pub struct Image {
        height: i32,
        width: i32,
        data: std::Vector,
}

impl Image {
        pub fn new() -> Self {
                Self { height: 1920, width: 1080, data: vec![] }
        }
}
