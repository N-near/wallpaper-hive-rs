use crate::transition::ControlTransicion;
use crate::transition::SolicitudTransicion;
use crate::wallpaper;
use gtk::gdk_pixbuf::Pixbuf;
use gtk::prelude::*;
use gtk::{ApplicationWindow, DrawingArea, ScrolledWindow};
use rand::SeedableRng;
use rand::seq::{IteratorRandom, SliceRandom};
use std::collections::HashSet;
use std::fs;
use std::rc::Rc;

const THUMB_WIDTH: f64 = 160.0;
const THUMB_HEIGHT: f64 = 138.56;
const GAP: f64 = 4.0;
const MARGIN: f64 = 24.0;
const CELL_X: f64 = THUMB_WIDTH * 0.75 + GAP;
const CELL_Y: f64 = THUMB_HEIGHT + GAP;

type Wallpaper = (String, Pixbuf, (f64, f64));

/// Construye la galería de hexágonos y conecta sus clics con la transición.
pub fn crear(window: &ApplicationWindow) -> ScrolledWindow {
    let wallpapers = leer_fondos();
    let positions = generate_positions(wallpapers.len());
    let data: Vec<Wallpaper> = wallpapers
        .into_iter()
        .zip(positions)
        .map(|((path, pixbuf), pos)| (path, pixbuf, pos))
        .collect();
    let data = Rc::new(data);

    let drawing_area = DrawingArea::new();
    let max_x = data.iter().map(|(_, _, (x, _))| *x).fold(0.0, f64::max) + THUMB_WIDTH + MARGIN;
    let max_y = data.iter().map(|(_, _, (_, y))| *y).fold(0.0, f64::max) + THUMB_HEIGHT + MARGIN;
    drawing_area.set_size_request(max_x as i32, max_y as i32);

    let transition = ControlTransicion::nuevo();
    conectar_dibujo(&drawing_area, data.clone(), transition.clone());
    conectar_clic(&drawing_area, window, data, transition);

    let scrolled = ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .build();
    scrolled.add(&drawing_area);
    scrolled
}

/// Lee y escala las miniaturas usando el mismo recorrido de archivos que tenía `main.rs`.
fn leer_fondos() -> Vec<(String, Pixbuf)> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let wallpaper_dir = format!("{}/Pictures/Wallpapers", home);
    let mut wallpapers = Vec::new();

    if let Ok(entries) = fs::read_dir(wallpaper_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let ext = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if ["jpg", "jpeg", "png", "webp"].contains(&ext.as_str()) {
                    // Se conserva el cálculo de dimensiones y carga de miniaturas original.
                    if let Some((w, h, _)) = crate::transition::dimensiones_seguros(&path) {
                        let w = w as f64;
                        let h = h as f64;
                        let ratio = THUMB_WIDTH / THUMB_HEIGHT;
                        let image_ratio = w / h;
                        let (scaled_w, scaled_h) = if image_ratio > ratio {
                            (
                                (THUMB_HEIGHT * image_ratio).ceil() as i32,
                                THUMB_HEIGHT as i32,
                            )
                        } else {
                            (
                                THUMB_WIDTH as i32,
                                (THUMB_WIDTH / image_ratio).ceil() as i32,
                            )
                        };

                        if let Ok(scaled) =
                            Pixbuf::from_file_at_scale(&path, scaled_w, scaled_h, true)
                        {
                            let path_str = path.to_string_lossy().to_string();
                            wallpapers.push((path_str, scaled));
                        }
                    }
                }
            }
        }
    }
    wallpapers
}

