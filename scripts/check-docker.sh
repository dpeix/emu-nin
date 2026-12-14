#!/usr/bin/env bash
# Lance la validation (scripts/check.sh) dans un conteneur Linux, pour vérifier
# que le projet compile et passe ses tests sous Linux sans quitter macOS.
#
# Usage : scripts/check-docker.sh
set -euo pipefail
cd "$(dirname "$0")/.."

IMAGE=emu-nin-check
docker build -t "$IMAGE" -f docker/Dockerfile docker

# Le dossier target/ du conteneur est séparé de celui du Mac (volume nommé) :
# les fichiers compilés pour Linux et pour macOS ne doivent pas se mélanger.
docker run --rm \
    -v "$PWD":/work \
    -v emu-nin-target:/work/target \
    -v emu-nin-cargo-registry:/usr/local/cargo/registry \
    -w /work \
    "$IMAGE" scripts/check.sh
