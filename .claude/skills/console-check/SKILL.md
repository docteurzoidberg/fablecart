---
name: console-check
description: Vérifier la fantasy console et voir ce qu'elle affiche — toutes les vérifications en une commande, captures d'un jeu sans fenêtre, comparaison navigateur et natif, essai dans Firefox, mesure du temps par image. À charger avant de dire qu'un changement du cœur, des hôtes, du SDK, du moteur TypeScript ou d'une cartouche est fini, quand un essai échoue ou que deux hôtes donnent des images différentes, et pour montrer un jeu à l'utilisateur.
---

# Vérifier la console

## Tout vérifier

```bash
tools/check.sh
```

Il trouve Chromium seul (sinon, `CHROME=/chemin`), compare les fiches au code, compile, puis rejoue chaque cartouche dans
les deux hôtes. Il lui faut `prototypes/p3-typescript/vendor/` ; s'il manque, `fetch-vendor.sh` le télécharge (600 Mo :
demander avant). La recompilation de l'hôte natif prend une à deux minutes : donner un délai de 10 minutes.

Après un changement de `runtime/runtime.c`, lancer d'abord `prototypes/p3-typescript/build-runtime.sh` : `check.sh` ne le
recompile que s'il est absent, et essaierait donc l'ancien moteur.

## Voir un jeu

```bash
tools/try_game.sh prototypes/p3-typescript/game/planes "$SCRATCH" prototypes/p2-abi/tests/planes.inputs 110 290 450
```

Puis lire les PNG. Les empreintes prouvent que deux hôtes sont d'accord, pas que l'image est bonne : regarder au moins une
image de chaque écran changé. Une cartouche Rust se lance directement avec `headless` (options dans
`docs/spec/agent-tools.md`).

## Écouter un jeu

`headless CARTOUCHE --inputs FICHIER --sound-report rapport.txt --wav son.wav`. Les empreintes comprennent le son : une
différence sans différence à l'écran vient donc de lui. En direct, `&listen=SECONDES` dans l'adresse de la page mesure
l'attente et les coupures. Seul l'utilisateur juge si c'est beau : lui donner l'adresse à écouter.

## Deux hôtes différents

1. Écrire les empreintes avec `--hashes`, et trouver la première image qui diffère.
2. Causes à chercher d'abord : fonction mathématique du système au lieu de `libm`, état du jeu ou de la console absent de
   `Console::to_bytes`, fonction reliée dans un seul des deux hôtes.

## Montrer à l'utilisateur

```bash
node prototypes/p2-abi/tests/server.mjs
```

À lancer en tâche de fond ; il sert les fichiers du disque, donc recharger la page suffit après une compilation. Adresses :
`http://localhost:8640/?cart=shooter`, `http://localhost:8640/?cart=/p3/planes.wasm`, `http://localhost:8640/?cart=/p6/voxel-ts.wasm`,
`http://localhost:8640/?cart=/p7/room.wasm`. Une nouvelle route dans `server.mjs` demande de le relancer. Pour mesurer dans son
navigateur : ajouter `&frames=600&inputs=planes.inputs`, la page affiche alors le temps par image.
