---
kind: plan
status: in-progress
created: 2026-12-29
updated: 2026-12-30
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
- 2026-12-29 — La console se télécharge en archive, avec ses outils déjà compilés pour chaque système (accord de l'utilisateur). Organisation du dossier à
  décider à l'étape T5a.
- 2026-12-29 — Les outils sont compilés et essayés par GitHub Actions pour chaque système (accord de l'utilisateur).
- 2026-12-29 — Sans Rust sur la machine, la console propose l'image Docker si Docker est présent, sinon d'installer Rust (accord de l'utilisateur). Elle
  n'installe rien d'elle-même, et ne conseille pas d'installer Docker exprès.
- 2026-12-29 — Un second dépôt, léger, pour les joueurs : skills, guide et exemples. Le dépôt actuel reste celui de la console (accord de l'utilisateur).
- 2026-12-29 — Le skill `fablecart-setup` (idée de l'utilisateur) installe la console et, au choix, d'autres langages. Les binaires se téléchargent, ou se
  compilent depuis le dépôt actuel pour qui ne veut pas exécuter un binaire venu d'ailleurs (demande de l'utilisateur).
- 2026-12-30 — **Deux archives par système** : la runtime seule, pour jouer ; la console complète, runtime comprise, pour créer des jeux (accord de l'utilisateur).
  Les deux se décompressent n'importe où, sans droits d'administrateur.
- 2026-12-30 — Le dépôt des joueurs s'appelle **`fablecart-studio`** (choix de l'utilisateur). Il vient **avant** la runtime complète (D3 de `plan-desktop-app.md`), qui affiche ses jeux.
  T5 est donc coupée : T5a, Linux seulement, maintenant ; T5b, Windows et Mac, avec la première version publique.

## Règles

- Aucune image envoyée sur un registre public sans l'accord de l'utilisateur.
- Les tailles se mesurent sur l'image construite, compressée et décompressée.
- L'image ne contient aucun chemin ni nom de l'ordinateur qui l'a construite, et les jeux qu'elle produit non plus.
- README et `docs/spec/languages.md` à jour dans les deux langues à chaque étape.

## Étapes

### ✓ T1 — Documents

README et fiche des langages : TypeScript conseillé, outils nécessaires pour chaque langage, image Docker annoncée comme prévue.

**Fait quand :** `tools/check_spec.py` passe et les deux langues disent la même chose.

### ○ T2 — Message quand Rust manque

`console build` sur un jeu Rust, sans `cargo` ou sans la cible WebAssembly, dit quoi faire selon la machine :

- Docker présent : `console build --docker` d'abord, puis l'installation de Rust. Tant que l'image n'existe pas (T3), seule l'installation est proposée ;
- ni Rust ni Docker : installer Rust (`https://rustup.rs`, puis `rustup target add wasm32-unknown-unknown`) ;
- Rust présent, cible absente : la seule commande `rustup target add`.

`console new --language rust` prévient dès le départ, et rappelle que TypeScript ne demande rien à installer. Le guide de l'agent lui dit de demander à
l'utilisateur avant d'installer quoi que ce soit.

**Fait quand :** chaque cas est couvert par un essai de `tests/check.mjs`, et le guide de l'agent est à jour.

### ○ T3 — Image Docker pour Rust

Contenu minimal estimé d'après l'installation de ce PC, environ 530 Mo décompressés : LLVM (208 Mo), `rustc_driver` (164 Mo), bibliothèque standard
WebAssembly (100 Mo), `cargo` (36 Mo), `rust-lld` (19 Mo). À essayer pour réduire :

- base la plus petite qui convient (Alpine, distroless) et construction en plusieurs étapes ;
- ni documentation, ni `clippy`, ni `rustfmt` ; bibliothèque standard de la machine (161 Mo) retirée si aucune dépendance n'en a besoin ;
- la commande `console` dans l'image, avec ses propres outils (environ 50 Mo), ou montée depuis l'ordinateur : à trancher avec l'utilisateur ;
- `console build --docker` lance l'image elle-même, sans commande Docker à apprendre, et retient ce choix pour les fois suivantes ;
- fichiers créés dans le dossier du jeu au nom de l'utilisateur, et non de `root` ; port de `console play` ouvert.

**Fait quand :** un jeu Rust neuf et Voxel Strike se compilent sans réseau dans l'image, avec les mêmes empreintes que hors de l'image ; taille mesurée et
notée ; commande d'une ligne dans le README ; utilisateur d'accord avec la taille.

### ○ T4 — Les autres langages

Étudiée en même temps que P11 de `plans/plan-prototypes.md` (demande de l'utilisateur, 2026-12-29), pour chaque langage essayé :

- C et C++ : `wasi-sdk`, `emsdk` ou `clang` seul ; taille, installation sous Windows, Mac et Linux, même image Docker que Rust ou une autre ;
- Lua et Python : confirmer que l'interpréteur embarqué suffit, donc qu'il n'y a rien à installer, comme pour TypeScript.

**Fait quand :** pour chaque langage gardé, les outils sont choisis par l'utilisateur, mesurés et documentés dans le README et la fiche des langages.

### ○ T5a — Archive de la console pour Linux

La part de T5b dont T6 a besoin : l'archive de la console complète, déjà compilée, pour Linux x86-64 et ARM 64 bits. La runtime s'y ajoutera après D3. Les choix de T5b valent ici :
`console` cherche ses outils à côté d'elle, aucun chemin personnel dans les fichiers, taille mesurée.

**Fait quand :** sur un Linux sans Rust ni Node, un jeu TypeScript se crée, s'essaie et s'assemble avec la seule archive ; de même sur l'uConsole.

### ○ T5b — Archives pour tous les systèmes

Aujourd'hui, la console se compile depuis le dépôt, avec Rust et un compilateur C, quel que soit le langage du jeu : l'avantage de TypeScript n'existera
qu'avec des outils déjà compilés pour Windows, Mac et Linux. À faire avec la première version publique (G3).

- Deux archives par système (`.zip` ou `.tar.gz`), à décompresser n'importe où : la runtime seule et la console complète. Leur organisation se décide au moment venu.
- À trancher : les « Releases » de quel dépôt. Proposé : `docteurzoidberg/fablecart`, où est le code.
- À compiler pour chaque système : `console`, `cart`, `headless`. `tsc` est repris de la version native de TypeScript, à vérifier pour chaque système.
  Systèmes : Windows, Mac, Linux, et Linux ARM 64 bits pour l'uConsole.
- Où compiler (étudié le 2026-12-29, pas essayé) : GitHub Actions, gratuit pour un dépôt public avec ses machines standard, dont Mac ARM et Intel ;
  les essais y tournent aussi sur le vrai système. En secours, Mac depuis Linux avec `cargo-zigbuild` : nos outils n'ont pas de bibliothèque Apple à lier (déduit des
  dépendances). `tsc` existe déjà pour chaque système dans les paquets `@typescript/typescript-*`, version 7.1.2.
- Mac bloque un programme téléchargé qui n'est pas signé et validé par Apple : compte développeur payant, à trancher avec l'utilisateur.
- Communs à tous : moteur TypeScript, librairie `voxel`, page de jeu, modèles de projet.
- Taille mesurée sous Linux, sans la page de jeu ni les modèles : 46 Mo, 15 Mo compressés (`zstd`), 18 Mo (`gzip`). `tsc` en fait 27.
- À changer : `console` cherche aujourd'hui ses outils dans le dossier où elle a été compilée ; elle devra les chercher à côté d'elle.

**Fait quand :** sur un ordinateur sans Rust ni Node, un jeu TypeScript se crée, s'essaie et se publie.

### ○ T6 — Dépôt des joueurs et skill `fablecart-setup`

Après T5a, dont elle utilise les archives, et avant D3 de `plan-desktop-app.md`. Le dépôt `fablecart-studio` reste privé tant que l'utilisateur ne l'ouvre pas ; il dit que la console change
encore, et qu'un jeu peut ne plus marcher après une mise à jour.

- **Dépôt des joueurs** : `AGENTS.md`, `CLAUDE.md`, skills pour joueurs, exemples, dossier `games/` vide. Rempli par un script depuis le dépôt
  actuel, jamais modifié à la main. Raison : dans le dépôt actuel, un agent lirait nos règles de développement.
- **Plusieurs jeux**, un dossier chacun dans `games/`, avec une seule console pour tous. Aucun dépôt git par jeu n'est demandé ni créé d'office : seulement si
  l'utilisateur le souhaite (sa décision, 2026-12-29). Proposé : `games/` n'est pas ignoré par git, pour qu'il puisse enregistrer tous ses jeux
  ensemble dans sa copie du dépôt ; nous n'y mettons jamais rien, donc `git pull` n'y crée pas de conflit.
- **Binaires** dans les « Releases » de GitHub, jamais dans l'historique de git.
- **`console setup`** fait le travail (regarder la machine, installer, vérifier), sans agent si on veut. **Le skill** pose les questions et l'appelle. Avant
  que la console soit là, le skill ne fait que la télécharger ou la compiler.
- **Télécharger** : archive de la machine, empreinte vérifiée, preuve d'origine de GitHub (« attestation ») contrôlable en une commande.
- **Compiler soi-même** : le skill clone le dépôt actuel à la version voulue, hors du dossier des jeux, et lance une seule commande, à écrire. Demande Rust et
  `wasi-sdk` (560 Mo) ; les scripts ne prennent aujourd'hui que Linux x86-64. `tsc` vient tout compilé de `npm` : le dire ; le compiler demanderait Go.
- **Langages en plus** : Rust (T2, T3), puis ceux de T4, un par entrée dans `console setup`. Rien n'est installé sans accord.
- **Raccourcis** (demande de l'utilisateur, 2026-12-30) : à la fin, le skill propose d'en créer un, selon le système, avec l'icône de `assets/icon`. Jamais sans accord, jamais en
  administrateur, et `console setup` sait aussi les retirer. Le raccourci ouvre la runtime sur son menu : la question n'est donc posée qu'une fois la runtime disponible (Linux après D3,
  Windows après D5 de `plan-desktop-app.md`), et le skill, relancé, la pose à qui a installé avant.
  - Linux : un fichier `.desktop` et les icônes dans `~/.local/share` ; menus des bureaux et rofi, donc l'uConsole.
  - Windows : menu Démarrer de l'utilisateur, et bureau s'il le veut. Console installée dans WSL : le raccourci ouvre la runtime Windows.
  - Mac : une petite application dans `~/Applications`, avec T5b.
- **`console update`** (règles du 2026-12-30, `PLAN.md`) : installe la nouvelle version à côté de l'ancienne, renouvelle le `sdk/` des jeux de `games/`, rejoue leurs tests et dit ce qui a
  changé ; une commande revient à la version d'avant. Jamais automatique.
- Relancé, le skill ajoute un langage, met à jour ou cherche une panne.
- À vérifier sur un vrai Mac : un téléchargement en ligne de commande échappe-t-il au blocage d'Apple ?

**Fait quand :** sur un ordinateur neuf, un agent ouvert dans le dépôt des joueurs installe la console par chacun des deux chemins, compile et lance un jeu, puis passe à une version plus récente et revient ;
l'utilisateur a accepté sa publication.

### ○ T7 — Coder des jeux sur l'uConsole (NixOS)

Demande de l'utilisateur, 2026-12-29 : en Rust **et** en TypeScript, dans le **dépôt des joueurs** (T6). Après le benchmark et l'essai avec fenêtre.

**Rien de propre à NixOS dans ce dépôt** (sa décision, 2026-12-29, transmise par la session du projet NixOS de l'uConsole) : paquets, environnement de développement
et entrée de menu sont faits là-bas, à partir d'un commit d'ici. À faire ici, utile à tout Linux :

- `console` trouve `cart`, `headless`, `runtime.wasm`, le SDK et `tsc` par le `PATH` ou des variables d'environnement ; par défaut, dans le dépôt (même changement que T5) ;
- un `Cargo.lock` par programme, et aucune connexion pendant la compilation en dehors des dépendances de Cargo ;
- version minimale de Rust déclarée (`rust-version`) : 1.99.1, celle de la console, compile nos trois programmes et Voxel Strike (essai de l'autre session sur PC, commit
  acd5994, 2026-12-29 ; compilé seulement) ;
- `tsc` : NixOS fournit 7.0.2 pour ARM, nous utilisons 7.1.2 ; essayer 7.0.2 sur nos jeux TypeScript ;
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
- 2026-12-30 — T6 : console update, avec retour en arrière (règles de mise à jour dans PLAN.md)

## Reprise

*Mise à jour : 2026-12-30*

- **Où on en est :** documents à jour (T1). T5 coupée en T5a et T5b, T6 avancée avant D3 de `plan-desktop-app.md`.
- **En cours, non terminé :** rien.
- **Prochaine action :** T5a puis T6, après les maquettes des menus (D2 de `plan-desktop-app.md`). T2 et T3 quand l'utilisateur le demandera.
- **En attente de l'utilisateur :** plus tard, ouverture de `fablecart-studio` au public et signature pour Mac.
