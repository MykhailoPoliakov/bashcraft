use backend::render::camera::Camera;

pub fn main() {
    let mut camera: Camera = Camera::new();
    camera.render();

}