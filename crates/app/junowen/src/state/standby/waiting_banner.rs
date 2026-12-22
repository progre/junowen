use std::ffi::c_void;

use junowen_th19::{Th19, structs::others::RenderingText};

use crate::signaling::waiting_for_match::{WaitingForMatch, WaitingForOpponent, WaitingInRoom};

fn render_message(text_renderer: &c_void, th19: &Th19, msg: &str, color: u32) {
    let mut text = RenderingText::default();
    text.set_text(msg.as_bytes());
    text.set_x(16, th19.window_inner());
    text.set_y(4, th19.window_inner());
    text.color = color;
    th19.render_text(text_renderer, &text);
}

fn render_waiting_message<T>(
    location: &str,
    room: &WaitingInRoom<T>,
    th19: &Th19,
    text_renderer: &c_void,
) {
    let room_name = room.room_name();
    let dot = ".".repeat((room.elapsed().as_secs() % 4) as usize);
    let msg = format!("Waiting in {}: {} {:<3}", location, room_name, dot);
    render_message(text_renderer, th19, &msg, 0xffc0c0c0);
    if !room.errors().is_empty() {
        let padding = " ".repeat(msg.chars().count());
        let msg = format!("{} E({})", padding, room.errors().len());
        render_message(text_renderer, th19, &msg, 0xffff2800);
    }
}

pub fn render_waiting_banner(
    th19: &Th19,
    text_renderer: &c_void,
    waiting_for_match: &Option<WaitingForMatch>,
) {
    match waiting_for_match {
        None
        | Some(WaitingForMatch::SpectatorHost(_))
        | Some(WaitingForMatch::Opponent(WaitingForOpponent::PureP2p(_))) => {}
        Some(WaitingForMatch::Opponent(WaitingForOpponent::SharedRoom(waiting))) => {
            render_waiting_message("Shared Room", waiting, th19, text_renderer);
        }
        Some(WaitingForMatch::Opponent(WaitingForOpponent::ReservedRoom(waiting))) => {
            render_waiting_message("Reserved Room", waiting, th19, text_renderer);
        }
        Some(WaitingForMatch::Opponent(WaitingForOpponent::TcpSignaling(waiting))) => {
            render_waiting_message("TCP Signaling", waiting, th19, text_renderer);
        }
    }
}
