pub(crate) enum Side {
    // Main Moves
    R, L,
    U, D,
    F, B,

    // Wide Moves for NxN cubes >3 (3x3, 4x4, ...)
    Rw, Lw,
    Uw, Dw,
    Fw, Bw,

    // Full Center Slice Moves for odd NxN cubes (3x3, 5x5, ...)
    M, E, S,
}

impl Side {
    pub(crate) fn as_str(&self) -> &str {
        match self {
            Side::R => "R", Side::L => "L",
            Side::U => "U", Side::D => "D",
            Side::F => "F", Side::B => "B",

            Side::Rw => "Rw", Side::Lw => "Lw",
            Side::Uw => "Uw", Side::Dw => "Dw",
            Side::Fw => "Fw", Side::Bw => "Bw",

            Side::M => "M", Side::E => "E", Side::S => "S"
        }
    }
}

pub(crate) enum MoveType {
    Clockwise,
    Double,
    CClockwise,
}

impl MoveType {
    pub(crate) fn to_notation_modifier(&self) -> &str {
        match self {
            MoveType::Clockwise => "",
            MoveType::Double => "2",
            MoveType::CClockwise => "'"
        }
    }
}

pub(crate) struct Notation {
    pub(crate) side: Side,
    pub(crate) move_type: MoveType,
}

impl Notation {
    pub(crate) fn new(
        side: Side,
        move_type: MoveType
    ) -> Self {
        Self {
            side, move_type
        }
    }

    pub(crate) fn to_string(&self) -> String {
        let mut output: String = String::new();
        output.push_str(self.side.as_str());
        output.push_str(self.move_type.to_notation_modifier());

        output
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn notation_to_string_clockwise() {
        let notation: Notation = Notation::new(
            Side::R, MoveType::Clockwise
        );

        assert_eq!(notation.to_string(), "R".to_owned());
    }

    #[test]
    fn notation_to_string_counter_clockwise() {
        let notation: Notation = Notation::new(
            Side::R, MoveType::CClockwise
        );

        assert_eq!(notation.to_string(), "R'".to_owned());
    }

    #[test]
    fn notation_to_string_counter_double() {
        let notation: Notation = Notation::new(
            Side::R, MoveType::Double
        );

        assert_eq!(notation.to_string(), "R2".to_owned());
    }

    #[test]
    fn notation_to_string_wide_double() {
        let notation: Notation = Notation::new(
            Side::Rw, MoveType::Double
        );

        assert_eq!(notation.to_string(), "Rw2".to_owned());
    }

    #[test]
    fn notation_to_string_wide_counter_clockwise() {
        let notation: Notation = Notation::new(
            Side::Rw, MoveType::CClockwise
        );

        assert_eq!(notation.to_string(), "Rw'".to_owned());
    }
}

