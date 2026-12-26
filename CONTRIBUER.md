# Contribuer

Le code vit dans `src/*.rs` et les ressources embarquées dans `assets/data`.
Les tests unitaires sont dans les modules Rust concernés.

```sh
cargo test
make lint
make verify
```

La CI couvre Linux et macOS. `make lint` vérifie la compilation et le formatage
avec `rustfmt`. `make packages` produit les trois formats Linux dans `dist/`
(`cargo-deb`, `cargo-generate-rpm` et `appimagetool` sont alors nécessaires).

## Dictionnaires

Les dictionnaires FrequencyWords sont versionnés dans `assets/data/dicts/` avec
leur provenance, leurs licences et leurs sommes de contrôle. Les scripts de
maintenance `scripts/update-dicts.py` et `scripts/seed-dicts.py` restent des
outils facultatifs et ne sont pas requis pour exécuter Gunterdown.
`python3 scripts/update-dicts.py` reconstruit les lexiques depuis la révision
figée de FrequencyWords ; `--source-dir DOSSIER` permet de travailler hors ligne.

## Identité visuelle

`gunterdown.png` est le logo source. Les tailles d’icônes dans `assets/icons/`
en sont dérivées et `assets/gunterdown.desktop` les référence. Le logo affiché
dans la TUI provient de `src/logo_art.rs`, généré depuis cette même image.
