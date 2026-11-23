use std::sync::Arc;
use kiss3d::camera::OrbitCamera3d;
use kiss3d::color::{RED, WHITE};
use kiss3d::event::{Action, Key, Modifiers, WindowEvent};
use kiss3d::glamx::{Vec2, Vec3};
use kiss3d::light::Light;
use kiss3d::text::Font;
use kiss3d::scene::SceneNode3d;
use kiss3d::window::Window;

pub(crate) async fn make_cube_and_show_text_and_check_for_some_keypress() {
    let mut window: Window = Window::new("Cube").await;
    let mut camera: OrbitCamera3d = OrbitCamera3d::default();
    let mut scene: SceneNode3d = SceneNode3d::empty();

    scene
        .add_light(Light::point(100.0))
        .set_position(Vec3::new(2.0, 2.0, 2.0));


    let mut cube = scene.add_cube(1.0, 1.0, 1.0);
    cube.set_color(RED);

    let _font_tff = include_bytes!("../assets/JetBrainsMono-Bold.ttf");
    let font: Arc<Font> = Arc::new(Font::from_bytes(_font_tff).expect("Font loading error"));

    let mut moves: Vec<String> = vec![
        "R".to_string(),
        "U".to_string(),
        "R'".to_string(),
        "U'".to_string(),
        "R'".to_string(),
        "F".to_string(),
        "R2".to_string(),
        "U'".to_string(),
        "R'".to_string(),
        "U'".to_string(),
        "R".to_string(),
        "U'".to_string(),
        "R'".to_string(),
        "F'".to_string(),
    ];

    let start_x = 16.0;
    let start_y = 16.0;
    let font_size = 24.0;
    let line_height = 28.0;

    while window.render_3d(&mut scene, &mut camera).await {
        for (i, line) in moves.iter().enumerate() {
            let y = start_y + (i as f32) * line_height;
            window.draw_text(
                line,
                Vec2::new(start_x, y),
                font_size,
                &font,
                WHITE,
            );
        }

        for event in window.events().iter() {
            match event.value {
                WindowEvent::Key(Key::Space, Action::Press, _) | WindowEvent::Key(Key::RShift, Action::Press, _) => {
                    println!("Space Pressed");
                },
                WindowEvent::Key(Key::R, Action::Release, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("Right CounterClockwise");
                        moves.push("R'".to_string());
                    } else {
                        println!("Right Clockwise");
                        moves.push("R".to_string());
                    }
                }
                _ => {}
            }
        }
    }
}
