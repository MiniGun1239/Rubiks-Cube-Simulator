use kiss3d::color::{BLACK, BLUE, GREEN, ORANGE_RED, RED, WHITE, YELLOW};
use kiss3d::glamx::Vec3;
use kiss3d::prelude::SceneNode3d;


pub(crate) fn get(scene: &mut SceneNode3d) -> SceneNode3d {
    scene
        .add_cube(1.0, 1.0, 1.0)
        .set_position(Vec3::new(0.0, 0.0, 0.0))
        .set_color(BLACK)
}


pub(crate) fn color_cube(cube: &mut SceneNode3d) -> SceneNode3d {
    let mut cube_group = cube.add_group();
    let half = 0.5;
    let thickness = 0.01;

    let _right = cube_group
        .add_cube(thickness, 1.0, 1.0)
        .set_position(Vec3::new(half, 0.0, 0.0))
        .set_color(RED);
    let _left = cube_group
        .add_cube(thickness, 1.0, 1.0)
        .set_position(Vec3::new(-half, 0.0, 0.0))
        .set_color(ORANGE_RED);

    let _top = cube_group
        .add_cube(1.0, thickness, 1.0)
        .set_position(Vec3::new(0.0, half, 0.0))
        .set_color(WHITE);
    let _bottom = cube_group
        .add_cube(1.0, thickness, 1.0)
        .set_position(Vec3::new(0.0, -half, 0.0))
        .set_color(YELLOW);

    let _front = cube_group
        .add_cube(1.0, 1.0, thickness)
        .set_position(Vec3::new(0.0, 0.0, half))
        .set_color(GREEN);
    let _back = cube_group
        .add_cube(1.0, 1.0, thickness)
        .set_position(Vec3::new(0.0, 0.0, -half))
        .set_color(BLUE);

    cube_group
}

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


pub(crate) fn make_27(scene: &mut SceneNode3d) -> CubeGrid3 {
    let mut cuberts: Vec<Cubert> = Vec::with_capacity(27);
    let half_cubert: f32 = CUBERT_SIZE * 0.5;
    let sticker_offset: f32 = half_cubert + (STICKER_THICKER * 0.5);

    for ix in -1..=1 {
        for iy in -1..=1 {
            for iz in -1..=1 {
                let mut cubert_nodie = scene.add_group();
                cubert_nodie.set_position(Vec3::new(
                    ix as f32 * STEP,
                    iy as f32 * STEP,
                    iz as f32 * STEP,
                ));

                cubert_nodie
                    .add_cube(CUBERT_SIZE, CUBERT_SIZE, CUBERT_SIZE)
                    .set_color(BLACK);

                if ix == 1 {
                    cubert_nodie
                        .add_cube(STICKER_THICKER, CUBERT_SIZE, CUBERT_SIZE)
                        .set_position(Vec3::new(sticker_offset, 0.0, 0.0))
                        .set_color(RED);
                }
                if ix == -1 {
                    cubert_nodie
                        .add_cube(STICKER_THICKER, CUBERT_SIZE, CUBERT_SIZE)
                        .set_position(Vec3::new(-sticker_offset, 0.0, 0.0))
                        .set_color(ORANGE_RED);
                }

                if iy == 1 {
                    cubert_nodie
                        .add_cube(CUBERT_SIZE, STICKER_THICKER, CUBERT_SIZE)
                        .set_position(Vec3::new(0.0, sticker_offset, 0.0))
                        .set_color(WHITE);
                }
                if iy == -1 {
                    cubert_nodie
                        .add_cube(CUBERT_SIZE, STICKER_THICKER, CUBERT_SIZE)
                        .set_position(Vec3::new(0.0, -sticker_offset, 0.0))
                        .set_color(YELLOW);
                }

                if iz == 1 {
                    cubert_nodie
                        .add_cube(CUBERT_SIZE, CUBERT_SIZE, STICKER_THICKER)
                        .set_position(Vec3::new(0.0, 0.0, sticker_offset))
                        .set_color(GREEN);
                }
                if iz == -1 {
                    cubert_nodie
                        .add_cube(CUBERT_SIZE, CUBERT_SIZE, STICKER_THICKER)
                        .set_position(Vec3::new(0.0, 0.0, -sticker_offset))
                        .set_color(BLUE);
                }

                cuberts.push(Cubert {
                    node: cubert_nodie,
                    grid_position: [ix, iy, iz]
                })
            }
        }
    }

    CubeGrid3 { cuberts }
}
