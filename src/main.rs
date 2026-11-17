use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, DrawingArea};
use gtk::gdk_pixbuf::Pixbuf;
use std::fs;
use std::collections::HashSet;
use std::rc::Rc;
use std::process::Command;
use rand::seq::{IteratorRandom, SliceRandom};
use rand::SeedableRng;

const THUMB_WIDTH: f64 = 160.0;
const THUMB_HEIGHT: f64 = 138.56;
const GAP: f64 = 4.0;
const MARGIN: f64 = 24.0;
const CELL_X: f64 = THUMB_WIDTH * 0.75 + GAP;
const CELL_Y: f64 = THUMB_HEIGHT + GAP;

fn point_inside_hexagon(px: f64, py: f64, x: f64, y: f64) -> bool {
    let w = THUMB_WIDTH;
    let h = THUMB_HEIGHT;
    let points = [
        (x + w / 4.0, y),
        (x + w * 3.0 / 4.0, y),
        (x + w, y + h / 2.0),
        (x + w * 3.0 / 4.0, y + h),
        (x + w / 4.0, y + h),
        (x, y + h / 2.0),
    ];
    let mut inside = false;
    let mut j = points.len() - 1;

    for i in 0..points.len() {
        let (xi, yi) = points[i];
        let (xj, yj) = points[j];

        if (yi > py) != (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn apply_wallpaper(path: &str) {
    let _ = Command::new("pkill").args(&["-x", "swaybg"]).output();
    let _ = Command::new("swaybg").args(&["-i", path, "-m", "fill"]).spawn();
}

fn generate_positions(count: usize) -> Vec<(f64, f64)> {
    if count == 0 { return vec![]; }
    let mut rng = rand::rngs::StdRng::seed_from_u64(42);
    let mut cells: HashSet<(i32, i32)> = HashSet::new();
    cells.insert((0, 1));
    cells.insert((0, 2));
    let target = count + std::cmp::max(2, count / 5);
    let mut frontier: HashSet<(i32, i32)> = HashSet::new();

    fn add_neighbors(cell: (i32, i32), cells: &HashSet<(i32, i32)>, frontier: &mut HashSet<(i32, i32)>) {
        let dirs = [(0, 1), (0, -1), (1, 0), (1, -1), (-1, 0), (-1, 1)];
        let (q, r) = cell;
        for (dq, dr) in dirs.iter() {
            let neighbor = (q + dq, r + dr);
            if !cells.contains(&neighbor) && neighbor.1 >= 0 && neighbor.1 <= 3 && neighbor.0 >= 0 {
                frontier.insert(neighbor);
            }
        }
    }

    for &cell in &cells { add_neighbors(cell, &cells, &mut frontier); }

    while cells.len() < target && !frontier.is_empty() {
        if let Some(&cell) = frontier.iter().choose(&mut rng) {
            frontier.remove(&cell);
            cells.insert(cell);
            add_neighbors(cell, &cells, &mut frontier);
        }
    }

    let mut cells_vec: Vec<(i32, i32)> = cells.into_iter().collect();
    cells_vec.shuffle(&mut rng);
    cells_vec.truncate(count);

    let mut positions: Vec<(f64, f64)> = Vec::new();
    for (q, r) in cells_vec {
        let x = q as f64 * CELL_X;
        let y = (r as f64 + (q % 2) as f64 * 0.5) * CELL_Y;
        positions.push((x, y));
    }

    let min_y = positions.iter().map(|&(_, y)| y).fold(f64::INFINITY, f64::min);
    for pos in positions.iter_mut() {
        pos.0 += MARGIN;
        pos.1 = pos.1 - min_y + MARGIN;
    }

    positions.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.partial_cmp(&b.1).unwrap()));
    positions
}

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
        css.load_from_data(b"
            window, box, scrolledwindow, viewport, drawingarea {
                background-color: transparent;
                background-image: none;
                border: none;
                box-shadow: none;
            }
        ").unwrap();
        
        if let Some(screen) = gtk::gdk::Screen::default() {
            gtk::StyleContext::add_provider_for_screen(&screen, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }

        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let wallpaper_dir = format!("{}/Pictures/Wallpapers", home);
        
        let mut wallpapers: Vec<(String, Pixbuf)> = Vec::new();

        if let Ok(entries) = fs::read_dir(wallpaper_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                    if ["jpg", "jpeg", "png", "webp"].contains(&ext.as_str()) {
                        
                        // OPTIMIZACIÓN EXTREMA: Leemos las dimensiones primero
                        if let Some((_, w, h)) = Pixbuf::file_info(&path) {
                            let w = w as f64;
                            let h = h as f64;
                            let ratio = THUMB_WIDTH / THUMB_HEIGHT;
                            let image_ratio = w / h;

                            let (scaled_w, scaled_h) = if image_ratio > ratio {
                                ( (THUMB_HEIGHT * image_ratio).ceil() as i32, THUMB_HEIGHT as i32 )
                            } else {
                                ( THUMB_WIDTH as i32, (THUMB_WIDTH / image_ratio).ceil() as i32 )
                            };

                            // Cargamos la imagen escalándola DESDE EL DISCO (no en RAM)
                            if let Ok(scaled) = Pixbuf::from_file_at_scale(&path, scaled_w, scaled_h, true) {
                                let path_str = path.to_string_lossy().to_string();
                                wallpapers.push((path_str, scaled));
                            }
                        }
                    }
                }
            }
        }

        let positions = generate_positions(wallpapers.len());
        let drawing_area = DrawingArea::new();
        
        let max_x = positions.iter().map(|&(x, _)| x).fold(0.0, f64::max) + THUMB_WIDTH + MARGIN;
        let max_y = positions.iter().map(|&(_, y)| y).fold(0.0, f64::max) + THUMB_HEIGHT + MARGIN;
        drawing_area.set_size_request(max_x as i32, max_y as i32);

        let data: Vec<(String, Pixbuf, (f64, f64))> = wallpapers.into_iter().zip(positions.into_iter()).map(|((path, pixbuf), pos)| (path, pixbuf, pos)).collect();
        let data_rc = Rc::new(data); 

        // --- LÓGICA DE DIBUJO ---
        let data_draw = data_rc.clone();
        drawing_area.connect_draw(move |_area, cr| {
            cr.set_operator(gtk::cairo::Operator::Clear);
            cr.paint().unwrap();
            cr.set_operator(gtk::cairo::Operator::Over);

            for (_, pixbuf, (x, y)) in data_draw.iter() {
                let w = THUMB_WIDTH;
                let h = THUMB_HEIGHT;

                cr.move_to(x + w / 4.0, *y);
                cr.line_to(x + w * 3.0 / 4.0, *y);
                cr.line_to(x + w, y + h / 2.0);
                cr.line_to(x + w * 3.0 / 4.0, y + h);
                cr.line_to(x + w / 4.0, y + h);
                cr.line_to(*x, y + h / 2.0);
                cr.close_path();

                cr.save().unwrap();
                cr.clip();

                let img_w = pixbuf.width() as f64;
                let img_h = pixbuf.height() as f64;
                cr.set_source_pixbuf(pixbuf, *x + (w - img_w) / 2.0, *y + (h - img_h) / 2.0);
                cr.paint().unwrap();
                cr.restore().unwrap();

                cr.set_source_rgb(1.0, 1.0, 1.0);
                cr.set_line_width(2.0);
                cr.stroke().unwrap();
            }
            
            gtk::glib::Propagation::Proceed 
        });

        // --- LÓGICA DE CLIC ---
        drawing_area.add_events(gtk::gdk::EventMask::BUTTON_PRESS_MASK);
        let data_click = data_rc.clone();
        let window_clone = window.clone();
        
        drawing_area.connect_button_press_event(move |_area, event| {
            let (px, py) = event.position();
            
            for (path, _, (x, y)) in data_click.iter() {
                if point_inside_hexagon(px, py, *x, *y) {
                    println!("¡Cambiando fondo a: {}!", path);
                    apply_wallpaper(path);
                    window_clone.close(); 
                    
                    return gtk::glib::Propagation::Stop; 
                }
            }
            
            gtk::glib::Propagation::Proceed
        });

        let scrolled = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Automatic)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .build();
        
        scrolled.add(&drawing_area);
        window.add(&scrolled);
        window.show_all();
    });

    app.run();
}
