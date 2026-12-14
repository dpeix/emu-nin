//! Le trait `Console` : ce que toute console émulée sait faire.
//!
//! Le frontend (la fenêtre) et headless (les tests) ne manipulent que ce trait.
//! Ils ne savent rien du processeur ou de la mémoire d'une console : pour
//! ajouter la DS, on écrira un nouveau type qui implémente `Console`, sans
//! modifier le frontend.

use crate::error::CoreError;
use crate::input::InputState;
use crate::screen::Screen;

/// Les consoles connues de l'émulateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsoleKind {
    /// Game Boy Advance.
    Gba,
    /// Nintendo DS.
    Nds,
    /// Nintendo 3DS (nom de code « CTR » chez Nintendo).
    Ctr,
}

impl ConsoleKind {
    /// Nom affiché à l'utilisateur.
    pub fn display_name(self) -> &'static str {
        match self {
            ConsoleKind::Gba => "Game Boy Advance",
            ConsoleKind::Nds => "Nintendo DS",
            ConsoleKind::Ctr => "Nintendo 3DS",
        }
    }

    /// Phase du projet où cette console est (ou sera) prise en charge.
    pub fn planned_phase(self) -> u8 {
        match self {
            ConsoleKind::Gba => 1,
            ConsoleKind::Nds => 2,
            ConsoleKind::Ctr => 3,
        }
    }

    /// Taille maximale d'une ROM pour cette console, en octets.
    ///
    /// - GBA : l'espace d'adressage de la cartouche fait 32 Mio
    ///   (GBATEK, « GBA Memory Map », 08000000h-09FFFFFFh).
    /// - DS : les plus grosses cartouches font 4 Gbit, soit 512 Mio.
    /// - 3DS : les cartouches vont jusqu'à 4 Gio.
    pub fn max_rom_size(self) -> u64 {
        const MIB: u64 = 1024 * 1024;
        match self {
            ConsoleKind::Gba => 32 * MIB,
            ConsoleKind::Nds => 512 * MIB,
            ConsoleKind::Ctr => 4096 * MIB,
        }
    }

    /// Numéro stable écrit dans les fichiers (en-tête des save states).
    /// Ne jamais changer ces valeurs : les anciens fichiers ne seraient plus lus.
    pub fn id(self) -> u8 {
        match self {
            ConsoleKind::Gba => 1,
            ConsoleKind::Nds => 2,
            ConsoleKind::Ctr => 3,
        }
    }

    /// Inverse de `id` ; `None` pour un numéro inconnu.
    pub fn from_id(id: u8) -> Option<Self> {
        match id {
            1 => Some(ConsoleKind::Gba),
            2 => Some(ConsoleKind::Nds),
            3 => Some(ConsoleKind::Ctr),
            _ => None,
        }
    }
}

/// Description d'un fichier BIOS qu'une console peut utiliser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BiosSpec {
    /// Nom du fichier cherché dans le dossier des BIOS (ex. `gba_bios.bin`).
    pub file_name: &'static str,
    /// Taille exacte attendue, en octets.
    pub size: usize,
    /// Vrai si la console ne peut pas démarrer sans ce fichier.
    pub required: bool,
}

impl BiosSpec {
    /// Vérifie un fichier BIOS fourni (ou son absence).
    ///
    /// - absent et facultatif : `Ok(None)` (la console utilisera son BIOS intégré) ;
    /// - absent et obligatoire : erreur `MissingBios` ;
    /// - présent mais de mauvaise taille : erreur `BiosSize` ;
    /// - présent et de bonne taille : `Ok(Some(données))`.
    pub fn check<'a>(&self, data: Option<&'a [u8]>) -> Result<Option<&'a [u8]>, CoreError> {
        match data {
            None if self.required => Err(CoreError::MissingBios {
                file_name: self.file_name,
            }),
            None => Ok(None),
            Some(bytes) if bytes.len() != self.size => Err(CoreError::BiosSize {
                file_name: self.file_name,
                expected: self.size,
                actual: bytes.len(),
            }),
            Some(bytes) => Ok(Some(bytes)),
        }
    }
}

/// Les fichiers BIOS trouvés par le frontend, rangés par nom de fichier.
///
/// La GBA en utilise au plus un ; la DS en demandera trois (bios7, bios9,
/// firmware). Chaque console prend ceux dont elle a besoin d'après `BiosSpec`.
#[derive(Debug, Clone, Default)]
pub struct BiosSet {
    files: Vec<(String, Vec<u8>)>,
}

impl BiosSet {
    /// Ensemble vide (aucun BIOS fourni).
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute (ou remplace) le fichier `file_name`.
    pub fn insert(&mut self, file_name: impl Into<String>, data: Vec<u8>) {
        let file_name = file_name.into();
        self.files.retain(|(name, _)| *name != file_name);
        self.files.push((file_name, data));
    }

