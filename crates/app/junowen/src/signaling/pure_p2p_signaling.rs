use anyhow::Error;
use junowen_connection::{
    BATTLE_PROTOCOL, SPECTATOR_PROTOCOL,
    signaling::{
        SignalingCodeType, parse_signaling_code,
        socket::async_read_write_socket::SignalingServerMessage,
    },
};
use tokio::sync::mpsc;

use crate::{
    session::{BattleSession, SpectatorSession},
    signaling::{
        code_exchange::Signaling,
        waiting_for_match::{
            WaitingForMatch, waiting_for_opponent::WaitingForPureP2pOpponent,
            waiting_for_spectator_host::WaitingForPureP2pSpectatorHost,
        },
    },
};

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Host,
    Guest,
    Spectator,
}

fn code_types(role: Role) -> (SignalingCodeType, SignalingCodeType) {
    match role {
        Role::Host => (
            SignalingCodeType::BattleOffer,
            SignalingCodeType::BattleAnswer,
        ),
        Role::Guest => (
            SignalingCodeType::BattleAnswer,
            SignalingCodeType::BattleOffer,
        ),
        Role::Spectator => (
            SignalingCodeType::SpectatorOffer,
            SignalingCodeType::SpectatorAnswer,
        ),
    }
}

enum SessionRx {
    Battle(mpsc::Receiver<BattleSession>),
    Spectator(mpsc::Receiver<SpectatorSession>),
}

pub struct PureP2pSignaling {
    role: Role,
    signaling: Signaling,
    session_rx: Option<SessionRx>,
}

impl PureP2pSignaling {
    pub fn host() -> Self {
        let (tx, rx) = mpsc::channel(1);
        let signaling = Signaling::new(
            tx,
            |pc, dc| BattleSession::new(pc, dc, true),
            BATTLE_PROTOCOL,
        );
        Self::new(Role::Host, signaling, SessionRx::Battle(rx))
    }

    pub fn guest() -> Self {
        let (tx, rx) = mpsc::channel(1);
        let signaling = Signaling::new(
            tx,
            |pc, dc| BattleSession::new(pc, dc, false),
            BATTLE_PROTOCOL,
        );
        Self::new(Role::Guest, signaling, SessionRx::Battle(rx))
    }

    pub fn spectator() -> Self {
        let (tx, rx) = mpsc::channel(1);
        let signaling = Signaling::new(tx, SpectatorSession::new, SPECTATOR_PROTOCOL);
        Self::new(Role::Spectator, signaling, SessionRx::Spectator(rx))
    }

    fn new(role: Role, signaling: Signaling, session_rx: SessionRx) -> Self {
        Self {
            role,
            signaling,
            session_rx: Some(session_rx),
        }
    }

    pub fn recv(&mut self) {
        self.signaling.recv();
    }

    pub fn own_code(&self) -> Option<String> {
        let (own_code_type, _) = code_types(self.role);
        let code = if self.role == Role::Guest {
            self.signaling.answer()
        } else {
            self.signaling.offer()
        };
        code.as_ref().map(|code| own_code_type.to_string(code))
    }

    pub fn error(&self) -> Option<&Error> {
        self.signaling.error().as_ref()
    }

    pub fn connected(&self) -> bool {
        self.signaling.connected()
    }

    pub fn accept_code(&mut self, text: &str) -> Option<(String, WaitingForMatch)> {
        let (_, expected) = code_types(self.role);
        let (code_type, sdp) = parse_signaling_code(text).ok()?;
        if code_type != expected {
            return None;
        }
        let code = expected.to_string(&sdp);
        let msg = if self.role == Role::Guest {
            SignalingServerMessage::RequestAnswer(sdp)
        } else {
            SignalingServerMessage::SetAnswerDesc(sdp)
        };
        self.signaling
            .msg_tx_mut()
            .take()
            .unwrap()
            .send(msg)
            .unwrap();
        let waiting = match self.session_rx.take().unwrap() {
            SessionRx::Battle(rx) => WaitingForPureP2pOpponent::new(rx).into(),
            SessionRx::Spectator(rx) => WaitingForPureP2pSpectatorHost::new(rx).into(),
        };
        Some((code, waiting))
    }
}
