use derive_new::new;
use tokio::sync::mpsc;

use crate::{
    session::SpectatorSession,
    signaling::waiting_for_match::waiting_in_room::WaitingForSpectatorHostInReservedRoom,
};

#[derive(new)]
pub struct WaitingForPureP2pSpectatorHost {
    spectator_session_rx: mpsc::Receiver<SpectatorSession>,
}

pub enum WaitingForSpectatorHost {
    PureP2p(WaitingForPureP2pSpectatorHost),
    ReservedRoom(WaitingForSpectatorHostInReservedRoom),
}

impl WaitingForSpectatorHost {
    pub fn try_into_session(self) -> Result<SpectatorSession, Self> {
        match self {
            Self::PureP2p(mut waiting) => waiting
                .spectator_session_rx
                .try_recv()
                .map_err(|_| WaitingForSpectatorHost::PureP2p(waiting)),
            Self::ReservedRoom(waiting) => waiting
                .try_into_session()
                .map_err(WaitingForSpectatorHost::ReservedRoom),
        }
    }
}
