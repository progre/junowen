use junowen_lobby::{MatchWaiting, Matchmaker, P2pRole, RoomWaiting, WaitingKind};

use crate::signaling::{WaitingForMatch, WaitingRoute};

use super::p2p_signaling_gateway::P2pSignalingGateway;

impl MatchWaiting for WaitingForMatch {
    type Error = anyhow::Error;

    fn kind(&self) -> WaitingKind {
        match self.route() {
            WaitingRoute::SharedRoom => WaitingKind::SharedRoom,
            WaitingRoute::ReservedRoomAsPlayer | WaitingRoute::ReservedRoomAsSpectator => {
                WaitingKind::ReservedRoom
            }
            WaitingRoute::TcpSignaling => WaitingKind::TcpSignaling,
            WaitingRoute::PureP2p => WaitingKind::PureP2p,
        }
    }

    fn recv(&mut self) {
        WaitingForMatch::recv(self);
    }

    fn room_status(&self) -> Option<RoomWaiting<'_, Self::Error>> {
        let status = WaitingForMatch::room_status(self)?;
        Some(RoomWaiting {
            elapsed: status.elapsed,
            errors: status.errors,
        })
    }
}

pub struct MatchmakerGateway;

impl Matchmaker for MatchmakerGateway {
    type Waiting = WaitingForMatch;
    type Signaling = P2pSignalingGateway;

    fn wait_in_shared_room(&self, room_name: String) -> WaitingForMatch {
        WaitingForMatch::shared_room(room_name)
    }

    fn wait_in_reserved_room_as_player(&self, room_name: String) -> WaitingForMatch {
        WaitingForMatch::reserved_room_as_player(room_name)
    }

    fn wait_in_reserved_room_as_spectator(&self, room_name: String) -> WaitingForMatch {
        WaitingForMatch::reserved_room_as_spectator(room_name)
    }

    fn host_tcp_signaling(&self, address: String, offline: bool) -> WaitingForMatch {
        WaitingForMatch::tcp_signaling_host(address, offline)
    }

    fn join_tcp_signaling(&self, address: String, offline: bool) -> WaitingForMatch {
        WaitingForMatch::tcp_signaling_guest(address, offline)
    }

    fn start_signaling(&self, role: P2pRole) -> P2pSignalingGateway {
        P2pSignalingGateway::new(role)
    }
}
