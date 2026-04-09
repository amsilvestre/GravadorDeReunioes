#![windows_subsystem = "windows"]

mod audio;
mod config;
mod db;
mod gpu;
mod transcription;
mod ui_bridge;

slint::include_modules!();

fn main() -> anyhow::Result<()> {
    // Inicializa banco de dados SQLite
    let database = db::Database::init()?;
    let app_config = config::AppConfig::load(&database)?;
    let gpu_info = gpu::detect_gpu_info();
    eprintln!("GPU Detection: {}", gpu_info.status_text());

    // Cria a janela Slint
    let app = AppWindow::new()?;

    // Configura a bridge UI <-> Backend
    ui_bridge::setup(&app, database, app_config, gpu_info)?;

    // Carrega historico de gravacoes ao iniciar
    app.invoke_load_recordings();

    // Roda o event loop do Slint (bloqueia na main thread)
    app.run()?;

    Ok(())
}
