pub(crate) mod make;

use kiss3d::scene::SceneNode3d;

/// A Cubert
pub(crate) struct Cubert {
    pub(crate) nobe: SceneNode3d,
    pub(crate) grid_position: [i32; 3],
}

/// A cube grid for any cube
pub(crate) struct CubeGrid {
    pub(crate) cuberts: Vec<Cubert>
}

/// Size of a Cubert, 3x3
const CUBERT_SIZE: f32 = 0.94;

/// Step-over of 3x3
const STEP: f32 = 1.0;

/// Sticker offset
const STICKER_THICKER: f32 = 0.015;

