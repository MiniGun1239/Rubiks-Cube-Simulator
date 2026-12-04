use kiss3d::prelude::Window;

/// Creates window
pub(crate) async fn get() -> Window {
    Window::new("3x3 Cube").await
}

