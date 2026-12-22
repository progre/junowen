use crate::{
    host::{GameMenu, GameMenuInput, GameTextEdit},
    menu::{GameText, GameTextRenderer, menu_item_color},
};

/// ゲーム本体がリピートを判定するのは、この処理より後になる。
/// そこで、押しっぱなしのボタンはリピート回数で判定する。
/// 回数がこの値と等しいフレームだけを、入力ありとする。
const REPEAT_COUNT: u32 = 25;

fn direction(current: bool, prev: bool, repeat_count: u32) -> bool {
    current && (!prev || repeat_count == REPEAT_COUNT)
}

pub struct TitleMenuModifier {
    first_time: bool,
    selected_junowen: bool,
}

impl Default for TitleMenuModifier {
    fn default() -> Self {
        Self::new()
    }
}

impl TitleMenuModifier {
    pub fn new() -> Self {
        Self {
            first_time: true,
            selected_junowen: false,
        }
    }

    pub fn is_lobby(&self, menu: &impl GameMenu) -> bool {
        menu.is_player_matchup_select() && self.selected_junowen
    }

    pub fn start_lobby(&mut self, menu: &impl GameMenu) -> bool {
        if !self.is_lobby(menu) {
            return false;
        }
        self.first_time = true;
        true
    }

    pub fn hides_object(&self, read_object_id: impl FnOnce() -> u32) -> bool {
        self.selected_junowen && (0xb4..=0xc0).contains(&read_object_id())
    }

    pub fn on_input_menu(&mut self, menu: &mut impl GameMenuInput) {
        if !menu.is_title() || menu.is_disabled() {
            return;
        }
        let current = menu.current_buttons();
        let prev = menu.prev_buttons();
        let up = direction(current.up, prev.up, menu.up_repeat_count());
        let down = direction(current.down, prev.down, menu.down_repeat_count());
        let decide = current.decide_pulsed(prev);
        let mut cursor = menu.cursor();
        if self.first_time {
            self.first_time = false;
            if self.selected_junowen {
                cursor = 2;
                menu.set_cursor(cursor);
            }
        }
        match (cursor, self.selected_junowen) {
            (2, false) => {
                if down {
                    self.selected_junowen = true;
                    menu.set_cursor(1);
                }
            }
            (2, true) => {
                if decide {
                    menu.press_shot();
                    menu.set_cursor(1);
                } else if up {
                    self.selected_junowen = false;
                    menu.set_cursor(3);
                } else if down {
                    self.selected_junowen = false;
                }
            }
            (3, _) => {
                if up {
                    self.selected_junowen = true;
                }
            }
            (7, _) => {
                self.selected_junowen = false;
            }
            _ => {}
        }
    }

    pub fn on_before_render_text(
        &self,
        menu: &impl GameMenu,
        text: &mut impl GameTextEdit,
        renderer: &impl GameTextRenderer,
    ) {
        if !menu.is_title() || menu.is_disabled() {
            return;
        }
        let label = text.text();
        if ["Story Mode", "VS Mode", "Online VS Mode"].contains(&label.as_str()) {
            text.shift_up(50);
        }
        let selected_junowen = [1, 2].contains(&menu.cursor()) && self.selected_junowen;
        if label == "VS Mode" && selected_junowen {
            // disable decide
            text.set_color(menu_item_color(text.font_type(), true, false));
        }
        if label == "Online VS Mode" {
            if selected_junowen {
                // disable shake
                text.set_position(64, 550);
                // reset color
                text.set_color(menu_item_color(text.font_type(), true, false));
            }
            render_junowen_item(renderer, selected_junowen);
        }
    }
}

fn render_junowen_item(renderer: &impl GameTextRenderer, selected: bool) {
    let mut game_text = GameText {
        text: b"Ju.N.Owen",
        x: 64,
        y: 600,
        color: menu_item_color(9, true, selected),
        font_type: 9,
        ..Default::default()
    };
    renderer.render_text(&game_text);

    game_text.color = if selected { 0xffff80e3 } else { 0xff806079 };
    game_text.font_type = 7;
    renderer.render_text(&game_text);
}
