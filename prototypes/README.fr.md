[English](README.md) · **Français**

# Prototypes

Code d'essai jetable de la phase d'étude (`plans/plan-prototypes.md`) : un dossier par étape. Il sert à mesurer et à
décider, et n'est jamais repris tel quel dans `software/`.

## Prérequis

Essayé seulement sous Linux x86-64 (WSL). Il faut Rust avec la cible `wasm32-unknown-unknown`, Node 22, clang, Python 3 et
un Chrome ou Chromium. Les outils de TypeScript se téléchargent à part, environ 600 Mo :

```bash
rustup target add wasm32-unknown-unknown
prototypes/p3-typescript/fetch-vendor.sh
prototypes/p3-typescript/build-runtime.sh
tools/check.sh
```

Les scripts chargent `wasm-env.sh`, qui retire du code compilé les dossiers et le nom d'utilisateur de l'ordinateur. Une
compilation lancée à la main avec `cargo` les y laisse : ne pas partager son résultat.

## p1-empty-cart

Cartouche Rust vide, pour vérifier la chaîne de compilation. Prérequis :

```bash
rustup target add wasm32-unknown-unknown
```

Compilation, depuis la racine du dépôt :

```bash
cargo build --release --target wasm32-unknown-unknown --manifest-path prototypes/p1-empty-cart/Cargo.toml
```

Résultat : `prototypes/p1-empty-cart/target/wasm32-unknown-unknown/release/empty_cart.wasm`.

## p2-abi

Contrat minimal entre un jeu et la console, exécuté dans le navigateur (Web Worker) et sans fenêtre (wasmtime).

| Dossier | Rôle |
|---|---|
| `core/` | cœur de la console, le même code dans les deux hôtes |
| `native/` | hôte sans fenêtre : entrées programmées, empreintes, capture PNG |
| `web/` | lecteur web |
| `cart-sdk/` | fonctions de la console pour les jeux Rust |
| `carts/` | `shooter` (le jeu), `hang` (boucle infinie), `future` (version de contrat inconnue), `hard-state` (état difficile à sauvegarder) |
| `tests/` | entrées programmées, serveur local, comparaison des deux hôtes |

Vérification complète, avec Node 22, clang et un Chrome ou Chromium :

```bash
CHROME=/path/to/chrome ./prototypes/p2-abi/tests/check.sh
```

Jouer, après cette vérification, sur `http://localhost:8640/?cart=shooter` :

```bash
node prototypes/p2-abi/tests/server.mjs
```

Exécution sans fenêtre, avec capture de la dernière image :

```bash
cd prototypes/p2-abi && ./target/release/headless target/wasm32-unknown-unknown/release/shooter.wasm --inputs tests/shooter.inputs --png shot.png
```

### Sauvegardes d'état (étape P4)

Le cœur contrôle chaque cartouche avant de la lancer (`core/src/loader.rs`) et écrit les états (`core/src/state.rs`).
Revenir à l'image 300 et rejouer, ou sauvegarder dans un fichier que l'autre hôte sait charger :

```bash
cd prototypes/p2-abi
CART=target/wasm32-unknown-unknown/release/shooter.wasm
./target/release/headless $CART --inputs tests/shooter.inputs --rewind-to 300
./target/release/headless $CART --inputs tests/shooter.inputs --save-at 300 --save shooter.state
./target/release/headless $CART --inputs tests/shooter.inputs --load shooter.state
```

## p3-typescript

Jeux en TypeScript : types vérifiés par TypeScript 7 (programme natif), effacés sans déplacer le code, puis exécutés par
QuickJS embarqué dans la cartouche. S'appuie sur les hôtes de `p2-abi`.

| Dossier | Rôle |
|---|---|
| `runtime/` | QuickJS et les fonctions de la console, compilés une fois par les auteurs de la console |
| `cli/` | commande `cart build` : vérifie, efface les types, assemble la cartouche |
| `sdk/` | déclarations TypeScript des fonctions de la console |
| `game/` | `shooter` (le jeu de P2), `stress` (1 000 objets simulés, 512 sprites montrés) et `planes` (démo des plans, P5) |
| `tests/` | jeux fautifs exprès, et comparaison des deux hôtes |

Outils de compilation (Linux x86-64, environ 600 Mo dans `vendor/`, ignoré par git), puis vérification complète :

```bash
./prototypes/p3-typescript/fetch-vendor.sh
CHROME=/path/to/chrome ./prototypes/p3-typescript/tests/check.sh
```

Jouer sur `http://localhost:8640/?cart=/p3/shooter-ts.wasm` ou `/?cart=/p3/planes.wasm`, mesurer sur `http://localhost:8640/bench.html` :

```bash
node prototypes/p2-abi/tests/server.mjs
```

## p6-voxel

Librairie partagée : un paysage survolé, en relief lissé ou en cubes, et des objets en cubes, dans un module WebAssembly copié dans la cartouche. Le même fichier sert au même
jeu écrit en Rust et en TypeScript, qui donnent les mêmes images.

