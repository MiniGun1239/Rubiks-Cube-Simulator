use kiss3d::event::{
    Action,
    Event,
    Key,
    Modifiers,
    WindowEvent,
};
use kiss3d::prelude::Window;


/// Calls both event checks
pub(crate) fn check (
    window: &mut Window,
    moves: &mut Vec<String>,
    all_moves: &mut Vec<String>,
) -> bool {
    let mut breaking: bool = false;
    for event in window.events().iter() {
        breaking = false;
        handle_moves(&event, moves);
        if handle_breaks(&event ) {
            breaking = true;
            break;
        }
    }

    breaking
}

/// Checks keyboard inputs for any moves
fn handle_moves(event: &Event, moves: &mut Vec<String>) {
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
        },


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

