mod game_gateway;
mod matchmaker_gateway;
mod menu_gateway;
mod p2p_signaling_gateway;
mod settings_gateway;
mod translator_gateway;

use std::ffi::c_void;

use junowen_lobby::{LobbyScreen, TitleMenuModifier};
use junowen_th19::{
    Th19,
    structs::{app::MainMenu, others::RenderingText},
};
use windows::Win32::Graphics::Direct3D9::IDirect3DDevice9;

use crate::{file::SettingsRepo, signaling::waiting_for_match::WaitingForMatch};

use self::{
    game_gateway::{GameTextEditGateway, GameTextRendererGateway, GameWindowGateway, object_id},
    matchmaker_gateway::MatchmakerGateway,
    menu_gateway::{GameMenuGateway, GameMenuInputGateway},
    settings_gateway::LobbySettingsGateway,
    translator_gateway::TranslatorGateway,
};

fn find_main_menu(th19: &Th19) -> Option<GameMenuGateway<&MainMenu>> {
    th19.app()
        .main_loop_tasks()
        .find_main_menu()
        .map(GameMenuGateway)
}

pub struct Lobby {
    settings_repo: SettingsRepo,
    title_menu_modifier: TitleMenuModifier,
    lobby_screen: LobbyScreen<MatchmakerGateway>,
}

impl Lobby {
    pub fn new(settings_repo: SettingsRepo) -> Self {
        Self {
            settings_repo,
            title_menu_modifier: TitleMenuModifier::new(),
            lobby_screen: LobbyScreen::new(),
        }
    }

    pub fn clear_input(&mut self) {
        self.lobby_screen.clear_input();
    }

    pub fn on_input_menu(
        &mut self,
        th19: &mut Th19,
        waiting_for_match: &mut Option<WaitingForMatch>,
    ) {
        let Some(main_menu) = th19.app_mut().main_loop_tasks_mut().find_main_menu_mut() else {
            return;
        };
        let input = th19.menu_input_mut();
        let mut menu = GameMenuInputGateway {
            th19,
            main_menu: GameMenuGateway(main_menu),
            input,
        };
        self.title_menu_modifier.on_input_menu(&mut menu);
        if !self.title_menu_modifier.start_lobby(&menu) {
            return;
        }
        let settings = LobbySettingsGateway {
            settings_repo: &self.settings_repo,
            th19,
        };
        self.lobby_screen.on_input_menu(
            &mut menu,
            &MatchmakerGateway,
            &settings,
            waiting_for_match,
        );
    }

    pub fn on_before_render_text(
        &self,
        th19: &Th19,
        text_renderer: &c_void,
        text: &mut RenderingText,
    ) {
        let Some(main_menu) = find_main_menu(th19) else {
            return;
        };
        self.title_menu_modifier.on_before_render_text(
            &main_menu,
            &mut GameTextEditGateway {
                text,
                window_inner: th19.window_inner(),
            },
            &GameTextRendererGateway {
                th19,
                text_renderer,
            },
        );
    }

    pub fn on_render_texts(
        &self,
        th19: &Th19,
        text_renderer: &c_void,
        waiting_for_match: &Option<WaitingForMatch>,
    ) {
        let Some(main_menu) = find_main_menu(th19) else {
            return;
        };
        if !self.title_menu_modifier.is_lobby(&main_menu) {
            return;
        }
        let renderer = GameTextRendererGateway {
            th19,
            text_renderer,
        };
        self.lobby_screen
            .on_render_texts(waiting_for_match, &renderer, &TranslatorGateway);
    }

    pub fn hides_object(&self, obj: &c_void) -> bool {
        self.title_menu_modifier.hides_object(object_id(obj))
    }

    pub fn render_overlay(
        &self,
        th19: &Th19,
        device: &IDirect3DDevice9,
        waiting_for_match: &Option<WaitingForMatch>,
    ) {
        let Some(main_menu) = find_main_menu(th19) else {
            return;
        };
        if !self.title_menu_modifier.is_lobby(&main_menu) {
            return;
        }
        self.lobby_screen.render_overlay(
            waiting_for_match,
            device,
            &GameWindowGateway(th19.window_inner()),
            &TranslatorGateway,
        );
    }
}
