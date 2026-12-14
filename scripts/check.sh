#!/usr/bin/env bash
# Commande de validation du projet (voir CLAUDE.md) : à lancer avant chaque commit.
# Elle enchaîne les mêmes étapes que la CI : format, lint, build, tests.
#
# Usage : scripts/check.sh
set -euo pipefail

# On se place à la racine du dépôt, d'où que le script soit lancé.
cd "$(dirname "$0")/.."

step() { printf '\n==> %s\n' "$*"; }

step "Format (cargo fmt --check)"
cargo fmt --all --check

step "Lint (cargo clippy, avertissements = erreurs)"
cargo clippy --workspace --all-targets -- -D warnings

step "Compilation"
cargo build --workspace

step "Tests"
cargo test --workspace

# Les tests qui ont besoin de ROMs de test sont marqués #[ignore] : on ne les
# lance que si les ROMs ont été téléchargées (tests/fetch-roms.sh, jalon 5).
if [ -d tests/roms ] && [ -n "$(ls -A tests/roms 2>/dev/null)" ]; then
    step "Tests avec ROMs (cargo test -- --ignored)"
    cargo test --workspace -- --ignored
else
    step "Tests avec ROMs ignorés : dossier tests/roms absent ou vide"
fi

printf '\nValidation OK.\n'
