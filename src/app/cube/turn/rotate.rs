use kiss3d::glamx::{Quat, Vec3};
use kiss3d::scene::SceneNode3d;
use crate::app::cube::{CubeGrid, STEP};
use crate::app::cube::turn::{ActiveMove3, AxisIndex};


/// Call once per frame with `dt` in seconds (`1 / fps`)
/// Returns 'true' when active move finishes moving
pub(crate) fn step_smoothly(grid: &mut CubeGrid, active: &mut ActiveMove3, dt: f32) -> bool {
    let remaining: f32 = active.change_in_angle - active.applied_angle;
    let max: f32 = active.speed * dt.max(0.0);

    let delta: f32 = if remaining.abs() <= max {
        remaining
    } else {
        remaining.signum() * max
    };

    let step: Quat = Quat::from_axis_angle(active.axis, delta);

    for cubert in &mut grid.cuberts {
        if cubert.grid_position[active.axis_index.to_usize()] == active.layer.to_i32() {
            rotate_around_origin(&mut cubert.nobert, step);
        }
    }

    active.applied_angle += delta;

    let done: bool = (active.change_in_angle - active.applied_angle).abs() < 1e-5;

    if done {
        for cubert in &mut grid.cuberts {
            if cubert.grid_position[active.axis_index.to_usize()] == active.layer.to_i32() {
                cubert.grid_position = rotate_with_grid(
                    cubert.grid_position,
                    active.axis_index,
                    active.change_in_angle > 0.0
                )
            }
            snap_cubert_position(&mut cubert.nobert, cubert.grid_position)
        }
    }

    done
}


/// Just applies small rotation around origin
fn rotate_around_origin(node: &mut SceneNode3d, delta: Quat) {
    let pos = node.position();
    let rot = node.rotation();

    node.set_position(delta * pos);
    node.set_rotation(delta * rot);
}

/// Snaps cubert to grid
fn snap_cubert_position(node: &mut SceneNode3d, pos: [i32; 3]) {
    node.set_position(Vec3::new(
        pos[0] as f32 * STEP,
        pos[1] as f32 * STEP,
        pos[2] as f32 * STEP
    ));

    node.set_rotation(node.rotation().normalize());
}

/// Rotates sharply with grid
fn rotate_with_grid([x, y, z]: [i32; 3], axis_index: AxisIndex, positive: bool) -> [i32; 3] {
    match (axis_index, positive) {
        // Around X: (y, z) -> (-z, y) for +90, (z, -y) for -90
        (AxisIndex::X, true) => [x, -z, y],
        (AxisIndex::X, false) => [x, z, -y],

        // Around Y: (x, z) -> (z, -x) for +90, (-z, x) for -90
        (AxisIndex::Y, true) => [z, y, -x],
        (AxisIndex::Y, false) => [-z, y, x],

        // Around Z: (x, y) -> (-y, x) for +90, (y, -x) for -90
        (AxisIndex::Z, true) => [-y, x, z],
        (AxisIndex::Z, false) => [y, -x, z],
    }
}

