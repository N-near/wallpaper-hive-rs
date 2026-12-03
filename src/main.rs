mod gallery;
mod transition;
mod wallpaper;

use gtk::prelude::*;
use gtk::{Application, ApplicationWindow};

/// Configura el aspecto GTK y delega la galería a su módulo.
fn main() {
    let app = Application::builder()
        .application_id("com.near.wallpaperhive")
        .build();

    app.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Wallpaper Hive - Rust")
            .default_width(1280)
            .default_height(720)
            .build();

        window.maximize();
        window.set_app_paintable(true);

        if let Some(screen) = gtk::gdk::Screen::default() {
            if let Some(visual) = screen.rgba_visual() {
                window.set_visual(Some(&visual));
            }
        }

        let css = gtk::CssProvider::new();
        css.load_from_data(
            b"
            window, box, scrolledwindow, viewport, drawingarea {
                background-color: transparent;
                background-image: none;
                border: none;
                box-shadow: none;
            }
        ",
        )
        .unwrap();

        if let Some(screen) = gtk::gdk::Screen::default() {
            gtk::StyleContext::add_provider_for_screen(
                &screen,
                &css,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        let gallery = gallery::crear(&window);
        window.add(&gallery);
        window.show_all();
    });

    app.run();
}
