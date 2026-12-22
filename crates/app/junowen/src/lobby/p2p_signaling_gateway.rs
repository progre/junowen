use junowen_connection::{
    BATTLE_PROTOCOL, SPECTATOR_PROTOCOL,
    signaling::{
        SignalingCodeType, parse_signaling_code,
        socket::async_read_write_socket::SignalingServerMessage,
    },
};
use junowen_lobby::{P2pRole, P2pSignaling};
use tokio::sync::mpsc;

use crate::{
    session::{battle::BattleSession, spectator::SpectatorSession},
    signaling::{
        Signaling,
        waiting_for_match::{
            WaitingForMatch, WaitingForPureP2pOpponent, WaitingForPureP2pSpectatorHost,
        },
    },
};

enum SessionRx {
    Battle(mpsc::Receiver<BattleSession>),
    Spectator(mpsc::Receiver<SpectatorSession>),
}

fn code_types(role: P2pRole) -> (SignalingCodeType, SignalingCodeType) {
    match role {
        P2pRole::Host => (
            SignalingCodeType::BattleOffer,
            SignalingCodeType::BattleAnswer,
        ),
        P2pRole::Guest => (
            SignalingCodeType::BattleAnswer,
            SignalingCodeType::BattleOffer,
        ),
        P2pRole::Spectator => (
            SignalingCodeType::SpectatorOffer,
            SignalingCodeType::SpectatorAnswer,
        ),
    }
}

pub struct P2pSignalingGateway {
    role: P2pRole,
    signaling: Signaling,
    session_rx: Option<SessionRx>,
}

impl P2pSignalingGateway {
    pub fn new(role: P2pRole) -> Self {
        let (signaling, session_rx) = match role {
            P2pRole::Host => {
                let (tx, rx) = mpsc::channel(1);
                let signaling = Signaling::new(
                    tx,
                    |pc, dc| BattleSession::new(pc, dc, true),
                    BATTLE_PROTOCOL,
                );
                (signaling, SessionRx::Battle(rx))
            }
            P2pRole::Guest => {
                let (tx, rx) = mpsc::channel(1);
                let signaling = Signaling::new(
                    tx,
                    |pc, dc| BattleSession::new(pc, dc, false),
                    BATTLE_PROTOCOL,
                );
                (signaling, SessionRx::Battle(rx))
            }
            P2pRole::Spectator => {
                let (tx, rx) = mpsc::channel(1);
                let signaling = Signaling::new(tx, SpectatorSession::new, SPECTATOR_PROTOCOL);
                (signaling, SessionRx::Spectator(rx))
            }
        };
        Self {
            role,
            signaling,
            session_rx: Some(session_rx),
        }
    }
}

impl P2pSignaling for P2pSignalingGateway {
    type Waiting = WaitingForMatch;
    type Error = anyhow::Error;

    fn recv(&mut self) {
        self.signaling.recv();
    }

    fn own_code(&self) -> Option<String> {
        let (own_code_type, _) = code_types(self.role);
        let code = if self.role == P2pRole::Guest {
            self.signaling.answer()
        } else {
            self.signaling.offer()
        };
        code.as_ref().map(|code| own_code_type.to_string(code))
    }

    fn error(&self) -> Option<&anyhow::Error> {
        self.signaling.error().as_ref()
    }

    fn connected(&self) -> bool {
        self.signaling.connected()
    }

    fn accept_code(&mut self, text: &str) -> Option<(String, WaitingForMatch)> {
        let (_, expected) = code_types(self.role);
        let (code_type, sdp) = parse_signaling_code(text).ok()?;
        if code_type != expected {
            return None;
        }
        let code = expected.to_string(&sdp);
        let msg = if self.role == P2pRole::Guest {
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
