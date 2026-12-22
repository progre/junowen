use std::fmt::Display;

use crate::{
    host::{LobbySettings, RoomWaiting, Translator},
    menu::{GameTextRenderer, MenuButtons, MenuDevice},
    scenes::{LobbyScene, MenuItem, OnMenuInputResult, OnSceneInputResult},
};

use super::{
    render_room_texts,
    tcp_signaling_menu::{
        ADDRESS_INPUT_ACTION_ID, CHANGE_ADDRESS_ACTION_ID, GUEST_ACTION_ID, HOST_ACTION_ID,
        OFFLINE_ACTION_ID, OFFLINE_ITEM_INDEX, TcpSignalingMenu,
    },
};

pub enum TcpSignalingRequest {
    Host { address: String, offline: bool },
    Guest { address: String, offline: bool },
    Leave,
}

pub struct TcpSignaling {
    menu: TcpSignalingMenu,
    address: Option<String>,
}

impl Default for TcpSignaling {
    fn default() -> Self {
        Self::new()
    }
}

impl TcpSignaling {
    pub fn new() -> Self {
        Self {
            menu: TcpSignalingMenu::new(),
            address: None,
        }
    }

    fn address(&self) -> &str {
        self.address.as_ref().unwrap()
    }

    pub fn on_input_menu(
        &mut self,
        settings: &impl LobbySettings,
        current_input: MenuButtons,
        prev_input: MenuButtons,
        device: &impl MenuDevice,
        waiting: bool,
    ) -> OnSceneInputResult<TcpSignalingRequest> {
        if self.address.is_none() {
            self.address = Some(settings.tcp_signaling_address());
        }
        if self.menu.offline().is_none() {
            self.menu.set_offline(settings.tcp_signaling_offline());
        }
        if !waiting && self.menu.has_role() {
            self.menu.change_to_idle();
        }

        match self
            .menu
            .common_menu_mut()
            .on_input_menu(current_input, prev_input, device)
        {
            OnMenuInputResult::None => OnSceneInputResult::none(),
            OnMenuInputResult::Cancel => OnSceneInputResult::change_scene(LobbyScene::Root),
            OnMenuInputResult::SubScene(_) => unreachable!(),
            OnMenuInputResult::Action(action) => match action.id() {
                HOST_ACTION_ID => {
                    if !self.menu.has_role() {
                        let address = self.address().to_owned();
                        let offline = self.menu.offline().unwrap();
                        self.menu.change_to_host();
                        OnSceneInputResult::request(TcpSignalingRequest::Host { address, offline })
                    } else {
                        self.menu.change_to_idle();
                        OnSceneInputResult::request(TcpSignalingRequest::Leave)
                    }
                }
                GUEST_ACTION_ID => {
                    if !self.menu.has_role() {
                        let address = self.address().to_owned();
                        let offline = self.menu.offline().unwrap();
                        self.menu.change_to_guest();
                        OnSceneInputResult::request(TcpSignalingRequest::Guest { address, offline })
                    } else {
                        self.menu.change_to_idle();
                        OnSceneInputResult::request(TcpSignalingRequest::Leave)
                    }
                }
                CHANGE_ADDRESS_ACTION_ID => {
                    let address = self.address().to_owned();
                    let MenuItem::TextInput(text_input_item) =
                        self.menu.common_menu_mut().menu_mut().selected_item_mut()
                    else {
                        unreachable!()
                    };
                    text_input_item.text_input_mut().set_value(address);
                    OnSceneInputResult::none()
                }
                ADDRESS_INPUT_ACTION_ID => {
                    let new_address = action.value().unwrap().to_owned();
                    self.address = Some(new_address.clone());
                    settings.set_tcp_signaling_address(new_address);
                    OnSceneInputResult::none()
                }
                OFFLINE_ACTION_ID => {
                    let offline = !self.menu.offline().unwrap();
                    self.menu.set_offline(offline);
                    settings.set_tcp_signaling_offline(offline);
                    OnSceneInputResult::none()
                }
                _ => unreachable!(),
            },
        }
    }

    pub fn on_render_texts<E: Display>(
        &self,
        waiting: Option<RoomWaiting<E>>,
        renderer: &impl GameTextRenderer,
    ) {
        render_room_texts(
            self.menu.common_menu(),
            waiting,
            "Address",
            Some(self.address()),
            renderer,
        );
    }

    pub fn text(&self, waiting: bool, translator: &impl Translator) -> String {
        if waiting {
            translator.translate("lobby.tcp_signaling_waiting")
        } else if self.menu.common_menu().menu().cursor() == OFFLINE_ITEM_INDEX {
            translator.translate("lobby.tcp_signaling_offline_mode")
        } else {
            String::new()
        }
    }
}
