use kiss3d::color::{BLACK, WHITE};
use kiss3d::event::{Action, Key, Modifiers, WindowEvent};
use kiss3d::prelude::{Font, Light, OrbitCamera3d, SceneNode3d, Vec2, Vec3, Window};
use std::sync::Arc;

pub(crate) async fn get_window() -> Window {
    Window::new("3x3 Cube").await
}

pub(crate) fn get_camera() -> OrbitCamera3d {
    OrbitCamera3d::default()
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

pub(crate) fn check_for_moves(
    window: &mut Window,
    moves: &mut Vec<String>
) {
    for event in window.events().iter() {
        match event.value {
            WindowEvent::Key(Key::R, Action::Press, modifiers) => {
                if modifiers.contains(Modifiers::Shift) {
                    println!("Right CounterClockwise");
                    moves.push("R'".to_string());
                } else {
                    println!("Right Clockwise");
                    moves.push("R".to_string());
                }
            },
            WindowEvent::Key(Key::U, Action::Press, modifiers) => {
                if modifiers.contains(Modifiers::Shift) {
                    println!("Up CounterClockwise");
                    moves.push("U'".to_string());
                } else {
                    println!("Up Clockwise");
                    moves.push("U".to_string());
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

            WindowEvent::Key(Key::L, Action::Press, modifiers) => {
                if modifiers.contains(Modifiers::Shift) {
                    println!("Left CounterClockwise");
                    moves.push("L'".to_string());
                } else {
                    println!("Left Clockwise");
                    moves.push("L".to_string());
                }
            },
            WindowEvent::Key(Key::D, Action::Press, modifiers) => {
                if modifiers.contains(Modifiers::Shift) {
                    println!("Down CounterClockwise");
                    moves.push("D'".to_string());
                } else {
                    println!("Down Clockwise");
                    moves.push("D".to_string());
                }
            },
            WindowEvent::Key(Key::B, Action::Press, modifiers) => {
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
                    println!("Middle Slice Follow R");
                    moves.push("M'".to_string());
                } else {
                    println!("Middle Slice Follow L");
                    moves.push("M".to_string());
                }
            },
            WindowEvent::Key(Key::E, Action::Press, modifiers) => {
                if modifiers.contains(Modifiers::Shift) {
                    println!("Equator Slice Follow U");
                    moves.push("E'".to_string());
                } else {
                    println!("Equator Slice Follow D");
                    moves.push("E".to_string());
                }
            },
            WindowEvent::Key(Key::S, Action::Press, modifiers) => {
                if modifiers.contains(Modifiers::Shift) {
                    println!("Standing Slice Follow B");
                    moves.push("S'".to_string());
                } else {
                    println!("Standing Slice Follow F");
                    moves.push("S".to_string());
                }
            }

            _ => {}
        }
    }
}

pub(crate) fn handle_multiple_moves(moves: &mut Vec<String>) {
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

pub(crate) fn handle_breaks(window: &mut Window) -> bool {
    for event in window.events().iter() {
        match event.value {
            WindowEvent::Key(Key::Back, Action::Press, _) => {
                return true;
            }

            _ => {}
        }
    }

    false
}

pub(crate) async fn main_loop(
    window: &mut Window,
    scene: &mut SceneNode3d,
    camera: &mut OrbitCamera3d
) {
    let mut moves: Vec<String> = Vec::new();

    while window.render_3d(scene, camera).await {
        render_notation(window, &mut moves);
        check_for_moves(window, &mut moves);
        handle_multiple_moves(&mut moves);

        if handle_breaks(window) {
            break;
        }
    }
}

pub(crate) async fn start_loop() {
    let mut window: Window = get_window().await;
    let mut scene: SceneNode3d = get_scene();
    let mut camera: OrbitCamera3d = get_camera();

    let mut cube: SceneNode3d = get_cube(&mut scene);
    color_cube(&mut cube);

    main_loop(&mut window, &mut scene, &mut camera).await;
}

fn color_cube(_cube: &mut SceneNode3d) {
    // TODO: Do THIS
}

