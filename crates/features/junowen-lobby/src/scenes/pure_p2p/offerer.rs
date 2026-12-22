use crate::{
    clipboard_gateway,
    helper::signaling_code_line_count,
    host::{Matchmaker, P2pRole, P2pSignaling, Translator},
    menu::{GameTextRenderer, MenuButtons, MenuDevice, MenuSound},
    overlay::OverlayText,
    scenes::{CommonMenu, LobbyScene, OnMenuInputResult, OnSceneInputResult},
    text_layout::TextLayout,
};

use super::offerer_menu::{
    COPY_ACTION_ID, PASTE_ACTION_ID, REGENERATE_ACTION_ID, make_empty_menu, make_menu,
};

/// 相手の役割によって変わるメッセージの翻訳キー
struct Messages {
    share: &'static str,
    opponent_code: &'static str,
    waiting: &'static str,
}

fn label_and_messages(role: P2pRole) -> (&'static str, Messages) {
    match role {
        P2pRole::Host => (
            "Connect as a Host",
            Messages {
                share: "pure_p2p.host_share",
                opponent_code: "pure_p2p.host_opponent_code",
                waiting: "pure_p2p.host_waiting",
            },
        ),
        P2pRole::Spectator => (
            "Connect as a Spectator",
            Messages {
                share: "pure_p2p.spectator_share",
                opponent_code: "pure_p2p.spectator_opponent_code",
                waiting: "pure_p2p.spectator_waiting",
            },
        ),
        P2pRole::Guest => unreachable!(),
    }
}

pub struct PureP2pOfferer<S> {
    role: P2pRole,
    messages: Messages,
    common_menu: CommonMenu,
    signaling: S,
    answer: Option<String>,
    /// 0: require generate, 1: copied, 2: already copied, 3: copied again
    copy_state: u8,
}

impl<S: P2pSignaling> PureP2pOfferer<S> {
    pub fn new(role: P2pRole, signaling: S) -> Self {
        let (label, messages) = label_and_messages(role);
        Self {
            role,
            messages,
            common_menu: make_menu(label),
            signaling,
            answer: None,
            copy_state: 0,
        }
    }

    fn reset(&mut self, matchmaker: &impl Matchmaker<Signaling = S>) {
        *self = Self::new(self.role, matchmaker.start_signaling(self.role));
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
        if self.copy_state == 0
            && let Some(offer) = self.signaling.own_code()
        {
            clipboard_gateway::set_text(&offer);
            self.copy_state = 1;
        }
        match self
            .common_menu
            .on_input_menu(current_input, prev_input, device)
        {
            OnMenuInputResult::None => OnSceneInputResult::none(),
            OnMenuInputResult::Cancel => {
                self.copy_state = 2;
                if self.answer.is_some() || self.signaling.error().is_some() {
                    self.reset(matchmaker);
                }
                OnSceneInputResult::change_scene(LobbyScene::Root)
            }
            OnMenuInputResult::SubScene(_) => unreachable!(),
            OnMenuInputResult::Action(action) => match action.id() {
                REGENERATE_ACTION_ID => {
                    self.reset(matchmaker);
                    OnSceneInputResult::none()
                }
                COPY_ACTION_ID => {
                    clipboard_gateway::set_text(&self.signaling.own_code().unwrap());
                    self.copy_state = if self.copy_state <= 1 { 1 } else { 3 };
                    OnSceneInputResult::none()
                }
                PASTE_ACTION_ID => self.paste_answer(device),
                _ => unreachable!(),
            },
        }
    }

    fn paste_answer(&mut self, device: &impl MenuDevice) -> OnSceneInputResult<S::Waiting> {
        let accepted =
            clipboard_gateway::get_text().and_then(|text| self.signaling.accept_code(&text));
        let Some((answer, waiting)) = accepted else {
            device.play_sound(MenuSound::Buzzer);
            return OnSceneInputResult::none();
        };
        device.play_sound(MenuSound::Decide);
        self.answer = Some(answer);
        self.common_menu = make_empty_menu(self.common_menu.root_title());
        OnSceneInputResult::request(waiting)
    }

    fn layout(&self, translator: &impl Translator) -> TextLayout {
        let mut layout = TextLayout::default();
        let mut line = 0;
        'a: {
            let Some(offer) = self.signaling.own_code() else {
                layout.push_text(line, translator.translate("pure_p2p.preparing"));
                break 'a;
            };
            let key = if [2, 3].contains(&self.copy_state) {
                "pure_p2p.your_code_already_created"
            } else {
                "pure_p2p.your_code"
            };
            layout.push_text(line, translator.translate(key));
            line += 2;
            let offer_line_count = signaling_code_line_count(&offer);
            layout.push_code(line, offer);
            line += offer_line_count + 1;
            if [1, 3].contains(&self.copy_state) {
                layout.push_text(line, translator.translate("pure_p2p.copied_to_clipboard"));
                layout.push_text(line + 1, translator.translate(self.messages.share));
            }
            line += 3;
            layout.push_text(line, translator.translate(self.messages.opponent_code));
            let Some(answer) = &self.answer else {
                break 'a;
            };
            let answer_line_count = signaling_code_line_count(answer);
            line += 2;
            layout.push_code(line, answer.to_owned());
            line += answer_line_count + 1;
            layout.push_text(line, translator.translate(self.messages.waiting));
        }
        if let Some(err) = self.signaling.error() {
            line += 1;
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
