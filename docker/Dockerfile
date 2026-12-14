# Environnement Linux pour vérifier la compilation et les tests
# (utilisé par scripts/check-docker.sh). Même version de Rust que rust-toolchain.toml.
FROM rust:1.100-trixie

# Bibliothèques système nécessaires pour compiler le frontend sous Linux :
# - cmake : compile SDL3 depuis ses sources (manettes) ;
# - libasound2-dev : son (ALSA, utilisé par cpal) ;
# - libudev-dev : détection des manettes branchées à chaud ;
# - libxkbcommon-dev, libwayland-dev, libx11-dev… : fenêtre (winit).
RUN apt-get update && apt-get install -y --no-install-recommends \
        cmake pkg-config \
        libasound2-dev libudev-dev \
        libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
    && rm -rf /var/lib/apt/lists/*

RUN rustup component add clippy rustfmt
