[English](README.md) · **Français**

# Prototypes

Code d'essai jetable de la phase d'étude (`plans/plan-prototypes.md`) : un dossier par étape. Il sert à mesurer et à décider. Ce que la console utilise est maintenant dans
[`software/`](../software/README.fr.md) ; ce qui reste ici disparaîtra avec la runtime complète pour Linux (étape D3 de `plans/plan-desktop-app.md`).

Compiler d'abord la console : chaque dossier s'appuie dessus.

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
EXTRA="$PWD/boot-lab/dist" node ../../software/tests/server.mjs
```

Puis ouvrir `http://localhost:8640/?cart=/extra/boot-lab.wasm`.

## p14-menus

Maquettes des menus de la console, dans une cartouche : menu de démarrage, liste des jeux, menu pendant un jeu, états gardés, options et messages, avec trois dispositions et un seul style
(skill `console-style`). Rien n'y ouvre un vrai jeu. La disposition choisie sera réécrite dans le cœur, et ce dossier disparaîtra alors.

```bash
cd prototypes/p14-menus && python3 make_pictures.py && FOLDER="$PWD" ../../games/build.sh
EXTRA="$PWD/menu-lab/dist" node ../../software/tests/server.mjs
```

Ouvrir ensuite `http://localhost:8640/?cart=/extra/menu-lab.wasm`. E et R changent la disposition.
