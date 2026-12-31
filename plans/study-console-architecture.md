---
kind: study
status: done
created: 2026-12-28
updated: 2026-12-28
---
# Étude : Fantasy console orientée agents : architecture, faisabilité, complexité

> Cadrage terminé le 2026-12-28. Les points « à prouver » sont testés par du code dans
> `plans/plan-prototypes.md` ; leurs résultats corrigeront cette fiche.

## Contexte

Créer une fantasy console **publique et orientée agents** : un joueur décrit son jeu à Claude ou à un autre LLM, et
l'agent l'écrit, le teste et le corrige, sans que le joueur écrive une ligne de code. C'est la caractéristique
principale. La seconde est de laisser le **choix du langage**.

La console fournit le « matériel virtuel » (vidéo, sprites, son, entrées). Les jeux s'écrivent avec des langages et des
outils existants, sans éditeur intégré.

## Contraintes

Décisions de l'utilisateur du 2026-12-28 :

| Sujet | Décision |
|---|---|
| Plateforme | logiciel ; web d'abord, testable en local sous Linux, macOS et Windows |
| Usage du LLM | d'abord un agent installé sur le PC du joueur (Claude Code, Codex, Cursor…) |
| Langages des jeux | Rust, C, C++, Lua, JavaScript/TypeScript, Python ; **TypeScript et Rust en premier** |
| Langages exclus | Kotlin, Java |
| Écran | 320×240, 8 bits par pixel, palette de 256 couleurs |
| Plans | 4 plans qui défilent, sprites devant ou derrière, 1 plan fixe au-dessus ; peut évoluer selon les essais |
| Rendu | logiciel, sur le processeur |
| Contrat jeu/console | fonctions ; assembleur étudié plus tard |
| 3D et voxel | second temps, en **librairies** |
| Limites | généreuses |
| Entrées | manette, souris, clavier |
| Licence | MIT |
| Méthode | du code d'essai est écrit pendant la phase d'étude |

Aucun lien avec les autres projets de l'utilisateur.

## Existant

| Console | Écran | Couleurs | Langages | Isole les jeux | Outils pour agents |
|---|---|---|---|---|---|
| **Pyxel** | non vérifié | non vérifié | Python | non, selon pyxel-mcp | **oui**, par son auteur : exécution sans fenêtre, entrées programmées, captures, état |
| PICO-8 | 128×128 | 16 | Lua | non vérifié | oui, par des tiers |
| TIC-80 | 240×136 | 16 | une dizaine de scripts + WASM | non vérifié | non trouvé |
| WASM-4 | 160×160 | 4 | compilés en WASM | oui (WASM) | non trouvé |
| MicroW8 | 320×240 | 256 | compilés en WASM | oui (WASM) | non trouvé |
| WASM-AD | 240×160 | RGB555 | Rust, C/C++, Zig, AssemblyScript, Go | oui (WASM) | exécution sans fenêtre, replays |

- **Pyxel est le concurrent le plus proche** : outils pour agents et 3D logicielle (Cube). Il se limite à Python.
- **MicroW8** a déjà la résolution et la palette visées, mais ni plans ni sprites matériels dans sa documentation.
- **WASM-AD** est un bon modèle de méthode : spécification écrite, suite de conformité, images identiques partout.
- **Place libre** : aucune console trouvée ne réunit choix du langage, jeux isolés, outils pour agents prévus dès le
  départ, et partage par un simple lien web. La recherche n'est pas exhaustive.

Ce que disent les études sur les agents qui font des jeux :

- GameDevBench : 51,4 % de réussite sur les tâches de gameplay, 33,0 % sur le graphisme 2D. Un retour visuel fait passer
  GPT-5.4 de 41,1 % à 52,0 %.
- GameXpert-Bench : les agents créent mieux une base jouable qu'ils ne trouvent les défauts ou vérifient l'exécution.

Conséquence : la valeur est dans la **boucle de vérification** (voir, mesurer, rejouer), plus que dans la génération.

## Options

Une sous-section par décision. L'option retenue est en gras.

### D1. Base de départ

| Option | Pour | Contre |
|---|---|---|
| Étendre MicroW8, WASM-4 ou TIC-80 | runtimes déjà faits | limites et format au cœur de ces projets |
| **Nouveau projet** | agents, états et librairies prévus dès le départ | tout est à faire |

### D2. Format d'exécution : WebAssembly

