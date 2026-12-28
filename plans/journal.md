# Journal

Historique détaillé des plans du projet : mesures, essais, raisons, écarts, cotes et décisions remplacées. Entrée la
plus récente en tête. **Pas relu par défaut** : on y cherche (`grep` sur l'identifiant d'étape ou un mot) la raison
d'une décision ou une ancienne valeur. L'état courant est dans les plans.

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
