use crate::core::renderer::renderer::renderer::Renderer;

use gtk4::prelude::*;
use gtk4::{gio::traits::ApplicationExt};

pub struct Window {
        app: gtk4::Application,
        pub title: String,
        pub renderer: Renderer,
        pub width: i32,
        pub height: i32,
}

impl Window {
        pub fn new() -> Self {
                Self {
                        app: gtk4::Application::builder().application_id("").build(),
                        title: String::new(),
                        renderer: Renderer::new(),
                        width: 1920,
                        height: 1080,
                }
        }
        pub fn init(&mut self) {
                let title = self.title.clone();
                let width = self.width;
                let height = self.height;

                self.app = gtk4::Application::builder().application_id(self.title.clone()).build();

                self.app.connect_activate(move |app| {
                        let app_window = gtk4::ApplicationWindow::builder()
                                .application(app)
                                .title(&title)
                                .default_width(width)
                                .default_height(height)
                                .build();

                        app_window.present();
                });
        }
        pub fn show(&self) {
                self.app.run();
        }
}

impl Default for Window {
        fn default() -> Self {
                Self::new()
        }
}
