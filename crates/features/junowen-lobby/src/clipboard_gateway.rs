use clipboard_win::{get_clipboard_string, set_clipboard_string};

pub fn get_text() -> Option<String> {
    get_clipboard_string().ok()
}

pub fn set_text(text: &str) {
    set_clipboard_string(text).unwrap();
}
