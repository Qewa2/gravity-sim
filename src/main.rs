use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Picture};
use gtk4::{gdk, glib};

use std::cell::RefCell;
use std::rc::Rc;

fn main() {
        let app = Application::builder().application_id("Gravity-Simulation").build();

        app.connect_activate(|app| {
                let width = 1920;
                let height = 1080;

                // Shared framebuffer (RGBA)
                let framebuffer = Rc::new(RefCell::new(vec![0u8; width * height * 4]));

                // Create initial texture
                let texture = create_texture(&framebuffer.borrow(), width, height);

                let picture = Picture::for_paintable(&texture);

                let window = ApplicationWindow::builder()
                        .application(app)
                        .title("GTK Raytracer Viewport")
                        .default_width(width as i32)
                        .default_height(height as i32)
                        .child(&picture)
                        .build();

                window.present();

                // Clone for update loop
                let fb_clone = framebuffer.clone();
                let picture_clone = picture.clone();

                // Fake "progressive rendering"
                let mut frame: u32 = 0;

                glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
                        {
                                let mut fb = fb_clone.borrow_mut();

                                // Update framebuffer (example gradient animation)
                                for y in 0..height {
                                        for x in 0..width {
                                                let i = (y * width + x) * 4;

                                                fb[i] = ((x as u32 + frame) % 256) as u8; // R
                                                fb[i + 1] = ((y as u32 + frame) % 256) as u8; // G
                                                fb[i + 2] = (frame % 256) as u8; // B
                                                fb[i + 3] = 255; // A
                                        }
                                }
                        }

                        // Recreate texture from updated buffer
                        let texture = create_texture(&fb_clone.borrow(), width, height);
                        picture_clone.set_paintable(Some(&texture));

                        frame = frame.wrapping_add(1);

                        glib::ControlFlow::Continue
                });
        });

        app.run();
}

fn create_texture(buffer: &[u8], width: usize, height: usize) -> gdk::MemoryTexture {
        let bytes = glib::Bytes::from(buffer);

        gdk::MemoryTexture::new(
                width as i32,
                height as i32,
                gdk::MemoryFormat::R8g8b8a8,
                &bytes,
                width * 4,
        )
}

