use crate::wallpaper;
use gtk::cairo::{Context, Format, ImageSurface, Operator};
use gtk::gdk_pixbuf::Pixbuf;
use gtk::prelude::*;
use gtk::{ApplicationWindow, DrawingArea};
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

const DURACION_MS: u64 = 700;
const PAUSA_TRASPASO_MS: u64 = 180;
const MAX_IMAGE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_IMAGE_SIDE: i32 = 20_000;
const MAX_IMAGE_PIXELS: u64 = 40_000_000;
const MAX_TRANSITION_PIXELS: u64 = 64_000_000;

/// Conserva en memoria los fondos anterior y nuevo durante la transición.
struct FondoAnimado {
    anterior: Rc<ImageSurface>,
    nuevo: Rc<ImageSurface>,
    inicio: Instant,
    frame_final_dibujado: bool,
    inicio_traspaso: Option<Instant>,
}

/// Reúne las imágenes nítidas antes de iniciar el cambio de fondo.
struct CargasImagenes {
    anterior: Option<Rc<ImageSurface>>,
    nuevo: Option<Rc<ImageSurface>>,
    respaldo_anterior: Pixbuf,
    respaldo_nuevo: Pixbuf,
    pendientes: usize,
    iniciada: bool,
}

/// Parámetros necesarios para iniciar una transición entre dos fondos.
pub struct SolicitudTransicion<'a> {
    pub area: &'a DrawingArea,
    pub window: &'a ApplicationWindow,
    pub path: String,
    pub ruta_actual: Option<String>,
    pub anterior_preview: &'a Pixbuf,
    pub nuevo_preview: &'a Pixbuf,
    pub width: i32,
    pub height: i32,
}

/// Controla la carga, el dibujo y el traspaso final de la transición.
#[derive(Clone)]
pub struct ControlTransicion {
    animacion: Rc<RefCell<Option<FondoAnimado>>>,
    carga_activa: Rc<Cell<bool>>,
}

impl ControlTransicion {
    /// Crea un controlador sin transiciones activas.
    pub fn nuevo() -> Self {
        Self {
            animacion: Rc::new(RefCell::new(None)),
            carga_activa: Rc::new(Cell::new(false)),
        }
    }

    /// Dibuja el efecto si está activo y devuelve si ocupó el área de dibujo.
    pub fn dibujar(&self, area: &DrawingArea, cr: &Context) -> bool {
        let mut estado = self.animacion.borrow_mut();
        let Some(fade) = estado.as_mut() else {
            return false;
        };

        let duracion = DURACION_MS as f64 / 1000.0;
        let lineal = (fade.inicio.elapsed().as_secs_f64() / duracion).clamp(0.0, 1.0);
        // Smoothstep desacelera suavemente al inicio y al final del movimiento.
        let progreso = lineal * lineal * (3.0 - 2.0 * lineal);

        cr.set_operator(Operator::Over);
        pintar_superficie(cr, &fade.anterior);
        let allocation = area.allocation();
        revelar_como_flor(
            cr,
            &fade.nuevo,
            allocation.width() as f64,
            allocation.height() as f64,
            progreso,
        );
        cr.set_operator(Operator::Over);

        if lineal >= 1.0 {
            // El callback de frames no cerrará la ventana hasta que este frame se haya pintado.
            fade.frame_final_dibujado = true;
        }
        true
    }

