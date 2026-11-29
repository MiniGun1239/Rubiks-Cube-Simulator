use kiss3d::color::{BLACK, BLUE, BROWN, DARK_ORANGE, GREEN, ORANGE, ORANGE_RED, RED, WHITE, YELLOW};
use kiss3d::prelude::{Font, Light, OrbitCamera3d, SceneNode3d, Vec2, Vec3, Window};
use std::sync::Arc;
use crate::window::events;

const PIVOT: Vec3 = Vec3::new(0.0, 0.0, 0.0);
const EYE: Vec3 = Vec3::new(3.0, 3.0, 3.0);

pub(crate) async fn get_window() -> Window {
    Window::new("3x3 Cube").await
}

pub(crate) fn get_camera() -> OrbitCamera3d {
    OrbitCamera3d::new(EYE, PIVOT)
}

pub(crate) fn get_scene() -> SceneNode3d {
    SceneNode3d::empty()
        .add_light(
            Light::point(100.0)
        )
        .set_position(
            Vec3::new(2.0, 2.0, 2.0)
        )
}

pub(crate) fn get_cube(scene: &mut SceneNode3d) -> SceneNode3d {
    scene
        .add_cube(1.0, 1.0, 1.0)
        .set_position(Vec3::new(0.0, 0.0, 0.0))
        .set_color(BLACK)
}


/// (start_x, start_y, font_size, line_height)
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

pub(crate) fn render_notation(
    window: &mut Window,
    moves: &mut Vec<String>
) {
    let (start_x, start_y, font_size, line_height): (f32, f32, f32, f32) = prep_text();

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

pub(crate) async fn main_loop(
    window: &mut Window,
    scene: &mut SceneNode3d,
    camera: &mut OrbitCamera3d
) {
    let mut moves: Vec<String> = Vec::new();

    while window.render_3d(scene, camera).await {
        let breaking: bool;
        render_notation(window, &mut moves);
        breaking = events::check(window, &mut moves);
        handle_multiple_moves(&mut moves);

        if breaking {
            break;
        }
    }
}

pub(crate) async fn start_loop() {
    let mut window: Window = get_window().await;
    let mut scene: SceneNode3d = get_scene();

    let mut camera: OrbitCamera3d = get_camera();

    let mut cube: SceneNode3d = get_cube(&mut scene);
    let mut colored_cube = color_cube(&mut cube);

    let window_width = window.width();
    let window_height = window.height();
    println!("{}x{}", window_width, window_height);

    main_loop(&mut window, &mut scene, &mut camera).await;
}

fn color_cube(cube: &mut SceneNode3d) -> SceneNode3d {
    let mut cube_group = cube.add_group();
    let half = 0.5;
    let thickness = 0.01;

    let _right = cube_group
        .add_cube(thickness, 1.0, 1.0)
        .set_position(Vec3::new(half, 0.0, 0.0))
        .set_color(RED);
    let _left = cube_group
        .add_cube(thickness, 1.0, 1.0)
        .set_position(Vec3::new(-half, 0.0, 0.0))
        .set_color(ORANGE_RED);

    let _top = cube_group
        .add_cube(1.0, thickness, 1.0)
        .set_position(Vec3::new(0.0, half, 0.0))
        .set_color(WHITE);
    let _bottom = cube_group
        .add_cube(1.0, thickness, 1.0)
        .set_position(Vec3::new(0.0, -half, 0.0))
        .set_color(YELLOW);

    let _front = cube_group
        .add_cube(1.0, 1.0, thickness)
        .set_position(Vec3::new(0.0, 0.0, half))
        .set_color(GREEN);
    let _back = cube_group
        .add_cube(1.0, 1.0, thickness)
        .set_position(Vec3::new(0.0, 0.0, -half))
        .set_color(BLUE);

    cube_group
}

