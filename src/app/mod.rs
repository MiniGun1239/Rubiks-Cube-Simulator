pub(crate) mod window;
pub(crate) mod text;
pub(crate) mod cube;
pub(crate) mod events;
pub(crate) mod camera;
pub(crate) mod scene;

// ---

use crate::app::cube::CubeGrid;
use kiss3d::camera::{Camera3d, OrbitCamera3d};
use kiss3d::prelude::{SceneNode3d, Window};

/// Just the loop, nothing special
///
/// Loops through (currently):
/// - Locks the camera (badly)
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

        text::text::render_notation(window, moves);
        breaking = events::check(window, moves);
        text::text::handle_multiple_moves(moves);

        if breaking {
            break;
        }
    }
}

/// Initializes Variables and starts the main loop
pub(crate) async fn start_loop() {
    let mut window: Window = window::get().await;
    let mut scene: SceneNode3d = scene::get();
    let mut camera: OrbitCamera3d = camera::get();

    let mut moves: Vec<String> = Vec::new();

    let mut cube_3x3: CubeGrid = cube::make::make_3x3x3(&mut scene);

    let window_width = window.width();
    let window_height = window.height();

    println!("Window Size: {}x{}", window_width, window_height);

    main_loop(
        &mut window,
        &mut scene,
        &mut camera,
        &mut moves
    ).await;
}

