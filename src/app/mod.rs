pub(crate) mod window;
pub(crate) mod text;
pub(crate) mod cube;
pub(crate) mod events;
pub(crate) mod camera;
pub(crate) mod scene;

// ---

use std::sync::Arc;
use crate::app::cube::CubeGrid;
use kiss3d::camera::{Camera3d, OrbitCamera3d};
use kiss3d::scene::SceneNode3d;
use kiss3d::text::Font;
use kiss3d::window::Window;
use crate::app::text::get_font;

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
    font: Arc<Font>,
    
    moves: &mut Vec<String>,
    all_moves: &mut Vec<String>,

    cube: &mut CubeGrid
) {
    while window.render_3d(scene, camera).await {
        let breaking: bool;

        camera.look_at(camera.eye(), camera::PIVOT);

        text::moves::render_notation(
            window,
            &font,
            moves
        );
        breaking = events::check(
            window,
            moves,
            all_moves,
            cube
        );
        
        text::moves::handle_multiple_moves(moves);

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
    let font: Arc<Font> = Arc::new(get_font());

    let mut moves: Vec<String> = Vec::new();
    let mut all_moves: Vec<String> = Vec::new();

    let mut cube_3x3: CubeGrid = cube::make::make_3x3x3(&mut scene);

    let window_width = window.width();
    let window_height = window.height();

    println!("Window Size: {}x{}", window_width, window_height);

    main_loop(
        &mut window,
        &mut scene,
        &mut camera,
        font,
        
        &mut moves,
        &mut all_moves,

        &mut cube_3x3
    ).await;
}

