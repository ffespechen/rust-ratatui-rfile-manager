use crate::app::App;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn event_loop(key: KeyEvent, app: &mut App) -> Result<(), std::io::Error> {
    match key.code {
        KeyCode::Char('c') if key.modifiers == KeyModifiers::CONTROL => {
            app.should_quit = true;
        }
        KeyCode::Down => {
            app.next();
        }
        KeyCode::Up => {
            app.previous();
        }
        KeyCode::Enter => {
            app.enter();
        }
        KeyCode::Backspace => {
            app.go_back();
        }
        _ => {}
    }

    Ok(())
}
