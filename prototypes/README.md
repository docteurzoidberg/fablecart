# Prototypes

Code d'essai jetable de la phase d'étude (`plans/plan-prototypes.md`) : un dossier par étape. Il sert à mesurer et à
décider, et n'est jamais repris tel quel dans `software/`.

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

Librairie partagée : un paysage survolé, en relief lissé ou en cubes, dans un module WebAssembly copié dans la cartouche. Le même fichier sert au même
jeu écrit en Rust et en TypeScript, qui donnent les mêmes images.

| Dossier | Rôle |
|---|---|
| `library/` | la librairie `voxel`, et `voxel.d.ts` qui la décrit |
| `game/`, `game-rust/` | le même jeu en TypeScript et en Rust |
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
