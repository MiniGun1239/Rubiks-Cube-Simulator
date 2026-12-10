use kiss3d::event::{
    Action,
    Event,
    Key,
    Modifiers,
    WindowEvent,
};
use kiss3d::prelude::Window;
use crate::app::cube;
use crate::app::cube::CubeGrid;
use crate::app::cube::turn::ActiveMove3;

/// Calls both event checks
pub(crate) fn check (
    window: &mut Window,
    moves: &mut Vec<String>,
    all_moves: &mut Vec<String>,

    cube_grid: &mut CubeGrid
) -> bool {
    let mut breaking: bool = false;
    for event in window.events().iter() {
        breaking = false;
        handle_moves(
            &event,
            moves,
            all_moves,

            cube_grid,
        );
        if handle_breaks(&event) {
            breaking = true;
            break;
        }
    }

    breaking
}

/// Checks keyboard inputs for any moves
fn handle_moves(
    event: &Event,
    moves: &mut Vec<String>,
    all_moves: &mut Vec<String>,

    cube: &mut CubeGrid
) {
    let mut events: Vec<&str> = Vec::new();

    match event.value {
        WindowEvent::Key(Key::R, Action::Press, modifiers) => {
            if modifiers.contains(Modifiers::Shift) {
                println!("Right CounterClockwise");
                events.push("R'");

                let mut active_move: ActiveMove3 = ActiveMove3::from_notation("R'").unwrap();

                cube::turn::rotate::step_smoothly(
                    cube, &mut active_move, 1.0/30.0,
                );
            } else {
                println!("Right Clockwise");
                events.push("R");
            }
        },
        WindowEvent::Key(Key::U, Action::Press, modifiers) => {
            if modifiers.contains(Modifiers::Shift) {
                println!("Up CounterClockwise");
                events.push("U'");
            } else {
                println!("Up Clockwise");
                events.push("U");
            }
        },
        WindowEvent::Key(Key::F, Action::Press, modifiers) => {
            if modifiers.contains(Modifiers::Shift) {
                println!("Front CounterClockwise");
                events.push("F'");
            } else {
                println!("Front Clockwise");
                events.push("F");
            }
        },

        WindowEvent::Key(Key::L, Action::Press, modifiers) => {
            if modifiers.contains(Modifiers::Shift) {
                println!("Left CounterClockwise");
                events.push("L'");
            } else {
                println!("Left Clockwise");
                events.push("L");
            }
        },
        WindowEvent::Key(Key::D, Action::Press, modifiers) => {
            if modifiers.contains(Modifiers::Shift) {
                println!("Down CounterClockwise");
                events.push("D'");
            } else {
                println!("Down Clockwise");
                events.push("D");
            }
        },
        WindowEvent::Key(Key::B, Action::Press, modifiers) => {
            if modifiers.contains(Modifiers::Shift) {
                println!("Back CounterClockwise");
                events.push("B'");
            } else {
                println!("Back Clockwise");
                events.push("B");
            }
        },


        WindowEvent::Key(Key::M, Action::Press, modifiers) => {
            if modifiers.contains(Modifiers::Shift) {
                println!("Middle Slice Follow R");
                events.push("M'");
            } else {
                println!("Middle Slice Follow L");
                events.push("M");
            }
        },
        WindowEvent::Key(Key::E, Action::Press, modifiers) => {
            if modifiers.contains(Modifiers::Shift) {
                println!("Equator Slice Follow U");
                events.push("E'");
            } else {
                println!("Equator Slice Follow D");
                events.push("E");
            }
        },
        WindowEvent::Key(Key::S, Action::Press, modifiers) => {
            if modifiers.contains(Modifiers::Shift) {
                println!("Standing Slice Follow B");
                events.push("S'");
            } else {
                println!("Standing Slice Follow F");
                events.push("S");
            }
        },

        _ => {}
    }

    push_move(
        moves,
        all_moves,
        events
    );

    match event.value {
        WindowEvent::Key(Key::Back, Action::Press, _) => {
            if moves.len() > 0 {
                println!("Undo-ing {}", moves.pop().unwrap());
            }
        }

        _ => {}
    }
}

/// Checks keyboard inputs for breaks
fn handle_breaks(event: &Event) -> bool {
    match event.value {
        WindowEvent::Key(Key::Escape, Action::Press, _) => {
            return true;
        }

        _ => {}
    }
    false
}

/// Pushes the move to both the vectors
fn push_move(
    moves: &mut Vec<String>,
    all_moves: &mut Vec<String>,
    strings: Vec<&str>,
) {
    for string in strings {
        moves.push(string.to_string());
        all_moves.push(string.to_string());
    }
}

