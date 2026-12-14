//! En-tête commun à tous les save states.
//!
//! Un save state est une « photographie » de la console, enregistrée dans un
//! fichier. Avant les données propres à la console, on écrit un en-tête fixe
//! de 24 octets qui permet de refuser proprement (sans plantage) un fichier
//! qui n'est pas un save state, qui vient d'une autre console ou d'un autre
//! jeu, qui a été créé par une version incompatible de l'émulateur, ou qui a
//! été abîmé.
//!
//! Disposition (tous les nombres en little-endian, octet de poids faible d'abord) :
//!
//! | Position | Taille | Contenu                                        |
//! |----------|--------|------------------------------------------------|
//! | 0        | 4      | magique `ENSS` (« Emu-Nin Save State »)        |
//! | 4        | 2      | version du format de cet en-tête               |
//! | 6        | 1      | console (`ConsoleKind::id`)                    |
//! | 7        | 1      | réservé (0)                                    |
//! | 8        | 2      | version du format des données de la console    |
//! | 10       | 2      | réservé (0)                                    |
//! | 12       | 4      | CRC32 de la ROM                                |
//! | 16       | 4      | taille des données qui suivent                 |
//! | 20       | 4      | CRC32 des données qui suivent                  |
//! | 24       | …      | données de la console                          |

use crate::console::ConsoleKind;
use crate::crc32::crc32;

/// Signature placée au tout début du fichier.
const MAGIC: [u8; 4] = *b"ENSS";

/// Version du format de l'en-tête. À augmenter si la disposition ci-dessus change.
const HEADER_FORMAT_VERSION: u16 = 1;

/// Taille de l'en-tête, en octets.
pub const HEADER_LEN: usize = 24;

/// Ce qui identifie un save state : la console, la version de ses données et la ROM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateHeader {
    pub kind: ConsoleKind,
    /// Version du format des données de la console. Chaque console l'augmente
    /// quand elle change ce qu'elle enregistre : les anciens states sont alors
    /// refusés avec un message clair au lieu d'être mal relus.
    pub core_version: u16,
    /// CRC32 de la ROM : un state ne peut être rechargé qu'avec le même jeu.
    pub rom_crc32: u32,
}

/// Raisons pour lesquelles un save state est refusé.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StateError {
    #[error("Save state incomplet : le fichier est tronqué.")]
    Truncated,

    #[error("Ce fichier n'est pas un save state.")]
    BadMagic,

    #[error(
        "Save state créé par une version plus récente de l'émulateur \
         (format {found}) : mets l'émulateur à jour pour le charger."
    )]
    UnsupportedFormat { found: u16 },

    #[error("Ce save state n'a pas été créé pour la {}.", expected.display_name())]
    WrongConsole { expected: ConsoleKind },

    #[error("Ce save state a été créé avec un autre jeu (ou une autre version de la ROM).")]
    WrongRom,

    #[error(
        "Save state créé par une autre version de l'émulateur \
         (format {found}, attendu {expected}) : il ne peut pas être chargé."
    )]
    IncompatibleVersion { found: u16, expected: u16 },

    #[error("Save state abîmé : son contenu ne correspond pas à son empreinte (CRC).")]
    Corrupted,
}

/// Construit un save state complet : en-tête puis `payload` (données de la console).
///
/// Renvoie `None` si les données dépassent 4 Gio : leur taille ne tiendrait
/// pas dans le champ de 32 bits de l'en-tête. C'est impossible en pratique
/// pour nos consoles, mais on refuse plutôt que d'écrire un fichier faux.
pub fn wrap(header: &StateHeader, payload: &[u8]) -> Option<Vec<u8>> {
    let payload_len = u32::try_from(payload.len()).ok()?;
    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&HEADER_FORMAT_VERSION.to_le_bytes());
    out.push(header.kind.id());
    out.push(0); // réservé
    out.extend_from_slice(&header.core_version.to_le_bytes());
    out.extend_from_slice(&[0, 0]); // réservé
    out.extend_from_slice(&header.rom_crc32.to_le_bytes());
    out.extend_from_slice(&payload_len.to_le_bytes());
    out.extend_from_slice(&crc32(payload).to_le_bytes());
    out.extend_from_slice(payload);
    Some(out)
}

