# 🦀 Wallpaper Hive (Rust Edition)

A fast, native hexagonal wallpaper gallery for Linux, rewritten from Python to Rust.

![Wallpaper Hive Screenshot](assets/screenshot.png)

Spanish version: [README_ES.md](README_ES.md)

## 🚀 Features

- **Fast startup:** Rust compiles to native code.
- **Efficient image handling:** thumbnails are scaled when loaded, and only the two images used by a transition are kept at monitor resolution.
- **GTK3 and Cairo:** a native GTK interface with Cairo rendering.
- **Custom hit testing:** point-in-polygon detection makes clicks register only inside a hexagon.
- **Shared UI data:** `Rc` shares image and transition state between GTK callbacks without copying the surfaces on every frame.

## Wallpaper transition

When an image is selected, GTK/GdkPixbuf asynchronously loads the new wallpaper and, when known, the current wallpaper at the monitor resolution. The gallery remains responsive while the images are read and decoded; the animation starts when both sharp surfaces are ready. Thumbnails are used only as a fallback if a load fails. This avoids enlarging a gallery thumbnail to fill the screen, which made the wallpaper look pixelated.

For 700 ms, GTK's frame clock schedules redraws of the `DrawingArea`. Cairo draws an eight-petal shape that grows from the center and reveals the new wallpaper over the previous one. The motion eases in and out, and the outline uses antialiasing. The surfaces are prepared once; each frame only updates the flower clipping path. Before handing off, GTK draws the complete final frame. The app then starts `swaybg` and keeps the image visible for 180 ms before closing the window, so the final frame does not disappear abruptly.

The window becomes fullscreen to show the transition over the desktop. The result depends on the compositor: some environments may place a GTK window above other applications or handle its transparency differently. If no `swaybg` process with the `-i` option is found, the already-loaded thumbnail is used as the previous image. The app keeps the existing wallpaper-folder reading flow and loads only the two images involved in the transition at monitor resolution. An image smaller than the monitor cannot gain detail that is not present in the source file.

For resource safety, images larger than 256 MiB, over 20,000 pixels on either side, or over 40 million pixels are skipped before thumbnail decoding; selecting one is also rejected before full-resolution loading. The two full-resolution transition images are loaded together only when their combined source size is at most 64 million pixels; otherwise the current-image thumbnail is used. When applying a wallpaper, the app checks `/proc` and signals only the verified `swaybg` process it found, rather than terminating every process with that name. If no process is running, it searches fixed system locations for a root-owned, non-writable `swaybg` executable instead of trusting `PATH`. Wallpaper paths are not printed to the terminal.

## Code organization

- `src/main.rs` configures GTK, the application window, and the general style.
- `src/gallery.rs` contains thumbnail loading, the hexagonal layout and drawing, and selection.
- `src/transition.rs` loads the two images involved, draws the flower, and coordinates the handoff.
- `src/wallpaper.rs` detects the current wallpaper and runs `swaybg` to apply the new one.

This separation keeps interface, animation, and system code in different files without changing how the wallpaper folder is read.

## 🛠️ Tech stack

- **Language:** Rust 🦀
- **GUI:** GTK3 (`gtk-rs`)
- **Graphics:** Cairo (`cairo-rs`)
- **Randomness:** `rand`, with a seeded layout for reproducible placement

## 🧠 Why Rust?

This project was originally built in Python and rewritten in Rust to reduce startup time and memory use, especially when handling wallpaper thumbnails. Actual performance depends on the machine, image files, and compositor.

## ⚙️ Installation and usage

1. Install GTK3 and Cairo development libraries (on Gentoo: `sudo emerge gui-libs/gtk:3`).
2. Clone the repository:
   ```bash
   git clone https://github.com/N-near/wallpaper-hive-rs.git
   cd wallpaper-hive-rs
   ```
3. Build and run in release mode:
   ```bash
   cargo run --release
   ```
4. Put wallpaper images in `~/Pictures/Wallpapers`.

## 🗺️ Roadmap

- [ ] Add support for different thumbnail sizes.
- [ ] Implement a smooth scrolling camera.
- [ ] Add a search bar to filter wallpapers by name.

## 🤝 Contributions

This is a personal project for learning Rust and GTK. Feedback, issues, and pull requests are welcome.

---

*Built with ❤️ on Gentoo Linux.*
