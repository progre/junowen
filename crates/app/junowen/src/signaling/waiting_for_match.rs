mod socket;
pub mod waiting_for_opponent;
mod waiting_for_pure_p2p_spectator;
mod waiting_for_spectator;
pub mod waiting_for_spectator_host;
mod waiting_in_room;

use std::time::Duration;

use anyhow::Error;

use crate::session::{BattleSession, SpectatorSession};

use self::{
    waiting_for_opponent::{WaitingForOpponent, WaitingForPureP2pOpponent},
    waiting_for_spectator_host::{WaitingForPureP2pSpectatorHost, WaitingForSpectatorHost},
    waiting_in_room::{
        WaitingForOpponentInReservedRoom, WaitingForOpponentInSharedRoom,
        WaitingForOpponentOverTcpSignaling, WaitingForSpectatorHostInReservedRoom, WaitingInRoom,
    },
};

pub use waiting_for_pure_p2p_spectator::WaitingForPureP2pSpectator;
pub use waiting_for_spectator::WaitingForSpectator;

fn encode_room_name(room_name: &str) -> String {
    urlencoding::encode(room_name).replace("%20", "+")
}

#[derive(Clone, Copy, PartialEq)]
pub enum WaitingRoute {
    SharedRoom,
    ReservedRoomAsPlayer,
    ReservedRoomAsSpectator,
    TcpSignaling,
    PureP2p,
}

pub struct RoomStatus<'a> {
    pub room_name: &'a str,
    pub elapsed: Duration,
    pub errors: &'a [Error],
}

fn room_status<T>(waiting: &WaitingInRoom<T>) -> RoomStatus<'_> {
    RoomStatus {
        room_name: waiting.room_name(),
        elapsed: waiting.elapsed(),
        errors: waiting.errors(),
    }
}

pub enum MatchedSession {
    Battle(BattleSession, WaitingForSpectator),
    Spectator(SpectatorSession),
}

pub enum WaitingForMatch {
    Opponent(WaitingForOpponent),
    SpectatorHost(WaitingForSpectatorHost),
}

impl WaitingForMatch {
    pub fn shared_room(room_name: String) -> Self {
        WaitingForOpponent::SharedRoom(WaitingForOpponentInSharedRoom::new(room_name)).into()
    }

    pub fn reserved_room_as_player(room_name: String) -> Self {
        WaitingForOpponent::ReservedRoom(WaitingForOpponentInReservedRoom::new(room_name)).into()
    }

    pub fn reserved_room_as_spectator(room_name: String) -> Self {
        Self::SpectatorHost(WaitingForSpectatorHost::ReservedRoom(
            WaitingForSpectatorHostInReservedRoom::new(room_name),
        ))
    }

    pub fn tcp_signaling_host(address: String, offline: bool) -> Self {
        WaitingForOpponent::TcpSignaling(
            WaitingForOpponentOverTcpSignaling::new_tcp_signaling_host(address, offline),
        )
        .into()
    }

    pub fn tcp_signaling_guest(address: String, offline: bool) -> Self {
        WaitingForOpponent::TcpSignaling(
            WaitingForOpponentOverTcpSignaling::new_tcp_signaling_guest(address, offline),
        )
        .into()
    }

    pub fn route(&self) -> WaitingRoute {
        match self {
            Self::Opponent(WaitingForOpponent::SharedRoom(_)) => WaitingRoute::SharedRoom,
            Self::Opponent(WaitingForOpponent::ReservedRoom(_)) => {
                WaitingRoute::ReservedRoomAsPlayer
            }
            Self::SpectatorHost(WaitingForSpectatorHost::ReservedRoom(_)) => {
                WaitingRoute::ReservedRoomAsSpectator
            }
            Self::Opponent(WaitingForOpponent::TcpSignaling(_)) => WaitingRoute::TcpSignaling,
            Self::Opponent(WaitingForOpponent::PureP2p(_))
            | Self::SpectatorHost(WaitingForSpectatorHost::PureP2p(_)) => WaitingRoute::PureP2p,
        }
    }

    pub fn room_status(&self) -> Option<RoomStatus<'_>> {
        match self {
            Self::Opponent(WaitingForOpponent::SharedRoom(waiting)) => Some(room_status(waiting)),
            Self::Opponent(WaitingForOpponent::ReservedRoom(waiting)) => Some(room_status(waiting)),
            Self::Opponent(WaitingForOpponent::TcpSignaling(waiting)) => Some(room_status(waiting)),
            Self::SpectatorHost(WaitingForSpectatorHost::ReservedRoom(waiting)) => {
                Some(room_status(waiting))
            }
            Self::Opponent(WaitingForOpponent::PureP2p(_))
            | Self::SpectatorHost(WaitingForSpectatorHost::PureP2p(_)) => None,
        }
    }

    pub fn recv(&mut self) {
        match self {
            Self::Opponent(WaitingForOpponent::SharedRoom(waiting)) => waiting.recv(),
            Self::Opponent(WaitingForOpponent::ReservedRoom(waiting)) => waiting.recv(),
            Self::Opponent(WaitingForOpponent::TcpSignaling(waiting)) => waiting.recv(),
            Self::SpectatorHost(WaitingForSpectatorHost::ReservedRoom(waiting)) => waiting.recv(),
            Self::Opponent(WaitingForOpponent::PureP2p(_))
            | Self::SpectatorHost(WaitingForSpectatorHost::PureP2p(_)) => {}
        }
    }

    pub fn try_into_session(self) -> Result<MatchedSession, Self> {
        match self {
            Self::Opponent(waiting) => waiting
                .try_into_session_and_waiting_for_spectator()
                .map(|(session, waiting)| MatchedSession::Battle(session, waiting))
                .map_err(Self::Opponent),
            Self::SpectatorHost(waiting) => waiting
                .try_into_session()
                .map(MatchedSession::Spectator)
                .map_err(Self::SpectatorHost),
        }
    }
}

impl From<WaitingForOpponent> for WaitingForMatch {
    fn from(value: WaitingForOpponent) -> Self {
        WaitingForMatch::Opponent(value)
    }
}

impl From<WaitingForPureP2pOpponent> for WaitingForMatch {
    fn from(value: WaitingForPureP2pOpponent) -> Self {
        WaitingForMatch::Opponent(WaitingForOpponent::PureP2p(value))
    }
}

impl From<WaitingForPureP2pSpectatorHost> for WaitingForMatch {
    fn from(value: WaitingForPureP2pSpectatorHost) -> Self {
        WaitingForMatch::SpectatorHost(WaitingForSpectatorHost::PureP2p(value))
    }
}
