#[derive(Clone, Copy, Debug)]
pub enum MenuSound {
    Buzzer,
    Cancel,
    Decide,
    Select,
}

pub trait MenuDevice {
    fn play_sound(&self, sound: MenuSound);
    fn keyboard_raw_keys(&self) -> &[u8; 256];
}
