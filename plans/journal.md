# Journal

Historique détaillé des plans du projet : mesures, essais, raisons, écarts, cotes et décisions remplacées. Entrée la
plus récente en tête. **Pas relu par défaut** : on y cherche (`grep` sur l'identifiant d'étape ou un mot) la raison
d'une décision ou une ancienne valeur. L'état courant est dans les plans.

## 2026-12-29 — plan-prototypes P8b

**Format revu, construit.** Dossiers `game/{src,sheets,maps}`, `out/reports/`, `dist/TITRE.wasm` ; `anim` et `image` nommés `PLANCHE.NOM`, `tiles`
partagé par les cartes, `mapCells` / `map_cells` (55e fonction du contrat) ; `cover=`, `icon=` en PNG, `source=`.

**Code caché.** `console build` compile chaque script en bytecode par `compiler.wasm`, le même QuickJS que le moteur, exécuté par `cart hide` avec
`wasmi` : rien ne dépend du PC. Le bytecode n'est lisible que par le moteur construit avec lui, d'où les deux fichiers toujours faits ensemble. Un jeu
caché donne les mêmes empreintes que le jeu d'essai (démo dans les deux hôtes ; Lantern Keep sur 5000 images en natif).

**Lantern Keep converti.** Sauvegardes identiques sur trois parties ; partie à deux : mêmes valeurs suivies, mêmes sons, mêmes 9 images. `world.ts`
passe de 138 à 97 lignes, les 9 fausses tuiles « marques » disparaissent. `sprites.txt` passe de 93 à 117 lignes, plus courtes. Reste une table des
images du château dans `light.ts`, pour trouver les quarts de tuiles.

**Choix faits, à confirmer par l'utilisateur.** Small Time est en `source=open` (son code est déjà public) ; PNG d'icône de 256×256 au plus ; nom du
fichier de `dist/` tiré du titre ; `build` signale l'absence de miniature.

**Pas essayé.** Lantern Keep dans un navigateur, une vraie manette, le son à l'oreille.

## 2026-12-29 — plan-prototypes P8b

**Essai du format par un agent neuf.** Lantern Keep, `~/projects/console-trials/lantern-keep` : 20 fichiers `.ts`, un `sprites.txt` de 93 lignes, 11 dessins,
7 cartes. Quatre parties enregistrées rejouées par la session, sans avertissement. Ni le son, ni le navigateur, ni une manette n'ont été essayés.

**Ce qui a coincé, vérifié dans les fichiers.** 1. Légende des cartes répétée 7 fois, 21 entrées par ligne. 2. Placer lanternes et fantômes
depuis la carte : 9 images « marques » et une table inverse de `getTile`, car le jeu ne voit que des numéros d'images. 3. Longues palettes
enchaînées par `from=` : l'agent n'a pas vu que des lignes de même nom se suivent (absent du guide). 4. Animations d'une image pour nommer
une case.

**Signalé par l'agent.** Limite de 2 s d'`update` absente du guide ; enregistrement du robot à convertir à la main ; pas de fonction pour savoir
si une seconde manette est branchée ; `image()` hors de la planche arrête le jeu alors que la doc parle de -1 ; un essai sans `--shots` efface
les images du précédent ; sous-dossiers et commentaires des entrées non documentés.

## 2026-12-29 — plan-prototypes P8b

**Résultat.** Planches, animations, polices, palettes, listes de couleurs et cartes décrites dans `*sprites.txt`, lues par le socle seul : le
constructeur et la commande `console` appellent le même lecteur, donc un seul message par faute. Démo : `prototypes/p8-agent/pictures`,
en Rust et en TypeScript à partir des mêmes fichiers, mêmes empreintes sur 600 images dans les deux hôtes et après retour en arrière.

**Vérifié.** Fichier et ligne donnés pour une planche absente, un nom en double, une taille fausse ; PNG oublié signalé. Limite de 4 Mo
appliquée ; les jeux actuels passent dessous.

**Choix faits, à confirmer par l'utilisateur.** Les planches prennent les derniers numéros d'images, `loadImage` garde les premiers.
`usePalette` remplace les 256 couleurs. Couleur -1 pour une police qui garde ses propres couleurs. Une couleur `colors` incomplète laisse le
reste inchangé. Les jeux de départ de `console new` utilisent maintenant `sprites.txt`.

