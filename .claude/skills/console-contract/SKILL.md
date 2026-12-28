---
name: console-contract
description: Ajouter, changer ou retirer une fonction du contrat entre les jeux et la fantasy console (module console_v0), une limite ou un état de la console — liste des fichiers à toucher dans les deux hôtes, le SDK Rust et le moteur TypeScript, règles de déterminisme et de sauvegarde d'état. À charger avant de modifier le cœur (core/src), les hôtes natif et web, cart-sdk ou runtime.c, donc pour toute nouvelle capacité (son, plans, sprites, manettes, sauvegarde du joueur, librairies).
---

# Changer le contrat de la console

Une fonction existe en sept endroits. En oublier un donne une console qui marche dans un hôte et pas dans l'autre.

| Ordre | Fichier | À faire |
|---|---|---|
| 1 | `prototypes/p2-abi/core/src/lib.rs` (ou `planes.rs`…) | le comportement, avec son test |
| 2 | `prototypes/p2-abi/core/src/web.rs` | export vers la page ; nombres seuls : une ligne de la macro |
| 3 | `prototypes/p2-abi/web/console.js` | nombres seuls : un nom dans `DIRECT` ; bloc de mémoire : une fonction avec `push` |
| 4 | `prototypes/p2-abi/native/src/main.rs` | `func_wrap` ; un bloc de mémoire passe par `block` |
| 5 | `prototypes/p2-abi/cart-sdk/src/lib.rs` | déclaration, et enveloppe Rust si elle prend un pointeur |
| 6 | `prototypes/p3-typescript/runtime/runtime.c` | `ABI(…)`, `JS(…)`, puis la table `SDK` |
| 7 | `prototypes/p3-typescript/sdk/cart-sdk.d.ts` | déclaration et commentaire : c'est la documentation que lit l'agent |

Puis la fiche de `docs/spec/` concernée, dans le même commit : `tools/check_spec.py` refuse une fonction absente, en trop,
ou dont le nombre d'arguments diffère. Une nouvelle constante s'ajoute à sa liste `CONSTANTS`.

Dans la page, les fonctions qui prennent un bloc sont dans `abiFor` : chaque module lit et écrit sa propre mémoire. La même
fonction sert donc au jeu et à ses librairies.

## Écrire une librairie

Modèle : `prototypes/p6-voxel/library`. Fonctions à nombres seuls, exportées en camelCase comme dans le `.d.ts`. Données par
les images de la console (`read_image`, `draw_pixels`). Pas d'allocation : sa mémoire ne grandit que si elle déclare un
maximum. Tables de départ à zéro, sinon elles gonflent le fichier. Prouver qu'elle sert à deux langages en comparant leurs
empreintes, comme `tests/check.mjs`.

## Règles

- **Même résultat partout.** Pas de fonction mathématique du système : `libm` pour sinus et cosinus. Pas d'heure, ni de
  hasard autre que `random`. Calculer en entiers quand c'est possible.
- **Tout état vit dans `Console::to_bytes` et `from_bytes`.** Sinon, revenir en arrière change le jeu. `from_bytes` lit un
  fichier peut-être abîmé : il rend `None`, sans jamais paniquer.
- **Un argument absurde ne fait rien** (cœur, qui ne doit jamais paniquer) **ou donne une erreur claire** (SDK). Essayer
  `i32::MIN`, `i32::MAX`, NaN et l'infini. L'agent qui écrit un jeu se corrige grâce au message : dire l'argument fautif et
  les valeurs admises.
- **Un compteur qui ne s'arrête jamais finit par déborder** (son tenu une heure) : prendre le reste avant de multiplier, et
  borner ce que `read` accepte. Remettre à zéro ce qui est fini, sinon la relecture d'un état le refuse.
- **Une fonction qui peut échouer pour plusieurs raisons** rend -1 et laisse son message dans `last_error` : le SDK le
  relance avec la ligne du jeu.
- **Un angle est en degrés, horaire.** Pour un plan c'est celui de la caméra, pour un sprite celui de l'image.
- Les choix visibles des joueurs (nom, limite, comportement) reviennent à l'utilisateur : proposer, avec une
  recommandation.

## Finir

`build-runtime.sh`, puis les vérifications du skill `console-check`. Faire utiliser la fonction par un jeu rejoué dans
`tests/check.mjs` : c'est lui qui prouve l'accord des deux hôtes et la sauvegarde d'état.
