mod app;
mod handlers;
mod run;
mod tui;
mod ui;

fn main() -> Result<(), color_eyre::Report> {
    color_eyre::install()?;
    let mut app = app::App::new().expect("Error al iniciar la aplicación");
    let mut tui = tui::init().expect("Error al iniciar la interfaz");

    run::run_app(&mut tui, &mut app).expect("Error al ejecutar la aplicación");

    if let Err(e) = tui::restore() {
        eprintln!("Error al restaurar la terminal: {}", e);
    }

    tui::restore().expect("Error al restaurar la terminal");

    Ok(())
}
