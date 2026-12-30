---
kind: plan
status: in-progress
created: 2026-12-29
updated: 2026-12-30
study: study-virtual-speed.md
---
# Plan : Vitesse virtuelle, la même charge permise sur toutes les machines

État des étapes : ○ à faire · ● en cours · ✓ fait · ✗ abandonné

## Objectif

Un jeu fluide sur le PC de son auteur l'est aussi sur une uConsole et sur toute machine au moins aussi rapide. La console compte le travail de chaque image,
en points, et permet le même total partout.

## Décisions

Réponses de l'utilisateur du 2026-12-29 aux questions de l'étude.

- 2026-12-29 — Q1 : une image trop lourde dure deux tours ou plus ; le jeu ralentit de la même façon partout.
- 2026-12-29 — Q2 : un jeu peut choisir 30 images par seconde, avec deux fois plus de points par image.
- 2026-12-29 — Q3 : les limites s'établissent par des essais sur l'uConsole, en fonction d'elle.
- 2026-12-29 — Q4 : marge, les 100 % valent trois quarts de ce que l'uConsole sait faire, à ajuster après les mesures.
- 2026-12-29 — Q5 : un jeu qui dépasse souvent la limite se publie quand même, avec un avertissement à l'auteur.
- 2026-12-29 — Q6 : le jeu ne connaît pas sa charge. C'est à l'agent d'essayer le jeu et de l'adapter. Tout au plus, le jeu pourrait lire ses images par
  seconde : à trancher en V5.
- 2026-12-29 — Q7 : compter et montrer la charge (V1, V2) avant que la spécification v0 (P9) soit validée ; limite appliquée après les mesures de P10a.
- 2026-12-29 — Ordre : V1, un benchmark lancé tout de suite sur l'uConsole (V1b), V2 avec des coûts mesurés, une petite runtime avec fenêtre pour l'uConsole (essai D1
  réduit de `plan-desktop-app.md`), puis V3 à V5. Ensuite seulement, un nouveau plan pour les runtimes natives complètes, puis le nouveau jeu par un agent neuf.
- 2026-12-29 — Accordé par l'utilisateur : cible ARM ajoutée à Rust sur ce PC ; dossier `~/fablecart-bench` copié sur l'uConsole, rien d'installé, effacé à la fin.
- 2026-12-30 — La runtime de V2b est jetable et ne vise pas l'uConsole en particulier : à terme, une seule runtime Linux ARM générique (décision de l'utilisateur).
- 2026-12-30 — Référence : l'uConsole avec la runtime native, fenêtre ouverte, et non plus le plus lent des navigateurs (proposition de l'utilisateur). Les navigateurs sont mesurés
  pour information : un jeu proche de 100 % peut y saccader sur l'uConsole.
