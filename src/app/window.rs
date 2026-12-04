use crate::app::{camera, cube, events, text};
use kiss3d::camera::Camera3d;
use kiss3d::prelude::{Light, OrbitCamera3d, SceneNode3d, Vec3, Window};
use crate::app::cube::CubeGrid;

/// Creates window
pub(crate) async fn get_window() -> Window {
    Window::new("3x3 Cube").await
}

/// Creates scene, and adds a light
pub(crate) fn get_scene() -> SceneNode3d {
    SceneNode3d::empty()
        .add_light(
            Light::point(100.0)
        )
        .set_position(
            Vec3::new(2.0, 2.0, 2.0)
        )
}

/// Just the loop, nothing special
///
/// Loops through (currently):
/// - Locks the camera (hopefully)
/// - renders the moves done
/// - handles multiple moves
pub(crate) async fn main_loop(
    window: &mut Window,
    scene: &mut SceneNode3d,
    camera: &mut OrbitCamera3d,
    moves: &mut Vec<String>,
) {
    while window.render_3d(scene, camera).await {
        let breaking: bool;

        camera.look_at(camera.eye(), camera::PIVOT);

        text::render_notation(window, moves);
        breaking = events::check(window, moves);
        text::handle_multiple_moves(moves);

        if breaking {
            break;
        }
    }
}

/// Initializes Variables and starts the main loop
pub(crate) async fn start_loop() {
    let mut window: Window = get_window().await;
    let mut scene: SceneNode3d = get_scene();
    let mut camera: OrbitCamera3d = camera::get();

    let mut moves: Vec<String> = Vec::new();

    let mut cube_3x3: CubeGrid = cube::make::make_3x3x3(&mut scene);

    let window_width = window.width();
    let window_height = window.height();
    println!("{}x{}", window_width, window_height);

    main_loop(&mut window, &mut scene, &mut camera, &mut moves).await;
}

