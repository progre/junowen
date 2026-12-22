use std::ffi::c_void;

use junowen_lobby::{GameText, GameTextEdit, GameTextRenderer, GameWindow, MenuButtons, MenuSound};
use junowen_th19::{
    Th19,
    structs::{
        input_devices::{InputFlags, InputValue},
        others::{RenderingText, WindowInner},
    },
};

pub struct GameWindowGateway<'a>(pub &'a WindowInner);

impl GameWindow for GameWindowGateway<'_> {
    fn height(&self) -> u32 {
        self.0.height()
    }

    fn screen_left_offset(&self, screen_width: u32) -> u32 {
        self.0.screen_left_offset(screen_width)
    }

    fn screen_top_offset(&self, screen_height: u32) -> u32 {
        self.0.screen_top_offset(screen_height)
    }
}

pub fn to_menu_buttons(input: InputValue) -> MenuButtons {
    let bits = |flags: &[InputFlags]| {
        flags
            .iter()
            .enumerate()
            .filter(|&(_, &flag)| input.0.contains(flag))
            .fold(0u8, |acc, (i, _)| acc | (1 << i))
    };
    MenuButtons {
        up: input.0.contains(InputFlags::UP),
        down: input.0.contains(InputFlags::DOWN),
        decide: bits(&[InputFlags::SHOT, InputFlags::ENTER]),
        cancel: bits(&[InputFlags::CHARGE, InputFlags::BOMB, InputFlags::PAUSE]),
    }
}

pub fn play_sound(th19: &Th19, sound: MenuSound) {
    let id = match sound {
        MenuSound::Buzzer => 0x10,
        MenuSound::Cancel => 0x09,
        MenuSound::Decide => 0x07,
        MenuSound::Select => 0x0a,
    };
    th19.play_sound(th19.sound_manager(), id, 0);
}

pub struct GameTextRendererGateway<'a> {
    pub th19: &'a Th19,
    pub text_renderer: &'a c_void,
}

impl GameTextRenderer for GameTextRendererGateway<'_> {
    fn render_text(&self, text: &GameText) {
        let mut rt = RenderingText::default();
        rt.set_text(text.text);
        rt.set_x(text.x, self.th19.window_inner());
        rt.set_y(text.y, self.th19.window_inner());
        rt.color = text.color;
        rt.font_type = text.font_type;
        rt.drop_shadow = text.drop_shadow;
        rt.horizontal_align = text.horizontal_align;
        rt.vertical_align = text.vertical_align;
        self.th19.render_text(self.text_renderer, &rt);
    }
}

pub struct GameTextEditGateway<'a> {
    pub text: &'a mut RenderingText,
    pub window_inner: &'a WindowInner,
}

impl GameTextEdit for GameTextEditGateway<'_> {
    fn text(&self) -> String {
        self.text.text().unwrap().to_string_lossy().to_string()
    }

    fn font_type(&self) -> u32 {
        self.text.font_type
    }

    fn shift_up(&mut self, dy: u32) {
        self.text.sub_y(dy, self.window_inner);
    }

    fn set_position(&mut self, x: u32, y: u32) {
        self.text.set_x(x, self.window_inner);
        self.text.set_y(y, self.window_inner);
    }

    fn set_color(&mut self, color: u32) {
        self.text.color = color;
    }
}

pub fn object_id(obj: &c_void) -> u32 {
    let obj = obj as *const c_void;
    unsafe { *(obj.add(0x28) as *const u32) }
}
