use junowen_lobby::LobbySettings;
use junowen_th19::Th19;

use crate::{TOKIO_RUNTIME, file::SettingsRepo};

pub struct LobbySettingsGateway<'a> {
    pub settings_repo: &'a SettingsRepo,
    pub th19: &'a Th19,
}

impl LobbySettings for LobbySettingsGateway<'_> {
    fn shared_room_name(&self) -> String {
        TOKIO_RUNTIME.block_on(self.settings_repo.shared_room_name(self.th19))
    }

    fn set_shared_room_name(&self, room_name: String) {
        TOKIO_RUNTIME.block_on(self.settings_repo.set_shared_room_name(room_name));
    }

    fn reserved_room_name(&self) -> String {
        TOKIO_RUNTIME.block_on(self.settings_repo.reserved_room_name(self.th19))
    }

    fn set_reserved_room_name(&self, room_name: String) {
        TOKIO_RUNTIME.block_on(self.settings_repo.set_reserved_room_name(room_name));
    }

    fn tcp_signaling_address(&self) -> String {
        TOKIO_RUNTIME.block_on(self.settings_repo.tcp_signaling_address())
    }

    fn set_tcp_signaling_address(&self, address: String) {
        TOKIO_RUNTIME.block_on(self.settings_repo.set_tcp_signaling_address(address));
    }

    fn tcp_signaling_offline(&self) -> bool {
        TOKIO_RUNTIME.block_on(self.settings_repo.tcp_signaling_offline())
    }

    fn set_tcp_signaling_offline(&self, offline: bool) {
        TOKIO_RUNTIME.block_on(self.settings_repo.set_tcp_signaling_offline(offline));
    }
}
