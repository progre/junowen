use junowen_th19::{Th19, structs::app::MainMenu};
use tokio::sync::mpsc::error::TryRecvError;

use crate::session::spectator_host::SpectatorHostSession;

use super::{
    waiting_for_pure_p2p_spectator::WaitingForPureP2pSpectator,
    waiting_in_room::WaitingForSpectatorInReservedRoom,
};

pub enum WaitingForSpectator {
    PureP2p(WaitingForPureP2pSpectator),
    ReservedRoom(WaitingForSpectatorInReservedRoom),
}

impl WaitingForSpectator {
    pub fn try_recv_session(
        &mut self,
        pushed: bool,
        menu: Option<&MainMenu>,
        th19: &Th19,
    ) -> Option<SpectatorHostSession> {
        match self {
            Self::PureP2p(waiting) => {
                waiting.update(pushed, menu, th19);
                match waiting {
                    WaitingForPureP2pSpectator::Standby { .. }
                    | WaitingForPureP2pSpectator::SignalingCodeRecved { .. } => None,
                    WaitingForPureP2pSpectator::SignalingCodeSent { session_rx, .. } => {
                        match session_rx.try_recv() {
                            Err(TryRecvError::Empty) => None,
                            Err(TryRecvError::Disconnected) => {
                                *self = Self::PureP2p(WaitingForPureP2pSpectator::standby());
                                None
                            }
                            Ok(session) => {
                                *self = Self::PureP2p(WaitingForPureP2pSpectator::standby());
                                Some(session)
                            }
                        }
                    }
                }
            }
            Self::ReservedRoom(waiting) => match waiting.try_session_and_waiting_for_spectator() {
                Ok((session, waiting)) => {
                    *self = waiting;
                    Some(session)
                }
                Err(_) => None,
            },
        }
    }
}
