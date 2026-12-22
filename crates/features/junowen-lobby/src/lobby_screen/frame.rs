use crate::{
    host::GameMenuInput,
    menu::{MenuDevice, MenuSound},
};

pub struct FrameDevice<'a, I: GameMenuInput>(pub &'a I);

impl<I: GameMenuInput> MenuDevice for FrameDevice<'_, I> {
    fn play_sound(&self, sound: MenuSound) {
        self.0.play_sound(sound);
    }

    fn keyboard_raw_keys(&self) -> &[u8; 256] {
        self.0.keyboard()
    }
}