Seule option qui réponde à la fois à « plusieurs langages », « web d'abord » et « jeux d'inconnus ».

| Fonction WASM | Safari (le plus tardif) | Choix |
|---|---|---|
| SIMD 128 bits, appels terminaux, exceptions finales | 18.4 au plus | acceptés |
| Ramasse-miettes (GC) | 18.2 | **refusé** : Kotlin et Java sont exclus, et il empêche les sauvegardes d'état |
| Threads, SIMD relâché | 15.2 / 27.3 | refusés : non déterministes |
| Multi-mémoire, memory64 | 27.3 | refusés : trop récents |

### D3. Langages

| Groupe | Langages | Fonctionnement |
|---|---|---|
| **Premier** | TypeScript/JavaScript | types vérifiés, code converti en JavaScript, exécuté par QuickJS embarqué dans la cartouche |
| **Premier** | Rust | compilé directement en WASM ; sert aussi à écrire les librairies |
| Ensuite | C, C++ | compilés ; petite couche WASI selon la bibliothèque standard utilisée |
| Ensuite | Lua, Python | interpréteur embarqué : Lua, MicroPython (sans paquets `pip`) |

- TypeScript par défaut : rien à compiler pour le joueur, et les erreurs de type sortent avant le lancement. TypeScript
  7.1.2 est livré en exécutables natifs par système : Node n'est pas nécessaire chez le joueur (vérifié sous Linux en P3).
- Les types sont effacés sans déplacer le code : les erreurs d'exécution donnent la ligne et la colonne du `.ts`. En
  échange, la syntaxe qui produit du code (`enum`, `namespace`) est refusée, avec un message clair.
- Pas d'API du navigateur dans les jeux JavaScript (ni DOM, ni `fetch`).
- AssemblyScript est écarté comme équivalent de TypeScript : la syntaxe se ressemble mais le langage diffère, ce qui
  risque de tromper les LLM *(jugement, non mesuré)*.

### D4. Contrat entre le jeu et la console (ABI)

| Option | Pour | Contre |
|---|---|---|
| Mémoire à adresses fixes | esprit rétro | réglages par langage, évolution bloquée |
| **Fonctions + copies en bloc** | tous les langages, extensible, validable | deux chemins à documenter |

Le jeu exporte `init` et `update` (60 fois par seconde). La console possède la VRAM. Les ressources passent de la
cartouche à la VRAM par numéro. L'ABI est versionnée dès le premier jour, et marquée instable jusqu'à ce que de vrais
jeux l'utilisent.

### D5. Plans

```text
 front   window plane : fixed, never scrolls (score, dialogs)
         BG3  \
         BG2   |  each: tiles or bitmap, own x/y scroll,
         BG1   |  optional per-line scroll
         BG0  /
 back    backdrop color

 sprites : each one picks its priority, in front of or behind any plane
```

Inspiré des consoles 8 et 16 bits, avec moins de limites : tout plan peut être une image, pas de limite de sprites par
ligne. Une librairie 3D ou voxel dessine dans un plan image, donc score et sprites s'affichent par-dessus sans effort.
Rotation, zoom et sol en perspective : essayés en P5 et gardés dans la console (décision de l'utilisateur du
2026-12-28). Détail dans `docs/spec/video.md`.

### D6. Rendu : logiciel

Image identique partout, vérifiable par empreinte, un seul code. Le GPU ne sert qu'à agrandir l'image finale.

Mesures du 2026-12-28 (essai jetable hors projet ; Node 22, un cœur de Ryzen 5 5600G ; médiane ; une image dure
16,7 ms). Le code C est naïf et l'aspect des images n'a pas été contrôlé. **Aucune mesure sur téléphone.**

| Essai | Temps |
|---|---|
| C, terrain voxel par carte de hauteurs | 1,4 ms |
| C, 1 000 triangles texturés, z-buffer (208 000 pixels) | 1,9 ms |
| C, 4 000 petits triangles (217 000 pixels) | 2,3 ms |
| C, monde voxel 128³, pleine résolution / demi-résolution | 71 ms / 19 ms |

| Langage | Interpréteur (compressé) | 1 000 objets mobiles | Écran rempli pixel par pixel |
|---|---|---|---|
| C | — | 0,002 ms | 0,007 ms |
| Lua (wasmoon 1.16.0) | 272 Ko (111 Ko) | 0,20 ms | 3,0 ms |
| JavaScript (QuickJS, paquet 0.32.0) | 503 Ko (231 Ko) | 0,38 ms | 5,1 ms |
| Python (MicroPython 1.29.0) | 450 Ko (198 Ko) | 1,9 ms | 50 ms |

