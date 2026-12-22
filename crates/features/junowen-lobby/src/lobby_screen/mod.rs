mod frame;
mod rooms;

use windows::Win32::Graphics::Direct3D9::IDirect3DDevice9;

use crate::{
    helper::overlay_description,
    host::{GameMenuInput, LobbySettings, Matchmaker, Translator, WaitingKind},
    menu::{GameTextRenderer, MenuButtons},
    overlay::{GameWindow, OverlayText, render_overlay},
    scenes::{
        LobbyScene, PureP2pScenes, ReservedRoom, Root, RootRequest, SharedRoom, TcpSignaling,
    },
};

use self::{
    frame::FrameDevice,
    rooms::{
        RoomInput, on_input_reserved_room, on_input_shared_room, on_input_tcp_signaling,
        room_status,
    },
};

pub struct LobbyScreen<M: Matchmaker> {
    scene: LobbyScene,
    prev_scene: LobbyScene,
    root: Root,
    shared_room: SharedRoom,
    reserved_room: ReservedRoom,
    tcp_signaling: TcpSignaling,
    pure_p2p: PureP2pScenes<M::Signaling>,
    prev_input: MenuButtons,
}

impl<M: Matchmaker> Default for LobbyScreen<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: Matchmaker> LobbyScreen<M> {
    pub fn new() -> Self {
        Self {
            scene: LobbyScene::Root,
            prev_scene: LobbyScene::Root,
            root: Root::new(),
            shared_room: SharedRoom::new(),
            reserved_room: ReservedRoom::new(),
            tcp_signaling: TcpSignaling::new(),
            pure_p2p: PureP2pScenes::default(),
            prev_input: MenuButtons::all_pressed(),
        }
    }

    pub fn clear_input(&mut self) {
        self.prev_input = MenuButtons::all_pressed();
    }

    pub fn on_input_menu(
        &mut self,
        menu: &mut impl GameMenuInput,
        matchmaker: &M,
        settings: &impl LobbySettings,
        waiting_for_match: &mut Option<M::Waiting>,
    ) {
        let current_input = menu.current_buttons();
        menu.clear_input();
        if self.on_input_scene(
            current_input,
            &*menu,
            matchmaker,
            settings,
            waiting_for_match,
        ) {
            menu.press_pause();
        }
    }

    fn on_input_scene(
        &mut self,
        current_input: MenuButtons,
        menu: &impl GameMenuInput,
        matchmaker: &M,
        settings: &impl LobbySettings,
        waiting_for_match: &mut Option<M::Waiting>,
    ) -> bool {
        self.prev_scene = self.scene;
        let device = FrameDevice(menu);
        let room_input = RoomInput {
            settings,
            current: current_input,
            prev: self.prev_input,
            device: &device,
        };
        let mut close_lobby = false;
        let next_scene = match self.scene {
            LobbyScene::Root => {
                let result = self
                    .root
                    .on_input_menu(current_input, self.prev_input, &device);
                close_lobby = matches!(result.request, Some(RootRequest::CloseLobby));
                result.next_scene
            }
            LobbyScene::SharedRoom => on_input_shared_room(
                &mut self.shared_room,
                room_input,
                matchmaker,
                waiting_for_match,
            ),
            LobbyScene::ReservedRoom => on_input_reserved_room(
                &mut self.reserved_room,
                room_input,
                matchmaker,
                waiting_for_match,
            ),
            LobbyScene::TcpSignaling => on_input_tcp_signaling(
                &mut self.tcp_signaling,
                room_input,
                matchmaker,
                waiting_for_match,
            ),
            scene @ (LobbyScene::PureP2pHost
            | LobbyScene::PureP2pGuest
            | LobbyScene::PureP2pSpectator) => self.pure_p2p.on_input_menu(
                scene,
                current_input,
                self.prev_input,
                &device,
                matchmaker,
                waiting_for_match,
            ),
        };
        if let Some(scene) = next_scene {
            self.scene = scene;
            self.prev_input = MenuButtons::all_pressed();
        } else {
            self.prev_input = current_input;
        }
        close_lobby
    }

    pub fn on_render_texts(
        &self,
        waiting: &Option<M::Waiting>,
        renderer: &impl GameTextRenderer,
        translator: &impl Translator,
    ) {
        match self.prev_scene {
            LobbyScene::Root => self.root.on_render_texts(renderer),
            LobbyScene::SharedRoom => self
                .shared_room
                .on_render_texts(room_status(waiting, WaitingKind::SharedRoom), renderer),
            LobbyScene::ReservedRoom => self
                .reserved_room
                .on_render_texts(room_status(waiting, WaitingKind::ReservedRoom), renderer),
            LobbyScene::TcpSignaling => self
                .tcp_signaling
                .on_render_texts(room_status(waiting, WaitingKind::TcpSignaling), renderer),
            scene @ (LobbyScene::PureP2pHost
            | LobbyScene::PureP2pGuest
            | LobbyScene::PureP2pSpectator) => {
                self.pure_p2p.on_render_texts(scene, renderer, translator)
            }
        }
    }

    pub fn render_overlay(
        &self,
        waiting: &Option<M::Waiting>,
        device: &IDirect3DDevice9,
        window: &impl GameWindow,
        translator: &impl Translator,
    ) {
        let texts = self.overlay_texts(waiting.is_some(), translator);
        render_overlay(device, window, &texts);
    }

    fn overlay_texts(&self, waiting: bool, translator: &impl Translator) -> Vec<OverlayText> {
        match self.scene {
            LobbyScene::Root => overlay_description(self.root.text(translator)),
            LobbyScene::SharedRoom => {
                overlay_description(self.shared_room.text(waiting, translator))
            }
            LobbyScene::ReservedRoom => vec![],
            LobbyScene::TcpSignaling => {
                overlay_description(self.tcp_signaling.text(waiting, translator))
            }
            scene @ (LobbyScene::PureP2pHost
            | LobbyScene::PureP2pGuest
            | LobbyScene::PureP2pSpectator) => self.pure_p2p.overlay_texts(scene, translator),
        }
    }
}
