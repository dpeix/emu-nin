//! Entrées du joueur, communes à toutes les consoles.
//!
//! Le frontend traduit le clavier et les manettes en un `InputState`, puis le
//! donne à la console à chaque frame. La console n'a donc jamais besoin de
//! savoir si le joueur utilise un clavier ou une manette.

/// Un bouton de console. La liste couvre la GBA, la DS et la 3DS : chaque
/// console ignore simplement les boutons qu'elle n'a pas (la GBA n'a ni X ni Y).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    A,
    B,
    X,
    Y,
    L,
    R,
    /// Gâchette supplémentaire de la New 3DS.
    ZL,
    /// Gâchette supplémentaire de la New 3DS.
    ZR,
    Start,
    Select,
    Up,
    Down,
    Left,
    Right,
    /// Bouton HOME de la 3DS.
    Home,
}

impl Button {
    /// Tous les boutons, dans un ordre fixe (pratique pour les parcourir).
    pub const ALL: [Button; 15] = [
        Button::A,
        Button::B,
        Button::X,
        Button::Y,
        Button::L,
        Button::R,
        Button::ZL,
        Button::ZR,
        Button::Start,
        Button::Select,
        Button::Up,
        Button::Down,
        Button::Left,
        Button::Right,
        Button::Home,
    ];

    /// Nom stable du bouton, utilisé dans le fichier de configuration.
    /// Ne pas le modifier : les configurations existantes ne seraient plus lues.
    pub fn name(self) -> &'static str {
        match self {
            Button::A => "A",
            Button::B => "B",
            Button::X => "X",
            Button::Y => "Y",
            Button::L => "L",
            Button::R => "R",
            Button::ZL => "ZL",
            Button::ZR => "ZR",
            Button::Start => "Start",
            Button::Select => "Select",
            Button::Up => "Up",
            Button::Down => "Down",
            Button::Left => "Left",
            Button::Right => "Right",
            Button::Home => "Home",
        }
    }

    /// Le bit qui représente ce bouton dans `Buttons`.
    /// `self as u32` donne le numéro de la variante (A = 0, B = 1, …).
    fn bit(self) -> u32 {
        1 << (self as u32)
    }
}

/// Ensemble des boutons appuyés, rangé dans un seul nombre de 32 bits :
/// le bit n° k vaut 1 si le bouton n° k est appuyé.
///
/// C'est compact (4 octets) et rapide à copier d'un thread à l'autre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Buttons(u32);

impl Buttons {
    /// Aucun bouton appuyé.
    pub const NONE: Buttons = Buttons(0);

    /// Vrai si `button` est appuyé.
    pub fn contains(self, button: Button) -> bool {
        self.0 & button.bit() != 0
    }

    /// Marque `button` comme appuyé.
    pub fn insert(&mut self, button: Button) {
        self.0 |= button.bit();
    }

    /// Marque `button` comme relâché.
    pub fn remove(&mut self, button: Button) {
        self.0 &= !button.bit();
    }

    /// Appuyé si `pressed` est vrai, relâché sinon.
    pub fn set(&mut self, button: Button, pressed: bool) {
        if pressed {
            self.insert(button);
        } else {
            self.remove(button);
        }
    }
}

/// Point touché sur l'écran tactile, en pixels de cet écran
/// (0..256 × 0..192 pour la DS). Une console n'a qu'un seul écran tactile :
/// c'est celui dont `Screen::touch` est vrai.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TouchPoint {
    pub x: u16,
    pub y: u16,
}

/// Position d'un stick analogique (Circle Pad de la 3DS).
/// Chaque axe va de -32768 à 32767 ; 0 = stick au repos. Vers le haut, `y` est positif.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stick {
    pub x: i16,
    pub y: i16,
}

/// Mesures de mouvement (3DS), si la manette en fournit.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Motion {
    /// Vitesse de rotation autour des axes x, y, z, en degrés par seconde.
    pub gyro: [f32; 3],
    /// Accélération le long des axes x, y, z, en g (1 g = pesanteur terrestre).
    pub accel: [f32; 3],
}

/// Tout ce que le joueur fait pendant une frame.
///
/// `Default` donne l'état « rien d'appuyé, rien de touché, sticks au repos ».
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InputState {
    pub buttons: Buttons,
    /// `None` si le stylet ne touche pas l'écran.
    pub touch: Option<TouchPoint>,
    /// Circle Pad (3DS).
    pub circle_pad: Stick,
    /// C-Stick de la New 3DS (prévu, pas encore utilisé).
    pub c_stick: Stick,
    /// `None` si aucun capteur de mouvement n'est disponible.
    pub motion: Option<Motion>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_remove_contains() {
        let mut buttons = Buttons::NONE;
        assert!(!buttons.contains(Button::A));
        buttons.insert(Button::A);
        buttons.insert(Button::Start);
        assert!(buttons.contains(Button::A));
        assert!(buttons.contains(Button::Start));
        assert!(!buttons.contains(Button::B));
        buttons.remove(Button::A);
        assert!(!buttons.contains(Button::A));
        assert!(buttons.contains(Button::Start));
    }

    #[test]
    fn set_presses_and_releases() {
        let mut buttons = Buttons::NONE;
        buttons.set(Button::Home, true);
        assert!(buttons.contains(Button::Home));
        buttons.set(Button::Home, false);
        assert_eq!(buttons, Buttons::NONE);
    }

    #[test]
    fn every_button_has_its_own_bit_and_name() {
        let mut all = Buttons::NONE;
        for button in Button::ALL {
            // Si deux boutons partageaient un bit, le second serait déjà « appuyé ».
            assert!(!all.contains(button), "bit partagé pour {button:?}");
            all.insert(button);
        }
        let mut names: Vec<_> = Button::ALL.iter().map(|b| b.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Button::ALL.len());
    }

    #[test]
    fn default_input_is_idle() {
        let input = InputState::default();
        assert_eq!(input.buttons, Buttons::NONE);
        assert!(input.touch.is_none());
        assert_eq!(input.circle_pad, Stick::default());
        assert!(input.motion.is_none());
    }
}
