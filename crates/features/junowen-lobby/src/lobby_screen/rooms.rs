use crate::{
    host::{LobbySettings, MatchWaiting, Matchmaker, RoomWaiting, WaitingKind},
    menu::{MenuButtons, MenuDevice},
    scenes::{
        LobbyScene, ReservedRoom, ReservedRoomRequest, SharedRoom, SharedRoomRequest, TcpSignaling,
        TcpSignalingRequest,
    },
};

pub struct RoomInput<'a, S, D> {
    pub settings: &'a S,
    pub current: MenuButtons,
    pub prev: MenuButtons,
    pub device: &'a D,
}

/// 種類の合わない待ち状態は捨てる
fn take_waiting<W: MatchWaiting>(
    waiting_for_match: &mut Option<W>,
    kind: WaitingKind,
) -> Option<W> {
    let mut waiting = waiting_for_match.take().filter(|x| x.kind() == kind);
    if let Some(waiting) = &mut waiting {
        waiting.recv();
    }
    waiting
}

pub fn room_status<W: MatchWaiting>(
    waiting_for_match: &Option<W>,
    kind: WaitingKind,
) -> Option<RoomWaiting<'_, W::Error>> {
    waiting_for_match
        .as_ref()
        .filter(|x| x.kind() == kind)
        .and_then(|x| x.room_status())
}

pub fn on_input_shared_room<M: Matchmaker>(
    scene: &mut SharedRoom,
    input: RoomInput<impl LobbySettings, impl MenuDevice>,
    matchmaker: &M,
    waiting_for_match: &mut Option<M::Waiting>,
) -> Option<LobbyScene> {
    let mut waiting = take_waiting(waiting_for_match, WaitingKind::SharedRoom);
    let result = scene.on_input_menu(
        input.settings,
        input.current,
        input.prev,
        input.device,
        waiting.is_some(),
    );
    match result.request {
        Some(SharedRoomRequest::Enter { room_name }) => {
            waiting = Some(matchmaker.wait_in_shared_room(room_name));
        }
        Some(SharedRoomRequest::Leave) => waiting = None,
        None => {}
    }
    *waiting_for_match = waiting;
    result.next_scene
}

pub fn on_input_reserved_room<M: Matchmaker>(
    scene: &mut ReservedRoom,
    input: RoomInput<impl LobbySettings, impl MenuDevice>,
    matchmaker: &M,
    waiting_for_match: &mut Option<M::Waiting>,
) -> Option<LobbyScene> {
    let is_waiting = waiting_for_match.is_some();
    *waiting_for_match = take_waiting(waiting_for_match, WaitingKind::ReservedRoom);
    let result = scene.on_input_menu(
        input.settings,
        input.current,
        input.prev,
        input.device,
        is_waiting,
    );
    match result.request {
        Some(ReservedRoomRequest::EnterAsPlayer { room_name }) => {
            *waiting_for_match = Some(matchmaker.wait_in_reserved_room_as_player(room_name));
        }
        Some(ReservedRoomRequest::EnterAsSpectator { room_name }) => {
            *waiting_for_match = Some(matchmaker.wait_in_reserved_room_as_spectator(room_name));
        }
        Some(ReservedRoomRequest::Leave) => *waiting_for_match = None,
        None => {}
    }
    result.next_scene
}

pub fn on_input_tcp_signaling<M: Matchmaker>(
    scene: &mut TcpSignaling,
    input: RoomInput<impl LobbySettings, impl MenuDevice>,
    matchmaker: &M,
    waiting_for_match: &mut Option<M::Waiting>,
) -> Option<LobbyScene> {
    let mut waiting = take_waiting(waiting_for_match, WaitingKind::TcpSignaling);
    let result = scene.on_input_menu(
        input.settings,
        input.current,
        input.prev,
        input.device,
        waiting.is_some(),
    );
    match result.request {
        Some(TcpSignalingRequest::Host { address, offline }) => {
            waiting = Some(matchmaker.host_tcp_signaling(address, offline));
        }
        Some(TcpSignalingRequest::Guest { address, offline }) => {
            waiting = Some(matchmaker.join_tcp_signaling(address, offline));
        }
        Some(TcpSignalingRequest::Leave) => waiting = None,
        None => {}
    }
    *waiting_for_match = waiting;
    result.next_scene
}
