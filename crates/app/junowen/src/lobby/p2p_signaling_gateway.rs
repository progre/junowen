use junowen_lobby::{P2pRole, P2pSignaling};

use crate::signaling::{PureP2pSignaling, WaitingForMatch};

pub struct P2pSignalingGateway(PureP2pSignaling);

impl P2pSignalingGateway {
    pub fn new(role: P2pRole) -> Self {
        Self(match role {
            P2pRole::Host => PureP2pSignaling::host(),
            P2pRole::Guest => PureP2pSignaling::guest(),
            P2pRole::Spectator => PureP2pSignaling::spectator(),
        })
    }
}

impl P2pSignaling for P2pSignalingGateway {
    type Waiting = WaitingForMatch;
    type Error = anyhow::Error;

    fn recv(&mut self) {
        self.0.recv();
    }

    fn own_code(&self) -> Option<String> {
        self.0.own_code()
    }

    fn error(&self) -> Option<&anyhow::Error> {
        self.0.error()
    }

    fn connected(&self) -> bool {
        self.0.connected()
    }

    fn accept_code(&mut self, text: &str) -> Option<(String, WaitingForMatch)> {
        self.0.accept_code(text)
    }
}