## 2026-12-29 — plan-prototypes P8c

**Résultat.** Boutons X, Y, L et R, 1 à 4 joueurs, sauvegarde de 64 Ko, fiche `cart.txt`. Démo : `prototypes/p8-agent/duel`.

**Vérifié.** Mêmes empreintes dans les deux hôtes et après retour en arrière. Vraie partie dans la page, joueur 1 au clavier et joueur 2 sur une
manette **simulée** par le navigateur : la partie enregistrée se rejoue, avec sa sauvegarde. Sauvegarde relue après fermeture de la page
et par une autre version du jeu. Un jeu sans `id` en reçoit un. **Pas vérifié :** une manette réelle.

**Choix faits, à confirmer par l'utilisateur.** Touches S, D, E et R pour X, Y, L et R. `cart.txt` à la racine du projet. `icon=PLANCHE:NUMÉRO`.
Moins de manettes que de joueurs : clavier pour le joueur 1, manettes pour les suivants. La sauvegarde fait partie des états.

**Compatibilité.** `small-time` ne se compilait plus : il donnait un état à chaque bouton du type `Button`, qui a grandi. Une ligne corrigée.
Le critère « les jeux actuels se compilent sans changement » n'est donc pas tenu pour ce jeu ; les autres n'ont pas changé.

## 2026-12-28 — plan-prototypes P8

Correction des blocages signalés par les deux agents, avec l'accord de l'utilisateur. 160 essais réussis.

- **Objets en voxels** (librairie `voxel`) : `material`, `drawModel`, `drawCube`, `look` (caméra sans paysage). Un objet est une image
  découpée en couches. Un rayon par pixel avance de cube en cube ; la profondeur de chaque pixel du paysage est gardée, donc une
  colline cache la moitié d'un objet. 30 objets de 30 pixels : 2,2 ms ; un objet plein écran : 1,6 ms ; paysage : 1,0 à 1,3 ms.
  Librairie : 41 Ko. `project` est juste jusqu'à 400 cases (avant : 128). `load` déclaré en Rust.
- **Parties du joueur** : `console play` enregistre les boutons dans `out/played/N.inputs`, jusqu'à l'image du plantage. Bug provoqué dans
  Chromium, rejoué sans fenêtre à la même image 316. Seule la page servie peut écrire.
- **Rapport** : mêmes clés quand la compilation échoue ; journal coupé à 200 messages avec un avertissement, complet dans
  `out/log.txt` ; plus grand nombre de sprites ; `out/sound.wav` seulement avec `--wav`.
- **Commande** : `--help` partout, plus d'erreur avec `| head`.
- **Guide** : ordre des sprites, taille des cartes, carte vers écran avec zoom, coûts mesurés, rejouer une partie, robot pour prouver
  une victoire.

Piège : `format!` réserve de la mémoire, ce qui arrête une librairie. Les navigateurs d'essai sont lancés avec `--mute-audio` : même
sans fenêtre, Chromium jouait sur les haut-parleurs de l'utilisateur.

Restent, non corrigés : plus grande taille de texte, images placées par leur centre, réglage passé à un essai (`--set`),
transparence, sauvegardes du joueur, filtre des valeurs suivies, relief qui cache un sprite. Le guide corrigé n'a pas encore été essayé
par un agent neuf.

## 2026-12-28 — plan-prototypes P8

Essai de l'agent neuf en TypeScript : `city`, titre **Small Time**, ville vue de dessus, 8 missions, 4 vies, police, 8 modèles de
voitures, jour puis nuit. Vérifié par la session principale : trois parties enregistrées rejouées sans erreur ni avertissement
(gagnée à l'image 16105 puis recommencée ; perdue à 9653 et à 12408, puis recommencées) ; 2,2 ms par image en moyenne, 7,1 ms au
pire ; écran titre, début et première mission vus dans Chromium. Pas encore joué par une personne : difficulté, conduite et
musique non jugées.

Blocages relevés par l'agent (son rapport, non vérifiés un par un) ; **en gras, ceux déjà signalés par l'agent Rust** :
- commande : **journal coupé à 200 lignes sans le dire** ; **pas de moyen d'enregistrer une partie jouée** (il a écrit un robot, puis
  un convertisseur) ; pas de réglage passé à un essai (`--set`) ; `out/sound.wav` écrit à chaque essai (83 Mo pour un long) ;
  rapport trop long, pas de filtre des valeurs suivies ; **JSON différent quand la compilation échoue** ; `run --help` refusé ;
  la durée d'un essai annoncée n'est vraie que pour les courts ;
