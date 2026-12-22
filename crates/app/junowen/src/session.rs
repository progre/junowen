use std::sync::mpsc;

use bytes::Bytes;
use junowen_connection::{DataChannel, PeerConnection};
use junowen_session::MessageChannel;
use junowen_th19::structs::settings::GameSettings;
use tokio::spawn;
use tracing::debug;

pub use junowen_session::{GameInitial, PlayerGameInitial, RoundInitial};

pub type BattleSession = junowen_session::BattleSession<PeerConnection, GameSettings>;
pub type SpectatorSession = junowen_session::SpectatorSession<PeerConnection, GameSettings>;
pub type SpectatorHostSession = junowen_session::SpectatorHostSession<PeerConnection, GameSettings>;
pub type MatchInitial = junowen_session::MatchInitial<GameSettings>;
pub type SpectatorInitial = junowen_session::SpectatorInitial<GameSettings>;

pub struct MessageChannelGateway(pub DataChannel);

impl MessageChannel for MessageChannelGateway {
    fn into_mpsc<T: Send + 'static>(
        self,
        encode: fn(&T) -> Vec<u8>,
        decode: fn(&[u8]) -> anyhow::Result<T>,
    ) -> (mpsc::Sender<T>, mpsc::Receiver<T>) {
        let mut data_channel = self.0;
        let (hook_outgoing_tx, hook_outgoing_rx) = std::sync::mpsc::channel();
        let data_channel_message_sender = data_channel.message_sender.clone();

        spawn(async move {
            let mut hook_outgoing_rx = hook_outgoing_rx;
            loop {
                let (msg, reusable) = tokio::task::spawn_blocking(move || {
                    (hook_outgoing_rx.recv(), hook_outgoing_rx)
                })
                .await
                .unwrap();
                let msg = match msg {
                    Ok(ok) => ok,
                    Err(err) => {
                        debug!("recv hook outgoing msg error: {}", err);
                        return;
                    }
                };
                hook_outgoing_rx = reusable;
                let data = Bytes::from(encode(&msg));
                if let Err(err) = data_channel_message_sender.send(data).await {
                    debug!("send hook outgoing msg error: {}", err);
                    return;
                }
            }
        });

        let (hook_incoming_tx, hook_incoming_rx) = mpsc::channel();
        spawn(async move {
            loop {
                let Some(data) = data_channel.recv().await else {
                    return;
                };
                let msg = decode(&data).unwrap();
                if let Err(err) = hook_incoming_tx.send(msg) {
                    debug!("send hook incoming msg error: {}", err);
                    return;
                }
            }
        });
        (hook_outgoing_tx, hook_incoming_rx)
    }
}
