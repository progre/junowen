use crate::{
    clipboard_gateway,
    helper::signaling_code_line_count,
    host::{Matchmaker, P2pRole, P2pSignaling, Translator},
    menu::{GameTextRenderer, MenuButtons, MenuDevice, MenuSound},
    overlay::OverlayText,
    scenes::{CommonMenu, LobbyScene, Menu, MenuItem, OnMenuInputResult, OnSceneInputResult},
    text_layout::TextLayout,
};

const PASTE_ACTION_ID: u8 = 0;
const COPY_ACTION_ID: u8 = 1;

pub struct PureP2pGuest<S> {
    common_menu: CommonMenu,
    signaling: S,
    offer: Option<String>,
    answer_generated: bool,
    error_received: bool,
}

impl<S: P2pSignaling> PureP2pGuest<S> {
    pub fn new(signaling: S) -> Self {
        Self {
            common_menu: CommonMenu::new(
                false,
                840,
                Menu::new(
                    "Connect as a Guest",
                    None,
                    vec![MenuItem::plain(
                        "Press SHOT to Paste",
                        PASTE_ACTION_ID,
                        false,
                    )],
                    0,
                ),
            ),
            signaling,
            offer: None,
            answer_generated: false,
            error_received: false,
        }
    }

    fn reset(&mut self, matchmaker: &impl Matchmaker<Signaling = S>) {
        *self = Self::new(matchmaker.start_signaling(P2pRole::Guest));
    }

    fn make_empty_menu(&self) -> CommonMenu {
        CommonMenu::new(
            false,
            0,
            Menu::new(self.common_menu.root_title(), None, vec![], 0),
        )
    }

    pub fn on_input_menu(
        &mut self,
        current_input: MenuButtons,
        prev_input: MenuButtons,
        device: &impl MenuDevice,
        matchmaker: &impl Matchmaker<Signaling = S>,
    ) -> OnSceneInputResult<S::Waiting> {
        self.signaling.recv();
        if self.signaling.connected() {
            self.reset(matchmaker);
        }
        if !self.answer_generated
            && let Some(answer) = self.signaling.own_code()
        {
            self.answer_generated = true;
            clipboard_gateway::set_text(&answer);
            self.common_menu = CommonMenu::new(
                false,
                840,
                Menu::new(
                    self.common_menu.root_title(),
                    None,
                    vec![MenuItem::plain(
                        "Press SHOT to Copy again",
                        COPY_ACTION_ID,
                        true,
                    )],
                    0,
                ),
            )
        }
        if !self.error_received && self.signaling.error().is_some() {
            self.error_received = true;
            self.common_menu = self.make_empty_menu();
        }
        match self
            .common_menu
            .on_input_menu(current_input, prev_input, device)
        {
            OnMenuInputResult::None => OnSceneInputResult::none(),
            OnMenuInputResult::Cancel => {
                self.reset(matchmaker);
                OnSceneInputResult::change_scene(LobbyScene::Root)
            }
            OnMenuInputResult::SubScene(_) => unreachable!(),
            OnMenuInputResult::Action(action) => match action.id() {
                PASTE_ACTION_ID => self.paste_offer(device),
                COPY_ACTION_ID => {
                    clipboard_gateway::set_text(&self.signaling.own_code().unwrap());
                    self.error_received = true;
                    OnSceneInputResult::none()
                }
                _ => unreachable!(),
            },
        }
    }

    fn paste_offer(&mut self, device: &impl MenuDevice) -> OnSceneInputResult<S::Waiting> {
        let accepted =
            clipboard_gateway::get_text().and_then(|text| self.signaling.accept_code(&text));
        let Some((offer, waiting)) = accepted else {
            device.play_sound(MenuSound::Buzzer);
            return OnSceneInputResult::none();
        };
        device.play_sound(MenuSound::Decide);
        self.offer = Some(offer);
        self.common_menu = self.make_empty_menu();
        OnSceneInputResult::request(waiting)
    }

    fn layout(&self, translator: &impl Translator) -> TextLayout {
        let mut layout = TextLayout::default();
        let mut line = 0;
        'a: {
            layout.push_text(line, translator.translate("pure_p2p.guest_opponent_code"));
            line += 2;
            let Some(offer) = self.offer.as_ref() else {
                break 'a;
            };
            let offer_line_count = signaling_code_line_count(offer);
            layout.push_code(line, offer.to_owned());
            line += offer_line_count + 1;
            layout.push_text(line, translator.translate("pure_p2p.your_code"));
            let Some(answer) = self.signaling.own_code() else {
                break 'a;
            };
            let answer_line_count = signaling_code_line_count(&answer);
            line += 2;
            layout.push_code(line, answer);
            line += answer_line_count + 1;
            layout.push_text(line, translator.translate("pure_p2p.copied_to_clipboard"));
            layout.push_text(line + 1, translator.translate("pure_p2p.guest_share"));
            line += 3;
            layout.push_text(line, translator.translate("pure_p2p.guest_waiting"));
        }
        if let Some(err) = self.signaling.error() {
            line += 2;
            layout.push_text(line, err.to_string());
        }
        layout
    }

    pub fn on_render_texts(&self, renderer: &impl GameTextRenderer, translator: &impl Translator) {
        self.common_menu.on_render_texts(renderer);
        self.layout(translator).render_codes(renderer);
    }

    pub fn overlay_texts(&self, translator: &impl Translator) -> Vec<OverlayText> {
        self.layout(translator).into_overlay_texts()
    }
}