    /// Contenu du fichier `file_name`, s'il a été fourni.
    pub fn get(&self, file_name: &str) -> Option<&[u8]> {
        self.files
            .iter()
            .find(|(name, _)| name == file_name)
            .map(|(_, data)| data.as_slice())
    }
}

/// Quel BIOS la console utilise réellement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiosMode {
    /// Le fichier BIOS fourni par l'utilisateur.
    Official,
    /// Le BIOS est imité en Rust par l'émulateur (HLE, « high-level emulation ») :
    /// aucun fichier n'est nécessaire, mais quelques jeux peuvent mal fonctionner.
    Hle,
}

impl BiosMode {
    /// Texte court affiché à l'utilisateur.
    pub fn label(self) -> &'static str {
        match self {
            BiosMode::Official => "BIOS officiel",
            BiosMode::Hle => "BIOS intégré (HLE)",
        }
    }
}

/// Caractéristiques fixes d'une console.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleInfo {
    pub kind: ConsoleKind,
    /// Fréquence d'images native, sous forme de fraction exacte
    /// `fps_num / fps_den`. Exemple GBA : 16 777 216 / 280 896 ≈ 59,7275 Hz
    /// (fréquence du processeur / nombre de cycles par image).
    pub fps_num: u32,
    pub fps_den: u32,
    /// Fréquence des échantillons audio produits (stéréo, 16 bits signés).
    pub audio_sample_rate: u32,
    /// Nombre d'écrans (1 pour la GBA, 2 pour la DS et la 3DS).
    pub screen_count: usize,
    /// Fichiers BIOS que la console sait utiliser.
    pub bios_files: &'static [BiosSpec],
}

impl ConsoleInfo {
    /// Nom de la console affiché à l'utilisateur.
    pub fn name(&self) -> &'static str {
        self.kind.display_name()
    }

    /// Fréquence d'images en images par seconde (0 si le dénominateur est nul).
    pub fn frame_rate(&self) -> f64 {
        if self.fps_den == 0 {
            0.0
        } else {
            f64::from(self.fps_num) / f64::from(self.fps_den)
        }
    }
}

/// Un échantillon audio stéréo : `[gauche, droite]`, 16 bits signés.
pub type StereoSample = [i16; 2];

/// Ce que toute console émulée sait faire.
///
/// `Send` signifie que la console peut être déplacée vers un autre thread :
/// le frontend la fait tourner dans un thread dédié à l'émulation.
pub trait Console: Send {
    /// Crée la console à partir d'une ROM et des BIOS disponibles.
    ///
    /// `where Self: Sized` exclut cette fonction des objets `dyn Console` :
    /// on ne peut pas « construire » un type inconnu. Le reste du trait reste
    /// utilisable via `Box<dyn Console>`.
    fn load(rom: Vec<u8>, bios: BiosSet) -> Result<Self, CoreError>
    where
        Self: Sized;

    /// Caractéristiques fixes (nom, fréquence d'images, écrans…).
    fn info(&self) -> &ConsoleInfo;

    /// BIOS réellement utilisé (fichier officiel ou imitation intégrée).
    fn bios_mode(&self) -> BiosMode;

    /// Redémarre la console, comme le bouton d'alimentation (la ROM reste chargée).
    fn reset(&mut self);

    /// Émule une image complète avec les entrées du joueur.
    fn run_frame(&mut self, input: &InputState);

    /// Les écrans, tels qu'à la fin de la dernière image émulée.
    fn screens(&self) -> &[Screen];

    /// Ajoute à `out` les échantillons audio produits depuis le dernier appel,
    /// puis vide le tampon interne de la console.
    fn drain_audio(&mut self, out: &mut Vec<StereoSample>);

    /// Contenu actuel de la sauvegarde de batterie, ou `None` si le jeu n'en a pas.
    fn battery_save(&self) -> Option<&[u8]>;

    /// Vrai si la sauvegarde de batterie a changé depuis le dernier appel
    /// (le frontend s'en sert pour écrire le fichier .sav seulement si nécessaire).
    fn battery_dirty(&mut self) -> bool;

    /// Remplace la sauvegarde de batterie (contenu d'un fichier .sav).
    fn load_battery_save(&mut self, data: &[u8]) -> Result<(), CoreError>;

    /// Photographie complète de l'état de la console (save state).
    fn save_state(&self) -> Result<Vec<u8>, CoreError>;

    /// Restaure une photographie produite par `save_state`.
    fn load_state(&mut self, data: &[u8]) -> Result<(), CoreError>;

