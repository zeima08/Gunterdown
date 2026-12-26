<p align="center">
  <img src="gunterdown.png" alt="Logo Gunterdown" width="280">
</p>

<h1 align="center">Gunterdown</h1>

<p align="center">
  Un éditeur Markdown multilingue, directement dans votre terminal.<br>
  Écrit en Rust, compilable en un binaire autonome, utilisable hors ligne.
</p>

<p align="center">
  Version actuelle : <strong>0.10.1</strong> ·
  <a href="CHANGES.md">Historique des versions</a>
</p>

<p align="center">
  <a href="#démarrage-rapide">Démarrer</a> ·
  <a href="#installation">Installer</a> ·
  <a href="USAGE.md">Manuel</a> ·
  <a href="CONTRIBUER.md">Contribuer</a>
</p>

## Écrire sans quitter le terminal

Conçu par Zeima pour rédiger des articles, Gunterdown réunit l’édition Markdown,
les modèles d’article et l’autocomplétion en **français, anglais, japonais,
chinois simplifié et coréen**. L’interface et le manuel intégré sont également
proposés dans ces cinq langues.

- **Édition** : coloration Markdown, annuler/rétablir, sélection avec
  Shift+flèches, presse-papiers interne, indentation et retour à la ligne visuel.
- **Documents** : arborescence optionnelle (F9), plusieurs buffers, fichiers
  récents, recherche et remplacement avec expressions régulières, recherche
  dans les fichiers.
- **Articles** : modèles avec front-matter, sommaire, structures Markdown et
  vérification des liens internes et des blocs ouverts.
- **Aide à la rédaction** : dictionnaires embarqués, détection de langue par
  paragraphe et suggestions près du curseur.
- **Code** : mode code dédié pour Rust, Python, C, C++, JavaScript,
  TypeScript, Go, Java, C#, Ruby, PHP, Lua, Kotlin, Swift, Shell, SQL, HTML,
  CSS, JSON, YAML et TOML, avec coloration syntaxique, auto-paires, indentation
  et exécution/compilation depuis F4.
- **Interface** : barre de menus et barre d’état inspirées de Microsoft Edit,
  dialogues centrés, arborescence optionnelle (F9 ou `--tree`) et palette de
  commandes `Ctrl+P`.
- **Personnalisation** : onze thèmes dont les quatre saveurs Catppuccin, langue
  d’interface indépendante de la langue de rédaction et raccourcis configurables.
- **Enregistrement** : sauvegarde atomique et récupération après incident.
- **Export** : HTML autonome intégré ; EPUB et PDF avec des outils facultatifs.

## Démarrage rapide

Il vous faut **Rust 1.75 ou plus récent** pour compiler, ainsi qu’un terminal
**UTF-8** sous Linux ou macOS. Les paquets Linux produits embarquent un binaire
statique et ne demandent aucune dépendance Python à l’exécution.

Depuis le dépôt :

```sh
cargo build --release
./gunterdown
./gunterdown mon_article.md
```

Le lanceur `./gunterdown` exécute le binaire construit dans `target/`. La
commande `make build` est un raccourci pour `cargo build --release`.

### Un premier lancement à votre rythme

Avant la création du fichier de configuration, un menu propose trois entrées :

| Choix                    | Comportement                                                                                                            |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------- |
| **Configurer**           | Choisir la langue de l’interface, la langue du document et du dictionnaire, puis le comportement des modèles d’article. |
| **Configuration rapide** | Enregistrer les réglages par défaut et continuer.                                                                       |
| **Lancer directement**   | Ouvrir l’éditeur et configurer plus tard, sans demande d’insertion de modèle.                                           |

Utilisez **↑ / ↓**, puis **Entrée** pour choisir. **Échap** permet aussi de
lancer directement. Le parcours reste accessible dans
**F2 → Outils → Préférences → Configurer**.
Une fois la configuration enregistrée, les lancements suivants ouvrent
l’éditeur directement. L’option `--new` conserve sa demande explicite de modèle.

### Les touches essentielles

