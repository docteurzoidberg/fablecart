---
kind: plan
status: in-progress
created: 2026-12-29
updated: 2027-01-01
---
# Plan : Outils à installer selon le langage, et image Docker

État des étapes : ○ à faire · ● en cours · ✓ fait · ✗ abandonné

## Objectif

Qu'un utilisateur sache en une minute quoi installer pour écrire un jeu, et n'ait rien à installer s'il choisit TypeScript. Pour Rust, une image
Docker prête à l'emploi, la plus petite possible, remplace l'installation du compilateur.

## Décisions

- 2026-12-29 — TypeScript est la méthode conseillée pour écrire un jeu, et le README le dit (décision de l'utilisateur) : aucun compilateur à installer.
- 2026-12-29 — Rust demande son compilateur ; une image Docker prête à l'emploi est proposée, la plus petite possible (décision de l'utilisateur).
- 2026-12-29 — `emsdk` n'est pas nécessaire pour Rust : la cible `wasm32-unknown-unknown` et l'éditeur de liens `rust-lld` viennent avec Rust. Un kit C
  (`wasi-sdk` ou `emsdk`) ne sert qu'à C et C++.
- 2026-12-29 — La console se télécharge en archive, avec ses outils déjà compilés pour chaque système (accord de l'utilisateur). Organisation du dossier :
  T5a.
- 2026-12-29 — Les outils sont compilés et essayés par GitHub Actions pour chaque système (accord de l'utilisateur).
- 2026-12-29 — Sans Rust sur la machine, la console propose l'image Docker si Docker est présent, sinon d'installer Rust (accord de l'utilisateur). Elle
  n'installe rien d'elle-même, et ne conseille pas d'installer Docker exprès.
- 2026-12-29 — Un second dépôt, léger, pour les joueurs : skills, guide et exemples. Le dépôt actuel reste celui de la console (accord de l'utilisateur).
- 2026-12-29 — Le skill `fablecart-setup` (idée de l'utilisateur) installe la console et, au choix, d'autres langages. Les binaires se téléchargent, ou se
  compilent depuis le dépôt actuel pour qui ne veut pas exécuter un binaire venu d'ailleurs (demande de l'utilisateur).
- 2026-12-30 — **Deux archives par système** : la runtime seule, pour jouer ; la console complète, runtime comprise, pour créer des jeux (accord de l'utilisateur).
  Les deux se décompressent n'importe où, sans droits d'administrateur.
- 2026-12-30 — Le dépôt des joueurs s'appelle **`fablecart-studio`** (choix de l'utilisateur). Il vient **avant** la runtime complète (D3 de `plan-desktop-app.md`), qui affiche ses jeux.
  T5 est donc coupée : T5a, Linux ; T5b, Windows et Mac (avancée depuis, voir plus bas).
- 2026-12-30 — **Où la console s'installe** (accord de l'utilisateur) : dans le dossier de l'utilisateur, hors de `fablecart-studio` et sans droits d'administrateur. Linux : `~/.local/share/fablecart/` ;
  Windows : `%LOCALAPPDATA%\Fablecart` ; Mac : `~/Library/Application Support/Fablecart`. Dedans : `versions/N/` (toutes sont gardées), `current` qui mène à la courante, et `data/`
  (progression, états, options), qu'aucune mise à jour ni aucun retrait de version ne touche. Raccourcis et lanceurs des jeux passent par `current`.
- 2026-12-30 — **Pas de paquet NixOS** (accord de l'utilisateur ; remplace sa décision du 2026-12-29) : l'uConsole prend la même archive que les autres Linux, et `fablecart update` y marche. La runtime
  avec fenêtre demandera sans doute une liste de bibliothèques dans le projet NixOS de l'uConsole : à voir à l'étape D3 de `plan-desktop-app.md`.
- 2026-12-30 — **Une seule commande, `fablecart`, dans le `PATH`** (demande de l'utilisateur) ; le lanceur `./console` des jeux est supprimé (son accord). **Le skill demande avant** de créer
  la commande ou de modifier le `PATH` (sa demande) ; elle sert surtout aux personnes. **L'agent utilise toujours le chemin complet**
  (précision de l'utilisateur), que la commande soit dans le `PATH` ou non. Linux et Mac : un lien dans `~/.local/bin` vers `current/fablecart`.

- 2026-12-30 — **Les archives se publient dès maintenant** dans les « Releases » du dépôt public `docteurzoidberg/fablecart`, sans attendre la v0 (décision de l'utilisateur : ce sera de toute façon la source). Leur texte dit que la
  console change encore.
- 2026-12-30 — **T5b avancée** : l'installation et la mise à jour marchent sous Linux, Windows et Mac avant la création de `fablecart-studio` et le chat voleur (demande de l'utilisateur). Le téléchargement
  marche sur les trois ; compiler soi-même, seulement sous Linux (WSL compris) et Mac. Aucune signature payante pour l'instant. Essais permis sur le Windows de l'utilisateur, dans un dossier temporaire effacé ensuite.
- 2026-12-31 — **Accords de l'utilisateur** : essai GitHub sur la branche `all-systems` ; si tout passe, fusion dans `main` et version 0.1.1 ; ensuite dépôt privé `fablecart-studio` ; l'agent neuf du chat voleur installe
  Fablecart pour de vrai dans le dossier de l'utilisateur.
- 2026-12-31 — **Le skill `fablecart-setup` n'a pas de script** (après une question de l'utilisateur) : il dit où télécharger et quel fichier prendre, donne la commande qui compare l'empreinte sur chaque système, et l'agent
  choisit ses outils. Seule reste `tools/build_here.sh`, dans le dépôt de la console, pour compiler soi-même.
- 2026-12-30 — **Toutes les versions installées sont gardées** (demande de l'utilisateur), pour qu'une cartouche ancienne trouve toujours une console qui la joue. Une commande de désinstallation demande
  lesquelles supprimer. Cela s'ajoute aux règles de `PLAN.md` sans les remplacer : la dernière version doit toujours jouer les anciennes cartouches, car un ami ou le site n'ont que celle-là.

## Règles

- Aucune image envoyée sur un registre public sans l'accord de l'utilisateur.
- Les tailles se mesurent sur l'image construite, compressée et décompressée.
- L'image ne contient aucun chemin ni nom de l'ordinateur qui l'a construite, et les jeux qu'elle produit non plus.
- README et `docs/spec/languages.md` à jour dans les deux langues à chaque étape.

## Étapes

### ✓ T1 — Documents

README et fiche des langages : TypeScript conseillé, outils nécessaires pour chaque langage, image Docker annoncée comme prévue.

**Fait quand :** `tools/check_spec.py` passe et les deux langues disent la même chose.

### ✓ T2 — Message quand Rust manque

Dans la version qui suit la 0.1.1, avec P8i et P8j de `plan-prototypes.md` (accord de l'utilisateur, 2026-12-31).

`fablecart build` sur un jeu Rust, sans `cargo` ou sans la cible WebAssembly, dit quoi faire selon la machine :

- Docker présent : `fablecart build --docker` d'abord, puis l'installation de Rust. Tant que l'image n'existe pas (T3), seule l'installation est proposée ;
- ni Rust ni Docker : installer Rust (`https://rustup.rs`, puis `rustup target add wasm32-unknown-unknown`) ;
- Rust présent, cible absente : la seule commande `rustup target add`.

`fablecart new --language rust` prévient dès le départ, et rappelle que TypeScript ne demande rien à installer. Le guide de l'agent lui dit de demander à
l'utilisateur avant d'installer quoi que ce soit.

**Fait quand :** chaque cas est couvert par un essai de `tests/check.mjs`, et le guide de l'agent est à jour.

### ○ T3 — Image Docker pour Rust

Après la v0 (accord de l'utilisateur, 2026-12-31) : TypeScript ne demande rien à installer.

Contenu minimal estimé d'après l'installation de ce PC, environ 530 Mo décompressés : LLVM (208 Mo), `rustc_driver` (164 Mo), bibliothèque standard
WebAssembly (100 Mo), `cargo` (36 Mo), `rust-lld` (19 Mo). À essayer pour réduire :

- base la plus petite qui convient (Alpine, distroless) et construction en plusieurs étapes ;
- ni documentation, ni `clippy`, ni `rustfmt` ; bibliothèque standard de la machine (161 Mo) retirée si aucune dépendance n'en a besoin ;
- la commande `fablecart` dans l'image, avec ses propres outils (environ 50 Mo), ou montée depuis l'ordinateur : à trancher avec l'utilisateur ;
- `fablecart build --docker` lance l'image elle-même, sans commande Docker à apprendre, et retient ce choix pour les fois suivantes ;
- fichiers créés dans le dossier du jeu au nom de l'utilisateur, et non de `root` ; port de `fablecart play` ouvert.

**Fait quand :** un jeu Rust neuf et Voxel Strike se compilent sans réseau dans l'image, avec les mêmes empreintes que hors de l'image ; taille mesurée et
notée ; commande d'une ligne dans le README ; utilisateur d'accord avec la taille.

### ○ T4 — Les autres langages

Étudiée en même temps que P11 de `plans/plan-prototypes.md` (demande de l'utilisateur, 2026-12-29), pour chaque langage essayé :

- C et C++ : `wasi-sdk`, `emsdk` ou `clang` seul ; taille, installation sous Windows, Mac et Linux, même image Docker que Rust ou une autre ;
- Lua et Python : confirmer que l'interpréteur embarqué suffit, donc qu'il n'y a rien à installer, comme pour TypeScript.

**Fait quand :** pour chaque langage gardé, les outils sont choisis par l'utilisateur, mesurés et documentés dans le README et la fiche des langages.

### ✓ T5a — Archive de la console pour Linux

La part de T5b dont T6 a besoin : l'archive de la console complète, déjà compilée, pour Linux x86-64 et ARM 64 bits. La runtime s'y ajoutera après D3. Les choix de T5b valent ici :
`fablecart` cherche ses outils à côté d'elle, aucun chemin personnel dans les fichiers, taille mesurée.

**Fait quand :** sur un Linux sans Rust ni Node, un jeu TypeScript se crée, s'essaie et s'assemble avec la seule archive ; de même sur l'uConsole.

### ✓ T5b — Archives pour tous les systèmes

Avancée le 2026-12-30, avant la création de `fablecart-studio` : installer et mettre à jour sous Linux, Windows et Mac.

- Archives de la console complète, compilées sous Linux avec `cargo-zigbuild` : Linux, Windows et Mac (à partir de macOS 13), deux processeurs chacun. Six depuis la 0.2.0, qui ajoute Windows ARM ; la fenêtre du Mac se compile sur un Mac.
  La runtime, seule ou dans ces archives, vient avec D3 et D5 de `plan-desktop-app.md`.
- Installation dans `%LOCALAPPDATA%\Fablecart` sous Windows (`current` est une jonction, commande par le `PATH` du compte) et `~/Library/Application Support/Fablecart` sous Mac.
- Pas de signature payante : les documents disent que Windows et Mac peuvent prévenir que l'auteur est inconnu.
- `tools/trial.py` remplace les trois essais en shell et tourne sur les trois systèmes. Le `PATH` de Windows et tout ce qui touche au Mac ne s'essaient que chez GitHub.

**Fait quand :** sur un ordinateur sans Rust ni Node, un jeu TypeScript se crée, s'essaie et se publie.

### ✓ T5c — Une seule commande, `fablecart`

Après T5a et avant T6, pour que `fablecart-studio` parte avec le bon nom. Le programme `console` devient `fablecart` ; `new` n'écrit plus de lanceur ; guide de l'agent, messages, page de jeu, SDK, tests
des jeux, fiches, README, guide et archive suivent. Environ 75 lignes dans une trentaine de fichiers.

Le guide de l'agent (`AGENTS.md`) donne le chemin complet, écrit sans le nom de l'utilisateur (`~/.local/share/fablecart/current/fablecart`, et son équivalent sous Windows et Mac) : le dossier d'un jeu
se partage donc tel quel. Tant que la console n'est pas installée à cet endroit (T6), dire à l'agent où elle est : à régler dans cette étape. Les documents pour les personnes écrivent `fablecart`.

**Fait quand :** plus aucun `./console` hors du journal, un dossier de jeu ne contient aucun chemin de l'ordinateur, `tools/check.sh` passe et l'archive refaite passe `tools/archive_trial.sh`.

### ✓ T6a — Version et description dans la cartouche

- **Description** (accord de l'utilisateur, 2026-12-30) : `description` dans `cart.txt`, une phrase courte et facultative, gardée dans la cartouche publiée ; pour le site, les liens partagés et les menus.
- **Version** : `fablecart build` note dans la cartouche la version qui l'a faite. Quand la console ne peut pas la jouer, son message dit les deux versions.
- **Fiche d'une version plus récente** (défaut trouvé le 2026-12-30) : une seule ligne inconnue de `cart.txt` faisait oublier à la console toute la fiche (joueurs, souris, cadence). La console ignore maintenant
  seulement cette ligne ; `fablecart build` la refuse toujours, avec son numéro.

**Fait quand :** les essais couvrent une cartouche d'une autre version, et la description de nos dix jeux et démos vient de leur `cart.txt`, sur le site aussi.

### ✓ T6b — Installer, mettre à jour, retirer

- **`fablecart setup`**, lancé depuis l'archive décompressée : se copie dans `versions/N/`, fait pointer `current`, vérifie, et propose la commande. Rien n'est modifié hors de son dossier sans accord.
- **Commande `fablecart`** (Décisions) : le skill demande, montre ce qui sera modifié, puis vérifie que la commande répond. Si `~/.local/bin` n'est pas dans le `PATH`, `fablecart setup` propose d'ajouter la ligne à la configuration du shell, ou la donne à copier.
  Il sait aussi la retirer.
  - Windows (T5b) : `%LOCALAPPDATA%\Fablecart\current` ajouté au `PATH` de l'utilisateur (registre, pas `setx`, qui coupe les longs `PATH`) ; `current` est une jonction. Seul `fablecart.exe` est à la racine de l'archive : rien d'autre n'entre dans le `PATH`.
- **`fablecart update`** (règles du 2026-12-30, `PLAN.md`) : installe la nouvelle version à côté de l'ancienne, renouvelle le `sdk/` des jeux de `games/`, rejoue leurs tests et dit ce qui a
  changé ; une commande revient à la version d'avant. Jamais automatique.
- **`fablecart uninstall`** (demande de l'utilisateur) : montre les versions avec leur date et leur taille (environ 50 Mo chacune), et demande lesquelles supprimer. La version en service ne part qu'en
  dernier, ou en en choisissant une autre. Tout retirer enlève aussi la commande et les raccourcis ; `data/` (progression, états) n'est effacé que sur une question à part.
- **Choisir la version pour une cartouche** (accord de l'utilisateur, 2026-12-30) : la cartouche note la version qui l'a faite ; la dernière console la joue d'abord, et si elle ne peut pas, propose une version
  installée plus ancienne. Jamais sans le demander : une ancienne version peut avoir des failles corrigées depuis, ce qui compte pour une cartouche reçue.

**Fait quand :** dans un conteneur Linux vide et sur l'uConsole, une version s'installe, une seconde la remplace, on revient à la première, une cartouche trouve la version qui la joue, et tout se retire sans toucher à
`data/`.

### ● T6 — Dépôt des joueurs et skill `fablecart-setup`

Après T6b ; avant D3 de `plan-desktop-app.md`. Le dépôt `fablecart-studio` est public depuis le 2027-01-01 (accord de l'utilisateur) ; il dit que la console change
encore, et qu'un jeu peut ne plus marcher après une mise à jour.

- **Dépôt des joueurs** : `AGENTS.md`, `CLAUDE.md`, skills pour joueurs, exemples, dossier `games/` vide. Rempli par un script depuis le dépôt
  actuel, jamais modifié à la main. Raison : dans le dépôt actuel, un agent lirait nos règles de développement.
- **Plusieurs jeux**, un dossier chacun dans `games/`, avec une seule console pour tous. Aucun dépôt git par jeu n'est demandé ni créé d'office : seulement si
  l'utilisateur le souhaite (sa décision, 2026-12-29). Proposé : `games/` n'est pas ignoré par git, pour qu'il puisse enregistrer tous ses jeux
  ensemble dans sa copie du dépôt ; nous n'y mettons jamais rien, donc `git pull` n'y crée pas de conflit.
- **Binaires** dans les « Releases » de GitHub, jamais dans l'historique de git.
- **`fablecart setup`** fait le travail (regarder la machine, installer, vérifier), sans agent si on veut. **Le skill** pose les questions et l'appelle. Avant
  que la console soit là, le skill ne fait que la télécharger ou la compiler.
- **Télécharger** : archive de la machine, empreinte vérifiée, preuve d'origine de GitHub (« attestation ») contrôlable en une commande.
- **Compiler soi-même** : le skill clone le dépôt actuel à la version voulue, hors du dossier des jeux, et lance `tools/build_here.sh` (Linux, WSL compris, et Mac). Demande Rust et
  `wasi-sdk` (560 Mo). `tsc` vient tout compilé de `npm` : le dire ; le compiler demanderait Go.
- **Langages en plus** : Rust (T2, T3), puis ceux de T4, un par entrée dans `fablecart setup`. Rien n'est installé sans accord.
- **Raccourcis** (demande de l'utilisateur, 2026-12-30) : à la fin, le skill propose d'en créer un, selon le système, avec l'icône de `assets/icon`. Jamais sans accord, jamais en
  administrateur, et `fablecart setup` sait aussi les retirer. Le raccourci ouvre la runtime sur son menu : la question n'est donc posée qu'une fois la runtime disponible (Linux après D3,
  Windows après D5 de `plan-desktop-app.md`), et le skill, relancé, la pose à qui a installé avant.
  - Linux : un fichier `.desktop` et les icônes dans `~/.local/share` ; menus des bureaux et rofi, donc l'uConsole.
  - Windows : menu Démarrer de l'utilisateur, et bureau s'il le veut. Console installée dans WSL : le raccourci ouvre la runtime Windows.
  - Mac : une petite application dans `~/Applications`, quand la runtime y marche.
- Relancé, le skill ajoute un langage, met à jour ou cherche une panne.
- À vérifier sur un vrai Mac : un téléchargement en ligne de commande échappe-t-il au blocage d'Apple ?

**Fait quand :** sur un ordinateur neuf, un agent ouvert dans le dépôt des joueurs installe la console par chacun des deux chemins, compile et lance un jeu, puis passe à une version plus récente et revient ;
l'utilisateur a accepté sa publication.

### ○ T7 — Coder des jeux sur l'uConsole (NixOS)

Demande de l'utilisateur, 2026-12-29 : en Rust **et** en TypeScript, dans le **dépôt des joueurs** (T6). Après le benchmark et l'essai avec fenêtre.

**Rien de propre à NixOS dans ce dépôt** (sa décision, 2026-12-29), et **pas de paquet** (2026-12-30, voir Décisions) : la console vient de l'archive, qui marche telle quelle sur l'uConsole (T5a).
TypeScript n'y demande rien de plus. Rust demande son compilateur, installé par le projet NixOS de l'uConsole. À faire ici, utile à tout Linux :

- ✓ un seul `Cargo.lock`, celui de `software/` ; aucune connexion pendant la compilation en dehors des dépendances de Cargo ;
- version minimale de Rust déclarée (`rust-version`) : 1.99.1, celle de la console, compilait nos trois programmes d'alors et Voxel Strike (essai de l'autre session sur PC, commit
  acd5994, 2026-12-29 ; compilé seulement) ;
- un jeu de `games/` ne compile pas seul dans un clone neuf : `games/build.sh` y remet `sdk/`. Le dire dans la documentation ;
- liste des bibliothèques système de la runtime avec fenêtre, et dossier de chaque programme à compiler.

**Fait quand :** sur l'uConsole, Voxel Strike et un jeu TypeScript se compilent et leurs tests passent, avec les mêmes empreintes que sur le PC.

## Suivi

Une ligne par étape (le résultat) ; le détail va dans `plans/journal.md`.

- 2026-12-29 — plan créé ; T1 faite : README et fiche des langages à jour dans les deux langues.
- 2026-12-29 — T5 précisée : une archive par système, outils à compiler, tailles mesurées sous Linux.
- 2026-12-29 — T2 et T3 précisées : Docker si présent, sinon installer Rust ; option `--docker`.
- 2026-12-29 — T6 ajoutée : dépôt des joueurs, skill fablecart-setup, binaires à télécharger ou à compiler soi-même.
- 2026-12-30 — deux archives par système : la runtime seule pour jouer, la console complète pour créer
- 2026-12-30 — dépôt des joueurs nommé fablecart-studio et avancé avant la runtime ; T5 coupée en T5a (Linux) et T5b (Windows, Mac)
- 2026-12-30 — T6 : le skill d'installation propose un raccourci selon le système, une fois la runtime disponible
- 2026-12-30 — T6 : fablecart update, avec retour en arrière (règles de mise à jour dans PLAN.md)
- 2026-12-30 — Décidé : installation dans le dossier de l'utilisateur (versions, current, data), et pas de paquet NixOS.
- 2026-12-30 — Décidé : une seule commande, fablecart, dans le PATH ; lanceur ./console supprimé (étape T5c).
- 2026-12-30 — Décidé : toutes les versions sont gardées ; fablecart uninstall demande lesquelles supprimer.
- 2026-12-30 — T5a faite : archives Linux PC (19,7 Mo) et ARM (17,8 Mo), essayées sans réseau ni Rust ni Node, et sur l'uConsole.
- 2026-12-30 — T5c faite : une seule commande, fablecart ; un jeu ne contient plus de lanceur ; 492 essais réussis, archives refaites.
- 2026-12-30 — T6 coupée en trois : T6a (version et description dans la cartouche), T6b (installer, mettre à jour, retirer), T6 (dépôt et skill).
- 2026-12-30 — T6b : archives publiées dès maintenant dans les Releases du dépôt public (décision de l'utilisateur).
- 2026-12-30 — T6a faite : la cartouche note sa version et sa description ; une ligne inconnue de cart.txt ne fait plus oublier toute la fiche.
- 2026-12-30 — T6b faite : Fablecart 0.1.0 publiée pour Linux x86-64 et ARM ; installation essayée sur PC, chez GitHub et sur l'uConsole.
- 2026-12-30 — T6 : contenu de fablecart-studio prêt et essayé sur PC, par téléchargement et par compilation ; dépôt GitHub pas encore créé.
- 2026-12-30 — T5b avancée avant fablecart-studio : installation sous Linux, Windows et Mac (demande de l'utilisateur).
- 2026-12-31 — T5b : essai complet réussi sous Linux et sur le Windows de l'utilisateur ; archives Mac compilées, à essayer chez GitHub.
- 2026-12-31 — T5b : 0.1.1 essayée par GitHub sur six machines (Linux, Windows et Mac, x86-64 et ARM), 0 échec ; publication lancée.
- 2026-12-31 — T2 placée dans la version après la 0.1.1, T3 après la v0 (accord de l'utilisateur).
- 2026-12-31 — T5b faite : Fablecart 0.1.1 publiée pour Linux, Windows et Mac, téléchargée, vérifiée et installée.
- 2026-12-31 — T6 : dépôt privé fablecart-studio créé, un commit pour la 0.1.1 ; reste l'essai par un agent neuf (chat voleur).
- 2026-12-31 — T2 faite : new et build disent quoi installer quand Rust ou sa cible manque ; trois cas essayés.
- 2026-12-31 — T6 : un agent neuf a installé la console depuis fablecart-studio et écrit le chat voleur sans blocage.
- 2027-01-01 — fablecart-studio rendu public (accord de l'utilisateur) ; cloné sans compte, aucune donnée personnelle dans son historique.
- 2027-01-01 — Relecture avant la 0.3.0 : plan à jour ; restent T3, T4, T7 et les raccourcis de T6.

## Reprise

*Mise à jour : 2026-12-31*

- **Où on en est :** T1, T2, T5a à T5c, T6a et T6b faites. Fablecart 0.2.0 publiée, six archives. T6 : `fablecart-studio` public depuis le 2027-01-01, essayé par un agent neuf.
- **En cours, non terminé :** rien.
- **Prochaine action :** T3 et T4, possibles depuis la v0 ; raccourcis de T6, la fenêtre existe maintenant. `fablecart-studio` est à la 0.2.0.
- **En attente de l'utilisateur :** rien.
