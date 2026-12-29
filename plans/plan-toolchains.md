---
kind: plan
status: in-progress
created: 2026-12-29
updated: 2026-12-29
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

`console build` sur un jeu Rust, sans `cargo` ou sans la cible WebAssembly, dit quoi installer et propose l'image. `console new --language rust` prévient
dès le départ.

**Fait quand :** les deux cas sont couverts par un essai de `tests/check.mjs`.

### ○ T3 — Image Docker pour Rust

Contenu minimal estimé d'après l'installation de ce PC, environ 530 Mo décompressés : LLVM (208 Mo), `rustc_driver` (164 Mo), bibliothèque standard
WebAssembly (100 Mo), `cargo` (36 Mo), `rust-lld` (19 Mo). À essayer pour réduire :

- base la plus petite qui convient (Alpine, distroless) et construction en plusieurs étapes ;
- ni documentation, ni `clippy`, ni `rustfmt` ; bibliothèque standard de la machine (161 Mo) retirée si aucune dépendance n'en a besoin ;
- la commande `console` dans l'image, avec ses propres outils (environ 50 Mo), ou montée depuis l'ordinateur : à trancher avec l'utilisateur ;
- fichiers créés dans le dossier du jeu au nom de l'utilisateur, et non de `root` ; port de `console play` ouvert.

**Fait quand :** un jeu Rust neuf et Voxel Strike se compilent sans réseau dans l'image, avec les mêmes empreintes que hors de l'image ; taille mesurée et
notée ; commande d'une ligne dans le README ; utilisateur d'accord avec la taille.

### ○ T4 — Les autres langages

Étudiée en même temps que P11 de `plans/plan-prototypes.md` (demande de l'utilisateur, 2026-12-29), pour chaque langage essayé :

- C et C++ : `wasi-sdk`, `emsdk` ou `clang` seul ; taille, installation sous Windows, Mac et Linux, même image Docker que Rust ou une autre ;
- Lua et Python : confirmer que l'interpréteur embarqué suffit, donc qu'il n'y a rien à installer, comme pour TypeScript.

**Fait quand :** pour chaque langage gardé, les outils sont choisis par l'utilisateur, mesurés et documentés dans le README et la fiche des langages.

### ○ T5 — Installation de la console

Aujourd'hui, la console se compile depuis le dépôt, avec Rust et un compilateur C, quel que soit le langage du jeu : l'avantage de TypeScript n'existera
qu'avec des outils déjà compilés pour Windows, Mac et Linux. À faire avec la première version publique (G3).

**Fait quand :** sur un ordinateur sans Rust ni Node, un jeu TypeScript se crée, s'essaie et se publie.

## Suivi

Une ligne par étape (le résultat) ; le détail va dans `plans/journal.md`.

- 2026-12-29 — plan créé ; T1 faite : README et fiche des langages à jour dans les deux langues.

## Reprise

*Mise à jour : 2026-12-29*

- **Où on en est :** documents à jour (T1).
- **En cours, non terminé :** rien.
- **Prochaine action :** T2, puis T3 quand l'utilisateur le demandera.
- **En attente de l'utilisateur :** rien.
