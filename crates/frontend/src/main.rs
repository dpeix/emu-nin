//! Point d'entrée de l'application `emu-nin`.
//!
//! Pour l'instant (jalon 0), la fenêtre affiche seulement une mire de test.

#![forbid(unsafe_code)]

mod app;
mod layout;
mod test_pattern;

use anyhow::anyhow;
use eframe::egui;

fn main() -> anyhow::Result<()> {
    // Les logs s'activent avec la variable d'environnement RUST_LOG,
    // par exemple `RUST_LOG=debug cargo run -p frontend`. Par défaut : avertissements.
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("emu-nin")
            // 240×160 agrandi 4 fois : une taille confortable au démarrage.
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([240.0, 160.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        "emu-nin",
        options,
        Box::new(|cc| Ok(Box::new(app::EmuApp::new(cc)))),
    )
    // L'erreur d'eframe est convertie en erreur `anyhow` avec un message clair.
    .map_err(|e| anyhow!("impossible de lancer la fenêtre : {e}"))
}
