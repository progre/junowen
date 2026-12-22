use std::io;

use anyhow::Result;
use clipboard_win::set_clipboard_string;
use junowen_connection::signaling::{CompressedSdp, SignalingCodeType, parse_signaling_code};

pub fn read_signaling_code(prompt: &str) -> Result<CompressedSdp> {
    println!("{}", prompt);
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    let (_, desc) = parse_signaling_code(&buf)?;
    Ok(desc)
}

pub fn print_signaling_code(code_type: SignalingCodeType, desc: &CompressedSdp) {
    let code = code_type.to_string(desc);
    println!("Your signaling code:");
    println!();
    println!("{}", code);
    println!();
    set_clipboard_string(&code).unwrap();
    println!("It was copied to your clipboard. Share it with the other player.");
    println!();
}
