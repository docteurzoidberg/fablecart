---
kind: plan
status: in-progress
created: 2026-12-28
updated: 2026-12-29
study: study-console-architecture.md
---
# Plan : Prototypes de la phase d'étude

État des étapes : ○ à faire · ● en cours · ✓ fait · ✗ abandonné

## Objectif

Prouver par du code les points incertains de l'étude, puis écrire la spécification v0 de la console. Le code des
prototypes est jetable ; ce qu'on garde, ce sont les mesures, les décisions et la spécification.

## Décisions

- 2026-12-28 — Caractéristique principale : console orientée agents, pour un agent installé sur le PC du joueur.
- 2026-12-28 — Premiers langages : TypeScript (QuickJS embarqué) et Rust. Ensuite C, C++, Lua, Python.
- 2026-12-28 — Structure : petite console, librairies WASM copiées dans la cartouche, outils pour agents.
- 2026-12-28 — Contrat par fonctions et copies en bloc ; pas de GC WASM ; déterminisme et sauvegardes d'état garantis.
- 2026-12-28 — 4 plans qui défilent, sprites à priorité libre, 1 plan fixe au-dessus.
- 2026-12-28 — Rendu logiciel, 320×240, 256 couleurs. Cœur en Rust. Licence MIT.
- 2026-12-28 — Son : ondes simples et échantillons ; musique jouée par la console depuis un fichier texte ; FM et
  MP3/OGG plus tard. Détail : étude, D12.
