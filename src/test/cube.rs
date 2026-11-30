use kiss3d::camera::OrbitCamera3d;
use kiss3d::glamx::Vec3;
use kiss3d::light::Light;
use kiss3d::scene::SceneNode3d;
use kiss3d::window::Window;

pub(crate) async fn _make_cube_and_show_text_and_check_for_some_keypress_and_display_new_notation() {
    let mut window: Window = Window::new("Cube").await;
    let mut camera: OrbitCamera3d = OrbitCamera3d::default();
    let mut scene: SceneNode3d = SceneNode3d::empty()
        .add_light(Light::point(100.0))
        .set_position(Vec3::new(2.0, 2.0, 2.0));


    /*let mut cube = scene.add_cube(1.0, 1.0, 1.0);
    cube.set_color(RED);*/

    let mut moves: Vec<String> = Vec::new();

    /*let _font_tff = include_bytes!("../../assets/fonts/JetBrainsMono-Bold.ttf");
    let font: Arc<Font> = Arc::new(Font::from_bytes(_font_tff).expect("Font loading error"));*/

    /*let start_x: f32 = 16.0;
    let start_y: f32 = 16.0;
    let font_size: f32 = 24.0;
    let line_height: f32 = 28.0;*/

    while window.render_3d(&mut scene, &mut camera).await {
        let breaking: bool = false;

        /*for (i, line) in moves.iter().enumerate() {
            let y = start_y + (i as f32) * line_height;
            app.draw_text(
                line,
                Vec2::new(start_x, y),
                font_size,
                &font,
                WHITE,
            );

            if line.len() > 1 {
                // TODO
            }
        }*/

        /*for event in app.events().iter() {
            match event.value {
                WindowEvent::Key(Key::R, Action::Press, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("Right CounterClockwise");
                        moves.push("R'".to_string());
                    } else {
                        println!("Right Clockwise");
                        moves.push("R".to_string());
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
                        println!("Middle Slice Follow R");
                        moves.push("M'".to_string());
                    } else {
                        println!("Middle Slice Follow L");
                        moves.push("M".to_string());
                    }
                },
                WindowEvent::Key(Key::S, Action::Release, modifiers) => {
                    if modifiers.contains(Modifiers::Shift) {
                        println!("Standing Slice Follow B");
                        moves.push("S'".to_string());
                    } else {
                        println!("Standing Slice Follow F");
                        moves.push("S".to_string());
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
        }*/

        let moves_len = moves.len();

        // TODO: change this to a struct or data struct like: side: R, verbose: Right, moves: [-4, 4]
        if moves_len >= 2 {
            // TODO: there is a way to make this better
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

// pub(crate) fn get(scene: &mut SceneNode3d) -> SceneNode3d {
//     scene
//         .add_cube(1.0, 1.0, 1.0)
//         .set_position(Vec3::new(0.0, 0.0, 0.0))
//         .set_color(BLACK)
// }
//
//
// pub(crate) fn color_cube(cube: &mut SceneNode3d) -> SceneNode3d {
//     let mut cube_group = cube.add_group();
//     let half = 0.5;
//     let thickness = 0.01;
//
//     let _right = cube_group
//         .add_cube(thickness, 1.0, 1.0)
//         .set_position(Vec3::new(half, 0.0, 0.0))
//         .set_color(RED);
//     let _left = cube_group
//         .add_cube(thickness, 1.0, 1.0)
//         .set_position(Vec3::new(-half, 0.0, 0.0))
//         .set_color(ORANGE_RED);
//
//     let _top = cube_group
//         .add_cube(1.0, thickness, 1.0)
//         .set_position(Vec3::new(0.0, half, 0.0))
//         .set_color(WHITE);
//     let _bottom = cube_group
//         .add_cube(1.0, thickness, 1.0)
//         .set_position(Vec3::new(0.0, -half, 0.0))
//         .set_color(YELLOW);
//
//     let _front = cube_group
//         .add_cube(1.0, 1.0, thickness)
//         .set_position(Vec3::new(0.0, 0.0, half))
//         .set_color(GREEN);
//     let _back = cube_group
//         .add_cube(1.0, 1.0, thickness)
//         .set_position(Vec3::new(0.0, 0.0, -half))
//         .set_color(BLUE);
//
//     cube_group
// }