- 2026-12-30 — Aucun réglage du système d'exploitation, ni demandé au joueur ni fait par la runtime : la console doit marcher partout, sur les machines telles qu'elles sont
  (décision de l'utilisateur). L'essai `--speed` de `p11-window`, propre à Linux, est retiré.
- 2026-12-30 — Un étalon, `demos/benchmark` (idée de l'utilisateur) : une démo qui appelle toutes les fonctions du socle et vérifie leurs réponses, puis cinq scènes proches de
  vrais jeux, remplies à une charge connue. Une machine qui les montre sans retard à 100 % tient tous les jeux sous 100 %. Mesurée aussi sur le PC.
- 2026-12-30 — Plafond d'images par seconde au choix dans la runtime, par exemple 30 pour économiser la batterie, en plus de celui de la cartouche (accord de l'utilisateur).
- 2026-12-30 — Limite gardée à 20 millions de points par image, avec de rares ralentissements acceptés sur une machine dont le processeur reste coincé à basse vitesse.
- 2026-12-30 — Pointes de Voxel Strike au-dessus de 100 % acceptées (environ 1 % des images, 138 % au plus) : les supprimer demanderait de réduire les effets.
- 2026-12-30 — Moteur TypeScript compilé pour la vitesse : 330 Ko de plus par cartouche acceptés, contre 15 % de travail en moins par image.
- 2026-12-30 — V5, dépassement avec report : ce qui dépasse 100 % s'accumule, les images légères le remboursent, et le jeu attend un tour chaque fois que le retard
  atteint 100 %. La règle stricte (101 % = deux tours) est écartée.
- 2026-12-30 — V5, son : la musique et les sons continuent à leur vitesse pendant que le jeu attend.
- 2026-12-30 — V5, images par seconde : le jeu ne peut pas les lire. À revoir seulement si un vrai besoin apparaît.
- 2026-12-30 — V5, machine plus lente que l'uConsole : garder la vitesse et sauter des images, sans les dessiner. Trop lente pour cela, elle ralentit le jeu.
- 2026-12-30 — La lecture au hasard dans plus de 128 Ko de mémoire échappe au compte : écart accepté, aucun des trois jeux complets n'est touché.
- 2026-12-29 — L'uConsole peut servir librement aux essais (« tu peux utiliser la uconsole comme tu veux pour les test »), à condition de tout nettoyer après.

## Règles

- Le compte ne dépend que du jeu et des boutons : jamais d'un temps mesuré, ni de la machine, ni du navigateur.
- Tant que V5 n'est pas faite, rien ne ralentit : mêmes images et mêmes sons qu'avant, à vérifier à chaque étape.
- L'uConsole : essais libres, puis ménage complet (fichiers, réglages, programmes lancés).
- Vérification : `tools/check.sh`. Fiche `docs/spec/cpu.md` à jour dans les deux langues à chaque étape.

## Étapes

### ✓ V1 — Compteur, et son coût

`loader.rs` ajoute au chargement un compteur par bloc d'instructions, dans le jeu et dans ses librairies. Mesurer le ralentissement sur Voxel Strike, Small Time
et Lantern Keep, en natif, dans Chromium et dans Firefox.

**Fait quand :** même compte, image par image, en natif et dans les deux navigateurs ; images et sons inchangés ; coût noté. Au-delà de 15 % de temps en plus
sur un jeu complet, retour devant l'utilisateur avant V2.

### ✓ V1b — Benchmark, lancé sur l'uConsole

Une commande lance de petits essais séparés (calcul, mémoire, sprites, plans, textes, voxels, son) et les trois jeux complets rejoués, avec et sans compteur, et note
pour chacun les points et le temps réel. Sans fenêtre, puis dans le navigateur. D'abord sur le PC, puis sur l'uConsole, écran actif et sur secteur. Compiler l'outil
sans fenêtre pour ARM 64 bits. Servira aussi au téléphone (P10b).

**Fait quand :** les mesures des deux machines sont notées, en natif et dans un navigateur, et le coût du compteur sur l'uConsole est connu (même seuil de 15 %).

### ✓ V2 — Charge visible par l'agent

Table de coûts, tirée des mesures de V1b, pour les fonctions de la console, selon la taille dessinée. Charge moyenne, image la plus lourde et fonctions les plus chères dans le
rapport de `console run` ; affichage au choix dans `console play`. Les 100 % restent à confirmer en V3 et le rapport le dit. Le guide de l'agent explique comment
alléger un jeu.

**Fait quand :** les trois jeux complets ont une charge dans leur rapport, identique dans le navigateur et sans fenêtre ; un essai le vérifie.

### ✓ V2b — Essai : une fenêtre native

Essai D1 réduit de `plan-desktop-app.md`, dans `prototypes/p11-window`, jetable : un programme Linux ordinaire (x86 et ARM 64 bits) qui ouvre une cartouche en plein
écran, avec le son, le clavier et une manette, sans isolement. Rien n'y est propre à l'uConsole : les boutons d'une manette inconnue viennent d'un fichier de réglages.
La vraie runtime viendra du plan des runtimes natives. Comparer au navigateur : calcul, affichage, images manquées, trous du son.

**Fait quand :** les trois jeux complets se jouent en plein écran sur l'uConsole, et les mesures sont notées à côté de celles des navigateurs.

### ✓ V3 — Réglage sur l'uConsole

Avec P10a de `plans/plan-prototypes.md`. Mesurer les trois jeux et de petits essais (calcul, mémoire, sprites, plans, voxels), sans fenêtre et dans la fenêtre native ;
régler sur la **fenêtre native**, plein écran (décision du 2026-12-30). En déduire la table de coûts et le total permis, avec la marge de Q4. Navigateurs mesurés pour
information. Ajouter au benchmark de petits essais en TypeScript, et une lecture en désordre plus proche d'un vrai jeu : ce sont les deux écarts connus de V2.
Écrire l'étalon `demos/benchmark` et le mesurer sur l'uConsole et sur le PC.

**Fait quand :** pour chaque essai, écart noté entre les points et le temps réel ; aucun essai sous 100 % ne dépasse 16,7 ms sur l'uConsole.

### ✓ V4 — Les jeux complets dans la limite

Charge des trois jeux avec la table définitive ; alléger ceux qui dépassent, ou revoir le total.
Comprendre aussi pourquoi `voxel` en cubes passe de 50 à 235 % selon la direction du regard (trouvé en V2).

**Fait quand :** les trois jeux restent sous 100 % hors chargement, ou l'utilisateur a accepté l'écart.

### ✓ V5 — Limite appliquée

- Image trop lourde : attendre 1 tour de plus, ou davantage ; décider ce que deviennent le son et la musique pendant l'attente.
- 30 images par seconde au choix dans `cart.txt`.
- Plafond d'images montrées par seconde au choix du joueur dans la runtime, pour la batterie. Le jeu garde sa vitesse et ses points : seules des images ne sont pas
  montrées.
- Arrêt d'un jeu bloqué selon les points, et non selon le temps réel.
- Avertissement de `console publish` pour un jeu qui dépasse souvent.
- Machine plus lente que l'uConsole : ne pas construire les images qui ne seront pas montrées.

**Fait quand :** un jeu trop lourd ralentit au même endroit en natif et dans le navigateur ; les trois jeux complets sont inchangés ; fiches, guide et table de
coûts dans la spécification.

## Suivi

Une ligne par étape (le résultat) ; le détail va dans `plans/journal.md`.

- 2026-12-29 — plan créé, après les réponses de l'utilisateur à l'étude.
- 2026-12-30 — V1 faite : mêmes points dans les trois hôtes, images et sons inchangés, compteur à +10 % au plus
- 2026-12-30 — V1b faite : fenêtre ouverte sur l'uConsole, Voxel Strike 9 ms, Lantern Keep 7 à 9 ms, Small Time 16 à 18 ms (trop lourd)
- 2026-12-30 — page figée dans Firefox corrigée (retard du son lu pendant le jeu), site republié avec ce seul changement
- 2026-12-30 — V2 faite : charge dans le rapport et dans console play --load, identique partout ; Voxel Strike 68 %, Small Time 131 %, Lantern Keep 44 %
- 2026-12-30 — V2b faite : jeux natifs fluides en plein écran sur l'uConsole (2996 images sur 3000 pour deux jeux, 2834 pour Small Time), boutons et son validés
- 2026-12-30 — Page : une image de jeu par image d'écran ; retards divisés par 3 à 5 dans Firefox ; dans Chromium, par 2 pour Lantern Keep, rien pour Voxel Strike
- 2026-12-30 — V3 mesurée : 100 % = 20 millions de points tient sur l'uConsole, sauf processeur coincé à 600 MHz ; étalon demos/benchmark, PC à 9 fois la limite
- 2026-12-30 — V3 faite : limite de 20 millions de points et écart de la lecture au hasard acceptés par l'utilisateur
- 2026-12-30 — V3 publiée : dépôt et site à jour, benchmark vérifié en ligne dans Chromium
- 2026-12-30 — V4 mesurée : Small Time 131 → 70 %, Voxel Strike 80 → 71 % ; objet au ras de l'œil corrigé dans voxel ; 2997 images sur 3000 sur l'uConsole pour les trois jeux
- 2026-12-30 — V4 faite : pointes restantes et cartouches plus grosses acceptées par l'utilisateur ; commit, dépôt et site mis à jour
- 2026-12-30 — V5 : règle du report, son qui continue, images par seconde non lisibles, vitesse gardée sur machine lente, choisis par l'utilisateur
- 2026-12-30 — V5 faite : trop lourd, un jeu ralentit aux mêmes images partout, vérifié sur PC, navigateur et uConsole ; 473 contrôles réussis

## Reprise

*Mise à jour : 2026-12-30*

- **Où on en est :** V0 à V5 faites, le plan est terminé.
- **En cours, non terminé :** rien.
- **Prochaine action :** envoyer le commit et publier le site, après accord ; puis archiver ce plan.
- **En attente de l'utilisateur :** accord pour l'envoi et la publication ; confirmation des 10 secondes de `init`.