    /// Carga ambos fondos de forma asíncrona y comienza la flor cuando están preparados.
    pub fn solicitar(&self, req: SolicitudTransicion<'_>) {
        let SolicitudTransicion {
            area,
            window,
            path,
            ruta_actual,
            anterior_preview,
            nuevo_preview,
            width,
            height,
        } = req;

        if self.carga_activa.replace(true) {
            return;
        }

        let Some((_, _, pixeles_nuevo)) = dimensiones_seguros(Path::new(&path)) else {
            eprintln!("No se cambió el fondo: supera los límites seguros de tamaño de imagen.");
            self.carga_activa.set(false);
            return;
        };

        // Si cargar ambos originales excedería el presupuesto, conservamos el preview anterior.
        let ruta_actual = ruta_actual.filter(|ruta| {
            ruta != &path
                && dimensiones_seguros(Path::new(ruta))
                    .map(|(_, _, pixeles_actuales)| {
                        pixeles_actuales + pixeles_nuevo <= MAX_TRANSITION_PIXELS
                    })
                    .unwrap_or(false)
        });
        let data = self.clone();
        let area = area.clone();
        let window = window.clone();
        let path_fin = path.clone();
        let respaldo_nuevo = nuevo_preview.clone();
        let respaldo_anterior = anterior_preview.clone();
        let cargar_anterior = ruta_actual.is_some();

        let cargas = Rc::new(RefCell::new(CargasImagenes {
            anterior: None,
            nuevo: None,
            respaldo_anterior,
            respaldo_nuevo,
            pendientes: 1 + usize::from(cargar_anterior),
            iniciada: false,
        }));

        let cargas_fin = cargas.clone();
        let area_fin = area.clone();
        let window_fin = window.clone();
        let data_fin = data.clone();
        let finish: Rc<dyn Fn()> = Rc::new(move || {
            let superficies = {
                let mut cargas = cargas_fin.borrow_mut();
                cargas.pendientes -= 1;
                if cargas.pendientes == 0 && !cargas.iniciada {
                    cargas.iniciada = true;
                    Some((
                        cargas.anterior.clone().or_else(|| {
                            pixbuf_a_superficie(&cargas.respaldo_anterior, width, height)
                        }),
                        cargas
                            .nuevo
                            .clone()
                            .or_else(|| pixbuf_a_superficie(&cargas.respaldo_nuevo, width, height)),
                    ))
                } else {
                    None
                }
            };

            match superficies {
                Some((Some(anterior), Some(nuevo))) => {
                    data_fin.iniciar(
                        area_fin.clone(),
                        window_fin.clone(),
                        anterior,
                        nuevo,
                        path_fin.clone(),
                    );
                }
                Some(_) => data_fin.carga_activa.set(false),
                None => {}
            }
        });

        let cargas_nuevo = cargas.clone();
        let finish_nuevo = finish.clone();
        cargar_superficie_async(path, width, height, move |surface| {
            cargas_nuevo.borrow_mut().nuevo = surface;
            finish_nuevo();
        });

        if let Some(ruta_anterior) = ruta_actual {
            let cargas_anterior = cargas.clone();
            let finish_anterior = finish.clone();
            cargar_superficie_async(ruta_anterior, width, height, move |surface| {
                cargas_anterior.borrow_mut().anterior = surface;
                finish_anterior();
            });
        }
    }

    fn iniciar(
        &self,
        area: DrawingArea,
        window: ApplicationWindow,
        anterior: Rc<ImageSurface>,
        nuevo: Rc<ImageSurface>,
        path: String,
    ) {
        *self.animacion.borrow_mut() = Some(FondoAnimado {
            anterior,
            nuevo: nuevo.clone(),
            inicio: Instant::now(),
            frame_final_dibujado: false,
            inicio_traspaso: None,
        });
        area.set_size_request(nuevo.width(), nuevo.height());
        window.fullscreen();
        area.queue_draw();

        let transicion = self.clone();
        let window_tick = window.clone();
        area.add_tick_callback(move |widget, _frame_clock| {
            widget.queue_draw();
            let etapa = {
                let mut estado = transicion.animacion.borrow_mut();
                match estado.as_mut() {
                    Some(fade)
                        if fade.inicio.elapsed() >= Duration::from_millis(DURACION_MS)
                            && fade.frame_final_dibujado =>
                    {
                        match fade.inicio_traspaso {
                            None => {
                                fade.inicio_traspaso = Some(Instant::now());
                                1
                            }
                            Some(inicio)
                                if inicio.elapsed() >= Duration::from_millis(PAUSA_TRASPASO_MS) =>
                            {
                                2
                            }
                            Some(_) => 0,
                        }
                    }
                    _ => 0,
                }
            };

            match etapa {
                1 => {
                    if let Err(error) = wallpaper::aplicar_fondo(&path) {
                        eprintln!("No se pudo aplicar el fondo con swaybg: {error}");
                    }
                }
                2 => {
                    *transicion.animacion.borrow_mut() = None;
                    transicion.carga_activa.set(false);
                    window_tick.close();
                    return gtk::glib::ControlFlow::Break;
                }
                _ => {}
            }
            gtk::glib::ControlFlow::Continue
        });
    }
}

