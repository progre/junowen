use crate::menu::{MenuButtons, MenuSound};

pub trait GameMenu {
    fn is_title(&self) -> bool;
    fn is_player_matchup_select(&self) -> bool;
    fn cursor(&self) -> u32;
    fn is_disabled(&self) -> bool;
}

pub trait GameMenuInput: GameMenu {
    fn current_buttons(&self) -> MenuButtons;
    fn prev_buttons(&self) -> MenuButtons;
    fn up_repeat_count(&self) -> u32;
    fn down_repeat_count(&self) -> u32;
    /// 仮想キーコードごとの押下状態。最上位ビットが立っていれば押されている
    fn keyboard(&self) -> &[u8; 256];
    fn play_sound(&self, sound: MenuSound);
    fn set_cursor(&mut self, cursor: u32);
    fn clear_input(&mut self);
    fn press_shot(&mut self);
    fn press_pause(&mut self);
}
