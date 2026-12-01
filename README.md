# 🦀 Wallpaper Hive (Rust Edition)

A fast, native, and transparent hexagonal wallpaper gallery for Linux, rewritten from Python to Rust for blazingly fast performance and low memory usage.

![Wallpaper Hive Screenshot](assets/screenshot.png) 


## 🚀 Features
*   **Instant Startup**: No more waiting for Python to load libraries. Rust compiles directly to machine code.
*   **Zero-Allocation Stack**: Images are loaded, resized, and managed on the stack, minimizing Heap usage.
*   **Native GTK3 + Cairo**: Built using `gtk-rs` and `cairo-rs` for a lightweight and native Wayland experience.
*   **Custom Hitbox Detection**: Mathematical point-in-polygon detection ensures clicks only register when clicking inside the hexagon.
*   **Smart Memory Management**: Uses `Arc` and `Rc` to share image data across the UI safely.

## 🛠️ Tech Stack
*   **Language**: Rust 🦀
*   **GUI**: GTK3 (`gtk-rs`)
*   **Graphics**: Cairo (`cairo-rs`)
*   **Randomness**: `rand` crate (seeded for reproducible layouts)

## 🧠 Why Rust? (The Python vs. Rust Story)
This project was originally built in Python. While Python is great for prototyping, it was too slow and consumed too much RAM (especially with 4K wallpapers) on low-end hardware. Rewriting it in Rust reduced the startup time from seconds to milliseconds and dropped CPU usage to near zero.

## ⚙️ Installation & Usage
1. Ensure you have GTK3 and Cairo development libraries installed (on Gentoo: `sudo emerge gui-libs/gtk:3`).
2. Clone the repository:
   ```bash
   git clone https://github.com/N-near/wallpaper-hive-rs.git
   cd wallpaper-hive-rs
   ```
3. Build and run in release mode for maximum performance:
   ```bash
   cargo run --release
   ```
4. *Note*: Make sure to place your wallpapers in `~/Pictures/Wallpapers`.

## 🗺️ Roadmap
- [ ] Add support for different thumbnail sizes.
- [ ] Implement a smooth scrolling camera.
- [ ] Add a search bar to filter wallpapers by name.

## 🤝 Contributions
This is a personal learning project to master Rust and GTK. Any feedback, issue, or Pull Request is highly appreciated!

---
*Built with ❤️ on Gentoo Linux.*