/// Vérifie un save state et renvoie ses données si tout correspond à `expected`.
///
/// Les vérifications se font de la plus générale à la plus précise, pour que
/// le message d'erreur soit le plus utile possible.
pub fn unwrap<'a>(data: &'a [u8], expected: &StateHeader) -> Result<&'a [u8], StateError> {
    // `split_first_chunk` renvoie un tableau de taille fixe (24 octets) et le
    // reste. Ensuite, lire `h[4]` ne peut jamais sortir du tableau : le
    // compilateur le sait, aucune panique n'est possible.
    let (h, payload) = data
        .split_first_chunk::<HEADER_LEN>()
        .ok_or(StateError::Truncated)?;

    if h[0..4] != MAGIC {
        return Err(StateError::BadMagic);
    }
    let format = u16::from_le_bytes([h[4], h[5]]);
    if format != HEADER_FORMAT_VERSION {
        return Err(StateError::UnsupportedFormat { found: format });
    }
    if ConsoleKind::from_id(h[6]) != Some(expected.kind) {
        return Err(StateError::WrongConsole {
            expected: expected.kind,
        });
    }
    let rom_crc32 = u32::from_le_bytes([h[12], h[13], h[14], h[15]]);
    if rom_crc32 != expected.rom_crc32 {
        return Err(StateError::WrongRom);
    }
    let core_version = u16::from_le_bytes([h[8], h[9]]);
    if core_version != expected.core_version {
        return Err(StateError::IncompatibleVersion {
            found: core_version,
            expected: expected.core_version,
        });
    }
    let payload_len = u32::from_le_bytes([h[16], h[17], h[18], h[19]]) as usize;
    if payload.len() < payload_len {
        return Err(StateError::Truncated);
    }
    if payload.len() > payload_len {
        // Des octets en trop : le fichier a été modifié ou mal écrit.
        return Err(StateError::Corrupted);
    }
    let payload_crc32 = u32::from_le_bytes([h[20], h[21], h[22], h[23]]);
    if crc32(payload) != payload_crc32 {
        return Err(StateError::Corrupted);
    }
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: StateHeader = StateHeader {
        kind: ConsoleKind::Gba,
        core_version: 3,
        rom_crc32: 0x1234_5678,
    };

    fn sample() -> Vec<u8> {
        wrap(&HEADER, b"donnees de la console").unwrap()
    }

    #[test]
    fn round_trip_returns_the_payload() {
        let state = sample();
        assert_eq!(state.len(), HEADER_LEN + 21);
        assert_eq!(unwrap(&state, &HEADER).unwrap(), b"donnees de la console");
    }

    #[test]
    fn empty_payload_round_trips() {
        let state = wrap(&HEADER, &[]).unwrap();
        assert_eq!(unwrap(&state, &HEADER).unwrap(), b"");
    }

    #[test]
    fn every_short_length_is_truncated() {
        let state = sample();
        for len in 0..HEADER_LEN {
            assert_eq!(unwrap(&state[..len], &HEADER), Err(StateError::Truncated));
        }
        // En-tête complet mais données coupées.
        assert_eq!(
            unwrap(&state[..state.len() - 1], &HEADER),
            Err(StateError::Truncated)
        );
    }

    #[test]
    fn bad_magic_is_rejected() {
        let mut state = sample();
        state[0] = b'X';
        assert_eq!(unwrap(&state, &HEADER), Err(StateError::BadMagic));
    }

    #[test]
    fn newer_header_format_is_rejected() {
        let mut state = sample();
        state[4] = 2;
        assert_eq!(
            unwrap(&state, &HEADER),
            Err(StateError::UnsupportedFormat { found: 2 })
        );
    }

    #[test]
    fn other_console_is_rejected() {
        let nds = StateHeader {
            kind: ConsoleKind::Nds,
            ..HEADER
        };
        let err = unwrap(&sample(), &nds).unwrap_err();
        assert_eq!(
            err,
            StateError::WrongConsole {
                expected: ConsoleKind::Nds
            }
        );
        assert!(err.to_string().contains("Nintendo DS"));
    }

    #[test]
    fn other_rom_is_rejected() {
        let other = StateHeader {
            rom_crc32: 0xDEAD_BEEF,
            ..HEADER
        };
        assert_eq!(unwrap(&sample(), &other), Err(StateError::WrongRom));
    }

    #[test]
    fn other_core_version_is_rejected() {
        let newer = StateHeader {
            core_version: 4,
            ..HEADER
        };
        assert_eq!(
            unwrap(&sample(), &newer),
            Err(StateError::IncompatibleVersion {
                found: 3,
                expected: 4
            })
        );
    }

    #[test]
    fn modified_payload_is_corrupted() {
        let mut state = sample();
        let last = state.len() - 1;
        state[last] ^= 0x01;
        assert_eq!(unwrap(&state, &HEADER), Err(StateError::Corrupted));
    }

    #[test]
    fn extra_bytes_are_corrupted() {
        let mut state = sample();
        state.push(0);
        assert_eq!(unwrap(&state, &HEADER), Err(StateError::Corrupted));
    }
}
