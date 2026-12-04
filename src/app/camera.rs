use kiss3d::camera::OrbitCamera3d;
use kiss3d::glamx::Vec3;


pub(crate) const PIVOT: Vec3 = Vec3::new(0.0, 0.0, 0.0);
pub(crate) const EYE: Vec3 = Vec3::new(7.0, 5.5, 7.0);

/// Creates camera
pub(crate) fn get() -> OrbitCamera3d {
    OrbitCamera3d::new(EYE, PIVOT)
}

