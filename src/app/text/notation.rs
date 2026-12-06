use crate::app::cube::turn::Direction;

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

pub(crate) enum MoveType {
    One,
    Double,
    Reverse,
}

pub(crate) struct Notation {
    pub(crate) side: Side,
    pub(crate) clockwise: Direction,
    pub(crate) move_type: MoveType,
}

