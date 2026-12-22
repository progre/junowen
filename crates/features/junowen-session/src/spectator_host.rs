use anyhow::Result;
use getset::{CopyGetters, Getters, Setters};
use serde::{Serialize, de::DeserializeOwned};
use tracing::info;

use crate::{
    message_channel::{MessageChannel, into_message_mpsc},
    session_message::RoundInitial,
    spectator::{GameInitial, SpectatorInitial, SpectatorSessionMessage},
};

#[derive(CopyGetters, Getters, Setters)]
pub struct SpectatorHostSession<C, S> {
    _conn: C,
    hook_outgoing_tx: std::sync::mpsc::Sender<SpectatorSessionMessage<S>>,
}

impl<C, S> SpectatorHostSession<C, S>
where
    S: Serialize + DeserializeOwned + Send + Sync + 'static,
{
    pub fn new(conn: C, channel: impl MessageChannel) -> Self {
        let (hook_outgoing_tx, _hook_incoming_rx) = into_message_mpsc(channel);
        Self {
            _conn: conn,
            hook_outgoing_tx,
        }
    }

    pub fn send_init_spectator(&self, init: SpectatorInitial<S>) -> Result<()> {
        Ok(self
            .hook_outgoing_tx
            .send(SpectatorSessionMessage::InitSpectator(init))?)
    }

    pub fn send_init_game(&self, init: GameInitial) -> Result<()> {
        Ok(self
            .hook_outgoing_tx
            .send(SpectatorSessionMessage::InitGame(init))?)
    }

    pub fn send_init_round(&self, init: RoundInitial) -> Result<()> {
        Ok(self
            .hook_outgoing_tx
            .send(SpectatorSessionMessage::InitRound(init))?)
    }

    pub fn send_inputs(&self, p1_input: u16, p2_input: u16) -> Result<()> {
        Ok(self
            .hook_outgoing_tx
            .send(SpectatorSessionMessage::Inputs(p1_input, p2_input))?)
    }
}

impl<C, S> Drop for SpectatorHostSession<C, S> {
    fn drop(&mut self) {
        info!("spectator session host closed");
    }
}
