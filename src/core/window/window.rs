use crate::core::renderer::renderer::Renderer;

use gtk4::{Application, ApplicationWindow, gio::traits::ApplicationExt};

struct Window {
        app: gtk4::Application,
        pub title: String,
        pub renderer: Renderer,
        pub width: i32,
        pub height: i32,
}

impl Window {
        pub fn new() -> Self {
                Self { 
                        app: gtk4::Application::builder()
                                .application_id("")
                                .build(),
                        title: String::new(),
                        renderer: Renderer::new(),
                        width: 1920,
                        height: 1080
                }
        }
        pub fn init(&mut self) {
                self.app = gtk4::Application::builder()
                        .application_id(self.title)
                        .build();
                
                self.app.connect_activate(|app| {
                        let app_window = gtk4::ApplicationWindow::builder()
                                .application(app)
                                .title(self.title)
                                .default_width(self.width)
                                .default_height(self.height)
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