| Action                           | Raccourci |
| -------------------------------- | --------- |
| Enregistrer                      | `Ctrl+S`  |
| Quitter                          | `Ctrl+X`  |
| Ouvrir les menus                 | `F2`      |
| Lire le manuel                   | `F1`      |
| Ouvrir un fichier                | `Ctrl+O`  |
| Changer de buffer                | `Alt+B`   |
| Rechercher                       | `Ctrl+W`  |
| Palette de commandes             | `Ctrl+P`  |
| Basculer le mode Code            | `Alt+G`   |
| Exécuter / compiler du code      | `F4`      |
| Afficher l’arborescence          | `F9`      |
| Insérer un modèle d’article      | `Alt+T`   |
| Choisir la langue de rédaction   | `Alt+L`   |
| Choisir la langue de l’interface | `Alt+U`   |
| Changer de thème                 | `Alt+Y`   |

Tous les raccourcis sont décrits dans le [manuel d’utilisation](USAGE.md),
également accessible avec `F1` ; `Alt+H` affiche leur liste.

## Logo et identité

Le fichier `gunterdown.png` est le logo officiel de Gunterdown. Il est affiché
en demi-blocs colorés dans l’écran d’accueil et la fenêtre **À propos**, avec
un repli monochrome dans les terminaux sans couleur. Les icônes dérivées
(`assets/icons/`) sont installées par `install.sh` et intégrées aux paquets
`.deb`, `.rpm` et `.AppImage`, avec l’entrée de bureau
`assets/gunterdown.desktop`.

## Installation

### Installer la commande

```sh
./install.sh
```

Le script installe le binaire `gunterdown` dans `~/.local/bin`, l’entrée de
bureau, les icônes et la page de manuel. Les licences et le script de
désinstallation sont placés dans `~/.local/share/gunterdown`. Ajoutez
`~/.local/bin` à votre `PATH` si nécessaire. L’installation est isolée et le
script refuse une installation déjà présente. Construisez d’abord le binaire
avec `cargo build --release`.

Un autre préfixe peut être choisi :

```sh
./install.sh /chemin/vers/un/prefixe
```

Pour désinstaller l’installation par défaut :

```sh
~/.local/share/gunterdown/uninstall.sh ~/.local
```

Pour un préfixe personnalisé, utilisez son script
`<prefixe>/share/gunterdown/uninstall.sh <prefixe>`.
La désinstallation demande confirmation et conserve la configuration utilisateur.

### Construire une distribution

```sh
make build
./gunterdown mon_article.md

# Construire les paquets Linux dans dist/
make packages

# Ou format par format
./scripts/build-deb.sh
./scripts/build-rpm.sh
APPIMAGETOOL=/chemin/vers/appimagetool ./scripts/build-appimage.sh
```

`make build` produit le binaire Rust dans `target/`. Les paquets sont construits
pour `x86_64-unknown-linux-musl` par défaut (binaire statique) et déposés dans
`dist/` : `gunterdown_<version>-1_amd64.deb`, `gunterdown-<version>-1.x86_64.rpm`
et `gunterdown-<version>-x86_64.AppImage`. Les scripts de paquetage utilisent
`cargo-deb`, `cargo-generate-rpm` et `appimagetool` ; ils ne publient rien sur
les dépôts. La variable `TARGET` permet de choisir une autre cible Rust, et
`APPIMAGETOOL` de désigner l’outil AppImage. Pour le paquetage :
`rustup target add x86_64-unknown-linux-musl`, puis
`cargo install cargo-deb cargo-generate-rpm` et l’installation d’`appimagetool`.

### Outils facultatifs

| Outil             | Fonction                                              |
| ----------------- | ----------------------------------------------------- |
| Pandoc            | Export EPUB et import de fichiers org/rst, notamment. |
| Pandoc et XeLaTeX | Export PDF.                                           |
| Aspell            | Liste des mots inconnus en français et en anglais.    |

Ces outils ne sont pas installés par les scripts. L’édition, l’autocomplétion
et l’export HTML intégré fonctionnent sans eux.

Le mode Code utilise les outils présents sur la machine pour `F4` : `rustc`,
`cc`/`gcc`/`clang`, `c++`/`g++`/`clang++`, `python3`, `node`/`tsx`/`deno`/`bun`,
`go`, `java`, `dotnet`, `ruby`, `php`, `lua`, `kotlin`, `swift` et `sh`. Si un
outil manque, la vue d’exécution affiche le message correspondant.

