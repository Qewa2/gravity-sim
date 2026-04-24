use gravity_sim::core::image::image::Image;


pub struct Renderer {}

impl Renderer {
        pub fn new() -> Self {
                Self {}
        }
        
        pub fn render(width: i32, height: i32, fov: f32) -> Image {
                return Image {
                        height: height,
                        width: width,
                        data:  vec![0.0f32; width as usize * height as usize * 3]
                }
        }
}
