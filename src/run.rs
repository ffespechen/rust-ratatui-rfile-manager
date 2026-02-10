use crate::app::App;
use crate::handlers::event_loop;
use crate::tui::Tui;
use crate::ui::render;
use crossterm::event::{self, Event};

pub fn run_app(tui: &mut Tui, app: &mut App) -> Result<(), std::io::Error> {
    while !app.should_quit {
        // Dibujamos la interfaz
        tui.terminal.draw(|frame| render(frame, app))?;

        // Manejo de eventos
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                event_loop(key, app)?;
            }
        }
    }

    Ok(())
}
