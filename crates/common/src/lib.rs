//! Types partagés par toutes les consoles émulées.
//!
//! Cette crate ne dépend d'aucune bibliothèque graphique, audio ou d'entrée :
//! elle décrit seulement *ce qu'est* une console pour le reste du programme
//! (le trait `Console`, les boutons, les écrans…). Son contenu arrive au jalon 1.

#![forbid(unsafe_code)]
