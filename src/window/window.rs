use crate::window::{camera, cube, events, text};
use kiss3d::prelude::{Font, Light, OrbitCamera3d, SceneNode3d, Vec2, Vec3, Window};
use kiss3d::camera::Camera3d;

pub(crate) async fn get_window() -> Window {
    Window::new("3x3 Cube").await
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

pub(crate) async fn main_loop(
    window: &mut Window,
    scene: &mut SceneNode3d,
    camera: &mut OrbitCamera3d
) {
    let mut moves: Vec<String> = Vec::new();

    while window.render_3d(scene, camera).await {
        let breaking: bool;

        camera.look_at(camera.eye(), camera::PIVOT);

        text::render_notation(window, &mut moves);
        breaking = events::check(window, &mut moves);
        text::handle_multiple_moves(&mut moves);

        if breaking {
            break;
        }
    }
}

pub(crate) async fn start_loop() {
    let mut window: Window = get_window().await;
    let mut scene: SceneNode3d = get_scene();

    let mut camera: OrbitCamera3d = camera::get();

    let mut cube: SceneNode3d = cube::get(&mut scene);
    let mut colored_cube = cube::color_cube(&mut cube);

    let window_width = window.width();
    let window_height = window.height();
    println!("{}x{}", window_width, window_height);

    main_loop(&mut window, &mut scene, &mut camera).await;
}

