use kiss3d::prelude::{Font, OrbitCamera3d, SceneNode3d, Window};

pub(crate) async fn open_window() -> Window {
    let window: Window = Window::new("3x3 Cube").await;
    let camera: OrbitCamera3d = OrbitCamera3d::default();

    window
}

pub(crate) fn prep_text() -> (f32, f32, f32, f32) {
    let start_x: f32 = 16.0;
    let start_y: f32 = 16.0;
    let font_size:f32 = 24.0;
    let line_height: f32 = 28.0;

    (start_x, start_y, font_size, line_height)
}

pub(crate) fn get_font() -> Font {
    let _font_ttf = include_bytes!("../../assets/fonts/JetBrainsMono-Bold.ttf");

    Font::from_bytes(_font_ttf).expect("Font loading error")
}
