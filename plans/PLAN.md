---
kind: plan
status: in-progress
created: 2026-12-28
updated: 2026-12-30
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
- 2026-12-28 — Langues : `README.md`, `software/README.md`, `prototypes/README.md` et `docs/spec/` en anglais avec un jumeau français `.fr.md` ;
  `CLAUDE.md`, skills et outils en anglais seulement ; `plans/` reste en français.
- 2026-12-30 — **Mises à jour du socle** (accord de l'utilisateur) :
  - à la première version publique, `console_v0` est **figé** : mêmes images, mêmes sons, mêmes coûts. On peut y ajouter des fonctions, jamais en changer une ;
  - ce qui casserait un jeu va dans `console_v1` ; la console garde les deux ;
  - une collection d'anciennes cartouches est rejouée avant chaque version : une image ou un son différent bloque la sortie ;
  - un jeu trop récent pour la console reçoit un message clair, « mets ta console à jour » ;
  - mise à jour par `fablecart update` ou par le skill, jamais automatique ; **toutes les versions installées sont gardées** (demande de l'utilisateur), et une commande de désinstallation demande
    lesquelles supprimer ;
  - les sources d'un jeu ne sont pas touchées : son `sdk/` est renouvelé, ses tests rejoués, et l'utilisateur voit ce qui a changé ;
  - avant ce gel, tout peut changer. Un état dont le format a changé est refusé, dit comme tel par le menu, et jamais effacé.
- 2026-12-31 — **Numéros de version** (accord de l'utilisateur) : une version 0.1.x n'ajoute rien que les jeux puissent utiliser, ni fonction de `console_v0` ni format de cartouche ; dès qu'on en ajoute, c'est 0.2.0. Le site et
  les anciennes consoles savent ainsi, au seul numéro, si un jeu plus récent peut marcher.

## Règles

- Ce plan est le chapeau : une étape par grande phase, détaillée dans son propre plan. Ses étapes sont préfixées `G`
  pour ne pas se confondre avec celles des plans détaillés (`P1`, `P2`…).
- Les règles de travail sont dans `CLAUDE.md` et dans chaque plan détaillé.

## Étapes

### ✓ G1 — Cadrage

Étude `plans/study-console-architecture.md`.

**Fait quand :** objectif, contraintes et premières décisions sont validés par l'utilisateur.

### ● G2 — Prototypes et spécification v0

Plan `plans/plan-prototypes.md`.

**Fait quand :** l'utilisateur a validé la spécification v0.

### ○ G3 — Première version publique

Plan à écrire après G2.

Site web complet : dans son propre projet, privé, depuis le 2026-12-30 (début de l'étude : `history/study-website.md`). Il avance à son rythme, sans attendre la v0 (précision de l'utilisateur, 2026-12-30) ; il suit la spécification v0 pour le format des cartouches.

Documentation : `plan-documentation.md`. Ses pages s'écrivent au fur et à mesure (décision de l'utilisateur, 2026-12-30).

Démarrage de la console (idée de l'utilisateur, 2026-12-29, pour plus tard) : le chargement s'affiche dans l'image de la console, avec une animation de
démarrage, au lieu d'un texte sur la page. À voir aussi pour la runtime de PC (`plan-desktop-app.md`).

À étudier alors : sur le futur site, garantir qu'un auteur ne puisse prendre ni le nom ni l'`id` d'un autre (demande de l'utilisateur,
2026-12-29). L'`id` de `cart.txt`, tiré au hasard, relie un jeu à sa sauvegarde, mais il se lit dans la cartouche, donc se copie.
Souhait de
l'utilisateur : au plus simple, sans compte ni connexion pour les auteurs. Piste : signature. La commande `fablecart` crée une clé sur
le PC de l'auteur, hors du dossier du jeu, et signe la cartouche ; le site lie l'`id` et le nom d'auteur à la première clé qui les
publie, et refuse les autres. La signature s'ajoute à la cartouche sans changer son format : rien à prévoir dans P8c. À étudier : clé
perdue ou volée.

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

## Reprise

*Mise à jour : 2026-12-28*

- **Où on en est :** cadrage terminé, phase de prototypes en cours (G2).
- **En cours, non terminé :** voir la Reprise de `plans/plan-prototypes.md`.
- **Prochaine action :** celle de `plans/plan-prototypes.md`.
- **En attente de l'utilisateur :** voir `plans/plan-prototypes.md`.
