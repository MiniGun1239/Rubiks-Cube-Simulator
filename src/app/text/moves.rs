use kiss3d::color::WHITE;
use kiss3d::glamx::Vec2;
use kiss3d::prelude::{Font, Window};
use std::sync::Arc;
use crate::app::text::{get_font, FONT_SIZE, LINE_HEIGHT, START_X, START_Y};



/// Displays the text VERTICALLY, down the screen  
/// ...cant handle overflow yet
///
/// Renders `moves` on screen
pub(crate) fn render_notation(
    window: &mut Window,
    font: &Arc<Font>,
    moves: &mut Vec<String>,
    all_moves: &mut Vec<String>,
) {
    for (i, line) in moves.iter().enumerate() {
        let y = START_Y + (i as f32 * LINE_HEIGHT);
        window.draw_text(
            line,
            Vec2::new(START_X, y),
            FONT_SIZE,
            font,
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