## Langues et autocomplétion

La langue de l’interface et celle de la rédaction se règlent séparément :

```sh
# Interface anglaise, rédaction anglaise
./gunterdown --ui-lang en --lang en article.md

# Interface française, rédaction japonaise
./gunterdown --ui-lang fr --lang ja article.md

# Désactiver certains dictionnaires
./gunterdown --no-lang ja,zh,ko article.md

# Créer un article avec un modèle
./gunterdown --new article.md
```

En session, **Alt+U** change et enregistre la langue de l’interface ;
**Alt+L** choisit la langue d’autocomplétion ou la détection automatique.
La langue choisie dans le parcours de configuration sert de référence pour
les paragraphes dont la langue est ambiguë.

Les suggestions apparaissent près du curseur : jusqu’à cinq mots, classés
par fréquence, après **3 lettres latines**, **2 caractères japonais ou coréens**,
ou **1 caractère chinois**. **↑ / ↓** ou **Shift+Tab** change la sélection,
**Tab** valide et **Échap** ferme la liste. **Entrée** insère une nouvelle ligne.

La complétion préserve les majuscules et fonctionne aussi dans les phrases
japonaises ou chinoises sans espaces. En français et en anglais, elle propose
également des corrections de frappe marquées `↺`, par exemple
`bonjoru` → `bonjour`. Cette aide lexicale n’effectue pas d’analyse grammaticale.
Les dictionnaires issus de sous-titres contiennent aussi des noms et des
formes familières.

Pour le japonais, le chinois et le coréen, utilisez votre méthode de saisie
système : Gunterdown complète les caractères déjà saisis. Pour un texte
composé uniquement de caractères Han, **Alt+L** permet de lever l’ambiguïté
entre japonais et chinois.

L’autocomplétion fonctionne **hors ligne, sans transmission du texte saisi**.

## Configuration et thèmes

Les réglages sont conservés dans `~/.config/gunterdown/config.json`, créé
lors de la configuration initiale ou à la première sortie normale.
Le menu **Outils → Préférences** donne accès au parcours de configuration,
à la langue de l’interface et aux thèmes.

**Alt+Y** ouvre les thèmes avec aperçu immédiat : sombre classique, clair
papier, Solarized sombre, Nord boréal, Dracula violet, océan bleu, contraste
élevé et les quatre saveurs Catppuccin (Latte, Frappé, Macchiato, Mocha).
**Entrée** applique et enregistre ; **Échap** restaure le thème précédent.
L’alias `catppuccin` sélectionne Catppuccin Mocha en ligne de commande.

```sh
./gunterdown --theme nord article.md
./gunterdown --no-color article.md
./gunterdown --diagnostics
```

Les palettes s’adaptent aux terminaux 256, 16 ou 8 couleurs. Les thèmes
personnalisés se placent dans `~/.config/gunterdown/themes/`.

| Réglage                          | Utilité                                                                        |
| -------------------------------- | ------------------------------------------------------------------------------ |
| `ui.language`                    | Langue de l’interface : `fr`, `en`, `ja`, `zh` ou `ko`.                        |
| `ui.theme`                       | Thème intégré ou personnel.                                                    |
| `ui.tree_width`                  | Largeur de l’arborescence en pourcentage (10 à 60).                            |
| `ui.show_line_numbers`           | Afficher les numéros de ligne.                                                 |
| `ui.show_hidden_files`           | Afficher les fichiers et dossiers cachés dans l’arborescence.                  |
| `ui.tab_size`                    | Largeur d’une tabulation en espaces (1 à 16).                                  |
| `ui.tree_sort`                   | Tri de l’arborescence : `alpha`, `reverse`, `mtime` ou `size`.                 |
| `editor.default_lang`            | Langue de repli pour la détection automatique.                                 |
| `editor.soft_wrap`               | Retour à la ligne visuel.                                                      |
| `editor.auto_indent`             | Conserver l’indentation lors d’un retour à la ligne.                           |
| `editor.autocompletion`          | Activer l’autocomplétion Markdown.                                             |
| `editor.autocompletion_threshold`| Nombre de caractères avant les suggestions (1 à 100).                          |
| `editor.auto_save_interval`      | Intervalle d’enregistrement automatique ; `0` le désactive, valeur par défaut. |
| `template.auto_insert`           | Insertion du modèle : `ask`, `always` ou `never`.                              |
| `template.path`                  | Chemin d’un modèle d’article personnalisé.                                     |
| `template.author`                | Auteur utilisé dans les modèles.                                               |

