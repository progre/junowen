use std::{fmt::Debug, sync::mpsc::RecvError};

use getset::{CopyGetters, Getters, Setters};
use serde::{Serialize, de::DeserializeOwned};
use tracing::{error, info, warn};

use crate::{
    message_channel::{MessageChannel, into_message_mpsc},
    session_message::RoundInitial,
};

use self::inbox::Inbox;

mod inbox;
mod message;

pub use message::{GameInitial, PlayerGameInitial, SpectatorInitial, SpectatorSessionMessage};

#[derive(CopyGetters, Getters, Setters)]
pub struct SpectatorSession<C, S> {
    _conn: C,
    inbox: Inbox<S>,
    spectator_initial: Option<SpectatorInitial<S>>,
    round_initial: Option<RoundInitial>,
}

impl<C, S> SpectatorSession<C, S>
where
    S: Debug + Serialize + DeserializeOwned + Send + 'static,
{
    pub fn new(conn: C, channel: impl MessageChannel) -> Self {
        let (_hook_outgoing_tx, hook_incoming_rx) = into_message_mpsc(channel);
        Self {
            _conn: conn,
            inbox: Inbox::new(hook_incoming_rx),
            spectator_initial: None,
            round_initial: None,
        }
    }

    pub fn spectator_initial(&self) -> Option<&SpectatorInitial<S>> {
        self.spectator_initial.as_ref()
    }

    /// 受信済みで未処理のメッセージ数を返す
    ///
    /// 呼び出し時点で受信できるメッセージをすべてバッファへ取り込む
    pub fn poll_buffered_len(&mut self) -> usize {
        self.inbox.fill_buffer();
        self.inbox.len()
    }

    /// ホスト側の準備が整うまで待つ必要があるため、ブロックせずに受信を試みる
    ///
    /// 受信できた場合は `true` を返す
    pub fn try_recv_init_spectator(&mut self) -> Result<bool, RecvError> {
        self.inbox.fill_buffer();
        let Some(msg) = self.inbox.pop_front() else {
            return if self.inbox.disconnected() {
                Err(RecvError)
            } else {
                Ok(false)
            };
        };
        let init = match msg {
            SpectatorSessionMessage::InitSpectator(init) => init,
            msg => {
                error!("unexpected message: {:?}", msg);
                return Err(RecvError);
            }
        };
        self.spectator_initial = Some(init);
        Ok(true)
    }

    /// 観戦者の試合中に次の試合が始まったかどうか
    ///
    /// 観戦者の試合がホストとずれた場合に起こる。この場合は今の試合を打ち切り、次の試合から同期し直す
    ///
    /// 試合中に受け取った `InitGame` はバッファの先頭に戻しておき、次の試合の待機状態で受け取る
    pub fn has_next_game_initial(&self) -> bool {
        matches!(
            self.inbox.front(),
            Some(SpectatorSessionMessage::InitGame(_))
        )
    }

    /// 前の試合で残ったラウンドの初期化情報を破棄する。試合開始を待つ状態に入るときに呼ぶ
    pub fn discard_round_initial(&mut self) {
        self.round_initial = None;
    }

    /// 試合開始時の状態をブロックせずに受信する
    ///
    /// 観戦者の試合がホストより早く終わった場合などに残った入力は読み捨てる
    pub fn try_recv_init_game(&mut self) -> Result<Option<GameInitial>, RecvError> {
        self.inbox.fill_buffer();
        while let Some(msg) = self.inbox.pop_front() {
            match msg {
                SpectatorSessionMessage::InitGame(init) => return Ok(Some(init)),
                SpectatorSessionMessage::InitSpectator(init) => {
                    error!("unexpected init spectator message: {:?}", init);
                    return Err(RecvError);
                }
                msg => warn!("discard message: {:?}", msg),
            }
        }
        if self.inbox.disconnected() {
            return Err(RecvError);
        }
        Ok(None)
    }

    /// 次の試合が始まっている場合は `None` を返す
    pub fn dequeue_init_round(&mut self) -> Result<Option<RoundInitial>, RecvError> {
        if let Some(round_initial) = self.round_initial.take() {
            return Ok(Some(round_initial));
        }
        loop {
            match self.inbox.next_message()? {
                SpectatorSessionMessage::InitSpectator(init) => {
                    error!("unexpected init spectator message: {:?}", init);
                    return Err(RecvError);
                }
                msg @ SpectatorSessionMessage::InitGame(_) => {
                    warn!("next game started during round over");
                    self.inbox.push_front(msg);
                    return Ok(None);
                }
                SpectatorSessionMessage::InitRound(round_initial) => {
                    return Ok(Some(round_initial));
                }
                SpectatorSessionMessage::Inputs(..) => continue,
            }
        }
    }

    pub fn dequeue_inputs(&mut self) -> Result<(u16, u16), RecvError> {
        if self.round_initial.is_some() {
            return Ok((0, 0));
        }
        match self.inbox.next_message()? {
            SpectatorSessionMessage::InitSpectator(init) => {
                error!("unexpected init spectator message: {:?}", init);
                Err(RecvError)
            }
            msg @ SpectatorSessionMessage::InitGame(_) => {
                warn!("next game started during game");
                self.inbox.push_front(msg);
                Ok((0, 0))
            }
            SpectatorSessionMessage::InitRound(round_initial) => {
                self.round_initial = Some(round_initial);
                Ok((0, 0))
            }
            SpectatorSessionMessage::Inputs(p1, p2) => Ok((p1, p2)),
        }
    }
}

impl<C, S> Drop for SpectatorSession<C, S> {
    fn drop(&mut self) {
        info!("spectator session guest closed");
    }
}
