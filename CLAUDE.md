# Projet : émulateur Nintendo multi-consoles (GBA, DS, 3DS) en Rust

Ce fichier contient les règles permanentes du projet. Elles s'appliquent à toutes les phases.

## Contexte

- Je suis **débutant en Rust**. Explique tes choix simplement, en français.
- Objectif final : un émulateur PC (Windows, macOS, Linux) pour GBA, DS et 3DS, propre, stable et agréable à utiliser.
- Le projet avance **par phases** : socle + GBA d'abord, puis DS, puis 3DS. Chaque phase a son propre prompt.

## Méthode de travail (obligatoire)

1. **Plan avant le code** : au début de chaque phase ou de chaque gros jalon, propose un plan détaillé et **attends ma validation** avant d'écrire du code.
2. **Petits pas** : avance jalon par jalon. Un jalon n'est terminé que si `cargo build`, `cargo test`, `cargo clippy -- -D warnings` et `cargo fmt --check` passent.
3. **Un commit git par jalon terminé**, avec un message clair en français.
4. **Après chaque jalon**, écris un court résumé pour débutant : ce qui a été fait, les concepts Rust importants utilisés, et comment je peux le tester moi-même.
5. **En cas de doute ou d'ambiguïté, pose-moi la question** au lieu de deviner. Ne change jamais l'architecture décrite ici sans me demander.
6. Ne passe jamais à l'étape suivante en laissant un test cassé ou un `todo!()` dans un chemin exécuté.

## Conventions de code

- Rust stable, édition 2021 (ou plus récente si stable), workspace Cargo. Toolchain **native** sur le Mac (rustup + CMake, version épinglée par `rust-toolchain.toml`) ; Docker (`scripts/check-docker.sh`) sert à vérifier le build Linux.
- **Commande de validation** : `scripts/check.sh` (format, clippy `-D warnings`, build, tests, puis tests avec ROMs si elles sont présentes).
- Noms (fonctions, types, variables) en **anglais**. **Commentaires en français**, nombreux et pédagogiques, surtout sur le matériel émulé (pourquoi tel registre, tel comportement).
- Pas de `unsafe` sauf justification écrite en commentaire et accord de ma part.
- Pas de `unwrap()` / `expect()` sur des données venant de l'extérieur (ROM, fichiers, config) : utiliser `Result` et des erreurs claires (`thiserror` dans les bibliothèques, `anyhow` dans le frontend).
- Pas de panique possible à cause d'une ROM malformée : un accès mémoire invalide doit être géré (open bus, log), jamais faire planter l'application.
- Logs avec `log` + `env_logger` (ou `tracing`), désactivables, jamais de `println!` dans le cœur.
- Ne copie pas de code d'autres émulateurs (mGBA, melonDS, NanoBoyAdvance, Citra/Azahar…). Utilise uniquement la documentation (GBATEK, 3dbrew, problemkaputt.de) et cite la section de doc en commentaire.

## Architecture (à respecter)

```
mon-emu/
├── Cargo.toml          # [workspace]
├── crates/
│   ├── common/         # trait Console, types partagés (entrées, écrans, audio, erreurs, détection ROM)
│   ├── arm/            # interpréteur CPU ARM générique (ARMv4T maintenant, extensible ARMv5TE/ARMv6K)
│   ├── gba/            # Game Boy Advance
│   ├── nds/            # (phase 2) Nintendo DS
│   ├── ctr/            # (phase 3) Nintendo 3DS (un nom de crate ne peut pas commencer par un chiffre)
│   ├── frontend/       # application : eframe/egui + SDL3 (manettes) + cpal (audio)
│   └── headless/       # exécutable en ligne de commande pour les tests automatiques
└── tests/              # scripts et références de tests (aucune ROM commerciale)
```

Règles :

- Les crates `common`, `arm`, `gba`, `nds`, `ctr` **ne dépendent d'aucune bibliothèque graphique, audio ou d'entrée**. Elles reçoivent des entrées et produisent des images + des échantillons audio.
- Le CPU `arm` est générique sur un trait `Bus` (lecture/écriture 8/16/32 bits + comptage des cycles), pour être réutilisé par la GBA, la DS (ARM7 + ARM9) et la 3DS.
- Le frontend ne connaît que le trait `Console`, jamais les détails d'une console.
- Le trait `Console` doit dès le départ prévoir : plusieurs écrans, écran tactile, stick analogique, gyroscope (optionnel), sauvegardes de batterie, save states, BIOS optionnel.

## Légal

- Le dépôt ne contient **jamais** de ROM commerciale, de BIOS, de firmware ni de clé de chiffrement. Les ajouter au `.gitignore` (`*.gba`, `*.nds`, `*.3ds`, `*.bin`, `*.sav`, etc., sauf ROMs de test libres explicitement autorisées).
- Pour la 3DS, seules les ROMs **déjà déchiffrées** seront supportées ; l'émulateur ne contient ni ne télécharge aucune clé.
- Les ROMs de test open source (jsmolka/gba-tests, armwrestler, etc.) peuvent être téléchargées par un script, en respectant leur licence.

## Performance

- Dans `Cargo.toml` du workspace : `[profile.dev] opt-level = 1` (sinon l'émulateur est inutilisable en debug) et `[profile.release] lto = "thin"`, `codegen-units = 1`.
- Objectif : la GBA doit tourner à au moins 8× la vitesse réelle en release sur un PC moyen (pour que le turbo fonctionne).
