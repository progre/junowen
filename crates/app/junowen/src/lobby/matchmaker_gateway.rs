use junowen_lobby::{MatchWaiting, Matchmaker, P2pRole, RoomWaiting, WaitingKind};

use crate::signaling::waiting_for_match::{
    WaitingForMatch, WaitingForOpponent, WaitingForOpponentInReservedRoom,
    WaitingForOpponentInSharedRoom, WaitingForOpponentOverTcpSignaling, WaitingForSpectatorHost,
    WaitingForSpectatorHostInReservedRoom, WaitingInRoom,
};

use super::p2p_signaling_gateway::P2pSignalingGateway;

fn to_room_waiting<T>(waiting: &WaitingInRoom<T>) -> RoomWaiting<'_, anyhow::Error> {
    RoomWaiting {
        elapsed: waiting.elapsed(),
        errors: waiting.errors(),
    }
}

impl MatchWaiting for WaitingForMatch {
    type Error = anyhow::Error;

    fn kind(&self) -> WaitingKind {
        match self {
            Self::Opponent(WaitingForOpponent::SharedRoom(_)) => WaitingKind::SharedRoom,
            Self::Opponent(WaitingForOpponent::ReservedRoom(_))
            | Self::SpectatorHost(WaitingForSpectatorHost::ReservedRoom(_)) => {
                WaitingKind::ReservedRoom
            }
            Self::Opponent(WaitingForOpponent::TcpSignaling(_)) => WaitingKind::TcpSignaling,
            Self::Opponent(WaitingForOpponent::PureP2p(_))
            | Self::SpectatorHost(WaitingForSpectatorHost::PureP2p(_)) => WaitingKind::PureP2p,
        }
    }

    fn recv(&mut self) {
        match self {
            Self::Opponent(WaitingForOpponent::SharedRoom(waiting)) => waiting.recv(),
            Self::Opponent(WaitingForOpponent::ReservedRoom(waiting)) => waiting.recv(),
            Self::Opponent(WaitingForOpponent::TcpSignaling(waiting)) => waiting.recv(),
            Self::SpectatorHost(WaitingForSpectatorHost::ReservedRoom(waiting)) => waiting.recv(),
            Self::Opponent(WaitingForOpponent::PureP2p(_))
            | Self::SpectatorHost(WaitingForSpectatorHost::PureP2p(_)) => {}
        }
    }

    fn room_status(&self) -> Option<RoomWaiting<'_, Self::Error>> {
        match self {
            Self::Opponent(WaitingForOpponent::SharedRoom(waiting)) => {
                Some(to_room_waiting(waiting))
            }
            Self::Opponent(WaitingForOpponent::ReservedRoom(waiting)) => {
                Some(to_room_waiting(waiting))
            }
            Self::Opponent(WaitingForOpponent::TcpSignaling(waiting)) => {
                Some(to_room_waiting(waiting))
            }
            Self::SpectatorHost(WaitingForSpectatorHost::ReservedRoom(waiting)) => {
                Some(to_room_waiting(waiting))
            }
            Self::Opponent(WaitingForOpponent::PureP2p(_))
            | Self::SpectatorHost(WaitingForSpectatorHost::PureP2p(_)) => None,
        }
    }
}

pub struct MatchmakerGateway;

impl Matchmaker for MatchmakerGateway {
    type Waiting = WaitingForMatch;
    type Signaling = P2pSignalingGateway;

    fn wait_in_shared_room(&self, room_name: String) -> WaitingForMatch {
        WaitingForMatch::Opponent(WaitingForOpponent::SharedRoom(
            WaitingForOpponentInSharedRoom::new(room_name),
        ))
    }

    fn wait_in_reserved_room_as_player(&self, room_name: String) -> WaitingForMatch {
        WaitingForMatch::Opponent(WaitingForOpponent::ReservedRoom(
            WaitingForOpponentInReservedRoom::new(room_name),
        ))
    }

    fn wait_in_reserved_room_as_spectator(&self, room_name: String) -> WaitingForMatch {
        WaitingForMatch::SpectatorHost(WaitingForSpectatorHost::ReservedRoom(
            WaitingForSpectatorHostInReservedRoom::new(room_name),
        ))
    }

    fn host_tcp_signaling(&self, address: String, offline: bool) -> WaitingForMatch {
        WaitingForMatch::Opponent(WaitingForOpponent::TcpSignaling(
            WaitingForOpponentOverTcpSignaling::new_tcp_signaling_host(address, offline),
        ))
    }

    fn join_tcp_signaling(&self, address: String, offline: bool) -> WaitingForMatch {
        WaitingForMatch::Opponent(WaitingForOpponent::TcpSignaling(
            WaitingForOpponentOverTcpSignaling::new_tcp_signaling_guest(address, offline),
        ))
    }

    fn start_signaling(&self, role: P2pRole) -> P2pSignalingGateway {
        P2pSignalingGateway::new(role)
    }
}
