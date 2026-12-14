# emu-nin

Émulateur Nintendo multi-consoles écrit en Rust : Game Boy Advance d'abord, puis Nintendo DS et Nintendo 3DS.

> **État actuel : jalon 1.** La fenêtre s'ouvre et affiche une mire de test. Le socle commun (trait `Console`, entrées, détection des ROMs, en-tête des save states) est en place ; aucune console n'est encore émulée.

Le dépôt ne contient et ne télécharge **aucune ROM commerciale, aucun BIOS, aucun firmware et aucune clé**.

## Installer les outils (une seule fois)

### macOS

1. Outils de compilation d'Apple (compilateur C) :
   ```sh
   xcode-select --install
   ```
2. Rust, avec l'installeur officiel. Il s'installe dans `~/.cargo` et se désinstalle avec `rustup self uninstall` :
   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
3. CMake, nécessaire pour compiler la bibliothèque des manettes (SDL3) :
   ```sh
   brew install cmake
   ```

### Linux (Debian/Ubuntu)

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sudo apt install cmake pkg-config libasound2-dev libudev-dev \
    libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev
```

### Windows

- Installer [Rust](https://rustup.rs) : il propose d'installer aussi les outils de compilation Visual Studio.
- Installer [CMake](https://cmake.org/download/).

La bonne version de Rust est choisie automatiquement grâce au fichier `rust-toolchain.toml`.

## Compiler et lancer

```sh
# Lancer l'application (version optimisée, recommandée pour jouer)
cargo run -p frontend --release

# Compiler tout le projet
cargo build --workspace
```

Le binaire produit s'appelle `emu-nin` et se trouve dans `target/release/`.

Pour afficher des messages de diagnostic, définir `RUST_LOG`, par exemple `RUST_LOG=debug cargo run -p frontend`.

## Vérifier le projet

```sh
scripts/check.sh          # format, clippy, compilation, tests (sur ta machine)
scripts/check-docker.sh   # la même chose dans un conteneur Linux (nécessite Docker)
```

C'est la commande à lancer avant chaque commit. La CI GitHub (`.github/workflows/ci.yml`) fait les mêmes vérifications sur Windows, macOS et Linux, et publie un binaire pour chaque système.

## Organisation

```
crates/
├── common/     # trait Console et types partagés (entrées, écrans, détection de ROM)
├── arm/        # processeur ARM générique
├── gba/        # Game Boy Advance
├── frontend/   # application : fenêtre, interface, son, manettes
└── headless/   # outil en ligne de commande pour les tests automatiques
tests/          # scripts et références de test (aucune ROM commerciale)
scripts/        # scripts de validation
```

Les règles du projet sont dans [`CLAUDE.md`](CLAUDE.md).