Les scripts suffisent pour la logique ; la console et les librairies dessinent. Rust n'a pas été mesuré.

### D7. Librairies : modules WASM copiés dans la cartouche

| Option | Pour | Contre |
|---|---|---|
| Une librairie par langage | intégration naturelle | à réécrire pour chacun ; trop lent en script |
| Moteurs dans la console | rapide | gonfle l'ABI, à figer pour toujours |
| **Module WASM embarqué dans la cartouche** | écrit une fois, sert à tous les langages ; une mise à jour ne casse aucun ancien jeu | assemblage de plusieurs modules à mettre au point |

**Prouvé en P6** : le même fichier `voxel.wasm` sert au même jeu en Rust et en TypeScript, avec les mêmes images. Chaque
librairie garde sa mémoire et échange ses données par les images de la console. Détail dans `docs/spec/languages.md`.

L'interpréteur d'un langage de script reste, lui, le programme principal de la cartouche. Ordre : **terrain voxel**, puis 3D (triangles et petits
objets voxel). Un terrain de **cubes** sans grotte ni
surplomb est fait en P6 (1,2 ms par image) ; un vrai monde de cubes façon *Minecraft* reste écarté (71 ms mesurés).

### D8. Cœur et exécution locale

**Cœur en Rust**, compilé en WASM pour le web et en natif. **Une seule commande** à installer, qui ouvre le jeu dans le
navigateur ou l'exécute sans fenêtre (wasmtime). Application de bureau plus tard. Le Web Worker du navigateur permet
d'arrêter un jeu bloqué sans figer la page.

### D9. Sauvegardes d'état et déterminisme

**Les deux sont garantis.** Mêmes entrées, même résultat ; et l'état complet se sauvegarde à chaque image. C'est ce qui
permet à l'agent de rembobiner avant un bug. Conditions : horloge et hasard fournis par la console, pas de GC WASM, tout
l'état dans les mémoires et variables que la console peut lire. **Prouvé en P4**, QuickJS compris : revenir en arrière
prend 1 à 6 ms, et un état sauvegardé sans fenêtre se charge dans le navigateur, et inversement.

La console contrôle chaque cartouche avant de la lancer et refuse celles qui casseraient ces promesses : threads, GC,
plus de 16 Mo de mémoire, table modifiée, variable d'un type non sauvegardable. Un état n'est valable que pour la
cartouche exacte qui l'a créé : modifier le jeu invalide ses états *(à traiter pour l'agent, en P8)*.

### D10. Outils pour agents

Une commande à sorties JSON, utilisable par tout agent, avec une fine couche MCP et un skill par-dessus.

| Besoin de l'agent | Outil |
|---|---|
| Démarrer | créer un projet avec sa documentation courte pour LLM |
| Vérifier sans lancer | erreurs avec fichier, ligne et correction proposée |
| Jouer | N images, entrées programmées, condition d'arrêt |
| Voir | captures, planche de plusieurs images, différences entre deux images |
| Mesurer | variables du jeu, sprites et plans affichés, temps par image |
| Rembobiner | sauvegarder, restaurer, rejouer |
| Créer images et sons | sprites, cartes et musique en fichiers texte ; import PNG |
| Montrer au joueur | ouvrir dans le navigateur, exporter une page partageable |

### D11. Limites et entrées

- Mémoire 16 Mo, VRAM 4 Mo, mémoire son 2 Mo, cartouche 8 Mo, sauvegarde 64 Ko, 512 sprites : valeurs de départ, à caler par les essais.
- Pas de limite de processeur imposée ; temps par image visible en développement. *(remis en cause le 2026-12-29 : `history/study-virtual-speed.md`)*
- Entrées : manette (croix + 8 boutons, 4 joueurs), souris, clavier. Tactile et sticks plus tard.

### D12. Son

Choix de l'utilisateur du 2026-12-28 : ondes simples **et** échantillons ; musique jouée **par la console** ; synthèse FM
et morceaux enregistrés (MP3/OGG) **plus tard**. Le reste du tableau est proposé, à confirmer par le prototype P7.

