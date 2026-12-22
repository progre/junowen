mod progress;
mod reserved;
mod shared;
mod tcp_signaling;
mod tcp_signaling_menu;

use std::fmt::Display;

use crate::{
    helper::render_text_line,
    host::RoomWaiting,
    menu::{GameTextRenderer, render_label_value},
    scenes::CommonMenu,
};

use self::progress::render_progress;

pub use self::{
    reserved::{ReservedRoom, ReservedRoomRequest},
    shared::{SharedRoom, SharedRoomRequest},
    tcp_signaling::{TcpSignaling, TcpSignalingRequest},
};

pub fn render_room_texts<E: Display>(
    menu: &CommonMenu,
    waiting: Option<RoomWaiting<E>>,
    label: &str,
    value: Option<&str>,
    renderer: &impl GameTextRenderer,
) {
    menu.on_render_texts(renderer);

    if let Some(value) = value {
        render_label_value(renderer, 240 - 56, 1, label, value);
    }
    if let Some(waiting) = waiting {
        render_progress(renderer, waiting.elapsed.as_secs_f64() / 4.0);
        for (i, error) in waiting.errors.iter().rev().enumerate() {
            let error_msg = format!("Failed: {}", error);
            render_text_line(renderer, 13 + i as u32, error_msg.as_bytes());
        }
    }
}
