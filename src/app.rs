use ratatui::widgets::ListState;
use std::path::PathBuf;

pub struct App {
    pub cwd: PathBuf,
    pub entries: Vec<PathBuf>,
    pub state: ListState,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Result<App, std::io::Error> {
        let cwd = std::env::current_dir()?;

        // Obtenemos y ordenamos para una experiencia profesional
        let mut entries = std::fs::read_dir(&cwd)?
            .filter_map(|res| res.ok().map(|e| e.path()))
            .collect::<Vec<PathBuf>>();
        entries.sort();

        // Inicializamos el estado y seleccionamos el primero
        let mut state = ListState::default();
        state.select(Some(0));

        Ok(App {
            cwd,
            entries,
            state,
            should_quit: false,
        })
    }

    pub fn next(&mut self) {
        if self.entries.is_empty() {
            return;
        }

        let i = match self.state.selected() {
            Some(i) => {
                if i >= self.entries.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn previous(&mut self) {
        if self.entries.is_empty() {
            return;
        }

        let i = match self.state.selected() {
            Some(i) => {
                if i == 0 {
                    self.entries.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    // Método para entrar en una carpeta
    pub fn enter(&mut self) {
        if let Some(selected) = self.state.selected() {
            if let Some(path) = self.entries.get(selected) {
                if path.is_dir() {
                    self.cwd = path.clone();
                    let _ = self.load_entries();
                    self.state.select(Some(0));
                }
            }
        }
    }

    fn load_entries(&mut self) -> Result<(), std::io::Error> {
        let mut entries = std::fs::read_dir(&self.cwd)?
            .filter_map(|res| res.ok().map(|e| e.path()))
            .collect::<Vec<PathBuf>>();
        entries.sort();
        self.entries = entries;
        Ok(())
    }

    pub fn go_back(&mut self) {
        if let Some(parent) = self.cwd.parent() {
            self.cwd = parent.to_path_buf();
            let _ = self.load_entries();
            self.state.select(Some(0));
        }
    }
}
