use gtk4;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, glib};

use core::renderer::{Renderer, Window};

fn main() {
        /*
        let renderer: Renderer;
        let app = Application::builder()
                .application_id("Gravity Simulation")
                .build();

        app.connect_activate(|app| {
                let window = ApplicationWindow::builder()
                        .application(app)
                        .default_width(1920)
                        .default_height(1080)
                        .title("Gravity Simulation")
                        .build();

                window.present();
        });

        app.run()
        */
        let mut window: Window = Window::new();
        window.title = "Gravity Simulation";
        window.width = 1920;
        window.height = 1080;

        window.init();
        window.show();
}
