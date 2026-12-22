use derive_new::new;
use tokio::sync::mpsc;

use crate::{
    session::BattleSession,
    signaling::waiting_for_match::{
        waiting_for_pure_p2p_spectator::WaitingForPureP2pSpectator,
        waiting_for_spectator::WaitingForSpectator,
        waiting_in_room::{
            WaitingForOpponentInReservedRoom, WaitingForOpponentInSharedRoom,
            WaitingForOpponentOverTcpSignaling,
        },
    },
};

#[derive(new)]
pub struct WaitingForPureP2pOpponent {
    battle_session_rx: mpsc::Receiver<BattleSession>,
}

pub enum WaitingForOpponent {
    SharedRoom(WaitingForOpponentInSharedRoom),
    ReservedRoom(WaitingForOpponentInReservedRoom),
    TcpSignaling(WaitingForOpponentOverTcpSignaling),
    PureP2p(WaitingForPureP2pOpponent),
}

impl WaitingForOpponent {
    pub fn try_into_session_and_waiting_for_spectator(
        self,
    ) -> Result<(BattleSession, WaitingForSpectator), Self> {
        match self {
            Self::SharedRoom(waiting) => waiting
                .try_into_session()
                .map(|session| {
                    (
                        session,
                        WaitingForSpectator::PureP2p(WaitingForPureP2pSpectator::standby()),
                    )
                })
                .map_err(WaitingForOpponent::SharedRoom),
            Self::ReservedRoom(waiting) => waiting
                .try_into_session_and_waiting_for_spectator()
                .map_err(WaitingForOpponent::ReservedRoom),
            Self::TcpSignaling(waiting) => waiting
                .try_into_session()
                .map(|session| {
                    (
                        session,
                        WaitingForSpectator::PureP2p(WaitingForPureP2pSpectator::standby()),
                    )
                })
                .map_err(WaitingForOpponent::TcpSignaling),
            Self::PureP2p(mut waiting) => waiting
                .battle_session_rx
                .try_recv()
                .map(|session| {
                    (
                        session,
                        WaitingForSpectator::PureP2p(WaitingForPureP2pSpectator::standby()),
                    )
                })
                .map_err(|_| Self::PureP2p(waiting)),
        }
    }
}
