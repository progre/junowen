use std::{fmt::Display, time::Duration};

pub struct RoomWaiting<'a, E> {
    pub elapsed: Duration,
    pub errors: &'a [E],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WaitingKind {
    SharedRoom,
    ReservedRoom,
    TcpSignaling,
    PureP2p,
}

pub trait MatchWaiting {
    type Error: Display;
    fn kind(&self) -> WaitingKind;
    fn recv(&mut self);
    fn room_status(&self) -> Option<RoomWaiting<'_, Self::Error>>;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum P2pRole {
    Host,
    Guest,
    Spectator,
}

pub trait P2pSignaling {
    type Waiting;
    type Error: Display;
    fn recv(&mut self);
    fn own_code(&self) -> Option<String>;
    fn error(&self) -> Option<&Self::Error>;
    fn connected(&self) -> bool;
    fn accept_code(&mut self, text: &str) -> Option<(String, Self::Waiting)>;
}

pub trait Matchmaker {
    type Waiting: MatchWaiting;
    type Signaling: P2pSignaling<Waiting = Self::Waiting>;
    fn wait_in_shared_room(&self, room_name: String) -> Self::Waiting;
    fn wait_in_reserved_room_as_player(&self, room_name: String) -> Self::Waiting;
    fn wait_in_reserved_room_as_spectator(&self, room_name: String) -> Self::Waiting;
    fn host_tcp_signaling(&self, address: String, offline: bool) -> Self::Waiting;
    fn join_tcp_signaling(&self, address: String, offline: bool) -> Self::Waiting;
    fn start_signaling(&self, role: P2pRole) -> Self::Signaling;
}
