# 🦀 rfile_manager

Un gestor de archivos TUI (Interfaz de Usuario de Texto) moderno, rápido y ligero, escrito en **Rust** utilizando **Ratatui**.

Este proyecto es una implementación profesional que demuestra el patrón de arquitectura "The Elm Architecture" (Model-View-Update) aplicado a aplicaciones de terminal.

## 🚀 Características Actuales

- **Navegación Fluida:** Movimiento rápido entre directorios con teclado.
- **Visualización Inteligente:** Ordenamiento automático (Carpetas primero, luego archivos alfabéticamente).
- **Interfaz Robusta:** Manejo de errores con `color-eyre` y recuperación de terminal segura.
- **Diseño Modular:** Código desacoplado separando lógica, vista y control.
- **Cero Dependencias de Runtime:** Binario único y estático.

## 🛠️ Tecnologías

- [Rust](https://www.rust-lang.org/) - Lenguaje de sistemas.
- [Ratatui](https://github.com/ratatui-org/ratatui) - Motor de TUI.
- [Crossterm](https://github.com/crossterm-rs/crossterm) - Manejo de terminal y eventos cross-platform.
- [Color-Eyre](https://github.com/yaahc/color-eyre) - Manejo de pánicos y errores.

## 📦 Instalación y Ejecución

Asegúrate de tener Rust y Cargo instalados.

```bash
# Clonar el repositorio
git clone [https://github.com/ffespechen/rust-ratatui-rfile-manager](https://github.com/ffespechen/rust-ratatui-rfile-manager)
cd rfile_manager

# Ejecutar en modo desarrollo
cargo run

# Compilar para producción (optimizado)
cargo build --release
```