| Dossier | Rôle |
|---|---|
| `library/` | la librairie `voxel`, `voxel.d.ts` qui la décrit, et `voxel.js` avec ses fonctions pour les scripts |
| `game/`, `game-rust/` | le même jeu en TypeScript et en Rust |
| `objects/` | scène d'essai des objets : ils tournent, se cachent derrière les collines et éclatent ; modèles décrits dans `sprites.txt` |
| `tests/` | comparaison des deux jeux et des deux hôtes |

Compilation seule (outils de `p3-typescript` nécessaires), puis vérification complète :

```bash
./prototypes/p6-voxel/build.sh
CHROME=/path/to/chrome ./prototypes/p6-voxel/tests/check.sh
```

Jouer, avec le même serveur, sur `http://localhost:8640/?cart=/p6/voxel-ts.wasm` ou `/?cart=/p6/voxel-rust.wasm`.

## p7-sound

Son : 16 voix, échantillons, écho et musique écrite en texte. Le calcul est dans le cœur de `p2-abi` ; ce dossier contient de
quoi l'écouter et l'essayer. Les deux jeux de tir ont aussi leur musique et leurs bruitages.

| Dossier | Rôle |
|---|---|
| `game/` | salle d'essai : 12 sons, 2 chansons, un éclair à chaque son pour juger le retard |
| `make_samples.py` | calcule les trois échantillons WAV de `game/` |
| `tests/` | jeux fautifs exprès, comparaison des deux hôtes, écoute en direct dans Chromium |

```bash
./prototypes/p7-sound/build.sh
CHROME=/path/to/chrome ./prototypes/p7-sound/tests/check.sh
```

Écouter, avec le même serveur, sur `http://localhost:8640/?cart=/p7/room.wasm`. Sans oreilles :

```bash
./prototypes/p2-abi/target/release/headless prototypes/p7-sound/build/room.wasm --inputs prototypes/p2-abi/tests/sounds.inputs --sound-report report.txt --wav room.wav
```

## p8-agent

La commande `fablecart`, seul outil d'un agent qui écrit un jeu, et ce que `fablecart new` met dans un nouveau dossier.

| Dossier | Rôle |
|---|---|
| `tool/` | la commande : `new`, `build`, `run`, `play` ; elle s'appuie sur les outils compilés des autres prototypes |
| `templates/` | guide pour agents (commun et par langage) et jeux de départ |
| `pictures/` | tout ce que décrit `sprites.txt`, en TypeScript et en Rust à partir des mêmes fichiers |
| `duel/` | deux joueurs, au clavier et à la manette, et une sauvegarde |
| `look/` | première personne : le jeu tient la souris, et la rend pour son menu |
| `tests/` | un nouveau jeu dans chaque langage, fautes comprises, les deux démos dans les deux hôtes, et de vraies parties dans la page, avec une manette simulée et avec la souris |

```bash
cd prototypes/p8-agent/tool && cargo build --release
FABLECART=$PWD/target/release/fablecart
$FABLECART new ~/my-game --language typescript
cd ~/my-game && $FABLECART run --press "30 a; 60-100 right" --shots 45,80
```

Vérification complète :

```bash
./prototypes/p8-agent/tests/check.sh
```

Les jeux complets sont dans `games/`, à la racine du dépôt, et les démos dans `demos/`. Ceci les compile et rejoue leurs
tests enregistrés :

```bash
./games/build.sh --test
./demos/build.sh --test
```

## p10-speed

Mesure la vitesse de la console sur un ordinateur : de petits essais, chacun avec un seul genre de travail (`trials.txt`, et `trials-ts.txt` en
TypeScript), trois jeux complets rejoués, et les scènes de `demos/benchmark`, le jeu étalon, à plusieurs charges.

| Fichier | Rôle |
|---|---|
| `src/`, `ts/`, `trials.txt`, `trials-ts.txt` | les cartouches des essais, et combien de fois chacun fait son travail |
| `full.py` | les mêmes essais avec presque autant de travail qu'une image peut en contenir, de plus en plus chargés, ou après un repos |
| `standard.py` | remplit les scènes de `demos/benchmark` jusqu'à une charge choisie. À relancer quand un coût ou la limite change |
| `speed.py` | joue tout, sans fenêtre, dans un navigateur ou dans la fenêtre native, et écrit un tableau et un fichier de résultats |
| `build.sh`, `build-arm.sh` | les cartouches, puis l'outil sans fenêtre pour Linux sur ARM 64 bits |
| `pack.sh` | rassemble dans un dossier ce qu'il faut pour mesurer, à copier sur un autre ordinateur : Python 3 y suffit |

`build-arm.sh` demande clang et `rustup target add aarch64-unknown-linux-musl`. Après `tools/check.sh` :

```bash
cd prototypes/p10-speed && ./build.sh && ./build-arm.sh && ./pack.sh
cd build/fablecart-bench
python3 speed.py native
python3 speed.py standard
python3 speed.py standard native
python3 speed.py browser chromium
python3 speed.py window chromium
```

