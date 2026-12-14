//! CRC32 (variante IEEE 802.3, celle de zip, png, ethernet…).
//!
//! Un CRC est une « empreinte » de 32 bits calculée à partir d'une suite
//! d'octets : si un seul octet change, l'empreinte change presque à coup sûr.
//! On s'en sert pour reconnaître une ROM et pour détecter un save state abîmé.
//! Ce n'est pas une protection contre une modification volontaire, seulement
//! contre les erreurs accidentelles.
//!
//! Paramètres de l'algorithme : polynôme réfléchi `0xEDB88320`, valeur
//! initiale `0xFFFFFFFF`, inversion finale de tous les bits.

/// Polynôme générateur, dans l'ordre « réfléchi » (bit de poids faible d'abord).
const POLYNOMIAL: u32 = 0xEDB8_8320;

/// Table précalculée : pour chaque valeur d'octet (0 à 255), l'effet de ses
/// 8 bits sur le CRC. Elle est calculée **à la compilation** (`const`), donc
/// elle ne coûte rien au démarrage du programme.
const TABLE: [u32; 256] = build_table();

const fn build_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    // Dans une `const fn`, les boucles `for` ne sont pas encore permises :
    // on utilise donc `while` avec un compteur.
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ POLYNOMIAL
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

/// Calcule le CRC32 de `data`.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        // Les 8 bits bas du CRC, mélangés à l'octet lu, choisissent la case de la table.
        let index = ((crc ^ u32::from(byte)) & 0xFF) as usize;
        crc = (crc >> 8) ^ TABLE[index];
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_check_value() {
        // Valeur de contrôle officielle de CRC-32/IEEE pour la chaîne "123456789".
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn empty_input() {
        assert_eq!(crc32(&[]), 0);
    }

    #[test]
    fn one_changed_byte_changes_the_crc() {
        assert_ne!(crc32(b"emu-nin"), crc32(b"emu-nim"));
    }
}
