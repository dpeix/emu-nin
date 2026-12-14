//! Reconnaître la console d'une ROM et lire le fichier sans risque.
//!
//! La détection regarde d'abord le **contenu** du fichier (des octets fixes
//! que chaque console impose dans son en-tête), et seulement ensuite son
//! **extension** : un fichier mal nommé est ainsi quand même reconnu.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::console::ConsoleKind;

/// Nombre d'octets lus pour la détection : de quoi couvrir tous les en-têtes
/// testés (le plus loin est à 0x15C + 2), sans charger le fichier entier.
pub const HEADER_PROBE_LEN: usize = 512;

/// Les sortes de fichiers 3DS reconnues.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CtrFormat {
    /// Image de cartouche (.3ds, .cci), signature `NCSD`.
    Cci,
    /// Application exécutable (.cxi), signature `NCCH`.
    Cxi,
    /// Programme homebrew (.3dsx), signature `3DSX`.
    Homebrew3dsx,
}

/// Format de fichier reconnu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RomFormat {
    Gba,
    Nds,
    Ctr(CtrFormat),
    /// Paquet .cia : un installateur pour la 3DS, pas une ROM jouable telle quelle.
    Cia,
}

impl RomFormat {
    /// Console qui fait tourner ce format, ou `None` pour un paquet .cia.
    pub fn console_kind(self) -> Option<ConsoleKind> {
        match self {
            RomFormat::Gba => Some(ConsoleKind::Gba),
            RomFormat::Nds => Some(ConsoleKind::Nds),
            RomFormat::Ctr(_) => Some(ConsoleKind::Ctr),
            RomFormat::Cia => None,
        }
    }
}

/// Comment le format a été reconnu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedBy {
    /// Par une signature dans l'en-tête du fichier (fiable).
    Header,
    /// Par l'extension du nom de fichier (en secours).
    Extension,
}

/// Résultat de la détection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detection {
    pub format: RomFormat,
    pub by: DetectedBy,
}

/// Lit `N` octets à partir de `offset`, ou `None` si le fichier est trop court.
/// `get` renvoie `None` au lieu de paniquer quand on sort du tableau.
fn bytes_at<const N: usize>(head: &[u8], offset: usize) -> Option<[u8; N]> {
    let end = offset.checked_add(N)?;
    head.get(offset..end)?.try_into().ok()
}

/// Reconnaît le format d'après les premiers octets du fichier.
///
/// Ordre des tests : des signatures les plus longues (les plus sûres) à la
/// plus courte, pour limiter les faux positifs.
fn detect_header(head: &[u8]) -> Option<RomFormat> {
    // 3dbrew, « 3DSX Format » : magique "3DSX" à l'offset 0.
    if bytes_at::<4>(head, 0x000) == Some(*b"3DSX") {
        return Some(RomFormat::Ctr(CtrFormat::Homebrew3dsx));
    }
    // 3dbrew, « NCSD » et « NCCH » : magique à l'offset 0x100, juste après la
    // signature RSA de 0x100 octets.
    match bytes_at::<4>(head, 0x100) {
        Some(magic) if magic == *b"NCSD" => return Some(RomFormat::Ctr(CtrFormat::Cci)),
        Some(magic) if magic == *b"NCCH" => return Some(RomFormat::Ctr(CtrFormat::Cxi)),
        _ => {}
    }
    // 3dbrew, « CIA » : l'en-tête commence par sa propre taille (« usually
    // 0x2020 »), suivie du type (0x04) et de la version (0x06), nuls en pratique.
    if bytes_at::<4>(head, 0x000).map(u32::from_le_bytes) == Some(0x2020)
        && bytes_at::<4>(head, 0x004) == Some([0; 4])
    {
        return Some(RomFormat::Cia);
    }
    // GBATEK, « DS Cartridge Header » : 15Ch = « Nintendo Logo Checksum,
    // CRC-16 of [0C0h-15Bh], fixed CF56h ». Toute cartouche DS porte cette valeur.
    if bytes_at::<2>(head, 0x15C).map(u16::from_le_bytes) == Some(0xCF56) {
        return Some(RomFormat::Nds);
    }
    // GBATEK, « GBA Cartridge Header » : 0B2h = « Fixed value (must be 96h,
    // required!) ». Un seul octet : c'est le test le moins sûr, donc le dernier.
    if head.get(0xB2) == Some(&0x96) {
        return Some(RomFormat::Gba);
    }
    None
}

