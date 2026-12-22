use std::collections::HashMap;

use derive_new::new;

#[derive(new)]
pub struct Lang {
    lang: HashMap<String, String>,
}

impl Lang {
    pub fn print(&self, msg: &str) {
        print!("{}", self.lang.get(msg).map(|s| s.as_str()).unwrap_or(msg));
    }

    pub fn println(&self, msg: &str) {
        println!("{}", self.lang.get(msg).map(|s| s.as_str()).unwrap_or(msg));
    }
}

pub fn to_lang_source(tag: &str) -> Option<&'static str> {
    match tag {
        "ja" => Some(include_str!("ja.toml")),
        _ => None,
    }
}
