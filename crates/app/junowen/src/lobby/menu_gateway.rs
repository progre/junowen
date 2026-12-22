use std::borrow::Borrow;

use junowen_lobby::{GameMenu, GameMenuInput, MenuButtons, MenuSound};
use junowen_th19::{
    Th19,
    structs::{
        app::{MainMenu, ScreenId},
        input_devices::{Input, InputFlags, InputValue},
    },
};

use super::game_gateway::{play_sound, to_menu_buttons};

pub struct GameMenuGateway<M>(pub M);

impl<M: Borrow<MainMenu>> GameMenu for GameMenuGateway<M> {
    fn is_title(&self) -> bool {
        self.0.borrow().screen_id() == ScreenId::Title
    }

    fn is_player_matchup_select(&self) -> bool {
        self.0.borrow().screen_id() == ScreenId::PlayerMatchupSelect
    }

    fn cursor(&self) -> u32 {
        self.0.borrow().menu().cursor()
    }

    fn is_disabled(&self) -> bool {
        self.0.borrow().menu().num_disabled() > 0
    }
}

pub struct GameMenuInputGateway<'a> {
    pub th19: &'a Th19,
    pub main_menu: GameMenuGateway<&'a mut MainMenu>,
    pub input: &'a mut Input,
}

impl GameMenu for GameMenuInputGateway<'_> {
    fn is_title(&self) -> bool {
        self.main_menu.is_title()
    }

    fn is_player_matchup_select(&self) -> bool {
        self.main_menu.is_player_matchup_select()
    }

    fn cursor(&self) -> u32 {
        self.main_menu.cursor()
    }

    fn is_disabled(&self) -> bool {
        self.main_menu.is_disabled()
    }
}

impl GameMenuInput for GameMenuInputGateway<'_> {
    fn current_buttons(&self) -> MenuButtons {
        to_menu_buttons(self.input.current())
    }

    fn prev_buttons(&self) -> MenuButtons {
        to_menu_buttons(self.input.prev())
    }

    fn up_repeat_count(&self) -> u32 {
        self.input.up_repeat_count()
    }

    fn down_repeat_count(&self) -> u32 {
        self.input.down_repeat_count()
    }

    fn keyboard(&self) -> &[u8; 256] {
        self.th19.input_devices().keyboard_input().raw_keys()
    }

    fn play_sound(&self, sound: MenuSound) {
        play_sound(self.th19, sound);
    }

    fn set_cursor(&mut self, cursor: u32) {
        self.main_menu.0.menu_mut().set_cursor(cursor);
    }

    fn clear_input(&mut self) {
        self.input.set_current(InputValue::empty());
    }

    fn press_shot(&mut self) {
        self.input.set_current(InputFlags::SHOT.into());
    }

    fn press_pause(&mut self) {
        self.input.set_current(InputFlags::PAUSE.into());
    }
}
