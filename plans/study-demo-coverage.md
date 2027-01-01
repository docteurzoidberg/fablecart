---
kind: study
status: draft
created: 2027-01-01
updated: 2027-01-01
---
# Étude : Des démos qui couvrent toute la console, pour montrer et pour vérifier

Brouillon, à reprendre plus tard (utilisateur, 2027-01-01). Rien n'est changé d'ici là.

## Contexte

Demande de l'utilisateur, 2027-01-01 : les contrôles complets rejouent plusieurs jeux qui font la même chose. Il veut des démos qui couvrent ensemble **toutes** les fonctions de la console, et qui servent deux fois : montrer chaque
capacité, et vérifier la console.

**Ce que coûtent les contrôles.** Chez GitHub, 20 minutes pour la 0.2.0, 34 pour la 0.3.0, qui rejoue en plus les onze jeux publiés. Détail de la 0.2.0 :

| Partie | Durée |
|---|---|
| Compiler la console | 5 min 54 |
| Isolement de la fenêtre, surtout de la compilation | 3 min 29 |
| Essais des quatre jeux complets | 2 min 31 |
| Essais unitaires | 1 min 25 |
| Fenêtre | 1 min 21 |
| Démos dans le navigateur | 1 min 09 |
| Tout le reste | environ 4 min |

**Ce que chaque jeu publié apporte.** Mesuré le 2027-01-01 dans Node, en rejouant les 22 parties et en notant chaque fonction appelée et ses variantes (retournement, zoom, origine, plan, bouton…) :

| Jeux | Durée | Fonctions appelées | Ce qu'eux seuls appellent |
|---|---|---|---|
| Benchmark | 1,4 s | 60 sur 66 | 2 fonctions et de nombreuses variantes |
| Les 6 autres démos | 10 s | 48 sur 66 | une variante (`floor` sur un autre plan) |
| Small Time | 64 s | 34 | 3 variantes de plans |
| Voxel Strike | 34 s | 29 | `text`, appelée directement en Rust |
| Cat Burglar | 26 s | 30 | rien |
| Lantern Keep | 10 s | 30 | 2 variantes de plans |

- Les quatre jeux prennent plus de neuf dixièmes du temps de jeu et n'apportent presque rien à la couverture.
- Cinq fonctions ne sont appelées dans aucune de ces parties : `capture_mouse`, `fail`, `last_error`, `log`, `materials`. D'autres contrôles peuvent les couvrir : à vérifier.
- Benchmark est la seule démo à en couvrir beaucoup, mais comme un catalogue : elle ne les montre pas.

**Limite de la mesure :** elle compte des appels, pas les lignes du cœur vraiment exécutées. Un jeu long peut aussi trouver ce qu'une liste ne dit pas : compteur qui déborde, état après vingt minutes, charge au-dessus de 100 %.

## Contraintes

- La promesse du contrat reste vérifiée : des cartouches publiées, jamais reconstruites, rejouées au pixel, à l'échantillon et au point près (`docs/spec/contract.md`).
- Une démo montre une capacité, se comprend seule, et son code sert d'exemple aux agents (`fablecart-studio`).
- Une fonction nouvelle sans démo doit faire échouer le contrôle, comme aujourd'hui avec Benchmark.
- Une démo publiée garde son adresse et son identifiant.

## Options

| | Option | Pour | Contre |
|---|---|---|---|
| A | Garder les onze jeux, mais raccourcir les parties longues | rapide à faire | couverture inchangée, aucune démo de plus |
| B | Benchmark seule, avec les six fonctions qui lui manquent | quelques secondes, tout est couvert | ne montre rien aux joueurs ; un seul programme pour tout juger |
| C | **Une démo par famille, qui couvrent tout ensemble** | chaque capacité a sa démo et son exemple ; un échec désigne la famille | plusieurs démos à écrire |

## Recommandation

**Option C**, en gardant deux jeux complets comme témoins. Les contrôles joueraient :

1. les démos, une par famille, en parties courtes : chaque fonction et chaque variante au moins une fois ;
2. un jeu complet en TypeScript et un en Rust, avec une seule partie chacun, pour la durée et la charge ;
3. une cartouche publiée par série (0.2, 0.3…) pour la promesse, choisie parmi les démos.

Les autres jeux gardent leurs essais, lancés seulement quand on change le jeu, ou avant une version.

Familles, d'après les fiches (proposition) :

| Famille | Démo | État |
|---|---|---|
| Plans, sol, rotation | Airship | existe, à compléter |
| Sprites | Swarm | existe, à compléter : retournements, origines |
| Palettes et couleurs | Living Colors | existe, à compléter : palettes mélangées, listes de couleurs |
| Sons et musique | Sound Room | existe, à compléter : échantillons, sons réglés en jouant |
| Cubes et librairies | Voxel Flight | existe, à compléter : modèles lus par le jeu |
| Boutons, manettes, souris, quatre joueurs | à écrire | ○ |
| Texte, polices, langues du joueur | à écrire | ○ |
| Cartes de tuiles, objets placés dans la carte | à écrire | ○ |
| Progression gardée, hasard, messages d'erreur | à écrire | ○ |

Benchmark garde ses scènes lourdes, qui mesurent la vitesse d'un ordinateur. Ses pages « chaque fonction » deviennent inutiles si les démos couvrent tout.

**Gain attendu, estimé :** surtout les minutes que la 0.3.0 a ajoutées, et une partie des essais des jeux. La compilation, près de la moitié du temps en 0.2.0, ne bouge pas : c'est un autre sujet, à étudier à part si l'attente reste trop longue.

## Questions

1. **Une démo par famille (C) ?** Recommandé. Sinon B, plus rapide mais sans rien à montrer.
2. **Jeux témoins :** Lantern Keep en TypeScript, Voxel Strike en Rust, avec une partie chacun ? Recommandé : Lantern Keep est le plus court des trois en TypeScript.
3. **Les autres jeux complets** sont-ils rejoués seulement quand ils changent et avant une version ? Recommandé.
4. **Les quatre démos à écrire :** ces familles te conviennent-elles ? Les idées de chacune te seront proposées avant d'écrire.
5. **Benchmark :** lui retirer ses pages « chaque fonction » une fois les démos prêtes ? Recommandé.
6. **Quand ?** Recommandé : avec V2 du plan de la 1.0.0 (autres langages), qui profiterait de démos courtes à comparer.

## À vérifier avant le plan

- Couverture des lignes du cœur (`cargo llvm-cov` ou équivalent), pour confirmer ce que les jeux longs apportent vraiment.
- Durée exacte de chaque partie chez GitHub pour la 0.3.0.
- Ce que `software/tests/carts` couvre déjà, pour ne pas le refaire.

## Hors périmètre

Accélérer la compilation ; changer les jeux publiés.

## Sources

- Journal de la publication 0.2.0 chez GitHub, lu le 2027-01-01.
- Mesure des appels du 2027-01-01, script jetable, sur `software/tests/published/`.
