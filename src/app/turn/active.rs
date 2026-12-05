use std::f32::consts::FRAC_PI_2;
use kiss3d::glamx::Vec3;
pub(crate) use crate::app::turn::{ActiveMove3, AxisIndex, Direction, Layer3, SPEED};

impl ActiveMove3 {
    pub(crate) fn from_notation(notation: &str) -> Option<Self> {
        let (axis, axis_index, layer, rotation): (Vec3, AxisIndex, Layer3, Direction) = match notation {
            "R" => (Vec3::X, AxisIndex::X, Layer3::Right, Direction::Clockwise),
            "R'" => (Vec3::X, AxisIndex::X, Layer3::Right, Direction::CounterClockwise),
            "L" => (Vec3::X, AxisIndex::X, Layer3::Left, Direction::Clockwise),
            "L'" => (Vec3::X, AxisIndex::X, Layer3::Left, Direction::CounterClockwise),

            "U" => (Vec3::Y, AxisIndex::Y, Layer3::Right, Direction::Clockwise),
            "U'" => (Vec3::Y, AxisIndex::Y, Layer3::Right, Direction::CounterClockwise),
            "D" => (Vec3::Y, AxisIndex::Y, Layer3::Left, Direction::Clockwise),
            "D'" => (Vec3::Y, AxisIndex::Y, Layer3::Left, Direction::CounterClockwise),

            "F" => (Vec3::Z, AxisIndex::Z, Layer3::Right, Direction::Clockwise),
            "F'" => (Vec3::Z, AxisIndex::Z, Layer3::Right, Direction::CounterClockwise),
            "B" => (Vec3::Z, AxisIndex::Z, Layer3::Left, Direction::Clockwise),
            "B'" => (Vec3::Z, AxisIndex::Z, Layer3::Left, Direction::CounterClockwise),


            "M" => (Vec3::X, AxisIndex::X, Layer3::Middle, Direction::Clockwise),
            "M'" => (Vec3::X, AxisIndex::X, Layer3::Middle, Direction::CounterClockwise),
            "E" => (Vec3::Y, AxisIndex::Y, Layer3::Middle, Direction::Clockwise),
            "E'" => (Vec3::Y, AxisIndex::Y, Layer3::Middle, Direction::CounterClockwise),
            "S" => (Vec3::Z, AxisIndex::Z, Layer3::Middle, Direction::Clockwise),
            "S'" => (Vec3::Z, AxisIndex::Z, Layer3::Middle, Direction::CounterClockwise),

            _ => return None,
        };

        Some(
            Self {
                axis,
                axis_index,
                layer,
                change_in_angle: rotation.to_f32() * FRAC_PI_2,
                applied_angle: 0.0,
                speed: SPEED
            }
        )
    }
}

