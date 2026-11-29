use kiss3d::color::{BLACK, BLUE, GREEN, ORANGE_RED, RED, WHITE, YELLOW};
use kiss3d::glamx::Vec3;
use kiss3d::prelude::SceneNode3d;


pub(crate) fn get_cube(scene: &mut SceneNode3d) -> SceneNode3d {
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