- documents : **ordre des images de même priorité** ; formule carte → écran avec zoom ; taille maximale d'une carte de tuiles ;
  **repères de coût par image** ;
- fonctions : une seule taille de texte (chaque agent refait une police pour ses titres) ; images placées par le coin mais tournées
  autour du centre ; pas de transparence ; pas de sauvegarde du joueur.

## 2026-12-28 — plan-prototypes P8

Arrêt brutal de WSL à 20 h 10 pendant l'essai de `city` : erreur matérielle du processeur (Machine Check Exception, processeur
logique 3), pas un programme du projet. Dépôt intact ; l'agent a été coupé et reprend ses fichiers. Avant le commit, sur place :
`tools/check.sh`, 140 essais réussis ; site de 5 jeux, 4 Mo, sans chemin personnel.

## 2026-12-28 — plan-prototypes P8

Essai de l'agent neuf en Rust : `voxel-shooter`, un jeu de tir en voxels vu de derrière l'avion, où les ennemis
explosent en cubes.

**Résultat.** Un jeu complet, « Voxel Strike » : 3 niveaux, 3 boss, explosions en cubes, écran de titre, victoire et défaite.
Environ 2 600 lignes, 17 minutes de travail, 24 exécutions, une seule compilation refusée. Partie gagnante rejouée par la session
principale : 15 800 images, aucun avertissement, 1,3 ms par image en moyenne, 8,4 ms au pire ; jeu vu dans Chromium. La victoire
vient d'un pilote automatique, pas d'un humain.

**Blocages relevés par l'agent**, non encore vérifiés un par un :

