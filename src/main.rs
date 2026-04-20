use gtk4;
use gtk4::prelude::*;
use gtk4::{glib, Application, ApplicationWindow};

use core::renderer::Rendere;

fn main() -> glib::ExitCode {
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
}
