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
- 2026-12-28 — Mesures sur téléphone reportées et regroupées en P10 (téléphone Android de l'utilisateur, pas disponible).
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
- 2026-12-29 — Code des jeux TypeScript : `source=hidden` (défaut) ou `source=open` dans `cart.txt`. Caché : le jeu publié contient le bytecode de
  QuickJS, sans source ni numéros de ligne ; les essais gardent le code lisible (accord de l'utilisateur).
- 2026-12-29 — Dossiers d'un jeu : `dist/` ne contient que le livrable (`dist/NOM-DU-JEU.wasm`), `out/` les fichiers intermédiaires du
  développement (décision de l'utilisateur).
- 2026-12-29 — Rapports d'essai regroupés dans `out/reports/` (`run.json`, `log.txt`, `sound.txt`), pour ne plus confondre avec `sounds.txt`
  (idée de l'utilisateur).
- 2026-12-29 — `cart.txt` dans `game/`, code dans `game/src/` (décision de l'utilisateur). Même disposition en Rust et en TypeScript ; images,
  cartes et sons dans `game/`, à côté de `src/`.
- 2026-12-29 — Sous-dossiers `game/assets/sheets/` (planches et polices) et `game/assets/maps/` (cartes), `assets/` accueillera les autres types de
  fichiers (demande de l'utilisateur) : habitude montrée par le guide et les jeux de
  départ, non imposée (accord de l'utilisateur).
- 2026-12-29 — Animations : `anim PLANCHE.NOM frames=…`, n'importe où dans le fichier de la planche ; l'ancienne écriture, liée à la ligne
  au-dessus, disparaît (demande de l'utilisateur).
- 2026-12-29 — Miniature : `game/cover.png`, 320×240, citée par `cover=` dans `cart.txt` et mise dans la cartouche. Pas de capture automatique : l'agent
  propose d'en faire une, ou la fait à la demande (décision de l'utilisateur). `icon=` accepte aussi un PNG.
- 2026-12-29 — Cartes : légende partagée `tiles PLANCHE "#"=0 …` pour toutes les cartes de la planche, et `mapCells("hall", "L")` qui rend les
  cases d'un caractère (accord de l'utilisateur).
- 2026-12-29 — Image nommée : `image PLANCHE.NOM frame=N`, utilisable par `sprite("door.open")` et `image("castle.stone")` (accord de
  l'utilisateur). Toutes les décisions de ce jour sont construites, et Lantern Keep est converti.
- 2026-12-29 — Tests d'un jeu : facultatifs, décrits dans `tests/TESTS.md` par l'agent ou par l'utilisateur, avec le résultat attendu quand c'est
  possible ; `console test` lit ce fichier et compare (demandes de l'utilisateur). Un test sans commande `Run` est du texte libre, listé à part.
- 2026-12-29 — Format des fichiers validé par l'utilisateur, avec `assets/` ; Small Time publié avec son code (`source=open`).
- 2026-12-29 — Jeux complets dans `games/` et démos dans `demos/`, à la racine du dépôt, hors de `prototypes/` (décision de l'utilisateur).
  Un dossier par jeu et par démo, avec la structure d'un projet d'utilisateur validée sur Lantern Keep : `game/{cart.txt,sprites.txt,sounds.txt,assets/,src/}`,
  `tests/`. `out/`, `dist/`, `sdk/` et `console` sont fabriqués sur place, hors du dépôt.
- 2026-12-29 — Les mesures sur téléphone et les autres langages passent après la spécification v0, qui ne couvre que TypeScript et Rust, avec des
  limites mesurées sur PC (décisions de l'utilisateur). Étapes renumérotées dans l'ordre : P9 spécification v0 (ancienne P10), P10 fluidité sur les machines modestes, uConsole (CM4) puis
  téléphone (ancienne P9b), P11 autres langages (ancienne P9).
- 2026-12-29 — Un format de fichier dédié aux modèles en cubes (voxels) est ajouté au socle (décision de l'utilisateur, après la réécriture de Voxel
  Strike). Dans `sprites.txt` : `model NOM file=assets/models/NOM.txt size=9x5 materials=LISTE`, avec `view=front depth=N` pour un objet dessiné de face ;
  une couche après l'autre, de haut en bas ; nombre de couches déduit du fichier ; `drawModel("NOM", x, y, z, options)` ; cubes lisibles par le jeu.
  Matières : une lettre, une couleur, nuances calculées ou données. Elles utilisent les palettes existantes (idée de l'utilisateur) : `palette day 88=shades(ffe048)`
  calcule 8 nuances, ou elles sont écrites une à une ; `materials ship r=80 y=88` donne la première des 8 couleurs de chaque lettre. Liste de matières
  choisie au dessin si besoin ; `console build` signale deux matières qui se chevauchent. Syntaxe validée par l'utilisateur.
  Une seule pose par modèle pour commencer ; les modèles animés seront étudiés ensuite.
- 2026-12-29 — Textures sur les cubes du sol (idée de l'utilisateur, essai validé) : `texture grass top=blocks.grass side=blocks.turf`, du nom d'une couleur.
  Rien ne change sans texture (condition de l'utilisateur). Au loin, de moins en moins de pixels, et non une couleur unie. Pas sur les modèles pour l'instant.
- 2026-12-29 — Des outils d'import faciliteront le travail plus tard, dont MagicaVoxel (`.vox`) (décision de l'utilisateur).
- 2026-12-29 — Après la réécriture des deux jeux (décisions de l'utilisateur). Corriger : dessins lisibles dans le fichier publié, couverture alourdie,
  images de `console test` écrasées, guide incomplet et message trompeur. Ajouter :
  `image NOM.x at=0,0 size=7x6` (plusieurs tailles par fichier) ; `palette day navy=65:16203a` (couleurs nommées, lisibles par le code) ; `palette night
  from=day tint=60688a` et fondu entre deux palettes ; taille d'une image lisible par nom ; noms d'images dans `tiles` ; zoom et couleurs pour le texte d'une
  police. Le décalage d'un pixel des images impaires, validé aussi, n'était pas un défaut : règle gardée (journal, P8d). Plus tard : objets placés au pixel sur une carte, commande pour comparer deux versions d'un jeu.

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
- `sprite("tree", x, y, { origin: "bottom" })` : les 9 points de l'image, `topleft`, `top`, `topright`,
  `left`, `center`, `right`, `bottomleft`, `bottom`, `bottomright` (`bottom` : milieu du bas ; côtés ajoutés le 2026-12-29),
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

### ● P8c — Compléments du contrat avant les autres langages

- Manettes : `button("a", 2)` pour le joueur 2, joueur 1 par défaut ; boutons X, Y, L et R ajoutés ; manettes reconnues par le
  navigateur ; 4 touches de plus au clavier pour le joueur 1 ; entrées programmées et parties enregistrées pour 4 joueurs.
- Sauvegarde : `save(valeur)` remplace tout le bloc, `load()` ne rend rien la première fois. Un essai sans fenêtre part d'une
  sauvegarde vide, ou d'un fichier choisi.
- Fiche `cart.txt` dans le dossier du jeu : `id`, `title`, `author`, `icon`, `players`. Créée par `console new`, avec un `id` tiré au
  hasard ; `console build` l'ajoute s'il manque, et le dit. Titre et auteur changent sans perdre la sauvegarde. Titre et nombre de joueurs repris par la page et la liste des démos.

**Fait quand :** un jeu à deux joueurs se joue avec une manette et le clavier, et ses parties enregistrées se rejouent avec les mêmes
empreintes dans les deux hôtes ; les jeux actuels se compilent sans changement ; une
sauvegarde se relit après fermeture de la page et après une nouvelle version du jeu ; un jeu sans `id` en reçoit un à la compilation.

### ● P8d — Démos du README et du site

Demande de l'utilisateur du 2026-12-29. Reste le jeu écrit par un agent neuf.

- ✓ Jeux complets : Lantern Keep, Voxel Strike, Small Time.
- ✓ Small Time et Voxel Strike réécrits à l'identique, trois jeux dans `games/`, ajouts du socle, modèles et sols en cubes (journal, P8d).
- Ensuite, un agent neuf écrit un nouveau jeu de zéro, pour un essai complet du guide et des outils (demande de l'utilisateur). Jeu à choisir avec lui.
  Idées gardées le 2026-12-29 : chat voleur de poissons vu de dessus (l'exemple du README, conseillé) ; course de karts à deux ; jeu de rythme.
- ✓ Démos techniques choisies par l'utilisateur, une par capacité, dans `demos/` : son, voxels, 2D simple, couleurs, plans, nuée (liste détaillée : journal,
  P8d). Objets en cubes et duel restent des essais ; labyrinthe 3D plus tard.
- Bannière avec `tools/build_images.py` : l'étagère, sept cartouches (trois jeux, quatre démos), choisie par l'utilisateur parmi six (2026-12-29).

**Fait quand :** chaque démo est validée par l'utilisateur ; les jeux réécrits se gagnent encore ; README, site et bannière ne montrent que celles-là.

### ✓ P8e — Souris

Demande de l'utilisateur du 2026-12-29, étude dans `study-mouse.md`. Clics lus comme des boutons, curseur dessiné par la console et remplaçable par un
sprite, `mouse=yes` dans `cart.txt`, souris tenue par le jeu (capture). Essais : Sound Room, et `look/` à la première personne. Bouton plein écran de la page.

**Fait quand :** Sound Room se joue à la souris, une partie enregistrée se rejoue à l'identique dans les deux hôtes, et l'utilisateur a jugé le retard du
curseur, la capture et le plein écran dans son navigateur.

### ○ P9 — Bilan et spécification v0

Correction de l'étude d'après les mesures faites sur PC, puis documents d'architecture et de spécification : contrat, cartouche,
plans, son, limites, états, librairies, outils pour agents.

Fin de `prototypes/`, à trancher ici avec l'utilisateur (recommandation de Claude du 2026-12-29) : figé à la fin de cette étape, puis supprimé quand
`software/` passe les mêmes contrôles. Les jeux et les démos en sont sortis avant (voir Décisions).

**Fait quand :** l'utilisateur a validé la spécification v0, et le plan de la première version publique peut être écrit.

### ○ P10 — Jeux fluides sur les machines modestes

But fixé par l'utilisateur le 2026-12-29 : les jeux gourmands sont fluides à partir d'un Raspberry Pi 4. Faite après P9 : les limites de la v0 sont fixées
d'après les mesures sur PC, et marquées comme à confirmer ici. Deux sous-étapes, l'uConsole d'abord car plus limitée.

Mesurer dans les deux cas : Voxel Strike, Small Time, Lantern Keep, 1 000 sprites, plans, terrain voxel, son ; moyenne et image la plus lente, en Rust et
en TypeScript.

Pistes si une machine ne tient pas 60 images par seconde, de la plus simple à la plus lourde :

- calcul des pointes étalé sur plusieurs images, dans les jeux et dans la librairie voxel ;
- rendu du socle accéléré (plans, sprites tournés), sans changer un seul pixel ;
- affichage d'une image sur deux quand la machine est en retard : le jeu garde sa vitesse et ses parties enregistrées restent exactes.

**Fait quand :** P10a et P10b sont faites, et les limites de l'étude (D11) sont confirmées ou corrigées, dans la spécification aussi.

### ○ P10a — uConsole (Raspberry Pi CM4)

Machine de référence. Lire d'abord sa fiche (demande de l'utilisateur) : le chemin est dans `CLAUDE.local.md`, hors du dépôt. Mesures avec l'outil sans
fenêtre compilé pour ARM 64 bits, puis avec `bench.html` et les vrais jeux dans Firefox et Chromium. Rien n'y est écrit ni installé sans l'accord de
l'utilisateur.

- Machine : CM4, 4 Go, 4 cœurs Cortex-A72 à 1,5 GHz sans surcadençage, Linux ARM 64 bits, écran 1280 × 720 à 59,9 Hz. L'image de la console s'y affiche
  agrandie exactement 3 fois (960 × 720).
- Avant chaque mesure, vérifier `scaling_max_freq` : écran en veille (10 minutes sans touche), le processeur est bridé à 600 MHz.
- Relever si le navigateur utilise l'accélération matérielle : pas encore vérifié.
- Boutons : la croix tape les flèches du clavier ; A, B, X, Y, Select et Start sont les boutons 2, 3, 1, 4, 9 et 10 d'une manette. À prévoir (déduit
  du code, pas essayé) : `gamepads.js` suppose la disposition standard des navigateurs, donc certains boutons seraient mélangés. Il faudra reconnaître une
  manette non standard, avec une table pour celle-ci ou un réglage des boutons par le joueur.
- Pas de L ni de R : un jeu qui en a besoin doit y rester jouable, au clavier par exemple. À trancher avec l'utilisateur.

Ensuite, `console run` prévient l'agent quand un jeu dépasse le budget de cette machine, calculé d'après le rapport de vitesse mesuré avec le PC.

**Fait quand :** les trois jeux complets tiennent 60 images par seconde, ou l'obstacle est décrit et soumis à l'utilisateur ; budget conseillé par image
écrit dans `docs/spec/cpu.md`.

### ○ P10b — Téléphone Android

Avant : étude des contrôles tactiles (idée de l'utilisateur, 2026-12-29) : une manette dessinée à l'écran, pour jouer sans clavier ni souris.

Téléphone de l'utilisateur, par câble USB : `bench.html` et les vrais jeux.

**Fait quand :** les temps par image sont notés pour chacun, et les trois jeux complets tiennent 60 images par seconde, ou l'obstacle est décrit et soumis à
l'utilisateur.

### ○ P11 — Les autres langages

Le même petit jeu en C, C++, Lua et Python, pour vérifier que le contrat convient à tous.
Faite après P9, sur la spécification v0 validée (décision de l'utilisateur, 2026-12-29). Si un langage révèle un manque du contrat, il est ajouté à la
spécification sans casser les jeux existants.
Pour chacun, étudier aussi les outils à installer : étape T4 de `plans/plan-toolchains.md` (demande de l'utilisateur, 2026-12-29).

**Fait quand :** les quatre jeux tournent en web et en natif, ou l'obstacle est décrit et soumis à l'utilisateur.

## Suivi

Une ligne par étape (le résultat) ; le détail va dans `plans/journal.md`.

- 2026-12-28 — plan créé.
- 2026-12-28 — P1 faite : dépôt git local, licence MIT, cartouche Rust vide compilée et chargée
- 2026-12-28 — son absent de la spécification, signalé par l'utilisateur ; spécifié dans l'étude (D12), critères de P7 précisés
- 2026-12-28 — P2 faite : 600 images identiques en natif, Chromium et Firefox ; jeu bloqué arrêté dans les deux hôtes
- 2026-12-28 — P3 presque faite : TypeScript identique partout, erreurs à la bonne ligne ; reste la mesure sur téléphone
- 2026-12-28 — P3 close : mesure sur téléphone reportée en P10 à la demande de l'utilisateur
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
- 2026-12-29 — P8c ajoutée au plan : manette de la Super Nintendo, 1 à 4 joueurs (accord de l'utilisateur) ; sauvegardes et fiche du jeu à trancher.
- 2026-12-29 — P8c : sauvegarde du joueur et fiche `cart.txt` décidées (accord de l'utilisateur) ; plus rien à trancher pour P8b et P8c.
- 2026-12-29 — P8b construite : même démo en Rust et TypeScript, mêmes empreintes dans les deux hôtes ; reste l'avis de l'utilisateur
- 2026-12-29 — P8c construite : jeu à deux, sauvegarde et `cart.txt` ; 226 essais réussis ; vraie manette pas encore essayée
- 2026-12-29 — Essai du guide lancé : un agent neuf écrit un jeu de plateforme à deux joueurs avec les nouveaux formats
- 2026-12-29 — Agent neuf : Lantern Keep livré (TypeScript, 6 niveaux, deux joueurs), 4 parties rejouées par la session sans avertissement ; format à juger par l'utilisateur
- 2026-12-29 — Format revu avec l'utilisateur, point par point : dossiers, animations, cartes, images nommées, miniature, code caché ; construction lancée
- 2026-12-29 — P8b et P8c : format revu construit en entier, code caché compris ; Lantern Keep converti, mêmes images et mêmes parties qu'avant ; 247 essais réussis
- 2026-12-29 — Format validé par l'utilisateur ; ajoutés à sa demande : `assets/`, miniature de Lantern Keep, `tests/TESTS.md` et `console test`
- 2026-12-29 — P8d lancée : deux agents neufs réécrivent Voxel Strike et Small Time à l'identique, comparés image par image à l'original
- 2026-12-29 — P8d : corrections et six ajouts du socle, modèles en cubes, trois jeux dans games/, images identiques ; 261 essais réussis
- 2026-12-29 — P8d : textures sur les sols en cubes construites ; sans texture, mêmes images et même vitesse ; 269 essais réussis
- 2026-12-29 — P8d : six démos dans demos/, bannière, README et site refaits ; mêmes images dans les deux hôtes ; à valider par l'utilisateur
- 2026-12-29 — P8d : démos validées par l'utilisateur, bannière « étagère » choisie parmi six ; site séparé en jeux et démos, avec ce que chacune montre
- 2026-12-29 — P8e : souris, curseur, capture et plein écran construits, validés par l'utilisateur ; Sound Room à la souris ; 348 essais réussis

## Reprise

*Mise à jour : 2026-12-29*

- **Où on en est :** P1 à P8c construites, P8d validée et envoyée le 2026-12-29, P8e (souris) validée et commitée, `tools/check.sh` réussi.
- **En cours, non terminé :** P8e, les balises `og:` du site et l'étude `study-website.md` ne sont pas envoyées (dépôt et site).
- **Prochaine action :** nouveau jeu de zéro par un agent neuf (idées dans P8d) ; puis V1 et V2 de `plan-virtual-speed.md`, avant de valider P9
  (spécification v0).
- **En attente de l'utilisateur :** accord pour l'envoi ; choix du nouveau jeu ; choix à confirmer (journal, P8b à P8e) ; essai avec une vraie
  manette ; avis sur Small Time et sur le retard du son ; contrôles lancés par GitHub Actions, proposés.
