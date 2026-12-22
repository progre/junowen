mod guest;
mod offerer;
mod offerer_menu;

use crate::{
    host::{Matchmaker, P2pRole, P2pSignaling, Translator},
    menu::{GameTextRenderer, MenuButtons, MenuDevice},
    overlay::OverlayText,
    scenes::LobbyScene,
};

use self::{guest::PureP2pGuest, offerer::PureP2pOfferer};

/// Pure P2P の 3 シーン。1 つを開いたら他は捨てる
pub struct PureP2pScenes<S> {
    host: Option<PureP2pOfferer<S>>,
    guest: Option<PureP2pGuest<S>>,
    spectator: Option<PureP2pOfferer<S>>,
}

impl<S> Default for PureP2pScenes<S> {
    fn default() -> Self {
        Self {
            host: None,
            guest: None,
            spectator: None,
        }
    }
}

impl<S: P2pSignaling> PureP2pScenes<S> {
    pub fn on_input_menu(
        &mut self,
        scene: LobbyScene,
        current_input: MenuButtons,
        prev_input: MenuButtons,
        device: &impl MenuDevice,
        matchmaker: &impl Matchmaker<Signaling = S>,
        waiting_for_match: &mut Option<S::Waiting>,
    ) -> Option<LobbyScene> {
        let result = match scene {
            LobbyScene::PureP2pHost => {
                if self.host.is_none() {
                    *waiting_for_match = None;
                    *self = Self {
                        host: Some(PureP2pOfferer::new(
                            P2pRole::Host,
                            matchmaker.start_signaling(P2pRole::Host),
                        )),
                        ..Default::default()
                    };
                }
                let host = self.host.as_mut().unwrap();
                host.on_input_menu(current_input, prev_input, device, matchmaker)
            }
            LobbyScene::PureP2pGuest => {
                if self.guest.is_none() {
                    *waiting_for_match = None;
                    *self = Self {
                        guest: Some(PureP2pGuest::new(
                            matchmaker.start_signaling(P2pRole::Guest),
                        )),
                        ..Default::default()
                    };
                }
                let guest = self.guest.as_mut().unwrap();
                guest.on_input_menu(current_input, prev_input, device, matchmaker)
            }
            LobbyScene::PureP2pSpectator => {
                if self.spectator.is_none() {
                    *waiting_for_match = None;
                    *self = Self {
                        spectator: Some(PureP2pOfferer::new(
                            P2pRole::Spectator,
                            matchmaker.start_signaling(P2pRole::Spectator),
                        )),
                        ..Default::default()
                    };
                }
                let spectator = self.spectator.as_mut().unwrap();
                spectator.on_input_menu(current_input, prev_input, device, matchmaker)
            }
            _ => unreachable!(),
        };
        if let Some(waiting) = result.request {
            *waiting_for_match = Some(waiting);
        }
        result.next_scene
    }

    pub fn on_render_texts(
        &self,
        scene: LobbyScene,
        renderer: &impl GameTextRenderer,
        translator: &impl Translator,
    ) {
        match scene {
            LobbyScene::PureP2pHost => self
                .host
                .as_ref()
                .unwrap()
                .on_render_texts(renderer, translator),
            LobbyScene::PureP2pGuest => self
                .guest
                .as_ref()
                .unwrap()
                .on_render_texts(renderer, translator),
            LobbyScene::PureP2pSpectator => self
                .spectator
                .as_ref()
                .unwrap()
                .on_render_texts(renderer, translator),
            _ => unreachable!(),
        }
    }

    pub fn overlay_texts(
        &self,
        scene: LobbyScene,
        translator: &impl Translator,
    ) -> Vec<OverlayText> {
        let texts = match scene {
            LobbyScene::PureP2pHost => self.host.as_ref().map(|x| x.overlay_texts(translator)),
            LobbyScene::PureP2pGuest => self.guest.as_ref().map(|x| x.overlay_texts(translator)),
            LobbyScene::PureP2pSpectator => {
                self.spectator.as_ref().map(|x| x.overlay_texts(translator))
            }
            _ => unreachable!(),
        };
        texts.unwrap_or_default()
    }
}
