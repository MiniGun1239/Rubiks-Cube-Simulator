use std::f32::consts::{FRAC_PI_2, PI};
use kiss3d::camera::OrbitCamera3d;
use kiss3d::color::{RED, WHITE, GREEN, BLUE, YELLOW, ORANGE};
use kiss3d::event::{Action, Key, Modifiers, WindowEvent};
use kiss3d::glamx::{Quat, Vec2, Vec3};
use kiss3d::light::Light;
use kiss3d::scene::SceneNode3d;
use kiss3d::text::Font;
use kiss3d::window::Window;
use std::sync::Arc;
use std::time::Instant;

pub(crate) async fn make_cube_and_show_text_and_check_for_some_keypress_and_display_new_notation() {
    let mut window: Window = Window::new("Cube").await;
    let mut camera: OrbitCamera3d = OrbitCamera3d::default();
    let mut scene: SceneNode3d = SceneNode3d::empty();

    scene
        .add_light(Light::point(100.0))
        .set_position(Vec3::new(2.0, 2.0, 2.0));


    let mut cube = scene.add_cube(1.0, 1.0, 1.0);
    cube.set_color(RED);

    let x_axis = Vec3::new(1.0, 0.0, 0.0);
    let y_axis = Vec3::new(0.0, 1.0, 0.0);
    let z_axis = Vec3::new(0.0, 0.0, 1.0);

    let rot_up = Quat::from_axis_angle(x_axis, FRAC_PI_2);
    let rot_down = Quat::from_axis_angle(x_axis, FRAC_PI_2);

    let start_rotation = Quat::IDENTITY;
    let mut previous_rotation = start_rotation;

    let start_time = Instant::now();
    let duration = 0.5;

    let mut moves: Vec<String> = Vec::new();

    let _font_tff = include_bytes!("../assets/JetBrainsMono-Bold.ttf");
    let font: Arc<Font> = Arc::new(Font::from_bytes(_font_tff).expect("Font loading error"));

    let start_x: f32 = 16.0;
    let start_y: f32 = 16.0;
    let font_size: f32 = 24.0;
    let line_height: f32 = 28.0;

    while window.render_3d(&mut scene, &mut camera).await {
        let mut breaking: bool = false;

        for (i, line) in moves.iter().enumerate() {
            let y = start_y + (i as f32) * line_height;
            window.draw_text(
                line,
                Vec2::new(start_x, y),
                font_size,
                &font,
                WHITE,
            );

            if line.len() > 1 {
                // TODO
            }
        }

        for event in window.events().iter() {
            let elapsed = start_time.elapsed().as_secs_f32();
            let t = (elapsed / duration).clamp(0.0, 1.0);

            let smooth = 0.25;

            match event.value {
                WindowEvent::Key(Key::R, Action::Release, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("Right CounterClockwise");
                        moves.push("R'".to_string());
                    } else {
                        println!("Right Clockwise");
                        moves.push("R".to_string());

                        let current_rotation = start_rotation.slerp(rot_up, smooth);
                        let change = current_rotation * previous_rotation.inverse();

                        cube.append_rotation(change);
                        previous_rotation = current_rotation;
                    }
                }
                WindowEvent::Key(Key::L, Action::Press, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("Left CounterClockwise");
                        moves.push("L'".to_string());
                    } else {
                        println!("Left Clockwise");
                        moves.push("L".to_string());
                    }
                }
                WindowEvent::Key(Key::U, Action::Release, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("Up CounterClockwise");
                        moves.push("U'".to_string());
                    } else {
                        println!("Up Clockwise");
                        moves.push("U".to_string());
                    }
                }
                WindowEvent::Key(Key::D, Action::Press, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("Down CounterClockwise");
                        moves.push("D'".to_string());
                    } else {
                        println!("Down Clockwise");
                        moves.push("D".to_string());
                    }
                },
                WindowEvent::Key(Key::F, Action::Press, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("Front CounterClockwise");
                        moves.push("F'".to_string());
                    } else {
                        println!("Front Clockwise");
                        moves.push("F".to_string());
                    }
                },
                WindowEvent::Key(Key::B, Action::Release, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("Back CounterClockwise");
                        moves.push("B'".to_string());
                    } else {
                        println!("Back Clockwise");
                        moves.push("B".to_string());
                    }
                },

                WindowEvent::Key(Key::M, Action::Press, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("M Slice CounterClockwise");
                        moves.push("M'".to_string());
                    } else {
                        println!("M Slice Clockwise");
                        moves.push("M".to_string());
                    }
                },
                WindowEvent::Key(Key::S, Action::Release, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("S Slice CounterClockwise");
                        moves.push("S'".to_string());
                    } else {
                        println!("S Slice Clockwise");
                        moves.push("S".to_string());
                    }
                },
                WindowEvent::Key(Key::E, Action::Press, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("E Slice CounterClockwise");
                        moves.push("E'".to_string());
                    } else {
                        println!("E Slice Clockwise");
                        moves.push("E".to_string());
                    }
                }

                WindowEvent::Key(Key::Back, Action::Press, _) => {
                    if moves.len() > 0 {
                        println!("Undo-ing {}", moves.last().cloned().unwrap());
                        moves.pop();
                    }
                },
                WindowEvent::Key(Key::Escape, Action::Release, _) => {
                    for mv in moves.iter() {
                        print!("{mv} ");
                    }
                    println!();
                    breaking = true;
                }
                _ => {}
            }
        }

        let moves_len = moves.len();

        // TODO: change this to like: side: R, verbose: Right, moves: [-4, 4]
        if moves_len >= 2 {
            if moves[moves_len - 1] == moves[moves_len - 2] {
                if moves.last().cloned().unwrap().ends_with('2') {
                    moves.pop();
                    moves.pop();
                } else {
                    moves.pop();
                    let mut notation: String = moves.last().cloned().unwrap();
                    let length = moves.len();

                    notation.truncate(1);
                    notation.push_str("2");

                    moves[length - 1] = notation;
                }
            }
        }

        if breaking {
            break;
        }
    }
}
