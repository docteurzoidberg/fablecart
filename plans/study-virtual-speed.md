---
kind: study
status: done
created: 2026-12-29
updated: 2026-12-29
---
# Étude : Vitesse virtuelle, la même charge permise sur toutes les machines

> Étude seulement : aucun code, aucune modification du projet en dehors de ce fichier.

## Contexte

Demande de l'utilisateur (2026-12-29) : un jeu qui tourne bien sur un PC puissant ne doit pas ralentir sur une machine moins puissante. Machine de
référence, donc minimum : l'uConsole (Raspberry Pi CM4, 4 cœurs Cortex-A72 à 1,5 GHz).

Ce qui existe, lu dans le code :

- La console appelle `update` 60 fois par seconde partout. Un PC puissant ne va donc jamais trop vite, mais il cache qu'un jeu est trop lourd.
- Page en retard : `worker.js` enchaîne plusieurs `update` avant d'afficher, puis renonce à rattraper au-delà de 250 ms. Chaque appel refait quand même
  toute l'image (`end_frame`), même celles que personne ne verra.
- Jeu bloqué : arrêté après environ 2 secondes de temps réel. La limite dépend donc de la machine.
- Le cœur réécrit déjà chaque cartouche au chargement (`loader.rs`, avec `wasmparser` et `wasm-encoder`), pour exposer ses variables et plafonner sa
  mémoire. C'est l'endroit où ajouter un compteur, une seule fois pour tous les hôtes.
- Un jeu TypeScript contient son moteur (QuickJS) : ses instructions se comptent comme celles d'un jeu Rust.

Cette étude remplace un choix de `plans/study-console-architecture.md` (D11) : « pas de limite de processeur imposée ». Les autres limites (512 sprites,
16 Mo, 4 Mo d'images) existent déjà, mais ne disent rien du temps de calcul.

## Contraintes

- **Même résultat partout** : la limite ne peut pas dépendre d'un temps mesuré. Seul un compte de travail donne la même réponse sur toutes les machines,
  donc des parties enregistrées et des essais exacts.
- Même compte dans le navigateur et sans fenêtre. Les navigateurs ne comptent pas les instructions ; `wasmtime` sait le faire (« fuel »), mais avec ses
  propres coûts. Il faut donc un compteur à nous, dans les deux.
- Les librairies (`voxel`) sont des modules à part : leur travail compte pour le jeu.
- Le compteur ralentit le jeu qu'il mesure. Coût inconnu, à mesurer en premier.
- Aucun accès à l'uConsole en écriture sans l'accord de l'utilisateur.

## Options

### Comment limiter

| Option | Principe | Pour | Contre | Effort |
|---|---|---|---|---|
| A. Conseiller | temps mesuré, avertissement à l'auteur | presque rien à faire | dépend du PC ; un jeu trop lourd se publie quand même | faible |
| B. Plafonner le contenu | moins de sprites, de plans, de cubes | simple, même effet partout | ne limite pas les calculs du jeu | faible |
| C. Chronométrer | ralentir quand le temps dépasse celui de l'uConsole | aucun compteur | résultat différent d'une machine à l'autre : contraire au principe de la console | moyen |
| **D. Compter le travail** | des points par instruction et par dessin, un total permis par image | même réponse partout ; charge visible sans uConsole | compteur à payer ; les points n'estiment le temps qu'à peu près | élevé |

PICO-8 fait comme D : 4 millions d'instructions par seconde, dessins compris dans le coût, pour qu'une cartouche faite sur un PC puissant tourne
« raisonnablement » sur une machine modeste. Sa charge s'affiche en jouant (Ctrl+P) et se lit dans le jeu (`STAT(1)`).

### Que faire d'une image trop lourde

| Option | Effet | Avis |
|---|---|---|
| **1. Elle dure deux tours, ou plus** | le jeu ralentit de la même façon partout, comme sur les vieilles consoles | recommandée : visible, rien ne casse |
| 2. Couper `update` au milieu | le jeu reste à 60 images par seconde | images incomplètes, états faux |
| 3. Arrêter le jeu avec une erreur | impossible de l'ignorer | un joueur perdrait sa partie pour une seule pointe |

Avec l'option 1, le jeu n'est pas coupé : `update` se termine, la console regarde le compte, puis attend 1, 2 ou 3 tours. À la différence de PICO-8, où
le jeu garde sa vitesse et affiche moins d'images, **le mouvement ralentit aussi**, car `update` calcule et dessine en même temps.

D'où un complément possible : **un jeu peut choisir 30 images par seconde** dans `cart.txt`. Il reçoit alors deux fois plus de points par image et avance à
vitesse constante. Utile à un jeu 3D ou à un gros jeu TypeScript.

### Comment compter

- **Instructions** : au chargement, une addition au début de chaque suite d'instructions sans saut (« bloc »), du coût de tout le bloc. Bien moins
  cher que compter une par une. Copies de mémoire comptées selon leur longueur.
- **Fonctions de la console** : une table de coûts, selon la taille réellement dessinée (sprite, sprite tourné, plan, texte, lecture de fichier).
- **Une part fixe** par image pour la console : son, assemblage de l'écran.
- **La table des coûts fait partie du contrat** : la changer changerait la vitesse des jeux déjà publiés. Elle est donc figée avec `console_v0`.

Deux gains au passage : le jeu bloqué s'arrêterait au même endroit partout, et l'agent verrait quelle fonction coûte le plus.

### Régler les 100 %

Mesurer sur l'uConsole les trois jeux complets et de petits essais (calcul, mémoire, sprites, plans, voxels), en déduire la table, puis fixer le total
permis sous ce qu'elle tient en 16,7 ms. La marge couvre ce que les points estiment mal (accès à la mémoire surtout) et le reste du système.

### Machines plus lentes que l'uConsole

Rien ne peut y garantir un jeu lourd. On peut les aider : quand la page rattrape son retard, ne pas construire les images qui ne seront pas montrées. Le jeu
garde sa vitesse tant que ses calculs seuls tiennent dans le temps. Cela n'allège pas les voxels, dessinés pendant `update`.

## Recommandation

**D avec l'option 1**, en deux temps : la charge est d'abord comptée et montrée, la limite n'est appliquée qu'une fois réglée sur l'uConsole. Raisons :
c'est la seule qui répond à la demande sans casser « mêmes boutons, mêmes images », et elle doit exister avant la première version publique, sinon elle
ralentirait des jeux déjà publiés.

Étapes proposées pour le plan, dans cet ordre :

| Étape | Contenu | Arrêt possible |
|---|---|---|
| V1 | compteur au chargement, coût mesuré en natif, Chromium et Firefox, en Rust et en TypeScript | oui : si le compteur coûte trop cher, revenir devant l'utilisateur |
| V2 | table de coûts provisoire ; charge dans le rapport de `console run` et à l'écran dans `console play` | |
| V3 | mesures sur l'uConsole, avec P10a de `plans/plan-prototypes.md` ; table et total définitifs | |
| V4 | vérifier les trois jeux complets, alléger ou revoir le total avec l'utilisateur | oui |
| V5 | appliquer la limite, 30 images par seconde au choix, images non montrées sautées ; fiches et guide | |

Seuil proposé pour V1, à confirmer : 15 % de temps en plus au maximum sur les jeux complets.

Déduit, pas mesuré : le coût du compteur, la précision des points, et le fait que les trois jeux tiennent dans la limite de l'uConsole.

## Questions

Réponses de l'utilisateur, le 2026-12-29 : voir Décisions de `plans/plan-virtual-speed.md`.

1. **Image trop lourde** : la faire durer deux tours, donc ralentir le jeu partout ? (recommandation : oui)
2. **30 images par seconde au choix de l'auteur**, avec deux fois plus de points par image ? (recommandation : oui)
3. **Référence** : l'uConsole dans un navigateur, plutôt que dans la future application de bureau ? (recommandation : le navigateur ; les jeux y seront
   joués d'abord, et il sera sans doute le plus lent des deux)
4. **Marge** : fixer les 100 % à trois quarts de ce que l'uConsole sait faire ? (recommandation : oui, à ajuster après les mesures)
5. **Publication** d'un jeu qui dépasse souvent la limite : l'autoriser, avec un avertissement à l'auteur ? (recommandation : oui, il ralentira partout
   pareil)
