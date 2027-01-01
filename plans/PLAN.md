---
kind: plan
status: in-progress
created: 2026-12-28
updated: 2027-01-02
---
# Plan : Fantasy Console

État des étapes : ○ à faire · ● en cours · ✓ fait · ✗ abandonné

## Objectif

Fantasy console orientée agents : un joueur décrit son jeu à un LLM, qui l'écrit, le teste et le corrige. Web d'abord, testable en local, jeux en WebAssembly écrits dans plusieurs langages (TypeScript et Rust en premier).

## Décisions

- 2026-12-28 — Parties du projet choisies à la création : Logiciel (appli, web, outils, serveur).
- 2026-12-28 — Une fiche de référence par partie importante de la console, dans `docs/spec/`, tenue à jour avec le code.
- 2026-12-28 — Skills du projet dans `.claude/skills/`, créés et complétés au fil du travail.
- 2026-12-28 — La console s'appelle **Fablecart**. Le module `console_v0` garde son nom ; la commande `console` devient `fablecart` (2026-12-30, étape T5c de
  `plan-toolchains.md`).
- 2026-12-28 — Langues : `README.md`, `software/README.md`, `studio/README.md` et `docs/spec/` en anglais avec un jumeau français `.fr.md` ;
  `CLAUDE.md`, skills et outils en anglais seulement ; `plans/` reste en français.