- 2026-12-28 — Mesures sur téléphone reportées et regroupées en P9b (téléphone Android de l'utilisateur, pas disponible).
- 2026-12-28 — Du code d'essai est écrit pendant la phase d'étude.
- 2026-12-28 — P6 : la librairie `voxel` garde les deux rendus, relief lissé et cubes.
- 2026-12-28 — P5 : modèle des plans validé après essai ; rotation, zoom et sol en perspective restent dans la console.
- 2026-12-28 — Dépôt public avec les démos sur GitHub Pages, sans attendre G3, une fois les chemins personnels retirés des
  fichiers compilés et le contrôle refait. Commit local après cette correction.
- 2026-12-29 — Texte : `text()` et sa police 3×5 restent dans le socle, avec minuscules et accents d'Europe de l'Ouest (demande de
  l'utilisateur). Grands textes : planches de lettres chargées par le socle (P8b), et non une librairie.
- 2026-12-29 — Planches (P8b) : le jeu décrit planches, animations, polices et palettes dans `sprites.txt`, chargé par le socle, comme
  `sounds.txt` pour le son. `text()` et `loadImage()` restent.
- 2026-12-29 — Palettes : le jeu déclare les siennes et peut en changer en cours de route, comme sur les machines d'époque.
- 2026-12-29 — Couleurs à deux niveaux : une palette générale de 256 couleurs, et des listes de numéros de cette palette, choisies par
  sprite et par plan (pas par case de carte : les 16 bits d'une case sont pris). Sans liste, le pixel donne la couleur, comme avant.
- 2026-12-29 — Plusieurs fichiers de planches permis : tout fichier dont le nom finit par `sprites.txt` est vérifié et mis dans la
  cartouche d'office ; le jeu choisit ensuite lesquels charger et libérer.
- 2026-12-29 — Polices à largeur fixe. Un jeu qui veut une largeur variable place ses lettres lui-même, un appel à `text()` par lettre.
- 2026-12-29 — Point d'ancrage d'un sprite : choisi dans le code, à chaque appel, et non dans la planche (choix de l'utilisateur). Par
  défaut, coin haut gauche en 0,0.
- 2026-12-29 — Cartes de tuiles en fichiers texte, un caractère par tuile. Les murs ne sont pas marqués dans le fichier : c'est l'affaire
  du jeu.
- 2026-12-29 — Limite de 1024 images chargées en même temps gardée, à relever si l'usage la montre trop contraignante : la relever ne
  casse aucun jeu, la baisser oui. Plafond prévu de 4095, pour réserver 2 bits par case de carte.
- 2026-12-29 — Manette : disposition de la Super Nintendo (croix, A, B, X, Y, L, R, START, SELECT), 1 à 4 joueurs.
- 2026-12-29 — Sauvegarde du joueur : un seul bloc de 64 Ko par jeu, gardé sur l'appareil du joueur, relié à l'`id` de la
  fiche `cart.txt`, attribué automatiquement et au hasard (idée de l'utilisateur). Noms d'auteurs et `id` protégés sur le futur site : à étudier plus tard (`PLAN.md`, G3).

## Règles

- Code, commentaires, messages et commits en anglais ; documents en français.
- Prototypes dans `prototypes/`, jamais repris tels quels dans la version finale.
- Accord de l'utilisateur avant : installation d'un outil sur le PC, commit, dépôt distant, publication.
- Chaque mesure note la machine, le navigateur et la version. Une estimation est signalée comme telle.
- Si un essai contredit l'étude, le signaler, puis corriger la fiche et les Décisions.
- « Identique » se vérifie par empreinte des images sur les mêmes entrées, pas à l'œil.

## Étapes

### ✓ P1 — Squelette du projet

Dépôt git local, `CLAUDE.md`, `README`, licence MIT, `plans/PLAN.md`, dossier `prototypes/` (skill `nouveau-projet`).
Cible WebAssembly de Rust, après accord pour l'installer.

**Fait quand :** une cartouche Rust vide se compile en `.wasm` par une commande écrite dans le README.

### ✓ P2 — Contrat minimal, en web et en natif

Un cœur minimal (image, sprite, texte, entrées, journal) exécute un petit jeu Rust dans le navigateur (Web Worker) et
sans fenêtre (wasmtime).

**Fait quand :** 600 images avec les mêmes entrées donnent les mêmes empreintes dans les deux hôtes, et une boucle
infinie s'arrête proprement dans les deux.

### ✓ P3 — Le même jeu en TypeScript

Vérification des types, conversion, exécution par QuickJS embarqué dans la cartouche, sans Node chez le joueur.

**Fait quand :** le jeu donne les mêmes empreintes en web et en natif ; une erreur de type et une erreur à l'exécution
indiquent toutes deux le fichier `.ts` et la bonne ligne ; taille et temps par image sont mesurés sur PC.

### ✓ P4 — Sauvegardes d'état

Sauvegarde et restauration de tout l'état (jeu, interpréteur, console), pour les jeux de P2 et de P3.

**Fait quand :** sauver à l'image 300, continuer, restaurer et rejouer donne les mêmes empreintes, en Rust et en
TypeScript, dans les deux hôtes. Taille et durée d'une sauvegarde sont mesurées.

### ✓ P5 — Plans et sprites

Démo : 4 plans qui défilent, défilement par ligne, priorités des sprites, plan fixe, et essai de rotation et zoom.

**Fait quand :** l'utilisateur a essayé la démo dans son navigateur et validé ou corrigé le modèle des plans ; le temps
par image est mesuré sur PC.

### ✓ P6 — Une librairie partagée : terrain voxel

Un module WASM copié dans la cartouche dessine dans un plan image, avec score et sprites par-dessus.

**Fait quand :** le même fichier de librairie sert au jeu Rust et au jeu TypeScript, y compris après restauration d'un
état, et le temps par image est mesuré sur PC.

### ✓ P7 — Son

16 voix calculées par le cœur (ondes et échantillons), écho, séquenceur lisant un morceau en texte, envoi à un
`AudioWorklet` sans `SharedArrayBuffer`. Export WAV et rapport lisible pour l'agent (étude, D12).

**Fait quand :** un même morceau avec bruitages donne un son calculé identique en web et en natif, y compris après
restauration d'un état ; le rapport signale une saturation et une voix coupée provoquées exprès ; l'utilisateur juge le
rendu et la latence acceptables sous Chrome et Firefox.

### ● P8 — Boucle de l'agent

Commande minimale : vérifier, jouer sans fenêtre avec entrées programmées, capturer, lire l'état, rembobiner ; sprites
et musique en texte ; documentation courte pour LLM. Puis essai réel, en TypeScript et en Rust.

**Fait quand :** un agent neuf, avec cette seule documentation et une phrase de l'utilisateur, livre un jeu dans chaque
langage ; l'utilisateur y a joué ; les blocages de l'agent sont listés.

### ● P8b — Planches, polices, animations et palettes

`loadSprites("sprites.txt")` charge tout ce que le fichier décrit ; le jeu y accède ensuite par des noms :

- `sheet NOM file= size=LxH` : planche découpée en images, pour les sprites et les tuiles ; `image("world", 3)` donne un numéro ;
- `anim NOM frames= speed= loop=` : `sprite("hero.walk", x, y, { since })`, sans état caché dans le socle ;
- `font NOM file= size= chars=` : `text(message, x, y, couleur, "title")`, dessinée dans le plan image, hors des 512 sprites ;
- `palette NOM couleurs…` ou `palette NOM from=AUTRE N=couleur…` : `usePalette("night")` remplace les couleurs, pas les images ;
- `colors NOM numéros…` : liste de couleurs, `sprite("enemy.walk", x, y, { colors: "red" })`, ou pour un plan entier. Le pixel `n`
  prend le numéro `n` de la liste ; la couleur 0 reste transparente ;
- `sprite("tree", x, y, { origin: "bottom" })` : `topleft`, `topright`, `bottomleft`, `bottomright`, `center`, `bottom` (milieu du bas)
  ou des coordonnées `[8, 31]`. Ce point reste fixe en rotation et en zoom, et se retourne avec l'image. Sans `origin`, règle
  actuelle : placé par le coin, tourné autour du centre. Vaut aussi pour les images de `loadImage()` ;
- `map NOM file= sheet= "#"=3 "o"=7` : carte dessinée dans un fichier texte, montrée par `showMap(plan, "level1")`. Caractères toujours
  entre guillemets, car `#` ouvre un commentaire ; pas de commentaire dans le fichier de la carte. `getTile` rend un numéro d'image,
  à comparer à `image("world", 3)`. Plus tard, peut-être : fichier de numéros venu d'un éditeur (Tiled).

Plusieurs fichiers possibles (`sprites.txt`, `level1.sprites.txt`…), chargés et libérés par `loadSprites` et `unloadSprites`.
`console build` les vérifie tous, même non chargés par le jeu : planche absente ou taille fausse (fichier et ligne), nom de planche,
d'animation ou de police en double dans le jeu, PNG cité par personne (avertissement). Il les met dans la cartouche en Rust comme en
TypeScript ; aujourd'hui, un jeu Rust inclut ses fichiers lui-même. Une seule palette générale calculée pour tout le jeu ; un niveau
peut déclarer la sienne.

Planches en texte (agents) ou en PNG (dessinateurs) ; `console build` convertit les PNG en numéros de couleurs. Une couleur de PNG
absente des palettes prend une entrée libre, la même dans toutes ; au-delà de 256, refus qui nomme les fichiers. Limite de 1024
images gardée, écrite à un seul endroit ; les cases vides d'une planche ne comptent pas ; l'erreur dit combien d'images sont chargées
et par quelles planches. Limite de 4 Mo de mémoire vidéo contrôlée, après vérification des jeux actuels. Ordre : planches, palettes et polices en texte, puis animations, puis PNG.

**Fait quand :** une même démo, en Rust et en TypeScript, affiche une planche, une animation, une police, un changement de
palette et une même planche en deux listes de couleurs, charge puis libère un second fichier, sans code de découpage, avec les mêmes
empreintes dans les deux hôtes et après restauration d'un état ; une erreur dans `sprites.txt` donne le fichier et la ligne ;
l'utilisateur a vu la démo.

### ○ P8c — Compléments du contrat avant les autres langages

- Manettes : `button("a", 2)` pour le joueur 2, joueur 1 par défaut ; boutons X, Y, L et R ajoutés ; manettes reconnues par le
  navigateur ; 4 touches de plus au clavier pour le joueur 1 ; entrées programmées et parties enregistrées pour 4 joueurs.
- Sauvegarde : `save(valeur)` remplace tout le bloc, `load()` ne rend rien la première fois. Un essai sans fenêtre part d'une
  sauvegarde vide, ou d'un fichier choisi.
- Fiche `cart.txt` dans le dossier du jeu : `id`, `title`, `author`, `icon`, `players`. Créée par `console new`, avec un `id` tiré au
  hasard ; `console build` l'ajoute s'il manque, et le dit. Titre et auteur changent sans perdre la sauvegarde. Titre et nombre de joueurs repris par la page et la liste des démos.

**Fait quand :** un jeu à deux joueurs se joue avec une manette et le clavier, et ses parties enregistrées se rejouent avec les mêmes
empreintes dans les deux hôtes ; les jeux actuels se compilent sans changement ; une
sauvegarde se relit après fermeture de la page et après une nouvelle version du jeu ; un jeu sans `id` en reçoit un à la compilation.

### ○ P9 — Les autres langages

Le même petit jeu en C, C++, Lua et Python, pour vérifier que le contrat convient à tous avant de l'écrire.

**Fait quand :** les quatre jeux tournent en web et en natif, ou l'obstacle est décrit et soumis à l'utilisateur.

### ○ P9b — Mesures sur téléphone

Page de mesure (`bench.html`) sur le téléphone Android de l'utilisateur, par câble USB : jeux Rust et TypeScript,
1 000 sprites, plans, terrain voxel, son.

**Fait quand :** les temps par image sont notés pour chacun, et les limites de l'étude (D11) sont confirmées ou corrigées.

### ○ P10 — Bilan et spécification v0

Correction de l'étude d'après les mesures, puis documents d'architecture et de spécification : contrat, cartouche,
plans, son, limites, états, librairies, outils pour agents.

**Fait quand :** l'utilisateur a validé la spécification v0, et le plan de la première version publique peut être écrit.

## Suivi

Une ligne par étape (le résultat) ; le détail va dans `plans/journal.md`.

- 2026-12-28 — plan créé.
- 2026-12-28 — P1 faite : dépôt git local, licence MIT, cartouche Rust vide compilée et chargée
- 2026-12-28 — l'utilisateur signale que le son n'est pas spécifié ; à cadrer avant P7
- 2026-12-28 — son spécifié dans l'étude (D12) et critères de P7 précisés
- 2026-12-28 — P2 faite : 600 images identiques en natif, Chromium et Firefox ; jeu bloqué arrêté dans les deux hôtes
- 2026-12-28 — P3 presque faite : TypeScript identique partout, erreurs à la bonne ligne ; reste la mesure sur téléphone
- 2026-12-28 — P3 close : mesure sur téléphone reportée en P9b à la demande de l'utilisateur
- 2026-12-28 — P4 faite : retour en arrière exact en 1 à 6 ms, états échangeables entre natif et navigateur
- 2026-12-28 — P5 faite : modèle des plans validé par l'utilisateur, 0,5 à 1,4 ms par image sur PC
- 2026-12-28 — P6 faite : même librairie voxel de 28 Ko pour Rust et TypeScript, images identiques, 1,2 à 3,1 ms par image
- 2026-12-28 — P7 construite : même son partout, 0,2 ms par image, 34 ms d'attente ; reste l'écoute par l'utilisateur
- 2026-12-28 — P7 validée à l'écoute par l'utilisateur sous Firefox : rendu et retard bons, aucune coupure ; Chrome mesuré seulement sans écran
- 2026-12-28 — P8 : commande console, guide pour agents et jeux de départ prêts ; reste l'essai par un agent neuf
- 2026-12-28 — P8 : essai lancé par deux agents neufs, « un jeu à la GTA (le premier) » en TypeScript et un shoot'em up voxel en Rust
- 2026-12-28 — P8 : l'agent neuf en Rust a livré un jeu de tir en voxels complet, vérifié ; 18 blocages relevés
- 2026-12-28 — P8 : Voxel Strike rejoint le dépôt, le site et le README (accord de l'utilisateur), avec le prompt simplifié
- 2026-12-28 — Publié : dépôt public docteurzoidberg/fablecart, site des démos sur GitHub Pages, 5 jeux ouverts en ligne dans Chromium.
- 2026-12-28 — Agent neuf en TypeScript : Small Time livré, trois parties rejouées par la session, 0 avertissement ; avis du joueur attendu.
- 2026-12-28 — Small Time rejoint le dépôt, le site et le README (demande de l'utilisateur) ; partie gagnée ajoutée aux contrôles, 141 essais réussis.
- 2026-12-28 — Correction des blocages des deux agents commencée (accord de l'utilisateur) : objets en voxels, journal, enregistrement, réponse d'échec, guide.
- 2026-12-28 — Blocages communs corrigés : objets en voxels, parties enregistrées, journal, réponse d'échec, guide ; 160 essais réussis.
- 2026-12-29 — P8 : avis de l'utilisateur sur Voxel Strike : « super » ; aucun changement demandé.
- 2026-12-29 — P8 : grands textes écartés pour l'instant ; `text()` reste tel quel dans le socle (décision de l'utilisateur).
- 2026-12-29 — P8 : minuscules, accents et ponctuation ajoutés à la police du socle ; même image en Rust et en TypeScript, 160 essais réussis.
- 2026-12-29 — P8b ajoutée au plan : planches, polices, animations et palettes décrites dans `sprites.txt` (accord de l'utilisateur sur la forme).
- 2026-12-29 — P8b : couleurs à deux niveaux retenues, palette générale et listes de couleurs par sprite et par plan (idée de l'utilisateur).
- 2026-12-29 — P8b : plusieurs fichiers `*sprites.txt` permis, tous compilés, chargés et libérés par le jeu (accord de l'utilisateur).
- 2026-12-29 — P8b : polices à largeur fixe retenues ; forme complète, en attente du go de l'utilisateur.
- 2026-12-29 — P8b : point d'ancrage des sprites ajouté, choisi à l'appel (choix de l'utilisateur).
- 2026-12-29 — P8b : cartes de tuiles en fichiers texte ajoutées, sans marquage des murs (accord de l'utilisateur).
- 2026-12-29 — P8b : limite de 1024 images gardée, à relever selon l'usage (choix de l'utilisateur).
- 2026-12-29 — P8c ajoutée au plan : manette de la Super Nintendo, 1 à 4 joueurs (accord de l'utilisateur) ; sauvegardes et fiche du jeu à trancher.
- 2026-12-29 — P8c : sauvegarde du joueur et fiche `cart.txt` décidées (accord de l'utilisateur) ; plus rien à trancher pour P8b et P8c.
- 2026-12-29 — P8c : `id` des jeux attribué automatiquement, au hasard (idée de l'utilisateur).
- 2026-12-29 — P8b lancée, puis P8c, puis un jeu fait par un agent neuf avec les nouveaux formats, que l'utilisateur jugera (demande de l'utilisateur).

## Reprise

*Mise à jour : 2026-12-29*

- **Où on en est :** P1 à P7 faites. P8 : deux jeux complets d'agents neufs, dans le dépôt et en ligne (Voxel Strike, Small Time) ;
  blocages communs aux deux agents corrigés, commités (`d376f71`) et envoyés, 160 essais réussis.
- **En cours, non terminé :** rien. Police du socle étendue (minuscules, accents), essais réussis ; commitée le 2026-12-29,
  à envoyer (dépôt et site) quand l'utilisateur le demandera.
- **Prochaine action :** P8b, dès le go de l'utilisateur. P8c ensuite. La forme des deux est
  décidée. Puis essai du guide corrigé par un agent neuf (fin de P8), puis P9 (C, C++, Lua, Python).
  Peut attendre : transparence. Site : `tools/check.sh`, `python3 tools/build_site.py`, `tools/publish_site.sh --push`.
- **En attente de l'utilisateur :** avis sur Small Time (conduite, difficulté, musique) et sur le retard du son dans son navigateur
  (affiché sous le jeu).
