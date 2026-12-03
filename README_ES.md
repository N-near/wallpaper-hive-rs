# 🦀 Wallpaper Hive (edición Rust)

Una galería de fondos hexagonal, rápida y nativa para Linux, reescrita de Python a Rust.

![Captura de Wallpaper Hive](assets/screenshot.png)

English version: [README.md](README.md)

## 🚀 Características

- **Inicio rápido:** Rust compila a código nativo.
- **Gestión eficiente de imágenes:** las miniaturas se escalan al cargarse y solo se mantienen a resolución del monitor las dos imágenes de cada transición.
- **GTK3 y Cairo:** interfaz GTK nativa con dibujo mediante Cairo.
- **Detección precisa de clics:** una comprobación geométrica hace que los clics se acepten solo dentro de cada hexágono.
- **Datos compartidos en la interfaz:** `Rc` comparte imágenes y estado de transición entre callbacks de GTK sin copiar las superficies en cada fotograma.

## Transición del fondo

Al seleccionar una imagen, GTK/GdkPixbuf carga de forma asíncrona el fondo nuevo y, cuando se conoce, el fondo actual a la resolución del monitor. La galería sigue respondiendo mientras se leen y decodifican las imágenes; la animación comienza cuando ambas superficies nítidas están listas. Las miniaturas solo se usan como respaldo si falla una carga. Así se evita ampliar una miniatura de la galería a toda la pantalla, lo que hacía que el fondo se viera pixelado.

Durante 700 ms, el reloj de fotogramas de GTK solicita nuevos dibujos del `DrawingArea`. Cairo dibuja una silueta de ocho pétalos que crece desde el centro y revela el fondo nuevo sobre el anterior. El movimiento empieza y termina gradualmente, y el contorno usa suavizado de bordes. Las superficies se preparan una vez; en cada fotograma solo se actualiza el recorte de la flor. Antes del traspaso, GTK dibuja el fotograma final completo. Luego inicia `swaybg` y mantiene la imagen visible durante 180 ms antes de cerrar la ventana, para que el último fotograma no desaparezca de golpe.

La ventana pasa a pantalla completa para mostrar la transición sobre el escritorio. El resultado depende del compositor: algunos entornos pueden colocar una ventana GTK encima de otras aplicaciones o gestionar su transparencia de otra forma. Si no se encuentra un proceso `swaybg` con la opción `-i`, se usa la miniatura ya cargada como imagen anterior. La aplicación conserva el flujo existente de lectura de la carpeta de fondos y carga a resolución del monitor solo las dos imágenes de la transición. Una imagen con menos resolución que el monitor no puede recuperar detalles que no existan en el archivo original.

Para limitar el consumo de recursos, se omiten antes de cargar su miniatura las imágenes que superen 256 MiB, 20.000 píxeles por lado o 40 millones de píxeles; tampoco se permite seleccionarlas para la carga a resolución completa. Las dos imágenes de la transición solo se cargan juntas si su tamaño total no supera los 64 millones de píxeles; si lo supera, se usa la miniatura del fondo actual. Al aplicar un fondo, la aplicación revisa `/proc` y envía la señal solo al proceso `swaybg` verificado que encontró, en lugar de terminar todos los procesos con ese nombre. Si no hay un proceso activo, busca el ejecutable `swaybg` en ubicaciones fijas del sistema y exige que sea propiedad de root y no permita escrituras de grupo u otros usuarios; no confía en `PATH`. Las rutas de los fondos no se imprimen en la terminal.

## Organización del código

- `src/main.rs` configura GTK, la ventana de la aplicación y el estilo general.
- `src/gallery.rs` contiene la carga de miniaturas, la distribución y el dibujo hexagonal, y la selección.
- `src/transition.rs` carga las dos imágenes implicadas, dibuja la flor y coordina el traspaso.
- `src/wallpaper.rs` detecta el fondo actual y ejecuta `swaybg` para aplicar el nuevo.

Esta separación mantiene la interfaz, la animación y el código del sistema en archivos distintos, sin cambiar cómo se lee la carpeta de fondos.

## 🛠️ Tecnologías

- **Lenguaje:** Rust 🦀
- **Interfaz gráfica:** GTK3 (`gtk-rs`)
- **Gráficos:** Cairo (`cairo-rs`)
- **Aleatoriedad:** `rand`, con una distribución inicializada para que el diseño sea reproducible

## 🧠 ¿Por qué Rust?

Este proyecto se creó originalmente en Python y se reescribió en Rust para reducir el tiempo de inicio y el uso de memoria, especialmente al manejar miniaturas de fondos. El rendimiento real depende del equipo, las imágenes y el compositor.

## ⚙️ Instalación y uso

1. Instala las bibliotecas de desarrollo de GTK3 y Cairo (en Gentoo: `sudo emerge gui-libs/gtk:3`).
2. Clona el repositorio:
   ```bash
   git clone https://github.com/N-near/wallpaper-hive-rs.git
   cd wallpaper-hive-rs
   ```
3. Compila y ejecuta en modo optimizado:
   ```bash
   cargo run --release
   ```
4. Coloca los fondos en `~/Pictures/Wallpapers`.

## 🗺️ Próximas mejoras

- [ ] Añadir tamaños distintos para las miniaturas.
- [ ] Implementar desplazamiento suave de cámara.
- [ ] Añadir una barra de búsqueda para filtrar fondos por nombre.

## 🤝 Contribuciones

Este es un proyecto personal para aprender Rust y GTK. Se agradecen comentarios, reportes de errores y solicitudes de cambios.

---

*Hecho con ❤️ en Gentoo Linux.*
