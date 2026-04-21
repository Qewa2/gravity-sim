use core::renderer::Renderer;

use gtk4::{Application, ApplicationWindow, gio::traits::ApplicationExt};

struct Window {
        app: gtk4::Application,
        app_window: Null,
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
                        app_window: gtk4::ApplicationWindow::builder()
                                .application(self.app)
                                .title("")
                                .default_width(1920)
                                .default_height(1080)
                                .build(),
                        title: String::new(),
                        renderer: Renderer::new(),
                        width: 1920,
                        height: 1080
                }
        }
        pub fn init(&mut self) -> Null {
                self.app = gtk4::Application::builder()
                        .application_id(self.title)
                        .build();
                
                self.app.connect_activate(|app| {
                        self.app_window = gtk4::ApplicationWindow::builder()
                                .application(app)
                                .title(self.title)
                                .default_width(self.width)
                                .default_height(self.height)
                                .build();
                        
                        self.layout();
                });
        }
        pub fn layout(&self);
        pub fn show(&self) -> Null {
                self.window.present();
        }
}
