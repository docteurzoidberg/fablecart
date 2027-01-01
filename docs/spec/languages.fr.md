[English](languages.md) · **Français**

# Langages et librairies

## Langages des jeux

| Langage | Exécution | État |
|---|---|---|
| TypeScript, JavaScript | types vérifiés puis effacés, code exécuté par QuickJS embarqué dans la cartouche | ✓ |
| Rust | compilé en WebAssembly | ✓ |
| C, C++ | compilés en WebAssembly | ◐ avant la 1.0.0 |
| Lua, Python | interpréteur embarqué : Lua, MicroPython | ◐ avant la 1.0.0 |
| Kotlin, Java | écartés | décision du 2026-12-28 |

### Ce qu'il faut installer

TypeScript est le langage conseillé : rien à installer en plus de la console.

| Langage | Nécessaire pour écrire un jeu | État |
|---|---|---|
| TypeScript, JavaScript | rien : le moteur est compilé d'avance, le vérificateur de types vient avec la console ; pas de Node | ✓ |
| Rust | `rustup` et la cible `wasm32-unknown-unknown` ; ni `emsdk`, ni compilateur C. `fablecart new` et `build` disent ce qui manque | ✓ |
| Rust, sans l'installer | une image Docker, la plus petite possible | ◐ plus tard |
| C, C++ | `wasi-sdk` ou `emsdk` | ◐ avant la 1.0.0 |
| Lua, Python | rien : interpréteur embarqué | ◐ avant la 1.0.0 |

La console se télécharge prête à l'emploi pour Linux et Windows sur x86-64 et ARM 64 bits, et pour Mac à processeur Apple ou Intel (✓, voir [agent-tools.md](agent-tools.fr.md)).

### TypeScript

| Élément | Valeur | État |
|---|---|---|
| Fichiers | `game/src/main.ts`, qui exporte `init` et `update`, et ceux qu'il importe avec leur extension | ✓ |
| Fonctions | module `cart-sdk`, décrit dans `cart-sdk.d.ts`, dans le dossier `sdk/` du jeu | ✓ |
| Mémoire | 12 Mo pour le jeu ; les appels les uns dans les autres ont une limite, voir [cpu.md](cpu.fr.md) | ✓ |
| Syntaxe refusée | celle qui produit du code : `enum`, `namespace` | ✓ |
| Absents | DOM, `fetch`, minuteries, paquets npm | ✓ |
| Horloge et hasard de JavaScript | remplacés par ceux de la console, donc rejouables | ✓ |
| Erreurs | fichier, ligne et colonne du `.ts`, à la vérification comme à l'exécution | ✓ |

## Langue du joueur

Un jeu peut avoir ses textes en plusieurs langues. La console choisit, le jeu demande la réponse : il ne pose jamais la question au joueur.

| Élément | Valeur | État |
|---|---|---|
| Langues d'un jeu | la ligne `languages=` de [cart.txt](cartridge.fr.md) ; les textes eux-mêmes sont dans le code | ✓ |
| Langues du joueur | celles de l'ordinateur ou du navigateur, dans leur ordre, ou celle choisie une fois pour tous les jeux dans OPTIONS de la fenêtre | ✓ |
| Choix | la première langue du joueur que le jeu possède, `fr-CA` trouve aussi `fr` ; sinon la première du jeu | ✓ |
| Quand | au démarrage du jeu, pour toute sa durée ; un état garde la sienne | ✓ |
| Lettres | celles de l'Europe de l'Ouest | ✓ |
| Essais des agents | la première langue du jeu, ou `--language`, voir [agent-tools.md](agent-tools.fr.md) | ✓ |

## Librairies partagées

Une librairie est un module WebAssembly copié dans la cartouche. Le même fichier sert à tous les langages, et une nouvelle
version ne change aucun ancien jeu.

| Élément | Valeur | État |
|---|---|---|
| Mémoire | la sienne, séparée de celle du jeu | ✓ |
| Fonctions | nombres seulement (32 bits entiers, 32 et 64 bits flottants), un résultat au plus | ✓ |
| Données | échangées par les images de la console, jamais par adresse | ✓ |
| Dessin | dans le plan image choisi par `draw_to` | ✓ |
| Accès | les fonctions de la console, mais pas une autre librairie | ✓ |
| Depuis Rust, C, C++ | importée directement, sous son nom | ✓ Rust |
| Depuis TypeScript | `import { draw } from "voxel"`, types vérifiés | ✓ |
| Copie dans la cartouche | automatique, si le jeu l'importe | ✓ |
| Fonctions pour les scripts | un `NOM.js` facultatif ajoute des fonctions qui prennent des noms ou des options, par-dessus celles qui prennent des nombres | ✓ |
| Livraison | `NOM.wasm`, `NOM.d.ts` qui sert aussi de documentation, et `NOM.js` s'il y en a un | ✓ |

| Librairie | Rôle | Taille | État |
|---|---|---|---|
| `voxel` | paysage que l'on survole, d'après une carte de hauteurs de 256×256 : relief lissé, ou cubes de 2 à 16 cases (`blocks`), unis ou avec des textures ; ni grotte ni surplomb. Objets en cubes, tournés dans tous les sens, cachés par le relief et les uns par les autres : les lignes `model` des fichiers d'images (`drawModel`), ce que le jeu calcule ou casse (`drawModelImage`), cubes seuls (`drawCube`) | 43 Ko | ✓ essai |
| 3D | triangles | | ◐ |

Les fonctions de `voxel` sont décrites dans `voxel.d.ts`, dans le dossier `sdk/` du jeu.

Code : `software/libraries/voxel`.

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `language(text, text_len)` | écrit la langue choisie par la console, une de `languages=`, et renvoie sa longueur ; 0 pour un jeu sans cette ligne |

Un script ne peut pas importer une librairie lui-même, car son moteur est compilé d'avance. Il l'appelle par ces fonctions,
que l'outil d'assemblage cache derrière les vrais noms.

| Fonction | Rôle |
|---|---|
| `library_function(name, name_len)` | numéro d'une fonction, `"voxel.draw"` par exemple, ou -1 |
| `library_call(function, args, count)` | l'appelle avec des nombres de 64 bits, et rend son résultat |
