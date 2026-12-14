//! Mire de test : une image générée par le code, affichée tant qu'aucune
//! console ne tourne.
//!
//! Elle sert à vérifier deux choses à l'œil :
//! - les couleurs arrivent bien jusqu'à l'écran (barres colorées) ;
//! - l'agrandissement se fait sans flou (damier d'un pixel sur le bord :
//!   avec un filtrage *nearest*, chaque case reste un carré net).

/// Nombre d'octets par pixel : rouge, vert, bleu, alpha (RGBA).
const BYTES_PER_PIXEL: usize = 4;

/// Les 8 couleurs des barres, de gauche à droite (blanc, jaune, cyan, vert,
/// magenta, rouge, bleu, noir), comme une mire de télévision classique.
const BARS: [[u8; 3]; 8] = [
    [255, 255, 255],
    [255, 255, 0],
    [0, 255, 255],
    [0, 255, 0],
    [255, 0, 255],
    [255, 0, 0],
    [0, 0, 255],
    [0, 0, 0],
];

/// Largeur, en pixels, du damier qui encadre l'image.
const BORDER: usize = 4;

/// Génère une mire de `width` × `height` pixels au format RGBA
/// (4 octets par pixel, ligne par ligne, de haut en bas).
///
/// Une taille nulle donne simplement une image vide, sans plantage.
pub fn generate(width: usize, height: usize) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(width * height * BYTES_PER_PIXEL);
    for y in 0..height {
        for x in 0..width {
            let on_border = x < BORDER || y < BORDER || x + BORDER >= width || y + BORDER >= height;
            let [r, g, b] = if on_border {
                // Damier : un pixel sur deux est blanc. `(x + y) % 2` alterne
                // à chaque pas, horizontalement comme verticalement.
                if (x + y) % 2 == 0 {
                    [255, 255, 255]
                } else {
                    [0, 0, 0]
                }
            } else {
                // Index de la barre : on découpe la largeur en 8 parts égales.
                BARS[x * BARS.len() / width]
            };
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Renvoie la couleur RGBA du pixel (x, y).
    fn pixel(rgba: &[u8], width: usize, x: usize, y: usize) -> [u8; 4] {
        let i = (y * width + x) * BYTES_PER_PIXEL;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    #[test]
    fn has_expected_size() {
        let rgba = generate(240, 160);
        assert_eq!(rgba.len(), 240 * 160 * 4);
    }

    #[test]
    fn border_is_a_checkerboard() {
        let rgba = generate(240, 160);
        assert_eq!(pixel(&rgba, 240, 0, 0), [255, 255, 255, 255]);
        assert_eq!(pixel(&rgba, 240, 1, 0), [0, 0, 0, 255]);
        assert_eq!(pixel(&rgba, 240, 0, 1), [0, 0, 0, 255]);
    }

    #[test]
    fn bars_go_from_white_to_black() {
        let rgba = generate(240, 160);
        // Première barre (blanche), au milieu en hauteur.
        assert_eq!(pixel(&rgba, 240, 10, 80), [255, 255, 255, 255]);
        // Dernière barre (noire).
        assert_eq!(pixel(&rgba, 240, 230, 80), [0, 0, 0, 255]);
        // Barre rouge (6e sur 8) : x = 5 * 30 + 15.
        assert_eq!(pixel(&rgba, 240, 165, 80), [255, 0, 0, 255]);
    }

    #[test]
    fn every_pixel_is_opaque() {
        let rgba = generate(240, 160);
        assert!(rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    }

    #[test]
    fn zero_size_gives_empty_image() {
        assert!(generate(0, 160).is_empty());
        assert!(generate(240, 0).is_empty());
    }
}
