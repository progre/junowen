use derive_new::new;
use getset::{CopyGetters, Getters};
use serde::{Deserialize, Serialize};

use crate::session_message::RoundInitial;

#[derive(new, Clone, Debug, Deserialize, Getters, Serialize)]
pub struct SpectatorInitial<S> {
    #[get = "pub"]
    p1_name: String,
    #[get = "pub"]
    p2_name: String,
    #[get = "pub"]
    game_settings: S,
}

#[derive(new, Clone, Copy, Debug, Deserialize, CopyGetters, PartialEq, Serialize)]
pub struct PlayerGameInitial {
    #[get_copy = "pub"]
    character: u8,
    #[get_copy = "pub"]
    card: u8,
}

/// 試合開始時の状態。観戦者はこれに合わせてキャラクターとカードを決定する
#[derive(new, Clone, Debug, Deserialize, CopyGetters, Getters, Serialize)]
pub struct GameInitial {
    #[get_copy = "pub"]
    difficulty: u8,
    #[get_copy = "pub"]
    p1: PlayerGameInitial,
    #[get_copy = "pub"]
    p2: PlayerGameInitial,
    #[get = "pub"]
    round_initial: RoundInitial,
}

#[derive(Debug, Deserialize, Serialize)]
pub enum SpectatorSessionMessage<S> {
    InitSpectator(SpectatorInitial<S>),
    InitGame(GameInitial),
    InitRound(RoundInitial),
    Inputs(u16, u16),
}
