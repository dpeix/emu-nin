//! Un écran de console : une image que la console remplit à chaque frame.

/// Nombre d'octets par pixel : rouge, vert, bleu, alpha (opacité).
pub const BYTES_PER_PIXEL: usize = 4;

/// Image produite par un écran de la console.
///
/// La GBA a un seul écran ; la DS et la 3DS en ont deux, dont celui du bas est
/// tactile. Le frontend se contente d'afficher ces images, sans savoir quelle
/// console les a produites.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    /// Largeur en pixels (240 pour la GBA).
    pub width: u32,
    /// Hauteur en pixels (160 pour la GBA).
    pub height: u32,
    /// Pixels au format RGBA, 4 octets par pixel, ligne par ligne en partant
    /// du haut. Taille : `width * height * 4`.
    pub rgba: Vec<u8>,
    /// Vrai si cet écran est tactile (l'écran du bas de la DS et de la 3DS).
    /// Les coordonnées de `TouchPoint` se rapportent à cet écran.
    pub touch: bool,
}

impl Screen {
    /// Crée un écran entièrement noir (et opaque) de la taille donnée.
    pub fn new(width: u32, height: u32, touch: bool) -> Self {
        let pixel_count = width as usize * height as usize;
        // `repeat` recopie le motif [0, 0, 0, 255] (noir opaque) pour chaque pixel.
        let rgba = [0, 0, 0, 255].repeat(pixel_count);
        Self {
            width,
            height,
            rgba,
            touch,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_screen_is_opaque_black() {
        let screen = Screen::new(240, 160, false);
        assert_eq!(screen.rgba.len(), 240 * 160 * BYTES_PER_PIXEL);
        assert!(
            screen
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| *p == [0, 0, 0, 255])
        );
        assert!(!screen.touch);
    }

    #[test]
    fn empty_screen_has_no_pixels() {
        assert!(Screen::new(0, 0, false).rgba.is_empty());
    }
}
