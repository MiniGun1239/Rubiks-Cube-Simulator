use kiss3d::color::WHITE;
use kiss3d::glamx::Vec2;
use kiss3d::prelude::{
    Font,
    Window,
};
use std::sync::Arc;

const START_X: f32 = 16.0;
const START_Y: f32 = 16.0;
const FONT_SIZE: f32 = 24.0;
const LINE_HEIGHT: f32 = 28.0;


/// Embeds font and gives it
pub(crate) fn get_font() -> Font {
    let _font_ttf = include_bytes!("../../assets/fonts/JetBrainsMono-Bold.ttf");

    Font::from_bytes(_font_ttf).expect("Font loading error")
}

/// Displays the text VERTICALLY, down the screen
/// ...cant handle overflow yet
///
/// Renders `moves` on screen
pub(crate) fn render_notation(
    window: &mut Window,
    moves: &mut Vec<String>
) {
    for (i, line) in moves.iter().enumerate() {
        let y = START_Y + (i as f32 * LINE_HEIGHT);
        window.draw_text(
            line,
            Vec2::new(START_X, y),
            FONT_SIZE,
            &Arc::new(get_font()),
            WHITE
        );

        if line.len() > 1 {
            // need to do this to work out horizontal shi
        }
    }
}

/// Groups the latest back to back moves meaning,
/// if moves = [.., R, R], moves will be modified to [.., R2]
///
/// AND, if the back to back moves are doubled up already,
/// it will cancel them out (4 turns = return to original position), meaning,
/// if moves = [.., R2, R2], moves will be modified to [..]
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