6. **Charge lisible par le jeu**, pour qu'il réduise lui-même ses effets ? (recommandation : pas au début ; facile à ajouter ensuite)
7. **Ordre** : V1 et V2 avant la spécification v0 (P9), qui annoncerait la limite « à confirmer » ? (recommandation : oui, car la table de coûts fait
   partie du contrat)

## Hors périmètre

- Accélérer la console elle-même : pistes déjà notées dans P10 de `plans/plan-prototypes.md`.
- Empêcher un joueur de modifier la console pour lever la limite.
- Limites de mémoire, d'images et de son : elles existent déjà.

## Sources

- [Manuel de PICO-8](https://www.lexaloffle.com/dl/docs/pico-8_manual.html) : processeur virtuel, passage à 30 puis 15 images par seconde, `STAT(1)` — lu le
  2026-12-29.
- [Wasmtime, interrompre un programme](https://docs.wasmtime.dev/examples-interrupting-wasm.html) : « fuel » identique d'une exécution à l'autre mais plus lent
  que « epoch », dont le coût est donné à environ 10 % — lu le 2026-12-29.
- [Wasmtime, exécution déterministe](https://docs.wasmtime.dev/examples-deterministic-wasm-execution.html) : préférer « fuel » à « epoch » pour un résultat
  identique — lu le 2026-12-29.
- Code du projet : `prototypes/p2-abi/web/worker.js`, `prototypes/p2-abi/core/src/loader.rs`, `prototypes/p2-abi/core/src/lib.rs`,
  `prototypes/p2-abi/native/src/main.rs` — lu le 2026-12-29.
