//! L'application eframe : ce qui est dessiné dans la fenêtre à chaque image.

use eframe::egui::{self, Color32, ColorImage, Rect, TextureHandle, TextureOptions, pos2};

use crate::{layout, test_pattern};

/// Taille de la mire : celle de l'écran d'une GBA (240 × 160 pixels).
const PATTERN_WIDTH: usize = 240;
const PATTERN_HEIGHT: usize = 160;

/// État de l'application.
pub struct EmuApp {
    /// La texture envoyée à la carte graphique. Une « texture » est une image
    /// stockée côté GPU, que l'on peut ensuite dessiner à n'importe quelle taille.
    screen: TextureHandle,
}

impl EmuApp {
    /// Appelé une seule fois par eframe, au démarrage.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let pixels = test_pattern::generate(PATTERN_WIDTH, PATTERN_HEIGHT);
        let image = ColorImage::from_rgba_unmultiplied([PATTERN_WIDTH, PATTERN_HEIGHT], &pixels);
        // NEAREST = « plus proche voisin » : quand on agrandit l'image, chaque
        // pixel est recopié tel quel au lieu d'être mélangé à ses voisins.
        // C'est ce qui garde les pixels nets (pas de flou).
        let screen = cc
            .egui_ctx
            .load_texture("screen", image, TextureOptions::NEAREST);
        Self { screen }
    }
}

impl eframe::App for EmuApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Panneau central sans marge, fond noir : les bandes noires autour de
        // l'image viennent de là.
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::BLACK))
            .show(ui, |ui| {
                let available = ui.max_rect();
                let [w, h] = self.screen.resolution();
                if let Some(rect) = layout::fit_aspect(available, w as u32, h as u32, false) {
                    // `uv` choisit la partie de la texture à afficher :
                    // de (0, 0) à (1, 1), c'est-à-dire toute l'image.
                    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                    ui.painter()
                        .image(self.screen.id(), rect, uv, Color32::WHITE);
                }
            });
    }
}
