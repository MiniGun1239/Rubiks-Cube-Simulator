use kiss3d::color::WHITE;
use kiss3d::glamx::Vec2;
use kiss3d::prelude::{
    Font,
    Window
};
use std::sync::Arc;


pub(crate) fn get_font() -> Font {
    let _font_ttf = include_bytes!("../../assets/fonts/JetBrainsMono-Bold.ttf");

    Font::from_bytes(_font_ttf).expect("Font loading error")
}

pub(crate) fn render_notation(
    window: &mut Window,
    moves: &mut Vec<String>
) {
    let (start_x, start_y, font_size, line_height): (f32, f32, f32, f32) = prep();

    for (i, line) in moves.iter().enumerate() {
        let y = start_y + (i as f32 * line_height);
        window.draw_text(
            line,
            Vec2::new(start_x, y),
            font_size,
            &Arc::new(get_font()),
            WHITE
        );

        if line.len() > 1 {
            // need to do this to work out horizontal shi
        }
    }
}

pub(crate) fn handle_multiple_moves(
    moves: &mut Vec<String>
) {
    let moves_len = moves.len();

    if moves_len >= 2 {
        if moves[moves_len - 1] == moves[moves_len - 2] {
            if moves.last().clone().unwrap().ends_with('2') {
                moves.pop();
                moves.pop();
            } else {
                moves.pop();
                let mut notation: String = moves[moves.len() - 1].clone();
                let length = moves.len();

                notation.truncate(1);
                notation.push('2');

                moves[length - 1] = notation;
            }
        }
    }
}

/// (start_x, start_y, font_size, line_height)
fn prep() -> (f32, f32, f32, f32) {
    let start_x: f32 = 16.0;
    let start_y: f32 = 16.0;
    let font_size:f32 = 24.0;
    let line_height: f32 = 28.0;

    (start_x, start_y, font_size, line_height)
}

