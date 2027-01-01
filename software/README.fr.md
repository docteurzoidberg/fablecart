[English](README.md) · **Français**

# Le code de la console

| Dossier | Rôle |
|---|---|
| `core/` | le cœur : images, son, boutons, limites, sauvegardes d'état. Le même code dans le navigateur et sur un ordinateur |
| `web/` | fait tourner une cartouche dans le navigateur : `fablecart play`, les démos en ligne |
| `native/` | fait tourner une cartouche sur un ordinateur |
| `net/` | ce que la console demande au réseau : ses nouvelles versions, et les jeux du site |
| `window/` | joue dans une fenêtre : écran, son et menus dans un programme, le code du jeu dans un autre, sans aucun droit |
| `cart/` | assemble une cartouche : vérifie et efface les types, lit les images, ajoute les librairies, cache les sources |
| `command/` | la commande `fablecart`, et `templates/` : le guide pour agents et les jeux de départ |
| `languages/rust/` | les fonctions de la console pour un jeu en Rust |
| `languages/typescript/` | les mêmes pour un jeu en TypeScript, dans `sdk/`, et le moteur qui le fait tourner, dans `engine/` |
| `libraries/voxel/` | paysages et objets en cubes : le calcul dans `src/`, écrit une seule fois, puis un dossier par langage |
| `tests/` | les essais de toute la console, et leurs petits jeux dans `carts/` |

## Compiler

Essayé sous Linux x86-64, WSL compris, et sur un Mac à processeur Apple. Sous Windows, passe par WSL. Il faut Rust, clang et CMake, et sous Linux les paquets de `tools/linux-packages.txt` (leurs noms sous Debian et Ubuntu). Les outils de TypeScript se téléchargent à part, environ 600 Mo :

```bash
rustup target add wasm32-unknown-unknown
software/languages/typescript/fetch-vendor.sh
software/build.sh
```

Pour la compiler et l'installer pour toi, comme la version à télécharger, une seule commande fait tout et nomme ce qui manque : `tools/build_here.sh`.

Sinon, la commande est alors `software/target/release/fablecart` :

```bash
FABLECART=$PWD/software/target/release/fablecart
$FABLECART new ~/my-game --language typescript
cd ~/my-game && $FABLECART run --press "30 a; 60-100 right" --shots 45,80
```

Ce que fabriquent les scripts va dans `software/build/` et `software/target/`, ignorés par git. Ils chargent `wasm-env.sh`, qui retire du code compilé les dossiers et le nom
d'utilisateur de l'ordinateur. Une compilation lancée à la main avec `cargo` les y laisse : ne pas partager son résultat.

`build.sh` ne fabrique le moteur de TypeScript que s'il manque ou s'il est plus vieux que ses sources, dans `languages/typescript/engine/` ; `languages/typescript/build-engine.sh` le fabrique toujours.

## Vérifier

Tout, avec Node 22, Python 3 et un Chrome ou Chromium :

```bash
tools/check.sh
```

Une seule partie, après `software/build.sh` et `software/tests/build.sh` :

```bash
CHROME=/path/to/chrome node software/tests/sound.mjs
```

| Essai | Ce qu'il prouve |
|---|---|
| `compare.mjs` | un jeu en Rust est le même dans le navigateur et sans fenêtre, image par image, et revient en arrière |
| `typescript.mjs` | la même chose en TypeScript, et les fautes donnent leur ligne |
| `libraries.mjs` | un seul fichier de librairie sert aux deux langages, avec les mêmes images |
| `published.mjs` | les onze jeux du site, gardés tels que leurs joueurs les ont, donnent toujours les mêmes images, sons et coûts. Un seul jeu : `published.mjs swarm` |
| `sound.mjs` | le son, son rapport, et l'écoute en direct dans le navigateur |
| `formats.mjs` | images décrites par des fichiers, manettes, souris et sauvegardes |
| `live.mjs` | de vraies parties dans la page, avec une manette simulée et avec la souris |
| `page.mjs` | la pause du joueur, et la page dans celle d'un site, sous des règles de sécurité strictes |
| `site.mjs` | le compte du joueur et `fablecart publish`, avec un site simulé ; ce qui est dit sur un ordinateur sans Rust |
| `command.mjs` | un nouveau jeu dans chaque langage, et ce que la commande répond à chaque faute |
| `window.mjs` | la fenêtre, sans écran : ses menus, et une partie enregistrée qui se rejoue à l'identique. `cargo test -p window --features trials` y ajoute les murs autour d'un jeu, et ses pannes |
| `pace.mjs` | combien d'images calculer pour chaque image de l'écran |

## Regarder et écouter

Une page locale joue les petits jeux des essais, sur `http://localhost:8640/?cart=shooter`, ou `planes`, `voxel-ts`, `room`, `duel` :

```bash
node software/tests/server.mjs
```

Sans fenêtre, `fablecart run FILE.wasm` garde la dernière image, le son, et ce qu'une oreille aurait remarqué :

```bash
cd software
CART=build/carts/room.wasm
target/release/fablecart run $CART --inputs tests/inputs/sounds.inputs --png shot.png --wav room.wav --sound-report report.txt
```

Elle revient aussi à un moment pour rejouer la suite, ou le sauvegarde dans un fichier que le navigateur sait charger :

```bash
target/release/fablecart run $CART --inputs tests/inputs/sounds.inputs --rewind-to 300
target/release/fablecart run $CART --inputs tests/inputs/sounds.inputs --save-at 300 --save room.state
target/release/fablecart run $CART --inputs tests/inputs/sounds.inputs --load room.state
```

Toutes ses options sont dans [agent-tools.md](../docs/spec/agent-tools.fr.md).