`GUNTERDOWN_HOME` change le répertoire de configuration, des logs et de
récupération. `GUNTERDOWN_LANG` définit la langue d’autocomplétion au démarrage ;
`--lang` est prioritaire. `GUNTERDOWN_NO_COLOR=1` désactive les couleurs.
Un fichier `keymap.json` dans le répertoire de configuration permet de modifier
les raccourcis, par exemple `{"save": "Alt+1"}` ; les conflits sont rejetés.

Les documents modifiés font l’objet de copies de récupération toutes les
30 secondes et sur exception interceptée. Au prochain lancement du même
fichier, une restauration est proposée. Une coupure avant la première copie
ne peut pas être récupérée. Ces copies sont supprimées après enregistrement,
abandon explicite ou après 30 jours.

## Dictionnaires et licences

Les cinq dictionnaires embarqués contiennent **225 615 entrées** :

| Français | Anglais | Japonais | Chinois | Coréen |
| -------- | ------- | -------- | ------- | ------ |
| 49 418   | 48 635  | 33 151   | 45 567  | 48 844 |

Ils proviennent de FrequencyWords, de Hermit Dave, corpus OpenSubtitles 2018,
avec un complément de vocabulaire original. Leur provenance, leur révision
figée, leurs licences et leurs sommes de contrôle sont livrées dans
`assets/data/dicts/`.

Pour régénérer les dictionnaires depuis cette révision :

```sh
python3 scripts/update-dicts.py
```

Cette commande de maintenance nécessite le réseau ; `--source-dir DOSSIER`
permet de réutiliser des sources locales. `GUNTERDOWN_DICT_PATH` permet de
choisir un autre répertoire de dictionnaires au lancement.

Le **code est sous licence MIT** ; les **dictionnaires adaptés sont sous
CC BY-SA 4.0**. Voir [LICENSE](LICENSE) et
[THIRD_PARTY_LICENSES](THIRD_PARTY_LICENSES).

## Développement et documentation

Les vérifications et les tests utilisent Cargo et Rust.

```sh
make lint        # cargo check et contrôle du formatage (rustfmt)
make test        # Tests unitaires et tests de rendu TUI
make verify      # Vérifications, tests et construction du binaire
```

Le code Rust se trouve dans `src/`, les dictionnaires, manuels et modèles dans
`assets/data/`, les icônes et l’entrée de bureau dans `assets/`, les outils de
construction dans `scripts/` et les tests unitaires dans les modules Rust. La
CI couvre Linux et macOS. Les scripts de maintenance des dictionnaires
(`scripts/update-dicts.py`, `scripts/seed-dicts.py`) restent facultatifs et
n’affectent pas l’exécution de l’application.

- [Manuel d’utilisation](USAGE.md)
- [Installation](INSTALL.md)
- [Contribuer](CONTRIBUER.md)
- [Architecture](ARCHITECTURE.md)
- [Historique des versions](CHANGES.md)
- [À propos](A_PROPOS.md)

### Limites actuelles

L’aperçu **F6** génère un fichier HTML à ouvrir dans votre navigateur ; un
nouvel appui sur F6 le régénère. Les fenêtres scindées, les onglets visuels
et la sélection rectangulaire ne sont pas implémentés. Les accents combinés
ordinaires et la largeur CJK sont pris en charge ; les séquences emoji
complexes ne bénéficient pas d’une segmentation complète en graphèmes.
Les messages des outils externes restent dans leur langue d’origine.
Le support souris de Microsoft Edit n’est pas encore repris ; l’interface
s’en inspire pour la barre de menus, la barre d’état et les dialogues.
