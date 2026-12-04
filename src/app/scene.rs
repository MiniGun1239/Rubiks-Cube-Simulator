use kiss3d::glamx::Vec3;
use kiss3d::light::Light;
use kiss3d::prelude::SceneNode3d;

/// Creates scene, and adds a light
pub(crate) fn get() -> SceneNode3d {
    SceneNode3d::empty()
        .add_light(
            Light::point(100.0)
        )
        .set_position(
            Vec3::new(2.0, 2.0, 2.0)
        )
}

