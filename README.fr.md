[English](README.md) · **Français**

<div align="center">

<a href="https://docteurzoidberg.github.io/fablecart/"><img src="docs/images/banner.png" alt="Fablecart" width="100%"></a>

### Raconte un jeu. Joue-y.

**Fablecart est une fantasy console faite pour les agents.**<br>
Tu décris le jeu que tu veux, ton LLM l'écrit, y joue, le regarde et le corrige.<br>
Tu n'as jamais à écrire une ligne de code.

![État : prototype](https://img.shields.io/badge/%C3%A9tat-prototype-ef7d57)
![Jeux en TypeScript et Rust](https://img.shields.io/badge/jeux-TypeScript%20%7C%20Rust-3178c6)
![Tourne sur WebAssembly](https://img.shields.io/badge/tourne%20sur-WebAssembly-654ff0)
[![Licence : MIT](https://img.shields.io/badge/licence-MIT-38b764)](LICENSE)

**[Jouer aux démos](https://docteurzoidberg.github.io/fablecart/)** ·
[Faire un jeu avec ton agent](#faire-un-jeu-avec-ton-agent) ·
[Choisir un langage](#choisir-un-langage) ·
[Sans agent](#sans-agent) ·
[La machine](docs/spec/README.fr.md) ·
[Feuille de route](#feuille-de-route)

</div>

> [!WARNING]
> **Prototype, travail en cours.** Rien n'est stable : le contrat entre les jeux et la console, les outils et les formats
> changent sans prévenir, et un jeu écrit aujourd'hui ne tournera peut-être plus demain. Le code de `prototypes/` est jetable.

## En mouvement

| [Voxel Flight](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-flight.wasm) | [Airship](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/airship.wasm) | [Living Colors](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/living-colors.wasm) |
|:---:|:---:|:---:|
| <a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-flight.wasm"><img src="docs/images/voxel-flight.gif" alt="Un avion survole une vallée de cubes texturés" width="280"></a> | <a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/airship.wasm"><img src="docs/images/airship.gif" alt="Un dirigeable vu de côté, d'en haut, puis de derrière" width="280"></a> | <a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/living-colors.wasm"><img src="docs/images/living-colors.gif" alt="Un village près d'une cascade, du soir au matin" width="280"></a> |
| **Librairie voxel** : sol en cubes, textures, relief lisse | **Plans** : défilement, rotation, zoom, sol en perspective | **Palette** : 256 couleurs qui changent à chaque image, sur un dessin peint une fois |
| **[▶ Tester en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-flight.wasm)** | **[▶ Tester en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/airship.wasm)** | **[▶ Tester en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/living-colors.wasm)** |

| [Swarm](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/swarm.wasm) | [Rock Shooter](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/rock-shooter.wasm) | [Sound Room](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/sound-room.wasm) |
|:---:|:---:|:---:|
| <a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/swarm.wasm"><img src="docs/images/swarm.gif" alt="Une galaxie de flèches colorées devient une boule" width="280"></a> | <a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/rock-shooter.wasm"><img src="docs/images/rock-shooter.gif" alt="Un vaisseau tire sur des rochers qui tombent" width="280"></a> | <a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/sound-room.wasm"><img src="docs/images/sound-room.gif" alt="Les notes d'une musique défilent sous douze touches" width="280"></a> |
| **Sprites** : 512 à la fois, tournés, agrandis et recolorés | **Un jeu entier** : animations, sons, meilleur score gardé, en un court fichier | **Son** : 16 voix, ondes, échantillons, écho, musiques écrites en texte |
| **[▶ Tester en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/swarm.wasm)** | **[▶ Tester en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/rock-shooter.wasm)** | **[▶ Tester en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/sound-room.wasm)** |

Ces extraits sont de vraies démos, filmées par la console sans fenêtre. Leur code est dans [`demos/`](demos), un dossier chacune.
Les jeux complets sont [plus bas](#est-ce-que-ça-marche-).

## Faire un jeu avec ton agent

**1. Fais installer la console.** Il n'y a pas encore d'installateur : elle se compile depuis ce dépôt. Ton agent peut s'en charger.
Dis-lui :

```text
Clone https://github.com/docteurzoidberg/fablecart
et compile-le en suivant prototypes/README.md.
Crée ensuite un jeu TypeScript dans ~/my-game avec « console new ».
```

> [!NOTE]
> Essayé seulement sous Linux x86-64 (WSL). Ton agent téléchargera environ 600 Mo d'outils, et doit pouvoir lancer des commandes sur ton ordinateur.

**2. Ouvre ton agent dans `~/my-game` et raconte-lui ton jeu**, comme à un ami :

```text
Fais un jeu où un chat vole des poissons sur un marché sans se faire voir des marchands.
```

Il ne lui en faut pas plus. Le dossier contient un jeu qui tourne déjà, un guide écrit pour lui (`AGENTS.md`, que Claude Code lit
aussi), et une seule commande pour vérifier le jeu, y jouer et le regarder.

**3. Joue, puis demande la suite :**

```text
Fais-moi jouer.
Les marchands sont trop rapides. Et ajoute un chien qui se réveille quand je cours.
Mets de la musique, quelque chose de discret.
```

### Ce qui se passe entre-temps

```mermaid
flowchart LR
    You([Toi]) -->|une phrase| Agent[Ton agent]
    Agent -->|écrit| Game[Fichiers du jeu]
    Game --> Run["console run"]
    Run -->|"images, sons, valeurs, erreurs"| Agent
    Run -->|ça marche| Play([Tu joues])
```

Un LLM écrit bien du code, mais il ne voit pas l'écran, n'entend pas le son et ne tient pas de manette. Fablecart lui donne les trois :

- **Il joue sans fenêtre.** Dix secondes de jeu passent en moins d'une, avec des boutons programmés.
- **Il voit.** Une seule planche réunit les images des moments qu'il a demandés.
- **Il entend.** Un rapport liste les notes, les bruitages, leur niveau et ce qui n'a pas marché.
- **Il remonte le temps.** Mêmes boutons, mêmes images, partout : un bug se rejoue toujours.
- **Il rejoue ta partie.** Elle est enregistrée pendant que tu joues : dis « ça s'est figé sur le pont », et il voit ce que tu as vu.
- **Il comprend ses erreurs.** Chacune donne le fichier, la ligne et les valeurs admises. Les fautes muettes deviennent des avertissements.

### Est-ce que ça marche ?

Deux essais pour l'instant, chacun avec un agent neuf et le guide du dossier pour seule documentation.

**Premier essai, en Rust.** Le prompt, simplifié :

```text
Fais-moi un petit jeu de tir complet en voxels : on suit l'avion de derrière, au-dessus d'un
paysage de cubes, et les ennemis arrivent de face. Quand ils explosent, leurs cubes volent partout.
```

Dix-sept minutes plus tard : trois niveaux, trois boss, un écran de titre, de la musique, et une partie que l'on peut gagner ou perdre.

<div align="center">

<a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-strike.wasm"><img src="docs/images/voxel-strike.gif" alt="Voxel Strike : un boss en cubes explose devant le vaisseau" width="480"></a>

**[▶ Tester Voxel Strike en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-strike.wasm)** · [son code](games/voxel-strike/game/src), écrit par des agents seuls

</div>

**Deuxième essai, en TypeScript.** Le prompt, simplifié :

```text
Fais-moi un petit jeu complet dans l'esprit des premiers jeux de gangsters en ville ouverte,
vu de dessus. Invente les noms et les images.
```

Une quarantaine de minutes plus tard : une ville de neuf quartiers, huit missions, huit modèles de voitures à voler, et une police qui ne lâche rien.

<div align="center">

<a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/small-time.wasm"><img src="docs/images/small-time.gif" alt="Small Time : une voiture rouge volée traverse un pont et arrive au garage" width="480"></a>

**[▶ Tester Small Time en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/small-time.wasm)** · [son code](games/small-time/game/src), écrit par des agents seuls

</div>

Pour l'instant, seul Claude a été essayé. Tout agent qui lit des fichiers, lance des commandes et regarde des images devrait convenir.

## Choisir un langage

**TypeScript est la méthode conseillée pour écrire un jeu.** Il n'y a aucun compilateur à installer, pas même Node : la console contient un moteur
déjà compilé, et lui ajoute seulement vos scripts.

| Langage | À installer en plus de la console | État |
|---|---|---|
| **TypeScript** (conseillé) | rien | ✓ |
| Rust | Rust et sa cible WebAssembly | ✓ |
| C, C++ | un compilateur C pour WebAssembly, comme `wasi-sdk` ou `emsdk` | prévu |
| Lua, Python | rien | prévu |

Un jeu en Rust est vraiment compilé sur votre ordinateur. Choisissez-le si vous le connaissez déjà, ou si votre jeu demande plus de vitesse :

```bash
rustup target add wasm32-unknown-unknown
```

Une petite image Docker avec tout ce qu'il faut pour Rust est prévue, pour ceux qui ne veulent pas l'installer. Pour jouer, un navigateur suffit.

> [!NOTE]
> Il s'agit ici d'écrire des jeux. Tant qu'il n'y a pas d'installateur, la console elle-même se compile depuis ce dépôt, ce qui demande Rust et un
> compilateur C sur votre ordinateur, quel que soit votre langage.

## Sans agent

Tu peux aussi écrire un jeu toi-même : c'est le même dossier et la même commande.

```bash
prototypes/p8-agent/tool/target/release/console new ~/my-game --language typescript
```

Un jeu entier, dans `game/src/main.ts` :

```ts
import { button, buttonPressed, clear, loadImage, loadSounds, playSound, sprite, watch } from "cart-sdk";

let x = 152;
let jumps = 0;

export function init(): void {
  loadImage(0, [
    "..5555..",
    ".555555.",
    ".516615.",
    ".555555.",
    "..4444..",
    ".444444.",
    "..3..3..",
    ".33..33.",
  ]);
  loadSounds("sounds.txt");
}

export function update(): void {
  if (button("right")) x += 2;
  if (buttonPressed("a")) {
    jumps++;
    playSound("jump");
  }
  clear(1);
  sprite(0, x, 116, { zoom: 2 });
  watch("x", x);
  watch("jumps", jumps);
}
```

Joues-y sans fenêtre avec `./console run --frames 120 --press "30 a; 60-80 right; 70 a"`, et lis la réponse (extrait) :

```json
{
  "ok": true,
  "frames": 120,
  "warnings": [],
  "watched": { "jumps": { "first": 0, "last": 2, "timeline": "0=0 30=1 70=2" } },
  "sheet": "out/shots/sheet.png",
  "sound": { "peak_percent": 13.0, "played": ["sound \"jump\": 2 times"] },
  "speed": { "average_ms": 0.073 }
}
```

Et avec une faute dans le nom du son :

```text
cartridge error in update, frame 30: TypeError: no sound is named "jmp", known sounds: jump
    at update (main.ts:24:5)
```

| Commande | Effet |
|---|---|
| `./console build` | vérifie le jeu, et donne la ligne de chaque erreur |
| `./console run` | y joue sans fenêtre, et rend le rapport |
| `./console play` | l'ouvre pour toi, dans ton navigateur |

## La machine

| Partie | Ce qu'elle offre |
|---|---|
| **Écran** | 320×240, 256 couleurs parmi 16,7 millions, 60 images par seconde |
| **Plans** | 4 plans qui défilent, images ou cartes de tuiles, avec rotation, zoom et sol en perspective, et 1 plan fixe pour le score |
| **Sprites** | 512 par image, avec rotation et zoom, devant le plan de ton choix |
| **Son** | 16 voix, ondes dessinées ou calculées, échantillons, écho, musique écrite en texte |
| **Mémoire** | 16 Mo pour le jeu |
| **Cartouche** | un seul fichier `.wasm`, avec ses images, ses sons et ses librairies |
| **Langages** | TypeScript et Rust aujourd'hui ; C, C++, Lua et Python ensuite |
| **Librairies** | partagées par tous les langages ; la première dessine des paysages en voxels |

Tous les détails, avec ce qui est construit et ce qui est seulement prévu : [fiches de référence](docs/spec/README.fr.md).

## S'y retrouver

| Dossier | Contenu |
|---|---|
| [`docs/spec/`](docs/spec/README.fr.md) | ce qu'est la console aujourd'hui, une fiche par partie |
| `games/` | les jeux complets écrits par des agents : leur code, leurs images, leurs sons et leurs tests |
| `demos/` | les six démos de cette page, une par capacité de la console, avec la même structure |
| [`prototypes/`](prototypes/README.fr.md) | code d'essai de la phase d'étude, avec ses commandes |
| `plans/` | carnet de travail, en français : décisions, étapes, journal |
| `tools/` | `check.sh` vérifie tout, `build_site.py` assemble le site des démos, `build_images.py` les images de cette page |
| `.claude/skills/` | méthodes de travail pour les agents qui développent la console |

Le site des démos s'assemble avec `python3 tools/build_site.py`, après `tools/check.sh`. Il refuse de finir si un fichier révèle un
chemin de l'ordinateur qui l'a compilé.

## Feuille de route

- [x] La même console dans le navigateur et sans fenêtre
- [x] Des jeux en TypeScript et en Rust
- [x] Sauvegardes d'état, plans, sprites, son et musique
- [x] Des librairies partagées, à commencer par les paysages en voxels
- [x] Un agent neuf fait un jeu entier à partir d'une phrase, en Rust et en TypeScript
- [ ] Corriger ce qui a ralenti ces agents
- [ ] Un installateur
- [ ] Manettes, souris, téléphones
- [ ] Spécification v0, puis une première vraie version
- [ ] C, C++, Lua et Python

## Licence

[MIT](LICENSE). Les logiciels embarqués dans les démos sont listés sur le site, avec leurs licences.
