use crate::{
    host::Translator,
    menu::{GameTextRenderer, MenuButtons, MenuDevice},
    scenes::{CommonMenu, LobbyScene, Menu, MenuItem, OnMenuInputResult},
};

use super::OnSceneInputResult;

pub enum RootRequest {
    CloseLobby,
}

pub struct Root {
    common_menu: CommonMenu,
}

impl Default for Root {
    fn default() -> Self {
        Self::new()
    }
}

impl Root {
    pub fn new() -> Self {
        let menu = Menu::new(
            "Ju.N.Owen",
            None,
            vec![
                MenuItem::sub_scene("Shared Room", LobbyScene::SharedRoom),
                MenuItem::sub_scene("Reserved Room", LobbyScene::ReservedRoom),
                MenuItem::sub_scene("TCP Signaling", LobbyScene::TcpSignaling),
                MenuItem::sub_menu(
                    "Pure P2P",
                    None,
                    Menu::new(
                        "Pure P2P",
                        None,
                        vec![
                            MenuItem::sub_scene("Connect as a Host", LobbyScene::PureP2pHost),
                            MenuItem::sub_scene("Connect as a Guest", LobbyScene::PureP2pGuest),
                            MenuItem::sub_scene(
                                "Connect as a Spectator",
                                LobbyScene::PureP2pSpectator,
                            ),
                        ],
                        0,
                    ),
                ),
            ],
            0,
        );
        Self {
            common_menu: CommonMenu::new(true, 240, menu),
        }
    }

    pub fn on_input_menu(
        &mut self,
        current_input: MenuButtons,
        prev_input: MenuButtons,
        device: &impl MenuDevice,
    ) -> OnSceneInputResult<RootRequest> {
        match self
            .common_menu
            .on_input_menu(current_input, prev_input, device)
        {
            OnMenuInputResult::None => OnSceneInputResult::none(),
            OnMenuInputResult::Cancel => OnSceneInputResult {
                next_scene: Some(LobbyScene::Root),
                request: Some(RootRequest::CloseLobby),
            },
            OnMenuInputResult::SubScene(scene) => OnSceneInputResult::change_scene(scene),
            OnMenuInputResult::Action(..) => unreachable!(),
        }
    }

    pub fn on_render_texts(&self, renderer: &impl GameTextRenderer) {
        self.common_menu.on_render_texts(renderer);
    }

    pub fn text(&self, translator: &impl Translator) -> String {
        match self.common_menu.menu().cursor() {
            0 => translator.translate("lobby.shared_room"),
            1 => translator.translate("lobby.reserved_room"),
            2 => translator.translate("lobby.tcp_signaling"),
            3 => {
                if self.common_menu.menu().decided() {
                    "".into()
                } else {
                    translator.translate("lobby.pure_p2p")
                }
            }
            _ => unreachable!(),
        }
    }
}
