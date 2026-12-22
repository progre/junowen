use std::fmt::Display;

use crate::{
    host::{LobbySettings, RoomWaiting, Translator},
    menu::{GameTextRenderer, MenuButtons, MenuDevice},
    scenes::{CommonMenu, LobbyScene, Menu, MenuItem, OnMenuInputResult, OnSceneInputResult},
};

use super::render_room_texts;

fn make_menu() -> CommonMenu {
    let items = vec![
        MenuItem::plain("Enter the Room", 0, true),
        MenuItem::text_input("Change Room Name", 11, 12, "Room name"),
    ];
    CommonMenu::new(false, 240 + 56, Menu::new("Shared Room", None, items, 0))
}

pub enum SharedRoomRequest {
    Enter { room_name: String },
    Leave,
}

pub struct SharedRoom {
    menu: CommonMenu,
    enter: bool,
    room_name: Option<String>,
}

impl Default for SharedRoom {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedRoom {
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

    fn change_menu_to_enter(&mut self) {
        self.enter = false;
        let item = &mut self.menu.menu_mut().items_mut()[0];
        item.set_label("Enter the Room");
        let item = &mut self.menu.menu_mut().items_mut()[1];
        item.set_enabled(true);
    }
    fn change_menu_to_leave(&mut self) {
        self.enter = true;
        let item = &mut self.menu.menu_mut().items_mut()[0];
        item.set_label("Leave the Room");
        let item = &mut self.menu.menu_mut().items_mut()[1];
        item.set_enabled(false);
    }

    pub fn on_input_menu(
        &mut self,
        settings: &impl LobbySettings,
        current_input: MenuButtons,
        prev_input: MenuButtons,
        device: &impl MenuDevice,
        waiting: bool,
    ) -> OnSceneInputResult<SharedRoomRequest> {
        if self.room_name.is_none() {
            self.room_name = Some(settings.shared_room_name());
        }
        if waiting != self.enter {
            if waiting {
                self.change_menu_to_leave();
            } else {
                self.change_menu_to_enter();
            }
        }

        match self.menu.on_input_menu(current_input, prev_input, device) {
            OnMenuInputResult::None => OnSceneInputResult::none(),
            OnMenuInputResult::Cancel => OnSceneInputResult::change_scene(LobbyScene::Root),
            OnMenuInputResult::SubScene(_) => unreachable!(),
            OnMenuInputResult::Action(action) => match action.id() {
                0 => {
                    if !waiting {
                        let room_name = self.room_name().to_owned();
                        self.change_menu_to_leave();
                        OnSceneInputResult::request(SharedRoomRequest::Enter { room_name })
                    } else {
                        self.change_menu_to_enter();
                        OnSceneInputResult::request(SharedRoomRequest::Leave)
                    }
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
                    settings.set_shared_room_name(new_room_name);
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
            &self.menu,
            waiting,
            "Room name",
            Some(self.room_name()),
            renderer,
        );
    }

    pub fn text(&self, waiting: bool, translator: &impl Translator) -> String {
        if waiting {
            translator.translate("lobby.shared_room_waiting")
        } else {
            String::new()
        }
    }
}
