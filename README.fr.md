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
[Architecture](#architecture) ·
[Feuille de route](#feuille-de-route)

</div>

> [!WARNING]
> **Prototype, travail en cours.** Rien n'est stable : le contrat entre les jeux et la console, les outils et les formats
> changent sans prévenir, et un jeu écrit aujourd'hui ne tournera peut-être plus demain. Le code de `prototypes/` est jetable.

## En mouvement

### Les jeux

Des jeux complets, écrits par des agents seuls. Clique sur un jeu pour y jouer.

<table>
  <tr>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-strike.wasm"><img src="docs/images/voxel-strike.gif" alt="Un boss en cubes explose devant le vaisseau" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/small-time.wasm"><img src="docs/images/small-time.gif" alt="Une voiture rouge volée traverse un pont et rejoint le garage" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/lantern-keep.wasm"><img src="docs/images/lantern-keep.gif" alt="Deux gardiens allument les lanternes d'une bibliothèque hantée" width="260"></a></td>
  </tr>
  <tr>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-strike.wasm"><b>▶ Voxel Strike</b></a><br>Trois niveaux et trois boss, en Rust</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/small-time.wasm"><b>▶ Small Time</b></a><br>Une ville, des voitures à voler et la police, en TypeScript</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/lantern-keep.wasm"><b>▶ Lantern Keep</b></a><br>Six niveaux à éclairer, seul ou à deux, en TypeScript</td>
  </tr>
</table>

Ce qui a été demandé aux agents, et le temps passé, est [plus bas](#est-ce-que-ça-marche-).

### Les démos techniques

Chacune montre une capacité de la console, et la dernière les vérifie toutes. Leur code est dans [`demos/`](demos), un dossier chacune.

<table>
  <tr>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-flight.wasm"><img src="docs/images/voxel-flight.gif" alt="Un avion survole une vallée de cubes texturés" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/airship.wasm"><img src="docs/images/airship.gif" alt="Un dirigeable vu de côté, d'en haut, puis de derrière" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/living-colors.wasm"><img src="docs/images/living-colors.gif" alt="Un village près d'une cascade, du soir au matin" width="260"></a></td>
  </tr>
  <tr>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-flight.wasm"><b>▶ Voxel Flight</b></a><br><b>Librairie voxel</b> : cubes, textures, sol lisse</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/airship.wasm"><b>▶ Airship</b></a><br><b>Plans</b> : défilement, rotation, zoom, sol en perspective</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/living-colors.wasm"><b>▶ Living Colors</b></a><br><b>Palette</b> : 256 couleurs qui changent, sur un dessin peint une fois</td>
  </tr>
  <tr>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/swarm.wasm"><img src="docs/images/swarm.gif" alt="Une galaxie de flèches colorées devient une boule" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/rock-shooter.wasm"><img src="docs/images/rock-shooter.gif" alt="Un vaisseau tire sur des rochers qui tombent" width="260"></a></td>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/sound-room.wasm"><img src="docs/images/sound-room.gif" alt="Les notes d'une musique défilent sous douze touches" width="260"></a></td>
  </tr>
  <tr>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/swarm.wasm"><b>▶ Swarm</b></a><br><b>Sprites</b> : 512 à la fois, tournés, agrandis et recolorés</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/rock-shooter.wasm"><b>▶ Rock Shooter</b></a><br><b>Un jeu entier</b> en un court fichier, avec le meilleur score gardé</td>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/sound-room.wasm"><b>▶ Sound Room</b></a><br><b>Son</b> : 16 voix, ondes, échantillons, écho, musiques en texte</td>
  </tr>
  <tr>
    <td width="260"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/benchmark.wasm"><img src="docs/images/benchmark.gif" alt="Des robots marchent sur des plans qui défilent, puis un vol au-dessus de cubes" width="260"></a></td>
  </tr>
  <tr>
    <td width="260" align="center" valign="top"><a href="https://docteurzoidberg.github.io/fablecart/play/?cart=../games/benchmark.wasm"><b>▶ Benchmark</b></a><br><b>Tout</b> : chaque fonction vérifiée, puis la vitesse de cet appareil</td>
  </tr>
</table>

Ces extraits sont de vraies parties, filmées par la console sans fenêtre.

## Faire un jeu avec ton agent

> [!NOTE]
> **Pas encore ouvert.** Les joueurs auront leur propre dépôt, bien plus léger que celui-ci : un guide pour les agents, des exemples et un dossier vide pour tes jeux. Ton agent y
> téléchargera la console tout seul, sans rien compiler. Voici à quoi cela ressemblera.

**1. Ouvre ton agent dans le dépôt des joueurs**, et demande-lui d'installer Fablecart. Cela se fait une fois, pour tous tes jeux.

**2. Raconte-lui ton jeu**, comme à un ami :

```text
Fais un jeu où un chat vole des poissons sur un marché sans se faire voir des marchands.
```

Il ne lui en faut pas plus. Il part d'un jeu qui tourne déjà, avec un guide écrit pour lui, et une seule commande pour vérifier le jeu, y jouer et le regarder.

**3. Joue, puis demande la suite :**

```text
Fais-moi jouer.
Les marchands sont trop rapides. Et ajoute un chien qui se réveille quand je cours.
Mets de la musique, quelque chose de discret.
```

<details>
<summary><b>Essayer dès aujourd'hui</b>, sous Linux, Windows ou Mac</summary>

La console change encore : un jeu fait aujourd'hui devra peut-être être recompilé avec une version suivante. Dis à ton agent :

```text
Télécharge la dernière console pour cet ordinateur depuis
https://github.com/docteurzoidberg/fablecart/releases/latest
et vérifie son empreinte avec SHA256SUMS. Décompresse-la, lance « fablecart setup »,
et pose-moi les questions qu'il te dit de me poser.
Crée ensuite un jeu TypeScript dans ~/my-game avec « fablecart new ».
```

À la main, c'est la même chose : [installer la console](docs/guide/install.fr.md). Tu peux aussi la [compiler toi-même](software/README.fr.md).

Ouvre ensuite ton agent dans `~/my-game`, et continue à l'étape 2.

</details>

### Ce qui se passe entre-temps

<img src="docs/images/loop.fr.svg" alt="Tu décris ton jeu, ton agent l'écrit, la console y joue seule et répond avec des images, des sons, des valeurs et des erreurs jusqu'à ce que ça marche, puis tu joues." width="100%">

Un LLM écrit bien du code, mais il ne voit pas l'écran, n'entend pas le son et ne tient pas de manette. Fablecart lui donne les trois :

- **Il joue sans fenêtre.** Dix secondes de jeu passent en moins d'une, avec des boutons programmés.
- **Il voit.** Une seule planche réunit les images des moments qu'il a demandés.
- **Il entend.** Un rapport liste les notes, les bruitages, leur niveau et ce qui n'a pas marché.
- **Il remonte le temps.** Mêmes boutons, mêmes images, partout : un bug se rejoue toujours.
- **Il rejoue ta partie.** Elle est enregistrée pendant que tu joues : dis « ça s'est figé sur le pont », et il voit ce que tu as vu.
- **Il comprend ses erreurs.** Chacune donne le fichier, la ligne et les valeurs admises. Les fautes muettes deviennent des avertissements.

### Est-ce que ça marche ?

Trois essais pour l'instant, chacun avec un agent neuf et le guide du dossier pour seule documentation.

**Premier essai, en Rust.** Le prompt, simplifié :

```text
Fais-moi un petit jeu de tir complet en voxels : on suit l'avion de derrière, au-dessus d'un
paysage de cubes, et les ennemis arrivent de face. Quand ils explosent, leurs cubes volent partout.
```

Dix-sept minutes plus tard : trois niveaux, trois boss, un écran de titre, de la musique, et une partie que l'on peut gagner ou perdre.

**[▶ Tester Voxel Strike en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/voxel-strike.wasm)** · [son code](games/voxel-strike/game/src), écrit par des agents seuls

**Deuxième essai, en TypeScript.** Le prompt, simplifié :

```text
Fais-moi un petit jeu complet dans l'esprit des premiers jeux de gangsters en ville ouverte,
vu de dessus. Invente les noms et les images.
```

Une quarantaine de minutes plus tard : une ville de neuf quartiers, huit missions, huit modèles de voitures à voler, et une police qui ne lâche rien.

**[▶ Tester Small Time en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/small-time.wasm)** · [son code](games/small-time/game/src), écrit par des agents seuls

**Troisième essai, en TypeScript.** Le prompt, simplifié :

```text
Je veux un jeu de plateforme dans un château hanté : un petit gardien de lanternes allume les
lanternes de chaque pièce en évitant les fantômes, avec plusieurs niveaux, la nuit dehors et une
lumière chaude dedans. Un ami doit pouvoir me rejoindre sur le même écran, et je veux que ma
progression soit gardée.
```

Une vingtaine de minutes plus tard : six niveaux, un roi fantôme qui souffle les lanternes, un ami qui peut rejoindre la partie, et une progression gardée.

**[▶ Tester Lantern Keep en direct](https://docteurzoidberg.github.io/fablecart/play/?cart=../games/lantern-keep.wasm)** · [son code](games/lantern-keep/game/src), écrit par des agents seuls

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

## Sans agent

Tu peux aussi écrire un jeu toi-même : c'est le même dossier et la même commande. [Installe la console](docs/guide/install.fr.md), puis :

```bash
fablecart new ~/my-game --language typescript
```

Si cette commande n'est pas connue, tape son chemin complet, donné dans la même page. Les suivantes se tapent depuis le dossier du jeu.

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

Joues-y sans fenêtre avec `fablecart run --frames 120 --press "30 a; 60-80 right; 70 a"`, et lis la réponse (extrait) :

```json
{
  "ok": true,
  "frames": 120,
  "warnings": [],
  "watched": { "jumps": { "first": 0, "last": 2, "timeline": "0=0 30=1 70=2" } },
  "sheet": "out/shots/sheet.png",
  "sound": { "peak_percent": 13.0, "played": ["sound \"jump\": 2 times"] },
  "load": { "average_percent": 3.8, "heaviest_percent": 4.0, "frames_over_100": 0 }
}
```

Et avec une faute dans le nom du son :

```text
cartridge error in update, frame 30: TypeError: no sound is named "jmp", known sounds: jump
    at update (main.ts:24:5)
```

| Commande | Effet |
|---|---|
| `fablecart build` | vérifie le jeu, et donne la ligne de chaque erreur |
| `fablecart run` | y joue sans fenêtre, et rend le rapport |
| `fablecart play` | l'ouvre pour toi, dans une fenêtre sous Linux, dans ton navigateur ailleurs |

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

## Architecture

<img src="docs/images/architecture.fr.svg" alt="La cartouche contient le jeu, ses fichiers et ses librairies. Elle n'atteint que le cœur de la console, qui donne son image et son son à un navigateur, à un programme sans fenêtre ou à une fenêtre." width="100%">

- **Un seul cœur pour tout.** Le même code Rust tourne dans le navigateur, compilé en WebAssembly, et dans les programmes de l'ordinateur. Il dessine chaque image et
  calcule chaque son lui-même : un jeu donne donc exactement le même résultat partout.
- **La cartouche contient tout ce qu'il lui faut** : le jeu, ses images, ses sons, ses librairies et, pour TypeScript, le moteur qui le fait tourner.
- **Le reste ne fait que montrer et écouter** : il donne les boutons au cœur soixante fois par seconde, et reçoit une image et un peu de son.
- **La vitesse est celle de la console**, pas celle de ton ordinateur. Le cœur compte le travail de chaque image, avec la même limite pour tout le monde : un jeu fluide
  sur un gros ordinateur ne devient pas trop lourd pour un petit sans avertissement.

### Jouer au jeu de quelqu'un qu'on ne connaît pas

Une cartouche est un programme, écrit par quelqu'un d'autre ou par son agent. La console ne lui fait pas confiance.

| Mur | Ce qu'il fait | État |
|---|---|---|
| **Liste fermée de fonctions** | une cartouche ne peut appeler que la console : dessiner, jouer un son, lire les boutons. Aucune fonction n'ouvre un fichier, le réseau ou un autre programme, et une cartouche qui demande autre chose est refusée avant de démarrer | ✓ |
| **Limites** | sa mémoire, ses images, ses sons et sa sauvegarde sont bornés, et un jeu qui ne rend jamais l'image est arrêté | ✓ |
| **Processus fermé** | dans les futurs programmes pour Linux et Windows, le jeu tourne à part, dans un processus qui n'a aucun droit sur l'ordinateur. Si une faille lui faisait passer le premier mur, il n'atteindrait toujours rien | essai sous Linux |

L'essai joue l'attaquant : du code mis à la place du jeu tente 13 sorties, comme lire un fichier, se connecter ou lancer un programme. Linux les refuse
toutes, sur un PC et sur un petit ordinateur ARM. Un jeu qui plante, se bloque ou répond n'importe quoi ne ferme pas la fenêtre. Dans un navigateur, la
cartouche est aussi derrière les murs du navigateur lui-même.

> [!IMPORTANT]
> Cela te protège quand tu **joues** à une cartouche compilée, un fichier `.wasm`. **Compiler** les sources de quelqu'un d'autre est une autre affaire : un projet en Rust peut
> exécuter son propre code sur ton ordinateur pendant la compilation. Lis-le d'abord, comme pour n'importe quel programme.

## S'y retrouver

| Dossier | Contenu |
|---|---|
| [`docs/spec/`](docs/spec/README.fr.md) | ce qu'est la console aujourd'hui, une fiche par partie |
| `games/` | les jeux complets écrits par des agents : leur code, leurs images, leurs sons et leurs tests |
| `demos/` | les sept démos de cette page, avec la même structure |
| [`software/`](software/README.fr.md) | le code de la console, comment le compiler et comment le vérifier |
| [`prototypes/`](prototypes/README.fr.md) | code d'essai de la phase d'étude, qui disparaît peu à peu |
| `plans/` | carnet de travail, en français : décisions, étapes, journal |
| `tools/` | `check.sh` vérifie tout, `build_site.py` assemble le site des démos, `build_images.py` les images de cette page |
| `.claude/skills/` | méthodes de travail pour les agents qui développent la console |

Le site des démos s'assemble avec `python3 tools/build_site.py`, après `tools/check.sh`. Il refuse de finir si un fichier révèle un
chemin de l'ordinateur qui l'a compilé.

## Feuille de route

- [x] La même console dans le navigateur et sans fenêtre
- [x] Des jeux en TypeScript et en Rust
- [x] Sauvegardes d'état, plans, sprites, son et musique
- [x] Manettes et souris
- [x] Des librairies partagées, à commencer par les paysages en voxels
- [x] Un agent neuf fait un jeu entier à partir d'une phrase, en Rust et en TypeScript
- [x] Le travail d'un jeu est compté et limité, pour qu'il tourne aussi sur un petit ordinateur
- [x] Installer, mettre à jour et retirer la console sous Linux, Windows et Mac
- [ ] Corriger ce qui a ralenti les agents
- [ ] Le dépôt des joueurs, où un agent installe la console tout seul
- [ ] Un programme avec sa fenêtre, sans navigateur : animation de démarrage, menus, et chaque jeu fermé dans son propre processus. Linux d'abord, puis Windows
- [ ] Spécification v0, puis une première vraie version
- [ ] Téléphones
- [ ] Ouverture du site web : y publier ses jeux, et jouer à ceux des autres
- [ ] Des outils pour retoucher soi-même les images et la musique d'un jeu
- [ ] C, C++, Lua et Python

## Licence

[MIT](LICENSE). Les logiciels embarqués dans les démos sont listés sur le site, avec leurs licences.
