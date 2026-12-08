pub(crate) mod make;
pub(crate) mod turn;

use kiss3d::scene::SceneNode3d;

/// A Cubert
#[derive(Default, Clone)]
pub(crate) struct Cubert {
    pub(crate) nobert: SceneNode3d,
    pub(crate) grid_position: [i32; 3],
}

/// A cube grid for any cube
pub(crate) struct CubeGrid {
    pub(crate) cuberts: Vec<Cubert>
}

impl CubeGrid {
    // Subject to change immediately
    pub(crate) fn get_cuberts_position(&self) {
        println!("Number of Cuberts: {}", self.cuberts.len());
        let step: usize = 0;
        for cubert in self.cuberts.iter() {
            println!("Cubert {}'s Position: [{:?}]", step, cubert.grid_position);
        }
    }
}

/// Size of a Cubert, 3x3
const CUBERT_SIZE: f32 = 0.94;

/// Step-over of 3x3
pub(crate) const STEP: f32 = 1.0;

/// Sticker offset
const STICKER_THICKER: f32 = 0.015;


#[cfg(test)]
mod tests {
    use kiss3d::prelude::SceneNode3d;
    use crate::app::{cube, scene};
    use crate::app::cube::CubeGrid;

    #[test]
    fn get_cuberts_details() {
        let mut scene: SceneNode3d = scene::get();
        let cube: CubeGrid = cube::make::make_3x3x3(&mut scene);

        cube.get_cuberts_position()
    }
}

