use std::fmt::Display;

use crate::{
    host::{LobbySettings, RoomWaiting},
    menu::{GameTextRenderer, MenuButtons, MenuDevice, MenuSound},
    scenes::{CommonMenu, LobbyScene, Menu, MenuItem, OnMenuInputResult, OnSceneInputResult},
};

use super::render_room_texts;

fn make_menu() -> CommonMenu {
    let menu = Menu::new(
        "Reserved Room",
        None,
        vec![
            MenuItem::sub_menu(
                "Enter as a Player",
                Some(0),
                Menu::new(
                    "Reserved Room",
                    Some(1),
                    vec![MenuItem::plain("Leave", 1, false)],
                    0,
                ),
            ),
            MenuItem::sub_menu(
                "Enter as a Spectator",
                Some(3),
                Menu::new(
                    "Reserved Room",
                    Some(1),
                    vec![MenuItem::plain("Leave", 1, false)],
                    0,
                ),
            ),
            MenuItem::text_input("Change Room Name", 11, 12, "Room name"),
        ],
        0,
    );
    CommonMenu::new(false, 240 + 56, menu)
}

pub enum ReservedRoomRequest {
    EnterAsPlayer { room_name: String },
    EnterAsSpectator { room_name: String },
    Leave,
}

pub struct ReservedRoom {
    menu: CommonMenu,
    enter: bool,
    room_name: Option<String>,
}

impl Default for ReservedRoom {
    fn default() -> Self {
        Self::new()
    }
}

impl ReservedRoom {
    pub fn new() -> Self {
        Self {
            menu: make_menu(),
            enter: false,
            room_name: None,
        }
    }

    fn room_name(&self) -> &str {
        self.room_name.as_ref().unwrap()
    }

    pub fn on_input_menu(
        &mut self,
        settings: &impl LobbySettings,
        current_input: MenuButtons,
        prev_input: MenuButtons,
        device: &impl MenuDevice,
        waiting: bool,
    ) -> OnSceneInputResult<ReservedRoomRequest> {
        if self.room_name.is_none() {
            self.room_name = Some(settings.reserved_room_name());
        }
        if !waiting && self.enter {
            self.enter = false;
            assert!(self.menu.menu_mut().bury());
        }

        match self.menu.on_input_menu(current_input, prev_input, device) {
            OnMenuInputResult::None => OnSceneInputResult::none(),
            OnMenuInputResult::Cancel => {
                self.enter = false;
                OnSceneInputResult {
                    next_scene: Some(LobbyScene::Root),
                    request: Some(ReservedRoomRequest::Leave),
                }
            }
            OnMenuInputResult::SubScene(_) => unreachable!(),
            OnMenuInputResult::Action(action) => match action.id() {
                0 => {
                    self.enter = true;
                    let room_name = self.room_name().to_owned();
                    OnSceneInputResult::request(ReservedRoomRequest::EnterAsPlayer { room_name })
                }
                1 => {
                    self.enter = false;
                    device.play_sound(MenuSound::Cancel);
                    self.menu.controller_mut().force_cancel();
                    OnSceneInputResult::request(ReservedRoomRequest::Leave)
                }
                3 => {
                    self.enter = true;
                    let room_name = self.room_name().to_owned();
                    OnSceneInputResult::request(ReservedRoomRequest::EnterAsSpectator { room_name })
                }
                11 => {
                    let room_name = self.room_name().to_owned();
                    let MenuItem::TextInput(text_input_item) =
                        self.menu.menu_mut().selected_item_mut()
                    else {
                        unreachable!()
                    };
                    text_input_item.text_input_mut().set_value(room_name);
                    OnSceneInputResult::none()
                }
                12 => {
                    let new_room_name = action.value().unwrap().to_owned();
                    self.room_name = Some(new_room_name.clone());
                    settings.set_reserved_room_name(new_room_name);
                    OnSceneInputResult::none()
                }
                _ => unreachable!(),
            },
        }
    }

    pub fn on_render_texts<E: Display>(
        &self,
        mut waiting: Option<RoomWaiting<E>>,
        renderer: &impl GameTextRenderer,
    ) {
        let mut room_name = Some(self.room_name());
        if !self.menu.menu().decided() {
            waiting = None;
        } else if waiting.is_none() {
            room_name = None;
        }
        render_room_texts(&self.menu, waiting, "Room name", room_name, renderer);
    }
}
