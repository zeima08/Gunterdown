# Architecture livrée

Gunterdown est une application Rust à interface TUI. Le point d'entrée
`gunterdown::tui::main` valide la configuration et les options, charge les
lexiques embarqués puis démarre le terminal avec `ratatui` et `crossterm`.
L'application utilise une seule boucle monothread, avec polling de 100 ms pour
l'auto-save et les checkpoints de récupération. Les outils externes ont un
timeout.

Le code est organisé en modules dans `src/` :

- `editor.rs` : lignes Unicode, curseur, sélection continue et historique
  différentiel limité à 1000 remplacements. Sauvegarde atomique, détection des
  modifications externes, refus du remplacement accidentel en interface.
- `markdown_parser.rs` : tokens par ligne ; cache texte/état/lookahead et
  propagation des états front-matter, clôture de code et commentaires.
- `treeview.rs` : chargement des dossiers développés à la demande, cache par
  mtime et filtre descendant conservant les ancêtres. Aucun suivi de dossier
  symbolique. Le filtrage est borné à 64 niveaux.
- `autocomplete.rs` : validation des JSON gzip, tableaux triés, recherche des
  bornes du préfixe par dichotomie puis classement par fréquence. Pas d'index
  de préfixes redondant pour limiter l'empreinte mémoire. Les mots FR/EN sont
  aussi indexés sans accents ; les variantes à une édition sont cherchées dans
  cet index sans balayage du corpus. Classement borné. Les dictionnaires sont
  embarqués à la compilation ; `GUNTERDOWN_DICT_PATH` permet une surcharge.
- `detect_lang.rs` : heuristiques Unicode CJK, kana/hangul, caractères Han et
  mots-outils FR/EN ; repli sur la langue précédente si texte ambigu. Pour les
  préfixes latins courts ambigus, la complétion cherche dans FR et EN. Les
  préfixes CJK courts ont un seuil adapté (ZH 1, JA/KO 2), avec recherche des
  suffixes pour les phrases japonaises/chinoises sans espaces.
- `coding.rs` : coloration lexicale du mode Code pour Rust, Python, C, C++,
  JavaScript, TypeScript, Go, Java, C#, Ruby, PHP, Lua, Kotlin, Swift, Shell,
  SQL, HTML, CSS, JSON, YAML et TOML ; recoloration des blocs de code Markdown ;
  détection de langage par extension et liste des fichiers de code affichables.
- `template.rs` : templates, scalaires YAML échappés, titres/ancres uniques,
  TOC entre marqueurs et numérotation ATX.
- `menus.rs`, `i18n.rs` : menus déclaratifs, touches normalisées, conflits
  détectés ; catalogues FR/EN/JA/ZH/KO, champs de format vérifiés par les tests,
  largeur en cellules pour les menus/invites et manuels natifs embarqués.
  `ui.language` et `--ui-lang` restent indépendants de la langue du document.
- `config.rs`, `recovery.rs` : configuration, remplacement atomique, snapshots
  de récupération et journal d'exception sans contenu du document.
- `export.rs` : HTML de secours échappé ; outils facultatifs via subprocess
  sans shell. Export publié seulement après conversion réussie.
- `themes.rs` : onze palettes dont les quatre saveurs Catppuccin et conversion xterm vers ANSI. Le sélecteur
  applique un aperçu sans écrire la préférence avant validation ; une
  annulation restaure la palette initiale. Les thèmes JSON sont validés au
  chargement et partagent le même format que les palettes intégrées.
- `tui.rs` : rendu et boucle d'événements, barre de menus et barre d'état
  sobres inspirées de Microsoft Edit, palette de commandes `Ctrl+P`, dialogues
  centrés, arborescence optionnelle (`F9`/`--tree`), complétion, mode Code
  (auto-paires, indentation, exécution), ligne de commande et tests d'interface
  avec `TestBackend`.
- `logo_art.rs` : art demi-blocs du logo `gunterdown.png` et repli monochrome.

Le rendu prend en compte les cellules doubles CJK, les accents combinés et
l'expansion des tabulations. Le modèle conserve des positions en points de
code. Les clusters emoji complexes ne sont pas segmentés.

Les icônes dérivées et l'entrée de bureau sont dans `assets/`. Les scripts de
`scripts/` produisent les paquets `.deb`, `.rpm` et `.AppImage`.

Les différences et fonctions différées figurent dans README.md et CHANGES.md.