- Librairie `voxel` : `load` absent des déclarations Rust ; `project` faux au-delà de 128 cases environ ; perspective non décrite ;
  rien pour dessiner un objet en voxels ou un cube (300 lignes écrites par l'agent, le plus gros coût) ; un sprite ne peut pas être
  caché en partie par le relief.
- Console : ordre des sprites non dit dans le guide ; pas de budget de temps indiqué ; nombre de sprites absent du rapport ; une seule
  police, trop petite sur un paysage.
- Commande : journal coupé à 200 lignes sans le dire ; aucun moyen d'enregistrer une vraie partie en entrées programmées ; réponse
  d'une compilation refusée de forme différente ; erreur « Broken pipe » avec `| head` ; rapport long ; planche trop petite pour
  juger les détails.

## 2026-12-28 — plan-prototypes P8

Documents publics en deux langues, à la demande de l'utilisateur : README refait (bannière et extraits de parties par
`tools/build_images.py`, exemple de jeu et rapport réels), fiches et `prototypes/README.md` en anglais avec un jumeau `.fr.md`.
`CLAUDE.md` et les skills sont passés en anglais. `tools/check_spec.py` contrôle les deux langues : fonctions, constantes et
options dans chacune, et même structure (titres, lignes de tableau, marques d'état, blocs de code). Essayé avec quatre
fautes volontaires, toutes trouvées. Il ne voit pas une traduction fausse.

## 2026-12-28 — plan-prototypes P8

Préparation de la publication, demandée par l'utilisateur pendant l'essai des agents.

**Problème trouvé.** Le lecteur web, la librairie `voxel` et les jeux qui l'embarquent contenaient des chemins de l'ordinateur,
donc le nom de l'utilisateur : le compilateur Rust les écrit dans les messages d'erreur. L'option `trim-paths` de cargo n'est pas
encore stable (1.100.1).

**Correction.** `--remap-path-prefix`, dans `prototypes/wasm-env.sh` pour les prototypes et dans la commande `console` pour les
jeux des joueurs. Un essai par langage et `tools/build_site.py` contrôlent les fichiers compilés.

**Site.** Page statique de 4 démos, 3,8 Mo. Un lien ne peut pas faire charger un jeu d'un autre site. Vol en voxels vu dans
Chromium depuis un sous-dossier, comme sur GitHub Pages.

**Contrôles**, sur une copie du dépôt pour ne pas gêner les agents : 139 essais réussis.

## 2026-12-28 — plan-prototypes P8

Première partie : les outils et la documentation. **L'essai par un agent neuf reste à faire.**

**Construit.** Commande `console` (`new`, `build`, `run`, `play`) dans `prototypes/p8-agent/tool`, à réponses JSON ; guide
`AGENTS.md` et jeu de départ pour TypeScript et pour Rust. `console run` assemble, joue 600 images et rend son rapport en
moins d'une seconde : 0,9 s en TypeScript, 0,7 s en Rust, cartouche déjà compilée une fois.

**Ajouté à la console.** `watch(nom, nombre)` pour suivre les variables du jeu ; avertissements écrits une fois pour les
fautes sans effet visible (image jamais chargée, dessin sur un plan qui n'est pas une image, caractère absent) ; captures
multiples et planche. Kit Rust documenté, avec un trait `Game`, une macro `game!` et `sprite_with`.

**Contrôles.** `tools/check.sh` : 137 essais réussis, dont 29 pour la commande. Les deux jeux de départ donnent le même
rapport. Page du joueur vue dans Chromium, touches comprises.

**Écart à l'étude (D10).** Pas de condition d'arrêt, de différence entre deux images ni de compte des sprites : à ajouter si
l'agent en a besoin. La couche MCP viendra après l'essai.

## 2026-12-28 — plan-prototypes P7

Son construit dans le cœur (`sound.rs`, `sound_text.rs`), porté dans les deux hôtes et les deux kits ; salle d'essai dans
`prototypes/p7-sound`, musique et bruitages dans les deux jeux de tir. **L'écoute par l'utilisateur reste à faire.**

**Résultat.** Mêmes images et même son sur 600 images en natif, Chromium et Firefox 162 : l'empreinte d'une image comprend
désormais le son. Retour en arrière exact, états échangés entre hôtes. `tools/check.sh` : 108 essais réussis.

**Mesures.** Salle d'essai, jeu compris : 0,2 ms par image en natif, dans Chromium et dans Firefox. État : 761 Ko.
Écoute en direct de 8 s dans Chromium sans écran : 34 ms d'attente dans la console, aucune coupure. Le retard ajouté par le
navigateur et la carte son n'est pas mesuré ici ; la page l'affiche.

**Choix faits.** Un fichier `sounds.txt` par jeu pour les sons et les chansons. 9 fonctions, dont `last_error` qui donne la
raison d'un échec. Musique de priorité 3, bruitages 5. File d'attente de 2 images, allongée si le jeu prend du retard,
vitesse corrigée de 0,5 % au plus. `cart build` embarque les `.txt` et `.wav`.

**Défauts trouvés par les essais.** Vibrato qui débordait sur un son tenu longtemps ; état refusé quand un long échantillon
jouait ou qu'une voix venait de finir ; volume général doublé après lecture du rapport (4 % de volume moyen) ; échantillon
absent resté muet, devenu une erreur.

**Pas fait.** Flux libre d'échantillons, reprise d'une boucle au milieu d'un échantillon : proposés dans la fiche.

## 2026-12-28 — plan-prototypes P6

Librairie `voxel` et jeu de vol en Rust et en TypeScript, dans `prototypes/p6-voxel`.

**Résultat.** Le même fichier de 28 Ko, copié dans les deux cartouches, donne 600 images identiques entre le jeu Rust et le
jeu TypeScript, en natif, dans Chromium et dans Firefox 162. Retour à l'image 300 exact et états échangés entre natif et
Chromium. `tools/check.sh` : 85 essais réussis.

| Jeu | Natif | Chromium | Firefox | État sauvegardé |
|---|---|---|---|---|
| Rust | 1,5 ms par image | 3,1 ms | 1,2 ms | 431 Ko |
| TypeScript | 1,5 ms par image | 3,1 ms | 1,4 ms | 718 Ko |

**Choix faits.** Une mémoire par librairie, prise sur les 16 Mo ; fonctions à nombres seuls ; données par les images de la
console (`read_image`, `draw_pixels`). Un jeu compilé importe la librairie directement ; un script passe par
`library_function` et `library_call`, car son moteur est compilé d'avance. `cart build` et `cart pack` ajoutent d'eux-mêmes
les librairies importées. Format des états étendu à plusieurs modules.

**Changé en route.** Transfert porté de 64 à 128 Ko : une carte de 256×256 cases se remplit maintenant en une fois.
`console.log` écrivait une ligne par valeur ; il en écrit une seule.

**Cubes.** L'utilisateur a trouvé le premier rendu trop peu cubique, puis a demandé de garder les deux : `blocks(taille)`
choisit entre relief lissé (1,5 ms par image) et cubes (1,2 ms), touche C dans la démo. Les mesures du tableau datent du
relief lissé seul.

**Limites.** Ni grotte ni surplomb. Une librairie n'en appelle pas une autre. Une mauvaise valeur donnée à `load` est seulement signalée dans le
journal. La carte fait 256×256 et se répète.

## 2026-12-28 — plan-prototypes P5

Démo écrite, en attente de l'essai de l'utilisateur. Cœur : `prototypes/p2-abi/core/src/planes.rs` ; démo :
`prototypes/p3-typescript/game/planes` (trois scènes en TypeScript).

**Modèle essayé.** 4 plans qui défilent et un plan fixe, chacun éteint, image ou carte de tuiles ; défilement par ligne ;
priorité de chaque sprite ; rotation et zoom d'un plan ; sol en perspective. Les 26 fonctions sont dans `docs/spec/`.

**Vérifié.** 600 images identiques en natif, Chromium et Firefox 162. Retour à l'image 300 exact, états échangés entre
natif et Chromium. `tools/check.sh` : 63 essais réussis.

| Scène | Temps moyen par image, natif (Ryzen 5 5600G) |
|---|---|
| Défilement | 0,52 ms |
| Rotation et zoom | 1,35 ms |
| Sol en perspective | 1,13 ms |

Sur les trois scènes, jeu et console compris : 0,96 ms en moyenne dans Chromium, 1,45 ms dans Firefox, 5 ms au pire
(changement de scène). Une image dure 16,7 ms. État sauvegardé : 1,1 Mo, à cause des images.

**Corrigé en route.** La documentation de `transform` décrivait l'angle à l'envers : c'est celui de la caméra. Ponctuation
manquante dans la police. **Limites vues.** `setMap` plafonné par le transfert de 64 Ko ; mémoire vidéo de 4 Mo non
appliquée ; sprites sur un sol à projeter par le jeu.

**Ajouté à la demande de l'utilisateur.** Neuf fiches `docs/spec/`, contrôle `tools/check_spec.py`, commande unique
`tools/check.sh`, et trois skills : `console-check`, `console-contract`, `console-game`.

## 2026-12-28 — plan-prototypes P4

Ajouté aux hôtes de `prototypes/p2-abi` : contrôle des cartouches, sauvegarde et restauration.

**Résultat.** Sauver à l'image 300, jouer jusqu'à 600, restaurer et rejouer : 300 empreintes identiques en natif et dans
Chromium 159, pour le jeu Rust, le jeu TypeScript, les 1 000 sprites, l'essai d'horloge et de hasard, et une cartouche
faite exprès (variables WASM des quatre types, mémoire qui grandit après la sauvegarde). Un état natif se charge dans
le navigateur et inversement ; les deux fichiers sont identiques à l'octet. Contrôle négatif : sans restauration des
variables, le test échoue. Pas essayé sous Firefox.

| Cartouche | Taille d'un état | Sauver / restaurer, natif | Sauver / restaurer, Chromium | Mémoire modifiée par image |
|---|---|---|---|---|
| Rust | 97 Ko | 0,7 / 0,9 ms | 6,6 / 3,6 ms | 8 Ko |
| TypeScript | 392 Ko | 0,6 / 1,1 ms | 2,9 / 5,4 ms | 38 Ko |
| 1 000 sprites | 465 Ko | 1,0 / 1,5 ms | 3,0 / 4,4 ms | 88 Ko |

Garder chaque image d'un jeu TypeScript coûterait environ 2,3 Mo par seconde (mémoire du jeu seule, calculé) et 0,04 ms
par image en natif.

**Choix faits.** Le cœur réécrit la cartouche au chargement pour exposer ses variables et plafonner sa mémoire à 16 Mo.
Un état se charge toujours dans une instance neuve, car la mémoire WASM ne peut pas rétrécir. Les pages vides sont
omises. Les limites notées en P2 (mémoire, fonctions interdites) sont donc traitées.

**Coût.** Le cœur passe de 37 à 606 Ko (169 Ko compressé), presque entièrement à cause du vérificateur `wasmparser`.

**Trouvé en route.** Le vérificateur refusait SIMD sans l'option `simd` de `wasmparser` ; corrigé et testé.

## 2026-12-28 — plan-prototypes P3

Prototype `prototypes/p3-typescript`, avec les hôtes de P2. Mesure sur téléphone reportée en P9b.

**Résultat.** Le jeu de P2 réécrit en TypeScript (deux fichiers) donne 600 empreintes identiques en natif, dans Chromium
159 et dans Firefox 162. Même chose pour 1 000 sprites, et pour un essai qui affiche `Date.now()`, `Math.random()`,
`Math.sin` et `Math.exp` (ce dernier pas essayé sous Firefox). L'assemblage se fait avec un `PATH` vide : ni Node, ni
compilateur C.

**Erreurs.** Type : `main.ts:6:25: error TS2345…`. Exécution : message, puis pile `enemy.ts:6:26`, `main.ts:10:8`,
identique dans les deux hôtes. `fetch` et un nom de bouton inconnu sont refusés avant le lancement.

**Temps moyen d'une image** (Ryzen 5 5600G ; une image dure 16,7 ms) :

| Jeu | Chromium | Firefox |
|---|---|---|
| Rust | 0,04 ms | 0,02 ms |
| TypeScript | 0,14 ms | 0,08 ms |
| TypeScript, 1 000 sprites | 0,46 ms | 0,55 ms |

**Tailles.** Moteur de script 721 Ko (286 Ko compressé), plus que les 503 Ko mesurés dans l'étude avec un autre paquet.
Le jeu lui-même ajoute 4 Ko. Vérification et assemblage : 0,06 s.

**Choix faits.** Types effacés par des espaces (`swc_ts_fast_strip`), donc pas de source map. Chaque fichier devient une
section `res:CHEMIN` de la cartouche, lue par deux nouvelles fonctions (`resource_size`, `resource_read`). `fail`
permet au jeu de s'arrêter avec un message ; le kit Rust s'en sert pour les `panic`. Les appels système de QuickJS sont
remplacés dans le moteur : horloge calée sur le numéro d'image, hasard de la console.

## 2026-12-28 — plan-prototypes P2

Prototype `prototypes/p2-abi`. Machine : Ryzen 5 5600G, WSL2 et Windows.

**Résultat.** 600 images avec les mêmes entrées : empreintes identiques en natif (wasmtime 52), dans Chromium 159 sans
fenêtre et dans Firefox 162 sous Windows. Le jeu utilise exprès des flottants, `sin`, `sqrt` et le hasard. Contrôle
négatif : une entrée décalée d'une image est détectée à l'image 61. Boucle infinie arrêtée en 2 s dans les deux hôtes,
contrat inconnu refusé dans les deux (Chromium et natif ; ces deux cas n'ont pas été essayés sous Firefox).

**Mesures.** 600 images, empreintes comprises : 48 ms en natif, 71 ms dans Chromium, 59 ms dans Firefox. Tailles : cœur
36 Ko, jeu 33 Ko, hôte natif 8 Mo. Aucune mesure sur téléphone.

**Choix faits.** La version du contrat est dans le nom du module importé (`console_v0`). Les fonctions à nombres vont
directement du jeu au cœur ; les blocs (sprite, texte, journal) sont copiés par la page, 64 Ko au plus. L'arrêt d'un jeu
bloqué se fait par `epoch` en natif et par un chien de garde de la page qui termine le Worker sur le web.

**Limites connues, à reprendre dans la spécification.** Les fonctions WASM refusées (GC, threads, SIMD relâché) et la
limite de mémoire de 16 Mo ne sont pas encore contrôlées. Le délai de 2 s est un temps réel : il dépend de la machine.
La compilation de l'hôte natif prend 1 à 3 minutes à cause de wasmtime.

## 2026-12-28 — plan-prototypes P1

Squelette créé avec `nouveau-projet` (partie Logiciel, visibilité « publié plus tard »), puis licence MIT, dossier
`prototypes/` et `PLAN.md` réécrit en chapeau (étapes G1 à G3). Cible `wasm32-unknown-unknown` installée par rustup
(rustc 1.100.1). `prototypes/p1-empty-cart` se compile, se charge dans Node 22 et ses exports `init` et `update`
s'appellent sans erreur. Aucun commit : dépôt initialisé seulement.
