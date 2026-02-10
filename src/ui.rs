use crate::app::App;
use ratatui::prelude::*;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, BorderType, Borders, List, ListItem, Paragraph};

pub fn render(frame: &mut Frame, app: &mut App) {
    let size = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(3),
            Constraint::Length(3),
        ])
        .split(size);

    // Título
    let title_block = Block::default()
        .style(Style::new().red().on_light_yellow().bold().italic())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" *** 🦀 Explorador de Archivos 🐭 *** ")
        .title_alignment(Alignment::Center);

    let title = Paragraph::new(format!("Ruta actual: {}", app.cwd.display()))
        .block(title_block)
        .alignment(Alignment::Left);

    // Creamos una lista de los archivos en el directorio actual
    let items: Vec<ListItem> = app
        .entries
        .iter()
        .map(|entry| {
            let file_type = if entry.is_dir() {
                " 📁 "
            } else {
                match entry.extension().and_then(|ext| ext.to_str()) {
                    Some("rs") => " 🦀 ",                               // Archivos Rust
                    Some("txt") => " 📄 ",                              // Archivos de texto
                    Some("md") => " 📘 ",                               // Archivos Markdown
                    Some("jpg") | Some("png") | Some("gif") => " 🖼️ ",  // Imágenes
                    Some("zip") | Some("tar") | Some("gz") => " 📦 ",   // Archivos comprimidos
                    Some("pdf") => " 📕 ",                              // Archivos PDF
                    Some("exe") | Some("bin") => " ⚙️ ",                // Ejecutables
                    Some("sh") | Some("bat") => " 🖥️ ",                 // Scripts
                    Some("log") => " 📜 ",                              // Archivos de log
                    Some("csv") => " 📊 ",                              // Archivos CSV
                    Some("json") => " {} ",                             // Archivos JSON
                    Some("xml") => " <> ",                              // Archivos XML
                    Some("mp3") | Some("wav") | Some("flac") => " 🎵 ", // Archivos de audio
                    Some("html") => " 🌐 ",                             // Archivos HTML
                    Some("css") => " 🎨 ",                              // Archivos CSS
                    Some("js") => " 📜 ",                               // Archivos JavaScript
                    Some("py") => " 🐍 ",                               // Archivos Python
                    Some("toml") => " 🧾 ",                             // Archivos TOML
                    _ => " 📄 ",                                        // Otros archivos
                }
            };
            let file_size = if entry.is_file() {
                match entry.metadata() {
                    Ok(metadata) => format!("({} bytes)", metadata.len()),
                    Err(_) => "(tamaño desconocido)".to_string(),
                }
            } else {
                "".to_string()
            };
            let file_name = entry.file_name().unwrap_or_default().to_string_lossy();
            ListItem::new(format!("{} {:<30} {}", file_type, file_name, file_size))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Archivos"))
        .highlight_style(Style::default().bg(Color::Blue).fg(Color::White))
        .highlight_symbol(">> ");

    // Instrucciones en la parte inferior
    let instrucciones = Paragraph::new("Use las flechas ↑ ↓ para navegar, <Enter> para entrar, <Backspace> para retroceder, <Ctrl+C> para salir")
        .block(Block::default().borders(Borders::ALL).title("Instrucciones"))
        .alignment(Alignment::Center);

    // Dibujamos la lista en el área disponible
    frame.render_widget(title, chunks[0]);
    frame.render_stateful_widget(list, chunks[1], &mut app.state);
    frame.render_widget(instrucciones, chunks[2]);
}
