pub(crate) mod make;

use kiss3d::scene::SceneNode3d;

pub(crate) struct Cubert {
    pub(crate) node: SceneNode3d,
    pub(crate) grid_position: [i32; 3],
}

pub(crate) struct CubeGrid3 {
    pub(crate) cuberts: Vec<Cubert>
}

const CUBERT_SIZE: f32 = 0.94;
const STEP: f32 = 1.0;
const STICKER_THICKER: f32 = 0.015;