`native` et `browser` calculent les images le plus vite possible et n'en montrent aucune. `window` joue les trois jeux à vitesse normale, image et son
compris, et compte les images vraiment montrées : garder la fenêtre devant. `full`, `curve`, `jump` et `standard` font de même avec
les essais et le jeu étalon ; avec `native` au lieu d'un navigateur, ils utilisent le programme de `p11-window`. `standard` seul calcule sans fenêtre, pour comparer
deux ordinateurs. `openings` ouvre un jeu de nombreuses fois et dit s'il lui arrive de se figer.

Sur un petit ordinateur, garder l'écran allumé et le secteur branché : sinon, beaucoup ralentissent leur processeur.

## p11-window

Joue une cartouche dans une fenêtre ou en plein écran, sans navigateur. Un essai pour les futurs programmes pour Linux, Windows et Mac : pas d'isolement, pas de
souris, pas de menu, et il sera jeté. C'est un programme Linux ordinaire, x86 ou ARM 64 bits, qui cherche SDL2 au lancement.

| Fichier | Rôle |
|---|---|
| `src/sdl.rs` | les quelques fonctions de SDL2 : fenêtre, image, son, clavier, manettes |
| `src/pace.rs` | combien d'images de jeu calculer pour chaque image de l'écran, quel que soit son rythme |
| `src/speaker.rs` | garde une courte file de son, au plus 0,5 % plus vite ou plus lentement |
| `pads.txt` | les boutons des manettes que SDL ne connaît pas |
| `build-arm.sh`, `pack.sh`, `measure.py` | le programme ARM, le dossier à copier sur un autre ordinateur, et les mesures là-bas |

```bash
cd prototypes/p11-window && cargo build --release
target/release/fablecart-window ../../games/lantern-keep/dist/lantern-keep.wasm --saves ~/.local/share/fablecart
```

F11 quitte le plein écran, Échap arrête le jeu, comme START et SELECT tenus une seconde. `--window` commence dans une fenêtre.

## p12-isolated

La même fenêtre, avec le jeu dans un autre processus qui n'a aucun droit : ni fichier, ni connexion, ni autre programme. La fenêtre vérifie tout ce que ce
processus répond, et reste ouverte quand il plante, se bloque ou ment. SDL3 est compilé dans le programme. Pour Linux seulement, x86 ou ARM 64 bits ; il sera jeté lui aussi.

| Fichier | Rôle |
|---|---|
| `src/sandbox.rs` | retire les droits, avec deux murs de Linux : Landlock et une liste d'appels système permis |
| `src/probe.rs` | ce qu'essaierait du code échappé du jeu, sans et avec les murs |
| `src/game.rs`, `src/link.rs` | le processus du jeu, et la fenêtre qui lui demande chaque image |
| `src/wire.rs`, `src/shared.rs` | les messages entre les deux, et la mémoire partagée pour l'image et le son |
| `src/sdl.rs`, `sdl-options.cmake` | les fonctions de SDL3, et ses parties laissées de côté |
| `compare_pictures.py` | l'image doit être celle de l'hôte sans fenêtre |
| `build-arm.sh`, `pack.sh` | le programme ARM, et le dossier pour le comparer à `p11-window` sur un autre ordinateur |

Il faut cmake, et les paquets de développement de X11, de Wayland et d'ALSA. La première compilation de SDL3 prend plusieurs minutes.

```bash
cd prototypes/p12-isolated && cargo build --release && cargo test --release && ./compare_pictures.py
target/release/fablecart-isolated --probe
target/release/fablecart-isolated ../../games/lantern-keep/dist/lantern-keep.wasm --trial crash
```

Les autres essais sont `hang`, `garbage`, `endless` et `half`. Les touches sont celles de `p11-window`.

## p13-boot

Maquettes de l'animation de démarrage de la console, avec leurs sons, dans une cartouche pour les essayer vite. Celle qui est retenue, `1 CHECK`, sera réécrite dans le
cœur, et ce dossier disparaîtra ensuite.

```bash
cd prototypes/p13-boot && FOLDER="$PWD" ../../games/build.sh
cd ../p2-abi && EXTRA="$PWD/../p13-boot/boot-lab/dist" node tests/server.mjs
```

Puis ouvrir `http://localhost:8640/?cart=/extra/boot-lab.wasm`.

## p14-menus

Maquettes des menus de la console, dans une cartouche : menu de démarrage, liste des jeux, menu pendant un jeu, états gardés, options et messages, avec trois dispositions et un seul style
(skill `console-style`). Rien n'y ouvre un vrai jeu. La disposition choisie sera réécrite dans le cœur, et ce dossier disparaîtra alors.

```bash
cd prototypes/p14-menus && python3 make_pictures.py && FOLDER="$PWD" ../../games/build.sh
cd ../p2-abi && EXTRA="$PWD/../p14-menus/menu-lab/dist" node tests/server.mjs
```

Ouvrir ensuite `http://localhost:8640/?cart=/extra/menu-lab.wasm`. E et R changent la disposition.
