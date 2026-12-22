use std::f64::consts::PI;

use crate::menu::{GameText, GameTextRenderer};

const PROGRESS_X: u32 = 640;
const PROGRESS_Y: u32 = 160 + 32 * 11;

fn progress_alphas(progress: f64) -> Vec<u8> {
    const LENGTH: f64 = 20.0;
    let progress = progress / 2.0 % 1.0;

    // 4PI ごとに波と凪が交互に来る関数
    let curve = |x: f64| ((x + PI).cos() + 1.0) / 2.0 * ((x + PI) / 2.0).cos().ceil();

    (0..LENGTH as usize)
        .map(|i| {
            (curve((i as f64 / LENGTH / 2.0 - progress) * 4.0 * PI) * 0xff as f64).ceil() as u8
        })
        .collect()
}

/// アルファと cos カーブを使った表現
/// ボツ
#[allow(unused)]
fn render_progress_alpha(renderer: &impl GameTextRenderer, progress: f64) {
    let mut game_text = GameText {
        text: b"|                    |",
        x: PROGRESS_X,
        y: PROGRESS_Y,
        color: 0xff000000,
        font_type: 8,
        horizontal_align: 0,
        ..Default::default()
    };
    renderer.render_text(&game_text);

    game_text.color = 0xffffffff;
    game_text.font_type = 6;
    renderer.render_text(&game_text);

    for (i, &alpha) in progress_alphas(progress).iter().enumerate() {
        game_text.x = (650 - 200 + i * 20) as u32;

        game_text.text = b"-";
        game_text.color = (0xff - alpha) as u32 * 0x1000000;
        game_text.font_type = 8;
        renderer.render_text(&game_text);
        game_text.color |= 0x00ffffff;
        game_text.font_type = 6;
        renderer.render_text(&game_text);

        game_text.text = b"#";
        game_text.color = alpha as u32 * 0x1000000;
        game_text.font_type = 8;
        renderer.render_text(&game_text);
        game_text.color |= 0x00ffffff;
        game_text.font_type = 6;
        renderer.render_text(&game_text);
    }
}

fn progress_text(progress: f64) -> Vec<u8> {
    const BUFFER_TIME: f64 = 0.25;
    const LENGTH: f64 = 20.0 * (1.0 + BUFFER_TIME);
    let progress = ((progress / (1.0 + BUFFER_TIME) + 1.0) % 2.0 - 1.0) * LENGTH;
    let mut progress_text = vec![];
    let (progress, left_char, right_char, left_len) = if progress >= 0.0 {
        (progress, b'#', b'-', progress as usize)
    } else {
        let progress = -progress;
        (progress, b'-', b'#', LENGTH as usize - progress as usize)
    };
    let right_len = LENGTH as usize - left_len;
    progress_text.append(&mut vec![left_char; left_len]);
    if progress < LENGTH {
        progress_text.push(b'#');
    }
    progress_text.append(&mut vec![right_char; right_len]);

    let mut text = vec![b'['];
    progress_text[0..20].iter().for_each(|&x| text.push(x));
    text.push(b']');
    text
}

fn render_progress_item(renderer: &impl GameTextRenderer, alpha: u8, text: &[u8]) {
    let mut game_text = GameText {
        text,
        x: PROGRESS_X,
        y: PROGRESS_Y,
        color: alpha as u32 * 0x1000000,
        font_type: 8,
        horizontal_align: 0,
        ..Default::default()
    };
    renderer.render_text(&game_text);

    game_text.color = (alpha as u32 * 0x1000000) | 0x00ffffff;
    game_text.font_type = 6;
    renderer.render_text(&game_text);
}

pub fn render_progress(renderer: &impl GameTextRenderer, progress: f64) {
    let base_text = progress_text(progress);
    render_progress_item(renderer, 0xff, &base_text);
}
