use std::vec::Vec;

pub struct Image {
        pub height: i32,
        pub width: i32,
        pub data: Vec<u8>,
}

impl Image {
        pub fn new() -> Self {
                Self { height: 1920, width: 1080, data: vec![] }
        }
}
