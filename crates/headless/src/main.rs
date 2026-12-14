//! Exécutable sans fenêtre, destiné aux tests automatiques.
//!
//! Il lancera une ROM pendant N images puis enregistrera une capture ou un
//! hash de l'image finale (jalon 5). Pour l'instant, il indique seulement
//! qu'il n'est pas encore disponible, sans planter.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!("headless : pas encore disponible (prévu au jalon 5).");
    ExitCode::FAILURE
}