/// Reconnaît le format d'après l'extension (sans le point, casse ignorée).
fn detect_extension(ext: &str) -> Option<RomFormat> {
    match ext.to_ascii_lowercase().as_str() {
        "gba" => Some(RomFormat::Gba),
        "nds" => Some(RomFormat::Nds),
        "3ds" | "cci" => Some(RomFormat::Ctr(CtrFormat::Cci)),
        "cxi" => Some(RomFormat::Ctr(CtrFormat::Cxi)),
        "3dsx" => Some(RomFormat::Ctr(CtrFormat::Homebrew3dsx)),
        "cia" => Some(RomFormat::Cia),
        _ => None,
    }
}

/// Reconnaît le format d'un fichier : d'abord par son en-tête `head` (ses
/// premiers octets), puis par son extension `ext` (sans le point) en secours.
///
/// Ne panique jamais, même avec un `head` vide ou tronqué.
pub fn detect(head: &[u8], ext: Option<&str>) -> Option<Detection> {
    if let Some(format) = detect_header(head) {
        return Some(Detection {
            format,
            by: DetectedBy::Header,
        });
    }
    ext.and_then(detect_extension).map(|format| Detection {
        format,
        by: DetectedBy::Extension,
    })
}

/// Une ROM lue en mémoire, prête à être donnée à une console.
#[derive(Debug, Clone)]
pub struct RomImage {
    pub kind: ConsoleKind,
    pub detection: Detection,
    pub data: Vec<u8>,
}

/// Pourquoi une ROM n'a pas pu être ouverte. Les messages sont affichés tels
/// quels à l'utilisateur.
#[derive(Debug, thiserror::Error)]
pub enum RomError {
    #[error("Impossible de lire « {} » : {source}", path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("Le fichier est vide.")]
    Empty,

    #[error("Format de ROM non reconnu (ni GBA, ni DS, ni 3DS).")]
    Unknown,

    #[error(
        "Fichier .cia : c'est un paquet à installer sur une console, \
         pas une ROM jouable directement. Non supporté."
    )]
    CiaPackage,

    #[error(
        "{} reconnue, mais pas encore prise en charge (prévue en phase {}).",
        .0.display_name(),
        .0.planned_phase()
    )]
    NotImplemented(ConsoleKind),

    #[error(
        "Fichier trop gros pour une ROM {} : {} Mio (maximum {} Mio).",
        kind.display_name(),
        size / MIB,
        kind.max_rom_size() / MIB
    )]
    TooLarge { kind: ConsoleKind, size: u64 },
}

const MIB: u64 = 1024 * 1024;

