use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MatchInitial<S> {
    pub game_settings: S,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RoundInitial {
    pub seed1: u32,
    pub seed2: u32,
    pub seed3: u32,
    pub seed4: u32,
}

/** input 以外はホストのみ発行できる */
#[derive(Debug, Deserialize, Serialize)]
pub enum SessionMessage<S> {
    InitMatch((String, Option<MatchInitial<S>>)),
    InitRound(Option<RoundInitial>),
    Delay(u8),
    Input(u16),
}
