pub(crate) mod moves;
pub mod notation;
// ---

use kiss3d::prelude::Font;

const START_X: f32 = 16.0;
const START_Y: f32 = 16.0;
const FONT_SIZE: f32 = 24.0;
const LINE_HEIGHT: f32 = 28.0;


/// Embeds font and gives it
pub(crate) fn get_font() -> Font {
    let _font_ttf = include_bytes!("../../../assets/fonts/JetBrainsMono-Bold.ttf");

    Font::from_bytes(_font_ttf).expect("Font loading error")
}