/// Ouvre une ROM : détecte sa console puis la lit en mémoire.
///
/// `supported` liste les consoles que l'émulateur sait faire tourner. Une ROM
/// d'une autre console est refusée **avant** d'être lue en entier, de même
/// qu'un fichier trop gros : un fichier 3DS de 4 Go n'est jamais chargé pour rien.
pub fn read_rom(path: &Path, supported: &[ConsoleKind]) -> Result<RomImage, RomError> {
    let io_error = |source| RomError::Io {
        path: path.to_path_buf(),
        source,
    };

    let mut file = File::open(path).map_err(io_error)?;
    let size = file.metadata().map_err(io_error)?.len();
    if size == 0 {
        return Err(RomError::Empty);
    }

    // 1. Lire seulement le début du fichier. `by_ref` permet de continuer à
    //    lire le même fichier ensuite, à partir de là où on s'est arrêté.
    let mut data = Vec::new();
    file.by_ref()
        .take(HEADER_PROBE_LEN as u64)
        .read_to_end(&mut data)
        .map_err(io_error)?;

    // 2. Détecter la console.
    let ext = path.extension().and_then(|e| e.to_str());
    let detection = detect(&data, ext).ok_or(RomError::Unknown)?;

    // 3. Refuser tôt ce qu'on ne lira pas.
    let kind = detection
        .format
        .console_kind()
        .ok_or(RomError::CiaPackage)?;
    if !supported.contains(&kind) {
        return Err(RomError::NotImplemented(kind));
    }
    let max = kind.max_rom_size();
    if size > max {
        return Err(RomError::TooLarge { kind, size });
    }

    // 4. Lire le reste. On limite la lecture à `max + 1` octets au total : si le
    //    fichier a grossi depuis la vérification, on le détecte sans tout lire.
    data.reserve(usize::try_from(size).unwrap_or(0));
    let remaining = (max + 1).saturating_sub(data.len() as u64);
    file.take(remaining)
        .read_to_end(&mut data)
        .map_err(io_error)?;
    if data.len() as u64 > max {
        return Err(RomError::TooLarge {
            kind,
            size: data.len() as u64,
        });
    }

    Ok(RomImage {
        kind,
        detection,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    // ---- Faux en-têtes, générés ici (aucune vraie ROM dans le dépôt) ----

    fn blank(len: usize) -> Vec<u8> {
        vec![0; len]
    }

    fn gba_rom() -> Vec<u8> {
        let mut rom = blank(1024);
        rom[0xB2] = 0x96;
        rom
    }

    fn nds_rom() -> Vec<u8> {
        let mut rom = blank(1024);
        rom[0x15C..0x15E].copy_from_slice(&0xCF56u16.to_le_bytes());
        rom
    }

    fn magic_at(offset: usize, magic: &[u8; 4]) -> Vec<u8> {
        let mut rom = blank(1024);
        rom[offset..offset + 4].copy_from_slice(magic);
        rom
    }

    fn cia_file() -> Vec<u8> {
        let mut file = blank(1024);
        file[0..4].copy_from_slice(&0x2020u32.to_le_bytes());
        file
    }

    fn by_header(format: RomFormat) -> Option<Detection> {
        Some(Detection {
            format,
            by: DetectedBy::Header,
        })
    }

    fn by_extension(format: RomFormat) -> Option<Detection> {
        Some(Detection {
            format,
            by: DetectedBy::Extension,
        })
    }

    // ---- detect ----

    #[test]
    fn each_header_signature_is_recognised() {
        assert_eq!(detect(&gba_rom(), None), by_header(RomFormat::Gba));
        assert_eq!(detect(&nds_rom(), None), by_header(RomFormat::Nds));
        assert_eq!(
            detect(&magic_at(0x100, b"NCSD"), None),
            by_header(RomFormat::Ctr(CtrFormat::Cci))
        );
        assert_eq!(
            detect(&magic_at(0x100, b"NCCH"), None),
            by_header(RomFormat::Ctr(CtrFormat::Cxi))
        );
        assert_eq!(
            detect(&magic_at(0, b"3DSX"), None),
            by_header(RomFormat::Ctr(CtrFormat::Homebrew3dsx))
        );
        assert_eq!(detect(&cia_file(), None), by_header(RomFormat::Cia));
    }

    #[test]
    fn header_wins_over_extension() {
        assert_eq!(detect(&gba_rom(), Some("nds")), by_header(RomFormat::Gba));
        assert_eq!(detect(&nds_rom(), Some("gba")), by_header(RomFormat::Nds));
    }

    #[test]
    fn ds_signature_wins_over_gba_byte() {
        let mut rom = nds_rom();
        rom[0xB2] = 0x96;
        assert_eq!(detect(&rom, None), by_header(RomFormat::Nds));
    }

    #[test]
    fn extension_is_the_fallback() {
        let unknown = blank(1024);
        let cases = [
            ("gba", RomFormat::Gba),
            ("GBA", RomFormat::Gba),
            ("nds", RomFormat::Nds),
            ("Nds", RomFormat::Nds),
            ("3ds", RomFormat::Ctr(CtrFormat::Cci)),
            ("cci", RomFormat::Ctr(CtrFormat::Cci)),
            ("cxi", RomFormat::Ctr(CtrFormat::Cxi)),
            ("3dsx", RomFormat::Ctr(CtrFormat::Homebrew3dsx)),
            ("cia", RomFormat::Cia),
            ("CIA", RomFormat::Cia),
        ];
        for (ext, format) in cases {
            assert_eq!(detect(&unknown, Some(ext)), by_extension(format), "{ext}");
        }
        assert_eq!(detect(&unknown, Some("txt")), None);
    }

    #[test]
    fn empty_or_truncated_header_does_not_panic() {
        assert_eq!(detect(&[], None), None);
        assert_eq!(detect(&[], Some("gba")), by_extension(RomFormat::Gba));
        // 100 octets : trop court pour toutes les signatures.
        assert_eq!(detect(&blank(100), None), None);
        assert_eq!(
            detect(&blank(100), Some("nds")),
            by_extension(RomFormat::Nds)
        );
        // Coupé au milieu d'une signature.
        assert_eq!(detect(&nds_rom()[..0x15D], None), None);
    }

    #[test]
    fn random_bytes_are_unknown() {
        // Générateur pseudo-aléatoire « xorshift », à graine fixe : le test
        // donne toujours le même résultat.
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut bytes: Vec<u8> = (0..HEADER_PROBE_LEN)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect();
        // On s'assure qu'aucune signature n'apparaît par pur hasard.
        bytes[0xB2] = 0;
        bytes[0x15C] = 0;
        bytes[0] = 0;
        assert_eq!(detect(&bytes, None), None);
    }

    // ---- read_rom, avec de vrais fichiers temporaires ----

    /// Fichier temporaire supprimé automatiquement à la fin du test
    /// (quand la variable est détruite, Rust appelle `drop`).
    struct TempFile(PathBuf);

    impl TempFile {
        fn new(name: &str, content: &[u8]) -> Self {
            // Un compteur rend chaque nom unique : les tests tournent en parallèle.
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("emu-nin-test-{}-{n}-{name}", std::process::id()));
            std::fs::write(&path, content).unwrap();
            TempFile(path)
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    const GBA_ONLY: &[ConsoleKind] = &[ConsoleKind::Gba];

    #[test]
    fn reads_a_whole_gba_rom() {
        let mut content = gba_rom();
        content.extend_from_slice(&[0xAB; 3000]); // plus long que la zone sondée
        let file = TempFile::new("jeu.gba", &content);
        let rom = read_rom(&file.0, GBA_ONLY).unwrap();
        assert_eq!(rom.kind, ConsoleKind::Gba);
        assert_eq!(rom.detection.by, DetectedBy::Header);
        assert_eq!(rom.data, content);
    }

    #[test]
    fn empty_file_is_refused() {
        let file = TempFile::new("vide.gba", &[]);
        let err = read_rom(&file.0, GBA_ONLY).unwrap_err();
        assert!(matches!(err, RomError::Empty));
        assert_eq!(err.to_string(), "Le fichier est vide.");
    }

    #[test]
    fn missing_file_gives_io_error_with_path() {
        let path = std::env::temp_dir().join("emu-nin-test-fichier-inexistant.gba");
        let err = read_rom(&path, GBA_ONLY).unwrap_err();
        assert!(matches!(err, RomError::Io { .. }));
        assert!(
            err.to_string()
                .contains("emu-nin-test-fichier-inexistant.gba")
        );
    }

    #[test]
    fn unknown_content_and_extension_is_refused() {
        let file = TempFile::new("notes.txt", &blank(1024));
        assert!(matches!(
            read_rom(&file.0, GBA_ONLY),
            Err(RomError::Unknown)
        ));
    }

    #[test]
    fn cia_is_refused_with_clear_message() {
        let file = TempFile::new("jeu.cia", &blank(64));
        let err = read_rom(&file.0, GBA_ONLY).unwrap_err();
        assert!(matches!(err, RomError::CiaPackage));
        assert!(err.to_string().contains("paquet à installer"));
    }

    #[test]
    fn ds_rom_is_recognised_but_not_implemented() {
        let file = TempFile::new("jeu.nds", &nds_rom());
        let err = read_rom(&file.0, GBA_ONLY).unwrap_err();
        assert!(matches!(err, RomError::NotImplemented(ConsoleKind::Nds)));
        let message = err.to_string();
        assert!(message.contains("Nintendo DS"), "{message}");
        assert!(message.contains("phase 2"), "{message}");
    }

    #[test]
    fn three_ds_rom_is_recognised_but_not_implemented() {
        let file = TempFile::new("jeu.3ds", &magic_at(0x100, b"NCSD"));
        let err = read_rom(&file.0, GBA_ONLY).unwrap_err();
        assert!(matches!(err, RomError::NotImplemented(ConsoleKind::Ctr)));
        assert!(err.to_string().contains("phase 3"));
    }

    #[test]
    fn oversized_gba_rom_is_refused_before_reading() {
        let file = TempFile::new("enorme.gba", &gba_rom());
        // `set_len` agrandit le fichier sans écrire les octets un par un :
        // c'est instantané, même pour 32 Mio.
        let handle = std::fs::OpenOptions::new()
            .write(true)
            .open(&file.0)
            .unwrap();
        handle.set_len(32 * MIB + 1).unwrap();
        drop(handle);

        let err = read_rom(&file.0, GBA_ONLY).unwrap_err();
        assert!(matches!(
            err,
            RomError::TooLarge {
                kind: ConsoleKind::Gba,
                ..
            }
        ));
        assert!(err.to_string().contains("maximum 32 Mio"));
    }

    #[test]
    fn rom_of_exactly_max_size_is_accepted() {
        let file = TempFile::new("pile.gba", &gba_rom());
        let handle = std::fs::OpenOptions::new()
            .write(true)
            .open(&file.0)
            .unwrap();
        handle.set_len(32 * MIB).unwrap();
        drop(handle);
        let rom = read_rom(&file.0, GBA_ONLY).unwrap();
        assert_eq!(rom.data.len() as u64, 32 * MIB);
    }
}
