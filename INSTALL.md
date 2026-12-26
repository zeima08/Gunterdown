# Installation

Les commandes maintenues et les prérequis sont dans [README.md](README.md).

Sans installation : `cargo build --release` puis `./gunterdown article.md`.
Installation isolée : `./install.sh [préfixe]` (défaut `~/.local`), après avoir
construit le binaire. Le script installe la commande, l’entrée de bureau, les
icônes et la page de manuel.

Paquets Linux : `make packages` construit les fichiers `.deb`, `.rpm` et
`.AppImage` dans `dist/`. Ils utilisent par défaut la cible statique
`x86_64-unknown-linux-musl`. `cargo-deb`, `cargo-generate-rpm` et
`appimagetool` sont nécessaires pour le paquetage, pas pour l’exécution.

Pandoc, XeLaTeX et Aspell sont facultatifs et ne sont pas installés par les
scripts. Les cinq dictionnaires FrequencyWords sont embarqués pour fonctionner
hors ligne.
