use kiss3d::glamx::Vec3;

pub(crate) mod active;
pub(crate) mod rotate;

pub(crate) const SPEED: f32 = 10.0;

#[derive(Debug, Copy, Clone)]
pub(crate) enum AxisIndex {
    X = 0,
    Y = 1,
    Z = 2,
}

impl AxisIndex {
    pub(crate) fn to_usize(&self) -> usize {
        *self as usize
    }
}

#[derive(Debug, Copy, Clone)]
pub(crate) enum Layer3 {
    Right = -1,
    Middle = 0,
    Left = 1,
}

impl Layer3 {
    pub(crate) fn to_i32(&self) -> i32 {
        *self as i32
    }
}


pub(crate) enum Direction {
    Clockwise = 1,
    CounterClockwise = -1,
}

impl Direction {
    pub(crate) fn to_f32(self) -> f32 {
        match self {
            Direction::Clockwise => 1.0,
            Direction::CounterClockwise => -1.0,
        }
    }
}


pub(crate) struct ActiveMove3 {
    pub(crate) axis: Vec3,
    pub(crate) axis_index: AxisIndex,

    pub(crate) layer: Layer3,

    pub(crate) change_in_angle: f32, // In Radians, so +-FRAC_PI_2
    pub(crate)   applied_angle: f32,

    pub(crate) speed: f32,
}