- 2026-12-30 — **Mises à jour du socle** (accord de l'utilisateur) :
  - à la première version publique, `console_v0` est **figé**, par version (précision du 2027-01-01) : un jeu garde pour toujours les images, les sons, les coûts et les limites de la console qui l'a fait. Une nouvelle série peut
    ajouter, et rarement corriger ou agrandir pour les jeux faits avec elle. Détail : `docs/spec/contract.md` et `history/plan-contract-freeze.md` ;
  - ce qui casserait un jeu va dans `console_v1` ; la console garde les deux ;
  - une collection d'anciennes cartouches est rejouée avant chaque version : une image ou un son différent bloque la sortie ;
  - un jeu trop récent pour la console reçoit un message clair, « mets ta console à jour » ;
  - mise à jour par `fablecart update` ou par le skill, jamais automatique ; **toutes les versions installées sont gardées** (demande de l'utilisateur), et une commande de désinstallation demande
    lesquelles supprimer ;
  - les sources d'un jeu ne sont pas touchées : son `sdk/` est renouvelé, ses tests rejoués, et l'utilisateur voit ce qui a changé ;
  - avant ce gel, tout peut changer. Un état dont le format a changé est refusé, dit comme tel par le menu, et jamais effacé.
- 2026-12-31 — **Numéros de version** (accord de l'utilisateur) : une version 0.1.x n'ajoute rien que les jeux puissent utiliser, ni fonction de `console_v0` ni format de cartouche ; dès qu'on en ajoute, ou qu'on corrige quelque chose qu'un jeu peut voir, c'est le numéro du milieu. Une ligne de `cart.txt` que les
  anciennes consoles ignorent en jouant, comme `category`, peut aller dans une 0.1.x. Le site et
  les anciennes consoles savent ainsi, au seul numéro, si un jeu plus récent peut marcher.
- 2026-12-31 — **Adresse du site** (décision de l'utilisateur) : `https://fablecart.tppt.eu`, écrite dans la console dès la 0.1.2. Un paramètre facultatif garde le choix d'une autre adresse, pour le site d'essai ou pour qui héberge
  le sien : `login --site ADRESSE`. La liste ONLINE a le même choix.
- 2026-12-31 — **Deux comptes sur le site** (décision de l'utilisateur) : les démos, et les jeux faits pour le socle, sont publiés sous un compte au nom du site, jamais sous le sien, pour les distinguer de
  ses propres jeux. Le premier compte qui publie un `id` le garde pour toujours : contrôler le compte avant chaque premier envoi. Les deux clés sont dans deux dossiers personnels séparés (`HOME`), chacune tapée par l'utilisateur.
- 2027-01-01 — **Publications à l'ouverture du site** (choix de l'utilisateur), sous le compte `fablecart` : les quatre jeux de `games/` (Cat Burglar, Lantern Keep, Small Time, Voxel Strike) et les sept démos de `demos/`.
  Faites avec la 0.2.0, donc après sa mise en place sur le site. Benchmark seul est parti avant, en 0.1.2, pour essayer une vraie mise à jour : premier jeu publié, à
  `https://fablecart.tppt.eu/u/fablecart/benchmark`. L'adresse de chaque jeu lui est montrée avant l'envoi. Auteur des quatre jeux : « Claude » ; des démos : « Fablecart ».
- 2027-01-01 — **La page des démos sur GitHub Pages va être retirée** (décision de l'utilisateur, avancée : elle devait attendre l'ouverture du site). Le guide envoie dès maintenant aux jeux du site, et l'adresse du
  site peut se montrer. Fait le même jour : elle redirige vers les jeux du site.
- 2026-12-31 — **Usage des skills** (accord de l'utilisateur) : un tableau de `CLAUDE.md` dit lequel charger avant de toucher à quelle partie. Si l'oubli continue, on ajoutera un hook de Claude Code : rappel avant
  une modification, et commit arrêté quand le skill d'un fichier modifié n'a pas été chargé.
- 2026-12-31 — Jeux en plusieurs langues : étude `study-game-languages.md` tranchée, dans la 0.2.0 (`languages=` et `language()`).
- 2026-12-31 — Description d'un jeu dans plusieurs langues : `description.fr=`, `description.en=`…, aucune par défaut ; à défaut de la sienne, le lecteur voit la première écrite, celle de l'auteur. L'agent
  du joueur déduit sa langue de la conversation, ou la demande s'il hésite, et la garde dans `games/PLAYER.md`.

## Règles

- Ce plan est le chapeau : une étape par grande phase, détaillée dans son propre plan. Ses étapes sont préfixées `G`
  pour ne pas se confondre avec celles des plans détaillés (`P1`, `P2`…).
- Les règles de travail sont dans `CLAUDE.md` et dans chaque plan détaillé.

## Étapes

### ✓ G1 — Cadrage

Étude `plans/study-console-architecture.md`.

**Fait quand :** objectif, contraintes et premières décisions sont validés par l'utilisateur.

### ✓ G2 — Prototypes et spécification v0

Plan `plans/plan-prototypes.md`.

**Fait quand :** l'utilisateur a validé la spécification v0.

### ○ G3 — Première version publique

Plan `plans/plan-first-release.md` : ce qui doit être prêt, et dans quel ordre.

Site web complet : dans son propre projet, privé, depuis le 2026-12-30 (début de l'étude : `history/study-website.md`). Il avance à son rythme, sans attendre la v0 (précision de l'utilisateur, 2026-12-30) ; il suit la spécification v0 pour le format des cartouches.

Documentation : `plan-documentation.md`. Ses pages s'écrivent au fur et à mesure (décision de l'utilisateur, 2026-12-30).

Démarrage de la console : animation CHECK choisie ; écrite dans le cœur à l'étape D3 de `plan-desktop-app.md`, et montrée aussi par la page pendant le chargement.

Nom d'auteur et `id` protégés (demande de l'utilisateur, 2026-12-29) : réglé par les comptes du site, qui relie un jeu au compte qui l'a publié. La piste d'une signature des cartouches est abandonnée.

**Fait quand :** les critères de son plan sont remplis et l'utilisateur accepte la publication.

## Suivi

Une ligne par étape (le résultat) ; le détail va dans `plans/journal.md`.

- 2026-12-28 — plan créé.
- 2026-12-28 — G1 faite : cadrage validé, étude terminée
- 2026-12-29 — `plans/plan-toolchains.md` créé : outils nécessaires selon le langage, image Docker pour Rust (demande de l'utilisateur).
- 2026-12-29 — `plans/plan-desktop-app.md` créé : application Linux, Windows et Mac, plein écran et visualisateur (demande de l'utilisateur).
- 2026-12-29 — G3 : à étudier, un auteur ne doit pas pouvoir prendre le nom d'un autre sur le futur site.
- 2026-12-29 — `plans/history/study-virtual-speed.md` créée : même charge permise sur toutes les machines, uConsole comme minimum (demande de l'utilisateur).
- 2026-12-29 — `plans/history/plan-virtual-speed.md` créé : V1 et V2 avant la validation de P9, réglage sur l'uConsole avec P10a.
- 2026-12-30 — G3 : documentation à prévoir dans un plan dédié (demande de l'utilisateur), questions de cadrage posées
- 2026-12-30 — `plans/plan-documentation.md` créé : pages pour les créateurs, avec ou sans agent, et leur contrôle
- 2026-12-31 — Étude study-game-languages.md : jeux en plusieurs langues, première version ; à trancher avant P9, car elle ajoute une fonction.
- 2027-01-01 — Version 0.2.0 publiée : fenêtre de la console, menus, langues et noms des boutons, Windows ARM
- 2027-01-01 — G2 : spécification v0 validée par l'utilisateur (docs/spec/contract.md) ; restent P10 et P11, sans attendre pour G3.

## Reprise

*Mise à jour : 2027-01-02*

- **Où on en est :** version 0.3.0 publiée le 2027-01-02 (contrat figé), sur le site aussi ; `fablecart-studio` à jour. Voxel Strike refait avec elle, republié, et gardé dans les contrôles. Plan de la première version publique écrit (1.0.0, sans date).
- **En cours, non terminé :** rien.
- **Prochaine action, dans l'ordre :** V1 de `plan-first-release.md` (essai du guide par un premier invité) ; V2 (autres langages), avec l'étude `study-demo-coverage.md` à reprendre.
- **En attente de l'utilisateur :** choix du premier invité et de son système ; voir aussi `plan-prototypes.md`.
