//! Types partagés par toutes les consoles émulées.
//!
//! Cette crate ne dépend d'aucune bibliothèque graphique, audio ou d'entrée :
//! elle décrit seulement *ce qu'est* une console pour le reste du programme.
//!
//! - [`console`] : le trait [`Console`] et ce qui décrit une console ;
//! - [`input`] : les boutons, l'écran tactile, les sticks ;
//! - [`screen`] : les images produites par la console ;
//! - [`rom`] : reconnaître et lire un fichier ROM ;
//! - [`savestate`] : l'en-tête commun des save states ;
//! - [`error`] : les erreurs d'une console.

#![forbid(unsafe_code)]

pub mod console;
pub mod crc32;
pub mod error;
pub mod input;
pub mod rom;
pub mod savestate;
pub mod screen;

// Réexportations : on peut écrire `common::Console` au lieu de
// `common::console::Console`.
pub use console::{BiosMode, BiosSet, BiosSpec, Console, ConsoleInfo, ConsoleKind, StereoSample};
pub use error::CoreError;
pub use input::{Button, Buttons, InputState, Motion, Stick, TouchPoint};
pub use rom::{Detection, RomError, RomFormat, RomImage, detect, read_rom};
pub use screen::Screen;
