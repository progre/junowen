pub trait LobbySettings {
    fn shared_room_name(&self) -> String;
    fn set_shared_room_name(&self, room_name: String);
    fn reserved_room_name(&self) -> String;
    fn set_reserved_room_name(&self, room_name: String);
    fn tcp_signaling_address(&self) -> String;
    fn set_tcp_signaling_address(&self, address: String);
    fn tcp_signaling_offline(&self) -> bool;
    fn set_tcp_signaling_offline(&self, offline: bool);
}
