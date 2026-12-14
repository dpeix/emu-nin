//! Erreurs renvoyées par une console émulée.
//!
//! `thiserror` génère pour nous le code qui transforme chaque variante en
//! message lisible (l'attribut `#[error("…")]`). Les messages sont en français
//! car le frontend les affiche tels quels à l'utilisateur.

use crate::savestate::StateError;

/// Erreur d'une console : chargement, BIOS, sauvegarde ou save state.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    /// Un fichier BIOS obligatoire est absent.
    #[error("BIOS « {file_name} » introuvable : il est obligatoire pour cette console.")]
    MissingBios { file_name: &'static str },

    /// Un fichier BIOS n'a pas la taille attendue (fichier tronqué, ou autre fichier).
    #[error(
        "BIOS « {file_name} » refusé : il fait {actual} octets au lieu de {expected}. \
         Vérifie qu'il s'agit du bon fichier."
    )]
    BiosSize {
        file_name: &'static str,
        expected: usize,
        actual: usize,
    },

    /// La ROM est reconnue mais son contenu est inutilisable.
    #[error("ROM invalide : {0}")]
    InvalidRom(String),

    /// Le fichier de sauvegarde de batterie (.sav) est inutilisable.
    #[error("Sauvegarde de batterie invalide : {0}")]
    InvalidBatterySave(String),

    /// Le save state est refusé (voir `StateError` pour le détail).
    /// `#[from]` permet d'écrire `?` sur une `StateError` dans une fonction
    /// qui renvoie une `CoreError` : la conversion est automatique.
    #[error(transparent)]
    State(#[from] StateError),
}