/// Dibuja la transición activa o, si no hay una, las miniaturas hexagonales.
fn conectar_dibujo(area: &DrawingArea, data: Rc<Vec<Wallpaper>>, transition: ControlTransicion) {
    area.connect_draw(move |area, cr| {
        cr.set_operator(gtk::cairo::Operator::Clear);
        cr.paint().unwrap();
        cr.set_operator(gtk::cairo::Operator::Over);

        if transition.dibujar(area, cr) {
            return gtk::glib::Propagation::Proceed;
        }

        for (_, pixbuf, (x, y)) in data.iter() {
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
}

/// Conecta la selección de una miniatura con la carga asíncrona del par de fondos.
fn conectar_clic(
    area: &DrawingArea,
    window: &ApplicationWindow,
    data: Rc<Vec<Wallpaper>>,
    transition: ControlTransicion,
) {
    area.add_events(gtk::gdk::EventMask::BUTTON_PRESS_MASK);
    let area = area.clone();
    let area_for_transition = area.clone();
    let window = window.clone();
    area.clone()
        .connect_button_press_event(move |_area, event| {
            let (px, py) = event.position();
            for (path, pixbuf, (x, y)) in data.iter() {
                if point_inside_hexagon(px, py, *x, *y) {
                    let screen_size = window
                        .window()
                        .and_then(|gdk_window| {
                            let display = gdk_window.display();
                            display.monitor_at_window(&gdk_window)
                        })
                        .map(|monitor| monitor.geometry())
                        .map(|geometry| (geometry.width().max(1), geometry.height().max(1)))
                        .unwrap_or((1280, 720));
                    let ruta_actual = wallpaper::ruta_fondo_actual();
                    let old_preview = ruta_actual
                        .as_ref()
                        .and_then(|current| {
                            data.iter().find(|(item_path, _, _)| item_path == current)
                        })
                        .map(|(_, preview, _)| preview)
                        .unwrap_or(pixbuf);
                    transition.solicitar(SolicitudTransicion {
                        area: &area_for_transition,
                        window: &window,
                        path: path.clone(),
                        ruta_actual,
                        anterior_preview: old_preview,
                        nuevo_preview: pixbuf,
                        width: screen_size.0,
                        height: screen_size.1,
                    });
                    return gtk::glib::Propagation::Stop;
                }
            }
            gtk::glib::Propagation::Proceed
        });
}

/// Comprueba si un punto está dentro de la miniatura hexagonal.
fn point_inside_hexagon(px: f64, py: f64, x: f64, y: f64) -> bool {
    let points = [
        (x + THUMB_WIDTH / 4.0, y),
        (x + THUMB_WIDTH * 3.0 / 4.0, y),
        (x + THUMB_WIDTH, y + THUMB_HEIGHT / 2.0),
        (x + THUMB_WIDTH * 3.0 / 4.0, y + THUMB_HEIGHT),
        (x + THUMB_WIDTH / 4.0, y + THUMB_HEIGHT),
        (x, y + THUMB_HEIGHT / 2.0),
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

/// Distribuye las miniaturas en una malla hexagonal reproducible.
fn generate_positions(count: usize) -> Vec<(f64, f64)> {
    if count == 0 {
        return vec![];
    }
    let mut rng = rand::rngs::StdRng::seed_from_u64(42);
    let mut cells: HashSet<(i32, i32)> = HashSet::new();
    cells.insert((0, 1));
    cells.insert((0, 2));
    let target = count + std::cmp::max(2, count / 5);
    let mut frontier: HashSet<(i32, i32)> = HashSet::new();

    fn add_neighbors(
        cell: (i32, i32),
        cells: &HashSet<(i32, i32)>,
        frontier: &mut HashSet<(i32, i32)>,
    ) {
        let dirs = [(0, 1), (0, -1), (1, 0), (1, -1), (-1, 0), (-1, 1)];
        let (q, r) = cell;
        for (dq, dr) in dirs {
            let neighbor = (q + dq, r + dr);
            if !cells.contains(&neighbor) && neighbor.1 >= 0 && neighbor.1 <= 3 && neighbor.0 >= 0 {
                frontier.insert(neighbor);
            }
        }
    }

    for &cell in &cells {
        add_neighbors(cell, &cells, &mut frontier);
    }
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
    let mut positions: Vec<(f64, f64)> = cells_vec
        .into_iter()
        .map(|(q, r)| {
            let x = q as f64 * CELL_X;
            let y = (r as f64 + (q % 2) as f64 * 0.5) * CELL_Y;
            (x, y)
        })
        .collect();

    let min_y = positions
        .iter()
        .map(|&(_, y)| y)
        .fold(f64::INFINITY, f64::min);
    for pos in &mut positions {
        pos.0 += MARGIN;
        pos.1 = pos.1 - min_y + MARGIN;
    }
    positions.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap()
            .then(a.1.partial_cmp(&b.1).unwrap())
    });
    positions
}
