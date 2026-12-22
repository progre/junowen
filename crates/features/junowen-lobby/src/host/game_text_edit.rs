pub trait GameTextEdit {
    fn text(&self) -> String;
    fn font_type(&self) -> u32;
    fn shift_up(&mut self, dy: u32);
    fn set_position(&mut self, x: u32, y: u32);
    fn set_color(&mut self, color: u32);
}
