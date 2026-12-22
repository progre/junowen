mod waiting_banner;

use std::ffi::c_void;

use junowen_th19::{Th19, structs::app::ScreenId, structs::others::RenderingText};
use tracing::trace;
use windows::Win32::Graphics::Direct3D9::IDirect3DDevice9;

use crate::{
    file::SettingsRepo, lobby::Lobby, signaling::waiting_for_match::WaitingForMatch,
    state::session::Session,
};

use self::waiting_banner::render_waiting_banner;

pub struct Standby {
    lobby: Lobby,
    waiting_for_match: Option<WaitingForMatch>,
}

impl Standby {
    pub fn new(settings_repo: SettingsRepo) -> Self {
        Self {
            lobby: Lobby::new(settings_repo),
            waiting_for_match: None,
        }
    }

    pub fn update_state(&mut self, th19: &Th19) -> Option<Session> {
        let session = self.try_into_session(th19)?;
        self.lobby.clear_input();
        Some(session)
    }

    fn try_into_session(&mut self, th19: &Th19) -> Option<Session> {
        let old_waiting = self.waiting_for_match.take()?;
        if let Some(main_menu) = th19.app().main_loop_tasks().find_main_menu() {
            if main_menu.screen_id() == ScreenId::OnlineVSMode {
                return None;
            }
        }
        match old_waiting {
            WaitingForMatch::Opponent(waiting) => {
                match waiting.try_into_session_and_waiting_for_spectator() {
                    Ok((session, waiting)) => {
                        trace!("session received");
                        Some(Session::battle_session(session, waiting))
                    }
                    Err(waiting) => {
                        self.waiting_for_match = Some(WaitingForMatch::Opponent(waiting));
                        None
                    }
                }
            }
            WaitingForMatch::SpectatorHost(waiting) => match waiting.try_into_session() {
                Ok(session) => {
                    trace!("session received");
                    Some(Session::spectator_session(session))
                }
                Err(waiting) => {
                    self.waiting_for_match = Some(WaitingForMatch::SpectatorHost(waiting));
                    None
                }
            },
        }
    }

    pub fn update_th19_on_input_menu(&mut self, th19: &mut Th19) {
        self.lobby.on_input_menu(th19, &mut self.waiting_for_match);
    }

    pub fn on_before_render_text(
        &self,
        th19: &Th19,
        text_renderer: &c_void,
        text: &mut RenderingText,
    ) {
        self.lobby.on_before_render_text(th19, text_renderer, text);
    }

    pub fn on_render_texts(&self, th19: &Th19, text_renderer: &c_void) {
        render_waiting_banner(th19, text_renderer, &self.waiting_for_match);
        self.lobby
            .on_render_texts(th19, text_renderer, &self.waiting_for_match);
    }

    pub fn on_before_render_object(&self, obj: &c_void) -> bool {
        !self.lobby.hides_object(obj)
    }

    pub fn render_overlay(&self, th19: &Th19, device: &IDirect3DDevice9) {
        self.lobby
            .render_overlay(th19, device, &self.waiting_for_match);
    }
}
