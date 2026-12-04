use crate::app::{camera, cube, events, text};
use kiss3d::camera::Camera3d;
use kiss3d::prelude::{Light, OrbitCamera3d, SceneNode3d, Vec3, Window};
use crate::app::cube::CubeGrid;

/// Creates window
pub(crate) async fn get() -> Window {
    Window::new("3x3 Cube").await
}

