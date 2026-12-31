---
kind: plan
status: in-progress
created: 2026-12-28
updated: 2026-12-31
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
- 2026-12-29 — Plusieurs fichiers de planches, polices à largeur fixe, point d'ancrage dans le code, cartes en texte : construits, `docs/spec/pictures.md` ; texte d'origine dans le journal (P8b).
- 2026-12-29 — Limite de 1024 images chargées en même temps gardée, à relever si l'usage la montre trop contraignante : la relever ne
  casse aucun jeu, la baisser oui. Plafond prévu de 4095, pour réserver 2 bits par case de carte.
- 2026-12-29 — Manette : disposition de la Super Nintendo (croix, A, B, X, Y, L, R, START, SELECT), 1 à 4 joueurs.
- 2026-12-29 — Sauvegarde du joueur : un seul bloc de 64 Ko par jeu, gardé sur l'appareil du joueur, relié à l'`id` de la
  fiche `cart.txt`, attribué automatiquement et au hasard (idée de l'utilisateur). Noms d'auteurs et `id` protégés sur le futur site : à étudier plus tard (`PLAN.md`, G3).
- 2026-12-29 — Code des jeux TypeScript : `source=hidden` (défaut) ou `source=open` dans `cart.txt`. Caché : le jeu publié contient le bytecode de
  QuickJS, sans source ni numéros de ligne ; les essais gardent le code lisible (accord de l'utilisateur).
- 2026-12-29 — Dossiers d'un jeu : `dist/` ne contient que le livrable (`dist/NOM-DU-JEU.wasm`), `out/` les fichiers intermédiaires du
  développement (décision de l'utilisateur).
- 2026-12-29 — `cart.txt` dans `game/`, code dans `game/src/` (décision de l'utilisateur). Même disposition en Rust et en TypeScript ; images,
  cartes et sons dans `game/`, à côté de `src/`.
- 2026-12-29 — Sous-dossiers `game/assets/sheets/` (planches et polices) et `game/assets/maps/` (cartes), `assets/` accueillera les autres types de
  fichiers (demande de l'utilisateur) : habitude montrée par le guide et les jeux de
  départ, non imposée (accord de l'utilisateur).
- 2026-12-29 — Miniature : `game/cover.png`, 320×240, citée par `cover=` dans `cart.txt` et mise dans la cartouche. Pas de capture automatique : l'agent
  propose d'en faire une, ou la fait à la demande (décision de l'utilisateur). `icon=` accepte aussi un PNG.
- 2026-12-29 — Légende partagée des cartes (`tiles`) et images nommées (`image PLANCHE.NOM`) : construites, `docs/spec/pictures.md` ; texte d'origine dans le journal (P8b).
- 2026-12-29 — Tests d'un jeu : facultatifs, décrits dans `tests/TESTS.md` par l'agent ou par l'utilisateur, avec le résultat attendu quand c'est
  possible ; `fablecart test` lit ce fichier et compare (demandes de l'utilisateur). Un test sans commande `Run` est du texte libre, listé à part.
- 2026-12-29 — Format des fichiers validé par l'utilisateur, avec `assets/` ; Small Time publié avec son code (`source=open`).
- 2026-12-29 — Jeux complets dans `games/` et démos dans `demos/`, à la racine du dépôt, hors de `prototypes/` (décision de l'utilisateur).
  Un dossier par jeu et par démo, avec la structure d'un projet d'utilisateur validée sur Lantern Keep : `game/{cart.txt,sprites.txt,sounds.txt,assets/,src/}`,
  `tests/`. `out/`, `dist/` et `sdk/` sont fabriqués sur place, hors du dépôt.
- 2026-12-29 — Les mesures sur téléphone et les autres langages passent après la spécification v0, qui ne couvre que TypeScript et Rust, avec des
  limites mesurées sur PC (décisions de l'utilisateur). Étapes renumérotées dans l'ordre : P9 spécification v0 (ancienne P10), P10 fluidité sur les machines modestes, uConsole (CM4) puis
  téléphone (ancienne P9b), P11 autres langages (ancienne P9).
- 2026-12-29 — Un format de fichier dédié aux modèles en cubes (voxels) est ajouté au socle (décision de l'utilisateur) : `docs/spec/pictures.md`, texte d'origine dans le journal (P8b). Une seule pose par modèle ;
  les modèles animés seront étudiés ensuite.
- 2026-12-29 — Textures sur les cubes du sol (idée de l'utilisateur, essai validé) : `texture grass top=blocks.grass side=blocks.turf`, du nom d'une couleur.
  Rien ne change sans texture (condition de l'utilisateur). Au loin, de moins en moins de pixels, et non une couleur unie. Pas sur les modèles pour l'instant.
- 2026-12-29 — Des outils d'import faciliteront le travail plus tard, dont MagicaVoxel (`.vox`) (décision de l'utilisateur).
- 2026-12-29 — Corrections et ajouts décidés après la réécriture des deux jeux : construits, texte dans le journal (P8d). Plus tard : objets placés au pixel sur une carte, commande pour comparer deux versions d'un jeu.

## Règles

- Code, commentaires, messages et commits en anglais ; documents en français.
- Prototypes dans `prototypes/`, jamais repris tels quels dans la version finale : relus et nettoyés à l'étape P8h.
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

Construite. Format et limites : `docs/spec/pictures.md` ; cahier des charges d'origine : journal, P8b. Reste à confirmer par l'utilisateur au moment de P9.

**Fait quand :** une même démo, en Rust et en TypeScript, affiche une planche, une animation, une police, un changement de
palette et une même planche en deux listes de couleurs, charge puis libère un second fichier, sans code de découpage, avec les mêmes
empreintes dans les deux hôtes et après restauration d'un état ; une erreur dans `sprites.txt` donne le fichier et la ligne ;
l'utilisateur a vu la démo.

### ● P8c — Compléments du contrat avant les autres langages

- Manettes : `button("a", 2)` pour le joueur 2, joueur 1 par défaut ; boutons X, Y, L et R ajoutés ; manettes reconnues par le
  navigateur ; 4 touches de plus au clavier pour le joueur 1 ; entrées programmées et parties enregistrées pour 4 joueurs.
- Sauvegarde : `save(valeur)` remplace tout le bloc, `load()` ne rend rien la première fois. Un essai sans fenêtre part d'une
  sauvegarde vide, ou d'un fichier choisi.
- Fiche `cart.txt` dans le dossier du jeu : `id`, `title`, `author`, `icon`, `players`. Créée par `fablecart new`, avec un `id` tiré au
  hasard ; `fablecart build` l'ajoute s'il manque, et le dit. Titre et auteur changent sans perdre la sauvegarde. Titre et nombre de joueurs repris par la page et la liste des démos.

**Fait quand :** un jeu à deux joueurs se joue avec une manette et le clavier, et ses parties enregistrées se rejouent avec les mêmes
empreintes dans les deux hôtes ; les jeux actuels se compilent sans changement ; une
sauvegarde se relit après fermeture de la page et après une nouvelle version du jeu ; un jeu sans `id` en reçoit un à la compilation.

### ● P8d — Démos du README et du site

Demande de l'utilisateur du 2026-12-29. Reste le jeu écrit par un agent neuf.

- ✓ Jeux complets : Lantern Keep, Voxel Strike, Small Time.
- ✓ Small Time et Voxel Strike réécrits à l'identique, trois jeux dans `games/`, ajouts du socle, modèles et sols en cubes (journal, P8d).
- Juste après T6 de `plan-toolchains.md` (accord de l'utilisateur, 2026-12-30 ; avant : après les runtimes natives) : un agent neuf écrit un nouveau jeu de zéro, en partant de
  `fablecart-studio` comme un vrai joueur, ce qui essaie aussi le dépôt et l'installation. **Jeu choisi par l'utilisateur
  (2026-12-30) : le chat voleur de poissons**, vu de dessus, l'exemple du README.
  Idées gardées pour plus tard : course de karts à deux ; jeu de rythme.
- ✓ Démos techniques choisies par l'utilisateur, une par capacité, dans `demos/` : son, voxels, 2D simple, couleurs, plans, nuée (liste détaillée : journal,
  P8d). Objets en cubes et duel restent des essais ; labyrinthe 3D plus tard.
- Bannière avec `tools/build_images.py` : l'étagère, sept cartouches (trois jeux, quatre démos), choisie par l'utilisateur parmi six (2026-12-29).

**Fait quand :** chaque démo est validée par l'utilisateur ; les jeux réécrits se gagnent encore ; README, site et bannière ne montrent que celles-là.

### ✓ P8e — Souris

Demande de l'utilisateur du 2026-12-29, étude dans `study-mouse.md`. Clics lus comme des boutons, curseur dessiné par la console et remplaçable par un
sprite, `mouse=yes` dans `cart.txt`, souris tenue par le jeu (capture). Essais : Sound Room, et `look/` à la première personne. Bouton plein écran de la page.

**Fait quand :** Sound Room se joue à la souris, une partie enregistrée se rejoue à l'identique dans les deux hôtes, et l'utilisateur a jugé le retard du
curseur, la capture et le plein écran dans son navigateur.

### ✓ P8f — Messages de débogage

Demande de l'utilisateur, 2026-12-29 : `log()` n'écrit rien sans la ligne `debug=yes` dans `cart.txt`, partout, `fablecart run` compris : l'agent la met pendant qu'il
cherche une erreur. Bloqué par la console elle-même, dans les deux hôtes. `fablecart build` avertit d'un jeu publié avec `debug=yes`.

**Fait quand :** un jeu sans `debug=yes` n'écrit rien dans un navigateur, un essai le prouve, et guide, fiches et avertissements le disent.

### ○ P8g — Le nom des boutons du joueur

Idée acceptée par l'utilisateur le 2026-12-30, après l'essai sur l'uConsole : l'écran titre de Voxel Strike dit « RIGHT SHIFT » alors que le joueur a un bouton Select.
Aujourd'hui, chaque jeu écrit les noms des touches en dur. La console, qui sait avec quoi l'on joue, donnerait le bon nom : touche du clavier, bouton de la manette
branchée, et **touche choisie par le joueur si l'on propose plus tard de changer les touches**. Même contrat dans le navigateur et dans les runtimes natives.

C'est un ajout au contrat, donc avant P9. À trancher avec l'utilisateur :

1. Forme : une fonction qui rend le nom (`button_name("select")`), ou une marque dans le texte que la console remplace en dessinant.
2. Même partie, mêmes images : le nom change d'un joueur à l'autre. Il ne doit pas pouvoir changer le déroulement d'une partie rejouée, et les tests gardent toujours
   le même nom.
3. Place à l'écran : un nom va de « X » à « RIGHT SHIFT ». Longueur maximale, ou petit dessin de taille fixe ?
4. Quel appareil nommer quand le clavier et une manette servent ensemble : le dernier utilisé ? Et le joueur 2 ?

Ensuite : les trois jeux, les démos et les modèles pour l'agent s'en servent.

**Fait quand :** le même jeu affiche le bon nom au clavier et à la manette, une partie rejouée donne le même déroulement, et aucun de nos jeux n'écrit plus un nom de touche.

### ✓ P8h — Déménager de `prototypes/` à `software/`

Accord de l'utilisateur, 2026-12-30. Après T5c et avant T6 de `plan-toolchains.md` : le chat voleur (P8d) essaie ainsi le code déménagé (sa demande), et les scripts de T6 ne sont écrits qu'une fois.

Détail et organisation : `plans/journal.md` (P8h) et `software/README.fr.md`.

- Supprimés, l'historique de git les garde : essais jetables et mesures. `p10-speed` (scènes du benchmark, mesures sur un petit ordinateur), `p11-window`, `p12-isolated`, `p13-boot` et `p14-menus` partent à la fin de D3, une fois refaits, et `prototypes/` avec eux.

**Fait quand :** tout ce que la console utilise est dans `software/`, `tools/check.sh` et l'archive n'ont plus besoin de `prototypes/`, et les empreintes n'ont pas changé.

### ○ P8i — La page de jeu dans un site

Après le chat voleur (P8d), dans la version qui suit la 0.1.1 (accord de l'utilisateur, 2026-12-31). Besoins de la session du site, qui ouvre la page de jeu dans une iframe de même origine :

- un affichage pour un site : l'image remplit le cadre, avec le message de la souris et le plein écran, sans les lignes techniques ni les touches. Charger `console-style` avant ; garder un moyen de demander le plein écran depuis la page parente ;
- un signal à la page parente, par `postMessage` vers la même origine : `{ from: "fablecart", state: "started" }` après la première image dessinée, même sans le focus ; `state: "stopped"` avec `message` (500 caractères au plus) pour toute fin
  anormale, une seule fois, et plus rien après. La ligne d'erreur de la page n'est cachée que si le signal est parti ;
- la langue des quelques textes par un paramètre, `lang=fr` ;
- **pause du joueur**, la même dans tous les lecteurs (demande de l'utilisateur, 2026-12-31) : quand le jeu perd le focus, par Échap, par Start + Select tenus une seconde, par un bouton, ou à la demande de la page
  parente. Image figée et assombrie, son éteint, reprise par un clic ou une touche qui ne compte pas dans le jeu, sans rattraper le temps passé. Le jeu n'en sait rien : aucune nouvelle fonction. Jamais dans
  les essais rejoués ou mesurés. Échap peut rester au navigateur : perdre la souris ou le plein écran met aussi en pause ;
- ni script, ni `onerror`, ni style écrits dans `index.html`, pour une politique de sécurité stricte. Le message quand un bloqueur refuse un fichier doit continuer de marcher.

**Fait quand :** la pause marche par chacun de ces moyens et une partie mise en pause se rejoue à l'identique ; dans Chrome et Firefox, une page d'essai reçoit `started` puis `stopped` d'un jeu qui plante, d'une cartouche refusée et d'un fichier absent, sous une politique de sécurité stricte ; ouverte seule, la page n'a gagné que la pause.

### ○ P8j — `fablecart login` et `fablecart publish`

Après P8i, dans la même version (accord de l'utilisateur, 2026-12-31). L'API est décrite dans le projet du site, relue le 2026-12-31.

- `login` : la personne tape sa clé elle-même, dans un terminal, sans qu'elle s'affiche ; gardée dans son compte, jamais montrée à l'agent. `logout` l'efface.
- `publish` : construit, vérifie le titre et les 8 Mo, joue la cartouche finale et ses tests, demande au site un envoi d'essai, montre l'adresse, et n'envoie un nouveau jeu qu'après l'accord de la personne.
- **Catégorie** (accord de l'utilisateur, 2026-12-31) : ligne facultative `category=game` ou `demo` dans `cart.txt`, `game` quand elle manque ; liste fermée, vérifiée par `fablecart build`. Pas de genres. Nos démos
  reçoivent la ligne ; fiches, guides des agents et `tools/site/games.json` suivent. L'agent n'écrit `demo` que si on lui demande une démo.
- 8 Mo au plus dans `fablecart build` aussi, comme le dit déjà la fiche des cartouches.
- **Essai commun avec la session du site** (demande de l'utilisateur) : prévenir cette session avant, et attendre qu'elle dise que le site local est prêt, avec sa page de jeu. `login` et `publish` acceptent une autre adresse, en http
  vers `localhost` seulement. L'utilisateur crée son compte d'essai juste avant. À lui demander alors : essayer avec une archive locale, avant de publier la version.

**Fait quand :** le chat voleur part de ce PC avec la vraie commande et se joue sur le site local ; un jeu qui plante n'est pas envoyé ; un refus dit quoi corriger.

### ○ P9 — Bilan et spécification v0

Après D3 et D5 de `plan-desktop-app.md` : la console avec fenêtre marche sous Linux et sous Windows avant la v0 (décision de l'utilisateur, 2026-12-31).

Correction de l'étude d'après les mesures faites sur PC, puis documents d'architecture et de spécification : contrat, cartouche,
plans, son, limites, états, librairies, outils pour agents.

Préparer le gel de `console_v0` (décision du 2026-12-30, `PLAN.md`) : relire chaque fonction et chaque coût avant de les figer, écrire dans la spécification ce qui peut encore s'ajouter, et
commencer la collection d'anciennes cartouches, avec les empreintes de leurs images et de leurs sons, rejouée par `tools/check.sh`.

Avant la v0 aussi (défauts signalés par la session du site, 2026-12-31) :

- le cœur de la console ne déclare pas de maximum de mémoire : une cartouche piégée peut le faire grandir, jusqu'à 4 Go en théorie, aussi chez le joueur. Mesurer nos jeux en marche, puis fixer un maximum, et prévenir la session du
  site avant : elle en écrit déjà un elle-même ;
- le contrôle d'une cartouche par le cœur accepte une fonction de `console_v0` qui n'existe pas ; seul le lancement la refuse. À refuser dès le contrôle.

La spécification se valide sur le code de `software/` (P8h) ; `prototypes/` n'existe plus depuis la fin de D3.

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

Ensuite, `fablecart run` prévient l'agent quand un jeu dépasse le budget de cette machine, calculé d'après le rapport de vitesse mesuré avec le PC.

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
- 2026-12-28 — P1 à P7 faites : contrat, TypeScript, retour en arrière, plans, librairie voxel et son, identiques en natif et en navigateur (détail : journal)
- 2026-12-28 et 29 — P8, P8b, P8c : Voxel Strike, Small Time et Lantern Keep écrits par des agents neufs, dépôt et site publiés, format revu et validé (détail : journal)
- 2026-12-29 — P8d lancée : deux agents neufs réécrivent Voxel Strike et Small Time à l'identique, comparés image par image à l'original
- 2026-12-29 — P8d : corrections et six ajouts du socle, modèles en cubes, trois jeux dans games/, images identiques ; 261 essais réussis
- 2026-12-29 — P8d : textures sur les sols en cubes construites ; sans texture, mêmes images et même vitesse ; 269 essais réussis
- 2026-12-29 — P8d : six démos dans demos/, bannière, README et site refaits ; mêmes images dans les deux hôtes ; à valider par l'utilisateur
- 2026-12-29 — P8d : démos validées par l'utilisateur, bannière « étagère » choisie parmi six ; site séparé en jeux et démos, avec ce que chacune montre
- 2026-12-29 — P8e : souris, curseur, capture et plein écran construits, validés par l'utilisateur ; Sound Room à la souris ; 348 essais réussis
- 2026-12-29 — P8e : panne en ligne corrigée (fichier refusé par un bloqueur de publicités), un dossier par version du site ; P8f ajoutée
- 2026-12-29 — P8f faite : sans debug=yes dans cart.txt, aucun message d'un jeu ne sort de la console ; 354 essais réussis
- 2026-12-30 — P8g ajoutée au plan : le jeu affiche le nom des boutons du joueur, manette ou touches choisies (accord de l'utilisateur)
- 2026-12-30 — P9 : préparer le gel de console_v0 et la collection d'anciennes cartouches
- 2026-12-30 — Ordre accepté : T5c, T6, nouveau jeu par un agent neuf depuis fablecart-studio, D3, P8g, puis P9.
- 2026-12-30 — P8d : nouveau jeu choisi par l'utilisateur, le chat voleur de poissons.
- 2026-12-30 — P8h ajoutée : déménager de prototypes/ à software/ avant D3 ; prototypes/ supprimé à la fin de D3 (accord de l'utilisateur).
- 2026-12-30 — P8h avancée avant T6 : le chat voleur essaiera le code déménagé (demande de l'utilisateur).
- 2026-12-30 — P8h : organisation de software/ acceptée ; headless devient une partie de la commande fablecart.
- 2026-12-30 — P8h faite : le code de la console est dans software/, headless a disparu, images et sons identiques, 492 essais réussis.
- 2026-12-31 — P8i ajoutée : la page de jeu dans un site (affichage, signal, langue, sans script dans la page), pour la version après la 0.1.1.
- 2026-12-31 — P8j ajoutée : fablecart login et publish, après P8i, avec un essai commun avec la session du site.
- 2026-12-31 — P8i complétée : pause du joueur, la même dans tous les lecteurs, sans que le jeu le sache.
- 2026-12-31 — P8j complétée : category=game ou demo dans cart.txt, pour la version après la 0.1.1.
- 2026-12-31 — Ordre : P8d, P8i, P8j, D3, D5 (Windows), P8g avant la fin de D3, P9.

## Reprise

*Mise à jour : 2026-12-31*

- **Où on en est :** P8h faite ; le code de la console est dans `software/`. Version 0.1.1 en cours de publication (T5b de `plan-toolchains.md`).
- **En cours, non terminé :** voir la Reprise de `plan-toolchains.md`.
- **Prochaine action :** T6 (`fablecart-studio`), puis dans l'ordre : chat voleur (P8d), P8i, P8j, version suivante et essai commun avec le site, D3 et D5 de `plan-desktop-app.md`, P8g avant la fin de D3, puis P9.
- **En attente de l'utilisateur :** lire `docs/guide/play-a-game.fr.md` et `docs/guide/install.fr.md` ; essayer une vraie manette dans le navigateur ; avis sur Small Time et sur le retard du son ; choix de P8b à P8e à confirmer à P9.
