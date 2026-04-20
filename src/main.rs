use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Button};

fn main() {
        let app = Application::builder().application_id("com.example.GtkApp").build();

        app.connect_activate(|app| {
                let window = ApplicationWindow::builder()
                        .application(app)
                        .title("GTK Rust App")
                        .default_width(400)
                        .default_height(300)
                        .build();

                let button = Button::with_label("Click me");
                window.set_child(Some(&button));

                window.present();
        });

        app.run();
}
