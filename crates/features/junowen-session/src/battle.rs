use std::{fmt::Debug, sync::mpsc::RecvError};

use anyhow::Result;
use getset::{CopyGetters, Getters, Setters};
use serde::{Serialize, de::DeserializeOwned};
use tracing::{info, trace};

use crate::{
    delayed_inputs::DelayedInputs,
    message_channel::{MessageChannel, into_message_mpsc},
    session_message::{MatchInitial, RoundInitial},
};

#[derive(CopyGetters, Getters, Setters)]
pub struct BattleSession<C, S> {
    _conn: C,
    #[getset(get = "pub", set = "pub")]
    remote_player_name: String,
    #[getset(get_copy = "pub")]
    host: bool,
    delayed_inputs: DelayedInputs<S>,
    #[getset(set = "pub")]
    match_initial: Option<MatchInitial<S>>,
}

impl<C, S> Drop for BattleSession<C, S> {
    fn drop(&mut self) {
        info!("session closed");
    }
}

impl<C, S> BattleSession<C, S>
where
    S: Debug + Serialize + DeserializeOwned + Send + 'static,
{
    pub fn new(conn: C, channel: impl MessageChannel, host: bool) -> Self {
        let (hook_outgoing_tx, hook_incoming_rx) = into_message_mpsc(channel);
        Self {
            _conn: conn,
            remote_player_name: "".to_owned(),
            host,
            delayed_inputs: DelayedInputs::new(hook_outgoing_tx, hook_incoming_rx, host),
            match_initial: None,
        }
    }

    pub fn match_initial(&self) -> Option<&MatchInitial<S>> {
        self.match_initial.as_ref()
    }

    pub fn delay(&self) -> u8 {
        self.delayed_inputs.delay()
    }

    pub fn init_match(
        &mut self,
        player_name: String,
        init: Option<MatchInitial<S>>,
    ) -> Result<(String, Option<MatchInitial<S>>), RecvError> {
        debug_assert!(self.host == init.is_some());
        if let Some(init) = init {
            self.delayed_inputs
                .send_init_match((player_name, Some(init)));
            self.delayed_inputs.recv_init_match()
        } else {
            self.delayed_inputs.send_init_match((player_name, None));
            self.delayed_inputs.recv_init_match()
        }
    }

    pub fn init_round(
        &mut self,
        init: Option<RoundInitial>,
    ) -> Result<Option<RoundInitial>, RecvError> {
        debug_assert!(self.host == init.is_some());
        trace!("init_round");
        self.delayed_inputs.send_init_round(init);
        self.delayed_inputs.recv_init_round()
    }

    pub fn enqueue_input_and_dequeue(
        &mut self,
        input: u16,
        delay: Option<u8>,
    ) -> Result<(u16, u16), RecvError> {
        self.delayed_inputs.enqueue_input_and_dequeue(input, delay)
    }
}