| Élément | Spécification de départ |
|---|---|
| Voix | 16, partagées entre musique et bruitages ; si tout est pris, la moins prioritaire est coupée |
| Source d'une voix | carré (largeur réglable), triangle, dents de scie, sinus, bruit, onde dessinée, ou échantillon |
| Réglages par voix | volume, panoramique, enveloppe, glissement de hauteur, vibrato, priorité |
| Échantillons | import WAV, bouclage, hauteur variable ; mémoire son de 2 Mo séparée de la VRAM |
| Effet global | un écho, dosé voix par voix |
| Musique | séquenceur dans la console, fichier texte commun à tous les langages |
| Flux libre | le jeu ou une librairie peut envoyer ses propres échantillons (synthé FM futur, par exemple) |
| Sortie | 48 kHz stéréo, soit 800 échantillons par image ; `AudioWorklet` sans `SharedArrayBuffer` |
| Déterminisme | calcul en entiers, même résultat partout ; état inclus dans les sauvegardes d'état |

Latence visée : 2 à 3 images d'avance, soit 33 à 50 ms, plus celle du navigateur *(calculé, à mesurer)*.

Un LLM n'entend généralement pas le résultat. Les outils pour agents fournissent donc un fichier WAV et un **rapport
lisible** : notes jouées, volume, saturation, silences, voix coupées.

## Recommandation

```text
 player + LLM agent
        |
 agent tools (CLI, thin MCP, skill)
        |
 cartridge = game (+ script runtime) + chosen libraries (3D, voxel)
        |  functions, ABI v1
 console core = planes, sprites, sound, input, save states
        |
 web player (Worker)   |   headless native   |   desktop app (later)
```

| Partie | Complexité | Risque |
|---|---|---|
| ABI, cartouche, assemblage de plusieurs modules | élevée | **élevé** |
| Sauvegardes d'état | moyenne | moyen, à prouver avec QuickJS |
| Chaîne TypeScript (types, conversion, erreurs lisibles) | moyenne | moyen |
| Plans et sprites | moyenne | faible |
| Son | moyenne | moyen (latence) |
| Outils pour agents | moyenne | faible techniquement, **élevé** sur l'utilité réelle : seul un essai avec un agent le dira |
| Librairie terrain | faible | faible |
| Librairie 3D | élevée | moyen |
| Six langages | faible chacun, entretien continu | moyen |

**Faisabilité : bonne.** Prouvé : images identiques en web et en natif (P2), TypeScript (P3), états avec QuickJS (P4),
librairies partagées (P6). Reste à prouver : son, vitesse sur téléphone, et un agent qui réussit un jeu avec la seule
documentation fournie.

## Questions

Toutes les questions de cadrage ont leur réponse (tableau des Contraintes). Restent ouvertes, à trancher par les essais :

1. Rotation et zoom des plans dans la console, ou en librairie ?
2. Valeurs finales des limites.
3. Format texte des sprites, cartes et musiques le mieux réussi par les agents (syntaxe musicale comprise).
4. Nom du projet.

## Hors périmètre

Console matérielle, éditeurs intégrés, site avec chat LLM intégré, galerie en ligne, jeu en réseau, assembleur, monde
voxel, application de bureau, synthèse FM, morceaux MP3/OGG.

## Sources

Vérifiées le 2026-12-28. « Résumé » : lu à travers un résumé de recherche, pas à la source.

- [pyxel-mcp](https://github.com/kitao/pyxel-mcp) et [pico-8-mcp](https://github.com/wstephenson/pico-8-mcp)
- [GameDevBench](https://arxiv.org/abs/2602.11103) et [GameXpert-Bench](https://arxiv.org/abs/2608.21833) (résumés des articles)
- [MicroW8, documentation](https://exoticorn.github.io/microw8/docs/), [WASM-AD](https://github.com/raskell-io/wasm-ad)
- [WASM-4](https://github.com/aduros/wasm4), [TIC-80](https://github.com/nesbox/TIC-80/wiki) (résumé)
- [MDN browser-compat-data 8.1.14](https://unpkg.com/@mdn/browser-compat-data/data.json) : versions des navigateurs
- [TypeScript 7.1.2](https://www.npmjs.com/package/typescript) : paquets natifs par système (registre npm)
- [GitHub Pages, en-têtes COOP/COEP](https://github.com/orgs/community/discussions/13309) (résumé)
- [TIC Topos](https://petet.itch.io/tic-topos) : paysage voxel pour TIC-80 (résumé)
- PICO-8 (couleurs, langage) : connaissances générales, non revérifié.
