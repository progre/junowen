use std::ffi::c_void;

use junowen_th19::{Th19, structs::others::RenderingText};

use crate::signaling::{RoomStatus, WaitingForMatch, WaitingRoute};

fn render_message(text_renderer: &c_void, th19: &Th19, msg: &str, color: u32) {
    let mut text = RenderingText::default();
    text.set_text(msg.as_bytes());
    text.set_x(16, th19.window_inner());
    text.set_y(4, th19.window_inner());
    text.color = color;
    th19.render_text(text_renderer, &text);
}

fn render_waiting_message(location: &str, room: RoomStatus, th19: &Th19, text_renderer: &c_void) {
    let dot = ".".repeat((room.elapsed.as_secs() % 4) as usize);
    let msg = format!("Waiting in {}: {} {:<3}", location, room.room_name, dot);
    render_message(text_renderer, th19, &msg, 0xffc0c0c0);
    if !room.errors.is_empty() {
        let padding = " ".repeat(msg.chars().count());
        let msg = format!("{} E({})", padding, room.errors.len());
        render_message(text_renderer, th19, &msg, 0xffff2800);
    }
}

pub fn render_waiting_banner(
    th19: &Th19,
    text_renderer: &c_void,
    waiting_for_match: &Option<WaitingForMatch>,
) {
    let Some(waiting) = waiting_for_match else {
        return;
    };
    let location = match waiting.route() {
        WaitingRoute::SharedRoom => "Shared Room",
        WaitingRoute::ReservedRoomAsPlayer => "Reserved Room",
        WaitingRoute::TcpSignaling => "TCP Signaling",
        WaitingRoute::ReservedRoomAsSpectator | WaitingRoute::PureP2p => return,
    };
    let Some(room) = waiting.room_status() else {
        return;
    };
    render_waiting_message(location, room, th19, text_renderer);
}
