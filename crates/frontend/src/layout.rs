//! Placement des écrans de la console dans la fenêtre.
//!
//! Ce module ne fait que des calculs (pas d'affichage), ce qui permet de le
//! tester facilement. Les dispositions à deux écrans (DS, 3DS) arriveront au
//! jalon 2.

use eframe::egui::{Rect, Vec2};

/// Calcule le plus grand rectangle de proportions `width` : `height` qui
/// tient dans `available`, centré. L'espace restant forme les bandes noires.
///
/// Si `integer_scale` est vrai, le facteur d'agrandissement est arrondi à
/// l'entier inférieur (×2, ×3…) : chaque pixel de la console devient un carré
/// de taille identique, au prix de bandes noires plus larges. Si la fenêtre
/// est trop petite pour ×1, on garde l'agrandissement exact (inférieur à 1).
///
/// Renvoie `None` si l'image ou la zone disponible est vide.
pub fn fit_aspect(available: Rect, width: u32, height: u32, integer_scale: bool) -> Option<Rect> {
    if width == 0 || height == 0 || available.width() <= 0.0 || available.height() <= 0.0 {
        return None;
    }
    let image = Vec2::new(width as f32, height as f32);
    // Le facteur limitant est le plus petit des deux rapports.
    let mut scale = (available.width() / image.x).min(available.height() / image.y);
    if integer_scale && scale >= 1.0 {
        scale = scale.floor();
    }
    Some(Rect::from_center_size(available.center(), image * scale))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    fn area(w: f32, h: f32) -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(w, h))
    }

    #[test]
    fn wide_window_gets_side_bars() {
        // Fenêtre 1000×320 pour une image 240×160 : la hauteur limite (×2).
        let r = fit_aspect(area(1000.0, 320.0), 240, 160, false).unwrap();
        assert_eq!(r.size(), Vec2::new(480.0, 320.0));
        assert_eq!(r.center(), pos2(500.0, 160.0));
    }

    #[test]
    fn tall_window_gets_top_and_bottom_bars() {
        let r = fit_aspect(area(480.0, 1000.0), 240, 160, false).unwrap();
        assert_eq!(r.size(), Vec2::new(480.0, 320.0));
    }

    #[test]
    fn integer_scale_rounds_down() {
        // 800×600 : échelle exacte 3,33 → entière 3 → 720×480.
        let r = fit_aspect(area(800.0, 600.0), 240, 160, true).unwrap();
        assert_eq!(r.size(), Vec2::new(720.0, 480.0));
    }

    #[test]
    fn integer_scale_keeps_fractional_below_one() {
        let r = fit_aspect(area(120.0, 80.0), 240, 160, true).unwrap();
        assert_eq!(r.size(), Vec2::new(120.0, 80.0));
    }

    #[test]
    fn empty_inputs_give_none() {
        assert!(fit_aspect(area(0.0, 100.0), 240, 160, false).is_none());
        assert!(fit_aspect(area(100.0, 100.0), 0, 160, false).is_none());
    }
}