/// Lee y decodifica una imagen a escala de monitor sin bloquear el hilo de GTK.
fn cargar_superficie_async<F>(path: String, width: i32, height: i32, callback: F)
where
    F: FnOnce(Option<Rc<ImageSurface>>) + 'static,
{
    let file = gtk::gio::File::for_path(path);
    file.read_async(
        gtk::glib::Priority::DEFAULT,
        None::<&gtk::gio::Cancellable>,
        move |result| match result {
            Ok(stream) => Pixbuf::from_stream_at_scale_async(
                &stream,
                width,
                height,
                true,
                None::<&gtk::gio::Cancellable>,
                move |result| {
                    let surface = result.ok().and_then(|pixbuf| {
                        let pixbuf = pixbuf.apply_embedded_orientation().unwrap_or(pixbuf);
                        pixbuf_a_superficie(&pixbuf, width, height)
                    });
                    callback(surface);
                },
            ),
            Err(_) => callback(None),
        },
    );
}

/// Acepta archivos con límites de bytes, dimensiones y píxeles antes de decodificarlos.
pub(crate) fn dimensiones_seguros(path: &Path) -> Option<(i32, i32, u64)> {
    if fs::metadata(path).ok()?.len() > MAX_IMAGE_BYTES {
        return None;
    }
    let (_, width, height) = Pixbuf::file_info(path)?;
    if width <= 0 || height <= 0 || width > MAX_IMAGE_SIDE || height > MAX_IMAGE_SIDE {
        return None;
    }
    let pixels = (width as u64).checked_mul(height as u64)?;
    (pixels <= MAX_IMAGE_PIXELS).then_some((width, height, pixels))
}

/// Convierte y escala un Pixbuf una sola vez a una superficie del tamaño de pantalla.
fn pixbuf_a_superficie(pixbuf: &Pixbuf, width: i32, height: i32) -> Option<Rc<ImageSurface>> {
    let surface = ImageSurface::create(Format::ARgb32, width, height).ok()?;
    let cr = Context::new(&surface).ok()?;
    let scale = (width as f64 / pixbuf.width() as f64).max(height as f64 / pixbuf.height() as f64);
    let x = (width as f64 - pixbuf.width() as f64 * scale) / 2.0;
    let y = (height as f64 - pixbuf.height() as f64 * scale) / 2.0;
    cr.translate(x, y);
    cr.scale(scale, scale);
    cr.set_source_pixbuf(pixbuf, 0.0, 0.0);
    cr.paint().ok()?;
    Some(Rc::new(surface))
}

/// Pinta una superficie de pantalla completa sin recalcular su escala en cada frame.
fn pintar_superficie(cr: &Context, surface: &ImageSurface) {
    cr.set_source_surface(surface, 0.0, 0.0).unwrap();
    cr.paint().unwrap();
}

/// Revela la imagen nueva como una flor de ocho pétalos que crece desde el centro.
fn revelar_como_flor(cr: &Context, surface: &ImageSurface, width: f64, height: f64, progress: f64) {
    let center_x = width / 2.0;
    let center_y = height / 2.0;
    let max_radius = center_x.hypot(center_y);
    let base_radius = (max_radius + 4.0) * progress;
    let petal_depth = max_radius * 0.20 * progress;
    let points = 720;

    cr.save().unwrap();
    cr.set_antialias(gtk::cairo::Antialias::Best);
    for index in 0..points {
        let angle = std::f64::consts::TAU * index as f64 / points as f64;
        let petal = (0.5 + 0.5 * (8.0 * angle).cos()) * petal_depth;
        let radius = base_radius + petal;
        let x = center_x + radius * angle.cos();
        let y = center_y + radius * angle.sin();
        if index == 0 {
            cr.move_to(x, y);
        } else {
            cr.line_to(x, y);
        }
    }
    cr.close_path();
    cr.clip();
    cr.set_source_surface(surface, 0.0, 0.0).unwrap();
    cr.paint().unwrap();
    cr.restore().unwrap();
}
