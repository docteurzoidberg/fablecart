---
kind: plan
status: planned
created: 2026-12-29
updated: 2026-12-29
---
# Plan : Application de bureau : jouer et inspecter un jeu

État des étapes : ○ à faire · ● en cours · ✓ fait · ✗ abandonné

## Objectif

Une application pour Linux, Windows et Mac qui ouvre un jeu en fenêtre ou en plein écran, sans navigateur, et qui montre ce qu'il contient : sprites,
planches, cartes, palettes, sons (demande de l'utilisateur, 2026-12-29). Le navigateur reste la première façon de jouer : l'application s'y ajoute.

## Décisions

- 2026-12-29 — L'étude prévoyait une application de bureau « plus tard » (D8) : elle a maintenant son plan (demande de l'utilisateur).

- 2026-12-29 — Une étude passe avant tout code (décision de l'utilisateur). Les quatre orientations ci-dessous lui conviennent ; l'étude les confirme ou
  les corrige.
- 2026-12-29 — Le jeu tourne isolé du système, dans un processus séparé et privé de droits (décision de l'utilisateur). L'étude dit comment sur chaque
  système et ce que cela coûte en fluidité ; l'essai D1 le vérifie.

Orientations :

- **Moment** : après P9 (spécification v0), pour ne pas suivre un contrat qui change encore. L'essai D1 peut se faire dans P10a, sur l'uConsole.
- **Moment, précisé le 2026-12-29 par l'utilisateur** : un essai réduit de D1 sur l'uConsole, jetable, sans isolement et avec nos trois jeux seulement, passe avant
  l'étude. Un nouveau plan pour les runtimes complètes suit les mesures et la limite de vitesse (`plan-virtual-speed.md`), avant le nouveau jeu par un agent neuf.
- **NixOS** (décision de l'utilisateur, 2026-12-29) : le paquet est fait dans le projet NixOS de l'uConsole, à partir d'un commit d'ici ; rien de propre à NixOS dans ce
  dépôt. Nous donnons la liste des bibliothèques système et le dossier à compiler (étape T7 de `plan-toolchains.md`). À prévoir dans la runtime : la veille de l'écran
  pendant le jeu, car la manette ne compte pas comme une activité ; pas d'OpenGL récent (3.1 au plus, à vérifier).
- **Boutons** (accord de l'utilisateur, 2026-12-30) : le jeu affiche le nom des boutons de la manette branchée, ou des touches choisies par le joueur si l'on propose de
  les changer. Contrat : étape P8g de `plan-prototypes.md`.
- **30 images montrées par seconde, au choix du joueur** (accord de l'utilisateur, 2026-12-30) : option de la runtime pour économiser la batterie. Le jeu calcule toujours
  ses 60 images et garde sa vitesse ; une image sur deux n'est pas montrée. À ne pas confondre avec le `fps=30` de l'auteur (V5 de `plan-virtual-speed.md`). Gain
  inconnu, sans doute petit (montrer prend 1 à 2 ms, calculer 8 à 14) : mesurer la consommation sur batterie, à 60 et à 30, avant de garder l'option.
- **Technique** : fenêtre native en Rust autour du cœur existant, plutôt qu'une page web emballée (Tauri, Electron). Le cœur, les cartouches et le son
  calculé tournent déjà en natif, sans fenêtre, sous Linux ; il manque la fenêtre, la sortie son et les manettes.
- **Outils** : regarder et écouter seulement, sans modifier. L'étude écarte un éditeur intégré ; l'agent, ou l'utilisateur, change les fichiers.
- **Cartouche publiée** : ses images et ses sons sont-ils visibles par tous, ou seulement ceux d'un dossier de jeu ? Les sources d'un jeu sont cachées
  par défaut.

## Règles

- Même cœur, mêmes images et mêmes sons que dans le navigateur : les empreintes d'une partie rejouée sont identiques.
- Agrandissement toujours entier : pixels carrés et nets.
- Aucun compte de développeur payant, signature ou publication sans l'accord de l'utilisateur.
- Code dans `software/`, pas dans `prototypes/`, sauf l'essai D1.

## Étapes

### ○ D0 — Étude

Document `plans/study-desktop-app.md`, sans code, avec ses sources :

- fenêtre native en Rust ou page web emballée : taille, fluidité, son, manettes, ARM 64 bits, entretien ; bibliothèques possibles et leur licence ;
- interface du visualisateur : dans la même fenêtre ou à part, et avec quelle bibliothèque ;
- ce que font les autres consoles (TIC-80, PICO-8, Pyxel, WASM-4) pour leur version de bureau ;
- sécurité (demande de l'utilisateur, 2026-12-29) : un jeu malveillant ne doit rien pouvoir exécuter sur la machine. Ce que le moteur garantit, ce que
  notre code doit garantir (lecture des images, sons, cartes et textes de la cartouche), failles passées de wasmtime et mises à jour, moyens d'isoler
  le processus du jeu sous Linux, Windows et Mac, essais avec des cartouches abîmées au hasard, compilation d'un projet Rust reçu d'un inconnu ;
- ce qui se montre d'une cartouche publiée dont les sources sont cachées ;
- paquets, avertissements et signatures sous Windows et Mac, avec les coûts ; lien avec l'installation de la commande `console`.

**Fait quand :** l'utilisateur a lu l'étude et validé les choix, et les étapes suivantes sont corrigées en conséquence.

### ○ D1 — Essai : un jeu dans une fenêtre

Ouvrir une cartouche dans une fenêtre et en plein écran, avec le son, le clavier et une manette. Mesurer la fluidité et le retard du son, sur le PC et sur
l'uConsole, et comparer au navigateur.

Le jeu tourne déjà dans son processus isolé, pour mesurer ce que l'isolement coûte.

**Fait quand :** les trois jeux complets se jouent, un jeu d'essai malveillant n'atteint ni fichier ni réseau, les mesures sont notées, et l'utilisateur a choisi la technique.

### ○ D2 — Lecteur complet

Ouvrir un fichier `.wasm`, jaquette et icône, jusqu'à 4 joueurs, réglage des boutons, sauvegarde du joueur, plein écran, message clair si le jeu s'arrête.

**Fait quand :** un jeu publié s'ouvre et se joue comme dans le navigateur, sauvegarde comprise.

### ○ D3 — Visualisateur

Sprites et animations, planches, cartes, palettes, polices ; effets et morceaux à écouter. Mise à jour quand un fichier du jeu change, pour regarder le
travail de l'agent en direct.

**Fait quand :** tout le contenu de Lantern Keep se voit et s'écoute.

### ○ D4 — Outils de mise au point

Pause, image par image, retour en arrière, temps de calcul de chaque image, valeurs suivies, partie enregistrée à donner à l'agent.

**Fait quand :** un problème vu par le joueur se retrouve à l'image exacte par l'agent.

### ○ D5 — Paquets pour chaque système

Linux (x86-64 et ARM 64 bits), Windows et Mac. Même installation que la commande `console` si possible : étape T5 de `plans/plan-toolchains.md`. À étudier :
avertissements de Windows et de Mac devant une application non signée, et coût d'une signature.

**Fait quand :** l'application s'installe et joue sur chaque système, essayée sur une vraie machine ou signalée comme non essayée.

## Suivi

Une ligne par étape (le résultat) ; le détail va dans `plans/journal.md`.

- 2026-12-29 — plan créé.

## Reprise

*Mise à jour : 2026-12-29*

- **Où on en est :** plan créé, aucune étape commencée.
- **En cours, non terminé :** rien.
- **Prochaine action :** D0 (étude), après P9 de `plans/plan-prototypes.md`, ou plus tôt si l'utilisateur le demande.
- **En attente de l'utilisateur :** rien.
