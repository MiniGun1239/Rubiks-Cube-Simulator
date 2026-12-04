use kiss3d::color::{
    BLACK,
    BLUE,
    GREEN,
    ORANGE_RED,
    RED,
    WHITE,
    YELLOW
};
use kiss3d::glamx::Vec3;
use kiss3d::prelude::SceneNode3d;
use crate::app::cube::{CubeGrid3, Cubert, CUBERT_SIZE, STICKER_THICKER, STEP};


pub(crate) fn make_3x3x3(scene: &mut SceneNode3d) -> CubeGrid3 {
    let mut cuberts: Vec<Cubert> = Vec::with_capacity(27);
    let half_cubert: f32 = CUBERT_SIZE * 0.5;
    let stickert_offsert: f32 = half_cubert + (STICKER_THICKER * 0.5);

    for ix in -1..=1 {
        for iy in -1..=1 {
            for iz in -1..=1 {
                let mut cubert_nobert = scene.add_group();
                cubert_nobert.set_position(Vec3::new(
                    ix as f32 * STEP,
                    iy as f32 * STEP,
                    iz as f32 * STEP,
                ));

                cubert_nobert
                    .add_cube(CUBERT_SIZE, CUBERT_SIZE, CUBERT_SIZE)
                    .set_color(BLACK);

                if ix == 1 {
                    cubert_nobert
                        .add_cube(STICKER_THICKER, CUBERT_SIZE, CUBERT_SIZE)
                        .set_position(Vec3::new(stickert_offsert, 0.0, 0.0))
                        .set_color(RED);
                }
                if ix == -1 {
                    cubert_nobert
                        .add_cube(STICKER_THICKER, CUBERT_SIZE, CUBERT_SIZE)
                        .set_position(Vec3::new(-stickert_offsert, 0.0, 0.0))
                        .set_color(ORANGE_RED);
                }

                if iy == 1 {
                    cubert_nobert
                        .add_cube(CUBERT_SIZE, STICKER_THICKER, CUBERT_SIZE)
                        .set_position(Vec3::new(0.0, stickert_offsert, 0.0))
                        .set_color(WHITE);
                }
                if iy == -1 {
                    cubert_nobert
                        .add_cube(CUBERT_SIZE, STICKER_THICKER, CUBERT_SIZE)
                        .set_position(Vec3::new(0.0, -stickert_offsert, 0.0))
                        .set_color(YELLOW);
                }

                if iz == 1 {
                    cubert_nobert
                        .add_cube(CUBERT_SIZE, CUBERT_SIZE, STICKER_THICKER)
                        .set_position(Vec3::new(0.0, 0.0, stickert_offsert))
                        .set_color(GREEN);
                }
                if iz == -1 {
                    cubert_nobert
                        .add_cube(CUBERT_SIZE, CUBERT_SIZE, STICKER_THICKER)
                        .set_position(Vec3::new(0.0, 0.0, -stickert_offsert))
                        .set_color(BLUE);
                }

                cuberts.push(Cubert {
                    nobe: cubert_nobert,
                    grid_position: [ix, iy, iz]
                })
            }
        }
    }

    CubeGrid3 { cuberts }
}


pub(crate) fn move_side(cube: SceneNode3d) {
    todo!()
}