    /// Intensité de vibration demandée par le jeu, de 0.0 à 1.0
    /// (cartouches à vibreur). Par défaut : aucune vibration.
    fn rumble(&self) -> f32 {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_ids_round_trip() {
        for kind in [ConsoleKind::Gba, ConsoleKind::Nds, ConsoleKind::Ctr] {
            assert_eq!(ConsoleKind::from_id(kind.id()), Some(kind));
        }
        assert_eq!(ConsoleKind::from_id(0), None);
        assert_eq!(ConsoleKind::from_id(255), None);
    }

    const GBA_BIOS: BiosSpec = BiosSpec {
        file_name: "gba_bios.bin",
        size: 16 * 1024,
        required: false,
    };

    #[test]
    fn bios_check_accepts_right_size() {
        let data = vec![0u8; 16 * 1024];
        assert!(matches!(GBA_BIOS.check(Some(&data)), Ok(Some(_))));
    }

    #[test]
    fn bios_check_rejects_wrong_size() {
        let data = vec![0u8; 100];
        let err = GBA_BIOS.check(Some(&data)).unwrap_err();
        assert!(matches!(
            err,
            CoreError::BiosSize {
                expected: 16384,
                actual: 100,
                ..
            }
        ));
        assert!(err.to_string().contains("gba_bios.bin"));
    }

    #[test]
    fn bios_check_missing_optional_and_required() {
        assert!(matches!(GBA_BIOS.check(None), Ok(None)));
        let required = BiosSpec {
            required: true,
            ..GBA_BIOS
        };
        assert!(matches!(
            required.check(None),
            Err(CoreError::MissingBios { .. })
        ));
    }

    #[test]
    fn bios_set_get_and_replace() {
        let mut set = BiosSet::new();
        assert!(set.get("gba_bios.bin").is_none());
        set.insert("gba_bios.bin", vec![1, 2]);
        set.insert("gba_bios.bin", vec![3]);
        assert_eq!(set.get("gba_bios.bin"), Some(&[3u8][..]));
    }

    #[test]
    fn frame_rate_of_gba() {
        let info = ConsoleInfo {
            kind: ConsoleKind::Gba,
            fps_num: 16_777_216,
            fps_den: 280_896,
            audio_sample_rate: 32_768,
            screen_count: 1,
            bios_files: &[GBA_BIOS],
        };
        assert!((info.frame_rate() - 59.7275).abs() < 0.001);
        assert_eq!(info.name(), "Game Boy Advance");
    }

    /// Mini-console de test : 4×2 pixels, un échantillon audio par image.
    /// Elle prouve que le trait est utilisable derrière `Box<dyn Console>`,
    /// exactement comme le fera le frontend.
    struct TinyConsole {
        info: ConsoleInfo,
        screens: Vec<Screen>,
        audio: Vec<StereoSample>,
        frames: u32,
    }

    impl Console for TinyConsole {
        fn load(_rom: Vec<u8>, _bios: BiosSet) -> Result<Self, CoreError> {
            Ok(Self {
                info: ConsoleInfo {
                    kind: ConsoleKind::Gba,
                    fps_num: 60,
                    fps_den: 1,
                    audio_sample_rate: 32_768,
                    screen_count: 1,
                    bios_files: &[],
                },
                screens: vec![Screen::new(4, 2, false)],
                audio: Vec::new(),
                frames: 0,
            })
        }
        fn info(&self) -> &ConsoleInfo {
            &self.info
        }
        fn bios_mode(&self) -> BiosMode {
            BiosMode::Hle
        }
        fn reset(&mut self) {
            self.frames = 0;
        }
        fn run_frame(&mut self, input: &InputState) {
            self.frames += 1;
            // Le premier pixel devient blanc si A est appuyé.
            let value = if input.buttons.contains(crate::input::Button::A) {
                255
            } else {
                0
            };
            self.screens[0].rgba[..3].fill(value);
            self.audio.push([1, -1]);
        }
        fn screens(&self) -> &[Screen] {
            &self.screens
        }
        fn drain_audio(&mut self, out: &mut Vec<StereoSample>) {
            out.append(&mut self.audio);
        }
        fn battery_save(&self) -> Option<&[u8]> {
            None
        }
        fn battery_dirty(&mut self) -> bool {
            false
        }
        fn load_battery_save(&mut self, _data: &[u8]) -> Result<(), CoreError> {
            Ok(())
        }
        fn save_state(&self) -> Result<Vec<u8>, CoreError> {
            Ok(self.frames.to_le_bytes().to_vec())
        }
        fn load_state(&mut self, _data: &[u8]) -> Result<(), CoreError> {
            Ok(())
        }
    }

    #[test]
    fn console_works_behind_box_dyn() {
        let mut console: Box<dyn Console> =
            Box::new(TinyConsole::load(Vec::new(), BiosSet::new()).unwrap());
        let mut input = InputState::default();
        input.buttons.insert(crate::input::Button::A);

        console.run_frame(&input);
        console.run_frame(&InputState::default());
        console.run_frame(&input);

        assert_eq!(console.screens().len(), console.info().screen_count);
        assert_eq!(&console.screens()[0].rgba[..4], &[255, 255, 255, 255]);

        let mut audio = Vec::new();
        console.drain_audio(&mut audio);
        assert_eq!(audio.len(), 3);
        // Le tampon interne est vidé : un second appel n'ajoute rien.
        console.drain_audio(&mut audio);
        assert_eq!(audio.len(), 3);
        assert_eq!(console.rumble(), 0.0);
    }
}
