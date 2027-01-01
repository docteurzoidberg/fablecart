---
kind: plan
status: in-progress
created: 2026-12-29
study: study-desktop-app.md
updated: 2027-01-01
---
# Plan : Runtime native : jouer et créer sans navigateur

État des étapes : ○ à faire · ● en cours · ✓ fait · ✗ abandonné

## Objectif

Une application pour Linux, Windows et Mac qui ouvre un jeu en fenêtre ou en plein écran, sans navigateur, et qui montre ce qu'il contient : sprites,
planches, cartes, palettes, sons (demande de l'utilisateur, 2026-12-29). Le navigateur reste, pour le site et là où la fenêtre n'existe pas.

## Décisions

- 2026-12-29 — L'étude prévoyait une application de bureau « plus tard » (D8) : elle a maintenant son plan (demande de l'utilisateur).

- 2026-12-29 — Une étude passe avant tout code (décision de l'utilisateur). Les quatre orientations ci-dessous lui conviennent ; l'étude les confirme ou
  les corrige.
- 2026-12-29 — Le jeu tourne isolé du système, dans un processus séparé et privé de droits (décision de l'utilisateur). L'étude dit comment sur chaque
  système et ce que cela coûte en fluidité ; l'essai D1 le vérifie.

Demandes de l'utilisateur pour l'étude D0 (2026-12-30), à compléter avec ses prochains messages :

- Démarrée sans cartouche en paramètre, la runtime affiche un menu.
- Entrées du menu : « Ouvrir » une cartouche ; « Online », la liste des cartouches hébergées sur le site, quand le site permettra d'en envoyer et aura un catalogue
  (`history/study-website.md`) ; « Options » ; « Quitter ».
- **Suite jusqu'à D5b sans attendre** (utilisateur, 2026-12-31) : D3d, D3e, D3f, D5, D5b à la suite. Les questions qui viennent en route sont gardées dans « En attente » de la Reprise et tranchées ensemble
  avant de publier la 0.2.0. La branche `window` peut être envoyée sur GitHub pour ses essais, sans publier de version. Première ouverture dans une fenêtre, pas en plein écran. Écrans d'ONLINE acceptés.
- **Online sans `curl`, et multiplateforme** (demande de l'utilisateur, 2026-12-31) : la runtime parle elle-même au site, avec une bibliothèque Rust (`ureq`) et les certificats du système ; rien de propre à Linux dans
  cette partie. La langue du joueur vient de SDL. Adresse du site au choix avec `--site`.
  Même bibliothèque pour `update`, `login` et `publish` (accord de l'utilisateur, 2026-12-31) : code commun dans `software/net`. Sur Mac, certificats de Mozilla fournis avec la console, car
  les bibliothèques d'Apple manquent quand on compile sous Linux.
- **Online dès la 0.2.0** (utilisateur, 2026-12-31) : le site ouvre dans un jour ou deux ; le code est prêt avant, pour ne pas refaire une version. Si le site ne répond pas, l'écran le dit.
- **Validation de la 0.2.0** (utilisateur, 2027-01-01) : les pastilles des menus montrent les vraies touches de ce que tient le joueur ; leurs noms restent en anglais ; choisir ses touches viendra plus tard ;
  le site n'affiche rien de `languages=` pour l'instant. OPTIONS : « FPS » au lieu de « PICTURES SHOWN », « BOOTSPLASH » au lieu de « START ANIMATION », et un écran « CONTROLS » qui règle ce qui ouvre le menu en
  jeu et liste les touches, où on les assignera. Fenêtre vue et entendue sur son Windows : « nickel ».
- **Une archive pour Windows ARM dès la 0.2.0** (utilisateur, 2027-01-01), au lieu de laisser un jeu lire le registre sur ces ordinateurs. L'archive PC y dit laquelle prendre, au lieu d'ouvrir le navigateur.
- Pendant un jeu, un **menu dédié**, différent de celui du démarrage : « Save » et « Load » d'un état de la console (pas la sauvegarde du joueur) ; « Outils », avec un
  visualisateur de planches et un outil pour la musique, tous deux à faire plus tard (étapes D6 et D7).
  À trancher dans l'étude : la touche et la combinaison de manette, le nombre d'états gardés, les autres entrées (reprendre, recommencer, quitter le jeu), ce que
  montrent les outils d'un jeu publié. À savoir : un état ne se recharge que dans la cartouche exacte qui l'a fait ; une nouvelle version du jeu le refuse.
- Animation de démarrage dans le style d'un BIOS, ajoutée au socle, donc la même dans le navigateur et en natif. À concevoir avec l'utilisateur. Rejoint son idée du
  2026-12-29 (`PLAN.md`, G3) : montrer le chargement dans l'image de la console. À respecter : elle passe avant l'image 0 du jeu, sans changer une partie rejouée.

Propositions de Claude, toutes acceptées par l'utilisateur (2026-12-30) :

- Première version : tout se fait à la manette, choix d'une cartouche compris ; « Open » montre les jeux avec leur jaquette, les derniers joués d'abord ; le menu en jeu a aussi
  « Continue », « Restart », « Options » et le retour au menu principal ; plusieurs états par jeu, avec une petite image et la date ; « Report a problem » écrit la partie
  jouée dans un fichier que l'agent rejoue ; un jeu qui plante donne un message clair, puis le menu ; pas de mise en veille pendant une partie à la manette.
- Plus tard : rechargement automatique d'un jeu recompilé ; retour en arrière de quelques secondes (mémoire à mesurer) ; capture d'écran et courte vidéo.
- Écartés au début : filtres d'écran, jeu à plusieurs en réseau.
- Menus dessinés par la console elle-même, en 320×240, dans le style de l'animation de démarrage ; ils peuvent alors servir aussi dans le navigateur.

Réponses de l'utilisateur aux questions de cadrage (2026-12-30) :

- Q1 — Linux (PC et ARM) d'abord, puis Windows, puis Mac (étape D5b, décision du 2026-12-31).
- Q2 — Les jeux viennent du dépôt du joueur s'il est présent (étape T6 de `plan-toolchains.md`), sinon du dossier où la runtime est lancée. Avec leurs jaquettes.
- Q3 — Menu en jeu : Échap, ou Start + Select tenus une seconde ; modifiables dans les options.
- Q4 — Les outils (planches, musique) **modifient** les fichiers du jeu. Ils n'existent que si le jeu est lancé depuis le dépôt du joueur, avec ses sources. Un jeu
  publié n'a pas d'outils. Remplace l'orientation « regarder et écouter seulement » du 2026-12-29.
- Q5 — Animation de démarrage : une fois au lancement, environ 2 secondes, passée avec un bouton ; dans le navigateur, pendant le chargement du jeu.

Réponses de l'utilisateur aux questions de l'étude (2026-12-30) :

- Q1 — Rust et SDL. SDL3, compilé dans le programme (voir l'étude).
- Q2 — Outils faits d'abord pour la souris ; la manette suffit pour regarder et écouter.
- Q3 — Les outils passent en **deuxième phase**, quand la runtime marche sous Linux (x86 et ARM) et sous Windows.
- Q4 — Quatre états par jeu, plus un automatique en quittant.
- Q5 — Le navigateur reçoit aussi l'animation et le menu en jeu, plus tard ; pas la liste des jeux.
- Q6 — On commence maintenant, avant P8g et le nouveau jeu. Remplace le « Moment » ci-dessous.

Animations de démarrage (D2, commencée en parallèle de D1 à la demande de l'utilisateur, 2026-12-30), avec un son qu'on reconnaît entre mille. Maquettes dans
`prototypes/p13-boot`, en cartouche pour les essayer vite ; la retenue sera réécrite dans le cœur, avec le synthétiseur de la console et aucun fichier.

- **Retenue : 1 CHECK** (décision de l'utilisateur, 2026-12-30). Processeur, image, son et cartouche répondent chacun par une note (ré, la, sol, ré), puis l'accord et le nom. Les quatre
  autres maquettes sont abandonnées ; elles partiront avec `prototypes/p13-boot` quand le cœur aura la sienne.

Orientations :

- **`fablecart play`** (accord de l'utilisateur, 2026-12-31) : ouvre la fenêtre par défaut dès qu'elle existe ; le navigateur avec une option, ou en secours là où la
  fenêtre n'existe pas encore. Option `--browser`, la même sur tous les systèmes ; pas d'option `--window` (décision de l'utilisateur, 2026-12-31).
- **Branches** (accord de l'utilisateur, 2026-12-31) : D3 et D5 passent avant la version suivante, sur la branche `window`. `next` garde de quoi publier une 0.1.2 à tout moment, si le site a besoin
  de la pause plus tôt. Avec P8g dans D3, la version qui porte la fenêtre est la 0.2.0.
- **Moment** : D3 et D5 avant la v0 ; D4 et les outils (D6 à D8) après.
- **NixOS** (accord de l'utilisateur, 2026-12-30 ; remplace la décision du 2026-12-29) : pas de paquet, l'uConsole prend la même archive que les autres Linux ; rien de propre à NixOS dans ce
  dépôt. La fenêtre a besoin des bibliothèques du système : en donner la liste au projet NixOS de l'uConsole, qui les rend visibles (essai SDL3 du 2026-12-30). À prévoir dans la runtime : la veille de l'écran
  pendant le jeu, car la manette ne compte pas comme une activité ; pas d'OpenGL récent (3.1 au plus, à vérifier).
- **Boutons** (accord de l'utilisateur, 2026-12-30) : le jeu affiche le nom des boutons de la manette branchée, ou des touches choisies par le joueur si l'on propose de
  les changer. Contrat : étape P8g de `plan-prototypes.md`.
- **30 images montrées par seconde, au choix du joueur** (accord de l'utilisateur, 2026-12-30) : option de la runtime pour économiser la batterie. Le jeu calcule toujours
  ses 60 images et garde sa vitesse ; une image sur deux n'est pas montrée. À ne pas confondre avec le `fps=30` de l'auteur (V5 de `history/plan-virtual-speed.md`). Gain
  inconnu, sans doute petit (montrer prend 1 à 2 ms, calculer 8 à 14) : mesurer la consommation sur batterie, à 60 et à 30, avant de garder l'option.
- **Technique** : fenêtre native en Rust autour du cœur existant, plutôt qu'une page web emballée (Tauri, Electron). Le cœur, les cartouches et le son
  calculé tournent déjà en natif, sans fenêtre, sous Linux ; il manque la fenêtre, la sortie son et les manettes.

## Règles

- Même cœur, mêmes images et mêmes sons que dans le navigateur : les empreintes d'une partie rejouée sont identiques.
- Agrandissement toujours entier : pixels carrés et nets.
- Aucun compte de développeur payant, signature ou publication sans l'accord de l'utilisateur.
- Code dans `software/`, pas dans `prototypes/`, sauf l'essai D1.

## Étapes

### ✓ D0 — Étude

Document `plans/study-desktop-app.md`, sans code, avec ses sources :

- fenêtre native en Rust ou page web emballée : taille, fluidité, son, manettes, ARM 64 bits, entretien ; bibliothèques possibles et leur licence ;
- interface du visualisateur : dans la même fenêtre ou à part, et avec quelle bibliothèque ;
- ce que font les autres consoles (TIC-80, PICO-8, Pyxel, WASM-4) pour leur version de bureau ;
- sécurité (demande de l'utilisateur, 2026-12-29) : un jeu malveillant ne doit rien pouvoir exécuter sur la machine. Ce que le moteur garantit, ce que
  notre code doit garantir (lecture des images, sons, cartes et textes de la cartouche), failles passées de wasmtime et mises à jour, moyens d'isoler
  le processus du jeu sous Linux, Windows et Mac, essais avec des cartouches abîmées au hasard, compilation d'un projet Rust reçu d'un inconnu ;
- ce qui se montre d'une cartouche publiée dont les sources sont cachées ;
- paquets, avertissements et signatures sous Windows et Mac, avec les coûts ; lien avec l'installation de la commande `fablecart`.

**Fait quand :** l'utilisateur a lu l'étude et validé les choix, et les étapes suivantes sont corrigées en conséquence.

Première phase : la runtime, sous Linux puis Windows.

### ✓ D1 — Un jeu dans son processus isolé

Essai dans `prototypes/` : une fenêtre SDL et, à part, un processus sans droits qui contient wasmtime, le cœur et la cartouche. Image, son et boutons passent par une mémoire partagée.
Landlock et seccomp sous Linux (le noyau de l'uConsole, 6.12, a Landlock). Mesurer ce que l'isolement coûte, sur le PC et sur l'uConsole, face à l'essai `p11-window`.

**Fait quand :** les trois jeux complets se jouent aussi bien que dans `p11-window` sur l'uConsole ; un programme d'essai placé dans le processus du jeu n'ouvre ni fichier, ni connexion, ni
autre programme ; un jeu qui plante laisse la fenêtre en vie ; les mesures sont notées.

### ✓ D2 — Maquettes du démarrage et des menus

Plusieurs animations de démarrage façon BIOS, menu principal, liste des jeux et menu en jeu, dessinés en 320×240 avec les fonctions de la console, visibles dans le navigateur.

**Charte graphique** (demande de l'utilisateur, 2026-12-30) : une seule pour toutes les interfaces, animation, menus, outils, site et schémas. Elle est écrite dans le skill
`console-style`, relu avant de dessiner. Les maquettes de menus la suivent toutes et ne diffèrent que par la disposition.

**Menus** : disposition **LIST** (choix de l'utilisateur, 2026-12-30), mots à gauche et grande image à droite ; maquettes dans `prototypes/p14-menus`. **CHECK** prend les couleurs de la charte (accord
du même jour) : mêmes mouvements et mêmes sons, fond bleu nuit et nom crème. Les deux seront réécrits dans le cœur (D3).

**Icône de Fablecart** (demande de l'utilisateur, 2026-12-30), choisie le même jour : cartouche rouge, étiquette sombre, F en dégradé du jaune au bleu (variante 1C) ; une seule pour la runtime (menu rofi de l'uConsole, raccourcis Linux, Windows et Mac) et pour le site (favicon). Dessinée en
32×32, avec une version 16×16 retouchée à la main. **Faite** : `tools/build_icon.py` écrit `assets/icon` (PNG de 16 à 512, `.ico`, `.icns`), et la place dans la page qui joue ; `tools/build_site.py` en fait le favicon.
Le raccourci est créé par `fablecart setup` (T6 de `plan-toolchains.md`).
Les pages de jeu gardent l'icône du jeu, et prennent celle de Fablecart quand il n'en a pas.

**Fait quand :** l'utilisateur a choisi une animation, un style de menus et une icône.

### ✓ D3 — Runtime complète sous Linux

Après P8h de `plan-prototypes.md`, T6 de `plan-toolchains.md` le chat voleur (décisions du 2026-12-30), P8i et P8j : elle s'essaie sur le vrai dépôt des joueurs, `fablecart-studio`.

Démarrage, menu principal, jeux du dépôt du joueur ou du dossier courant avec leurs jaquettes, menu en jeu, états, sauvegarde du joueur, jusqu'à 4 joueurs, souris, réglage des boutons,
plafond d'images, plein écran, pas de mise en veille, message quand un jeu plante. Icônes et jaquettes lues dans le processus sans droits. Le nom des boutons vient de P8g
(`plan-prototypes.md`), à faire avant la fin de cette étape. Le code va dans `software/`, où P8h a mis le cœur.
À la fin de cette étape, `prototypes/` est supprimé ; les essais d'isolement et de pannes de `p12-isolated` passent avant dans `software/`, car D5 les rejoue sous Windows.

`fablecart play` ouvre cette fenêtre au lieu du navigateur (voir Orientations) ; le guide, les fiches et l'`AGENTS.md` des joueurs changent avec.

Pause : mêmes règles que dans la page de jeu (P8i de `plan-prototypes.md`) ; perdre le focus met en pause, et le menu en jeu s'ouvre par ses deux gestes (Q3).

Ouverture des jeux (accord de l'utilisateur, 2026-12-30) : traduire un jeu TypeScript en code machine prend 7 s sur l'uConsole, contre 1 s pour Voxel Strike. Or tous ces jeux
contiennent le même moteur, à l'octet près.

- Le moteur est traduit **à l'installation et à la mise à jour**, sur l'ordinateur du joueur, seul et avec la bibliothèque voxel ; un jeu qui le contient est reconnu à l'empreinte de ses
  octets. L'archive ne grossit pas, et rien n'est traduit pour un autre processeur (accord de l'utilisateur, 2026-12-31 ; avant : livré déjà traduit dans la runtime). Si cela échoue,
  l'installation réussit quand même et le premier jeu le fait.
- Tout autre code est traduit à la première ouverture, puis gardé. Ce qui est gardé ne se charge que dans le processus fermé.
- Jamais de code machine dans une cartouche : elle ne tournerait plus partout, et il échapperait à la liste fermée de fonctions.
- Mesurer l'ouverture et la taille ajoutée, sur le PC et sur l'uConsole.

Découpage (2026-12-31), chaque morceau essayé avant le suivant :

- **D3a** — la fenêtre joue un jeu dans son processus sans droits : `software/window`, clavier, manettes, souris, sauvegarde du joueur, pause, enregistrement de la partie, message quand le
  jeu plante ; `fablecart play` l'ouvre, `--browser` garde la page, qui sert aussi de secours. Essais d'évasion et de pannes dans `tools/check.sh`.
- **D3b** — ouverture rapide : moteur TypeScript traduit à l'installation, autre code gardé après la première ouverture.
- **D3c** — démarrage CHECK, menu principal, liste des jeux avec jaquettes, dessinés par le cœur ; version du jeu vérifiée avant de l'ouvrir.
- **D3d** — d'abord le menu en jeu et les états, ensuite les options (boutons, images par seconde, plein écran) et la veille de l'écran.
- **D3e** — nom des boutons (P8g) et langue du joueur donnée au jeu (`study-game-languages.md`), réponses de l'utilisateur du 2026-12-31.
- **D3f** — archives Linux avec la fenêtre, compilation chez GitHub, essai sur l'uConsole, fiches et guide, fin de `prototypes/`.

**Fait quand :** sur le PC et sur l'uConsole, l'utilisateur lance la runtime sans cartouche, choisit un jeu, joue, sauve un état et revient au menu, sans toucher au clavier.

### ○ D4 — Signaler un problème, recharger

« Report a problem » : état de départ, boutons et image du moment dans un fichier que `fablecart` rejoue. Rechargement quand le jeu est reconstruit.

**Fait quand :** un problème vu par le joueur se retrouve à l'image exacte par l'agent, y compris après un « Load ».

### ● D5 — Windows et paquets

Juste après D3, avant D4 et avant la v0 (P9 de `plan-prototypes.md`) : décision de l'utilisateur, 2026-12-31.

Même runtime sous Windows, isolée par AppContainer. Archives Linux (x86-64, ARM 64 bits) et Windows : la runtime seule pour jouer, et la même dans la console
complète pour créer (décision du 2026-12-30, `plan-toolchains.md`). Lien avec la commande `fablecart` : étapes T5a et T5b de `plan-toolchains.md`. Commencer par l'essai d'isolement, seul point jamais essayé sous Windows.

**Fait quand :** la runtime joue les trois jeux sur un vrai Windows, avec les mêmes essais d'isolement que D1.

### ● D5b — Mac

Juste après D5, sans retenir la 0.2.0 si elle coince (accord de l'utilisateur, 2026-12-31). Compilée et essayée sur les Mac de GitHub, Apple et Intel ; personne n'a de Mac pour la regarder.

- Commencer par l'isolement, avec le bac à sable d'Apple : vérifier dans sa documentation que la fonction, déclarée dépassée, reste utilisable. S'il ne tient pas, pas de fenêtre sur Mac.
- La fenêtre s'ouvre par défaut, comme ailleurs. Si elle marche mal, le joueur prend `--browser` et ouvre une « issue » : le dire dans le guide et dans les notes de version, qui annoncent aussi
  qu'elle n'a pas été essayée par une personne.
- Mémoire partagée sans `memfd`, icône et nom dans le Dock.

**Fait quand :** sur les deux Mac de GitHub, image, partie rejouée, sauvegarde, évasions et pannes passent les mêmes essais que sous Linux.

Deuxième phase : les outils, seulement dans le dépôt du joueur, avec les sources.

### ○ D6 — Outil pour les planches

Règles d'écriture des fichiers : voir l'étude, partie 4. Dessin dans une planche texte avec la palette du jeu, zoom, animations. Ensuite : PNG, cartes, palettes.

**Fait quand :** un dessin changé dans l'outil se voit dans le jeu, le fichier garde ses commentaires, et un fichier changé par l'agent n'est jamais écrasé.

### ○ D7 — Outil pour la musique

Écouter chaque piste de `sounds.txt`, changer notes et tempo, voir la lecture avancer. Ensuite : réglage des sons, nouvelle piste.

**Fait quand :** une musique changée dans l'outil s'entend dans le jeu, avec les mêmes garanties que D6.

### ○ D8 — Retour en arrière, captures et vidéos

Mesurer d'abord sur l'uConsole le temps d'écriture d'un état.

**Fait quand :** les trois marchent sur le PC et sur l'uConsole, ou l'obstacle est décrit et soumis à l'utilisateur.

« Online » se fait dans D3d (décision du 2026-12-31) : la liste du site, le téléchargement et les mises à jour.

## Suivi

Une ligne par étape (le résultat) ; le détail va dans `plans/journal.md`.

- 2026-12-29 — plan créé.
- 2026-12-30 — l'utilisateur donne ses demandes pour l'étude D0, avancée avant P9
- 2026-12-30 — demandes de l'utilisateur et propositions acceptées notées dans les Décisions
- 2026-12-30 — questions de cadrage tranchées ; les outils modifieront les fichiers du jeu, seulement dans le dépôt du joueur
- 2026-12-30 — étude écrite, six questions posées
- 2026-12-30 — D0 faite : étude validée ; runtime Linux puis Windows d'abord, outils en deuxième phase ; départ immédiat
- 2026-12-30 — D2 : animation de démarrage choisie, CHECK ; reste les menus
- 2026-12-30 — D3 : moteur TypeScript traduit d'avance dans la runtime, pour ouvrir ces jeux sans attendre (7 s sur l'uConsole aujourd'hui)
- 2026-12-30 — D1 faite : jeu isolé aussi fluide que sans isolement sur l'uConsole (0,2 ms par image), 13 évasions refusées, 5 pannes sans perdre la fenêtre
- 2026-12-30 — D2 : une icône pour la runtime et le site, quatre propositions montrées à l'utilisateur
- 2026-12-30 — D2 : icône choisie, variante 1C (cartouche rouge, F en couleurs sur étiquette sombre)
- 2026-12-30 — D2 : icône produite dans tous les formats, posée sur le site et la page de jeu
- 2026-12-30 — D2 : charte graphique (skill console-style) et trois dispositions de menus à essayer (p14-menus)
- 2026-12-30 — D2 faite : menus LIST, charte graphique, CHECK aux couleurs de la charte
- 2026-12-31 — D3 complétée : pause à la perte du focus, comme dans la page de jeu.
- 2026-12-31 — D5 (Windows) passe juste après D3, avant la v0 (décision de l'utilisateur).
- 2026-12-31 — Décidé : `fablecart play` ouvrira la fenêtre par défaut, le navigateur en option ou en secours (D3).
- 2026-12-31 — Ordre : D3 et D5 avant la version suivante, sur la branche window ; une 0.1.2 reste possible depuis next.
- 2026-12-31 — D5b ajoutée : fenêtre sur Mac juste après D5, essayée sur les Mac de GitHub ; --browser partout, pas de --window.
- 2026-12-31 — D3a faite : fenêtre validée par l'utilisateur avec Cat Burglar (image, son, pause, progression) ; reste une vraie manette à essayer.
- 2026-12-31 — Descriptions par langue et D3a commitées sur window ; D3b commencée.
- 2026-12-31 — D3b faite : jeux TypeScript ouverts en 0,07 s sur PC, moteur traduit à l'installation ; durée de celle-ci sur l'uConsole à mesurer en D3f.
- 2026-12-31 — D3c écrite et vérifiée (598 essais) : CHECK, menu, liste avec jaquettes, retour au menu après un jeu. Attend l'avis de l'utilisateur avant le commit.
- 2026-12-31 — D3d, première partie écrite : menu en jeu (continuer, sauver, reprendre, recommencer, quitter), quatre états et un automatique.
- 2026-12-31 — D3d : écrans acceptés par l'utilisateur ; défaut des imports corrigé dans la page et le cœur (la 0.1.1 est touchée)
- 2026-12-31 — Commits sur window : correction des imports (aussi sur next), D3c, première partie de D3d ; rien n'est envoyé
- 2026-12-31 — D3d : ONLINE écrit et essayé (site local, vrai site en lecture) ; plus de curl, réseau commun dans software/net
- 2026-12-31 — D3d et D3e écrites et vérifiées ; D3f : archives Linux avec la fenêtre, essayées sur PC ; D5 : jeu enfermé sous Windows, 14 tentatives refusées
- 2026-12-31 — D3f : archive ARM essayée sur l'uConsole, trois jeux fluides, installation en 5 s ; prototypes/ supprimé, mesures dans tools/speed
- 2027-01-01 — Troisième passage chez GitHub : cinq ordinateurs sur six réussis ; Windows ARM refuse les jeux, archive propre à ce processeur en cours
- 2027-01-01 — D5 : archive Windows ARM essayée chez GitHub, jeu lancé, 14 évasions refusées ; avertissement de l'archive PC vérifié

## Reprise

*Mise à jour : 2027-01-01*

- **Où on en est :** D3 faite. Fenêtre validée par l'utilisateur sur son Windows. Mac : tout passe chez GitHub. Menus refaits selon ses réponses.
- **En cours, non terminé :** passage complet de `release.yml` sur `window`, numéro 0.2.0 déjà posé ; relecture des plans, fiches, guide et README.
- **Prochaine action :** lire ce passage, prévenir la session du site et lui donner les fichiers de la 0.2.0, puis demander l'accord pour publier et fusionner `window` dans `main`.
- **En attente de l'utilisateur :** essai avec une vraie manette (pas bloquant) ; accord pour publier la 0.2.0.
