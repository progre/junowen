mod input_result;
mod pure_p2p;
mod room;
mod root;

use crate::menu;

pub use input_result::OnSceneInputResult;
pub use pure_p2p::PureP2pScenes;
pub use room::{
    ReservedRoom, ReservedRoomRequest, SharedRoom, SharedRoomRequest, TcpSignaling,
    TcpSignalingRequest,
};
pub use root::{Root, RootRequest};

#[derive(Clone, Copy, Debug)]
pub enum LobbyScene {
    Root,
    SharedRoom,
    ReservedRoom,
    TcpSignaling,
    PureP2pHost,
    PureP2pGuest,
    PureP2pSpectator,
}

pub type CommonMenu = menu::CommonMenu<LobbyScene>;
pub type Menu = menu::Menu<LobbyScene>;
pub type MenuItem = menu::MenuItem<LobbyScene>;
pub type OnMenuInputResult = menu::OnMenuInputResult<LobbyScene>;
