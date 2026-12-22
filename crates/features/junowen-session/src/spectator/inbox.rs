use std::{
    collections::VecDeque,
    sync::mpsc::{Receiver, RecvError, TryRecvError},
};

use crate::spectator::message::SpectatorSessionMessage;

pub struct Inbox<S> {
    hook_incoming_rx: Receiver<SpectatorSessionMessage<S>>,
    /// 受信済みで未処理のメッセージ。試合開始がホストより遅れた分を把握するために使う
    buffer: VecDeque<SpectatorSessionMessage<S>>,
    disconnected: bool,
}

impl<S> Inbox<S> {
    pub fn new(hook_incoming_rx: Receiver<SpectatorSessionMessage<S>>) -> Self {
        Self {
            hook_incoming_rx,
            buffer: VecDeque::new(),
            disconnected: false,
        }
    }

    pub fn disconnected(&self) -> bool {
        self.disconnected
    }

    pub fn front(&self) -> Option<&SpectatorSessionMessage<S>> {
        self.buffer.front()
    }

    pub fn push_front(&mut self, msg: SpectatorSessionMessage<S>) {
        self.buffer.push_front(msg);
    }

    pub fn pop_front(&mut self) -> Option<SpectatorSessionMessage<S>> {
        self.buffer.pop_front()
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn fill_buffer(&mut self) {
        loop {
            match self.hook_incoming_rx.try_recv() {
                Ok(msg) => self.buffer.push_back(msg),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.disconnected = true;
                    return;
                }
            }
        }
    }

    pub fn next_message(&mut self) -> Result<SpectatorSessionMessage<S>, RecvError> {
        if let Some(msg) = self.buffer.pop_front() {
            return Ok(msg);
        }
        self.hook_incoming_rx.recv()
    }
}
