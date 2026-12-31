---
kind: study
status: done
created: 2026-12-31
updated: 2026-12-31
---
# Étude : Des jeux en plusieurs langues

> Étude seulement : aucun code, aucune modification du projet en dehors de ce fichier. Première version, écrite à la demande de l'utilisateur le 2026-12-31 pour être reprise plus en détail **avant la 0.2.0** (décision de l'utilisateur, le même jour).

## Contexte

Question de l'utilisateur, 2026-12-31 : les créateurs peuvent-ils faire des jeux en plusieurs langues, pour les textes du jeu ? Aujourd'hui, seulement à la main.

| Ce qui existe | Où |
|---|---|
| La description d'un jeu dit sa langue, plusieurs possibles, aucune par défaut (décision du 2026-12-31) | `software/core/src/card.rs`, fiche `docs/spec/cartridge.fr.md` |
| Les textes de la page autour du jeu existent en anglais et en français, choisis par `?lang=` ; une langue inconnue donne l'anglais | `software/web/texts.js` |
| La police de la console a les accents d'Europe de l'Ouest ; un caractère absent montre un bloc plein. Un jeu peut apporter sa police | `software/core/src/font.rs`, fiche `video.fr.md` |
| La langue du joueur est notée pour son agent dans `games/PLAYER.md` ; la console et les jeux ne la connaissent pas | `studio/AGENTS.md` |

Ce qui manque : un jeu ne peut pas savoir quelle langue parle le joueur. Il peut seulement la demander sur son écran titre. Le guide des agents n'en dit rien.

## Contraintes

- **Aucune langue par défaut** : pas d'anglais d'office, la première est celle de l'auteur (décision du 2026-12-31 pour les descriptions).
- **Même partie, mêmes images** : la langue change les textes, donc l'image. Elle doit être enregistrée avec la partie, et entrer dans les états sauvegardés. Même problème que le nom des boutons (P8g de `plan-prototypes.md`).
- **Les deux hôtes d'accord** : navigateur et fenêtre donnent la même réponse pour le même joueur.
- **Nouvelle fonction du contrat** : donc une 0.2.0, et avant le gel de `console_v0` (P9). Après, elle resterait possible, mais les jeux de la v0 ne l'auraient pas.
- **Écran de 320×240** : une traduction est souvent plus longue ; un texte peut déborder.

## Options

Comment le jeu connaît la langue :

| Option | Principe | Pour | Contre | Effort |
|---|---|---|---|---|
| A. Rien | chaque jeu demande la langue sur son écran titre | aucun changement | le joueur choisit dans chaque jeu ; chacun le fait à sa façon ; le site n'en sait rien | nul, un exemple dans le guide |
| B. `language()` seule | la console donne la langue du joueur, quelle qu'elle soit | très simple | chaque jeu doit prévoir les langues qu'il n'a pas ; oubli probable | petit |
| C. `languages=fr,en` et `language()` | `cart.txt` liste les langues du jeu, celle de l'auteur d'abord ; la fonction rend toujours une langue de la liste | le jeu n'a rien à prévoir ; le site et les menus connaissent les langues ; même règle que les descriptions | une ligne de plus à tenir juste | petit |
| D. Fichiers de textes | C, plus un fichier de textes par langue dans la cartouche, lus par leur nom | textes séparés du code, faciles à relire et à compléter ; la console signale un texte manquant | nouveau format, nouvelles fonctions, plus long à apprendre pour l'agent | moyen |

Quand la langue change :

| Option | Pour | Contre |
|---|---|---|
| Fixée au démarrage | un jeu peut préparer ses textes une fois ; une partie rejouée n'a qu'une langue | changer de langue relance le jeu |
| À tout moment | immédiat dans les options | textes déjà peints dans un plan à refaire ; change en cours de partie enregistrée |

## Recommandation

**C, avec la langue fixée au démarrage.** Les textes restent dans le code, une liste par langue, et l'agent traduit. D peut venir ensuite sans rien casser, si des jeux ont vraiment beaucoup de textes.

```ini
languages=fr,en
```

- **Choix :** la langue exacte du joueur, sinon la même d'une autre région (`pt` et `pt-BR`), sinon la première de la liste. Règle déjà écrite pour les descriptions.
- **D'où elle vient :** `?lang=` donné par le site, sinon les langues du navigateur ; dans la fenêtre, celle du système, modifiable dans les options (D3d de `plan-desktop-app.md`).
- **Sans la ligne `languages=` :** le jeu a une seule langue, inconnue, et `language()` rend un texte vide.
- **Partie enregistrée :** une ligne `language fr`, comme `save` ; sans elle, la première langue de la liste. État sauvegardé : il garde sa langue.
- **Essais :** `fablecart run --language en`, et la même option dans `tests/TESTS.md`. La console pourrait prévenir quand aucune image n'a été essayée dans une des langues.
- **Guide des agents :** commencer dans la langue du joueur, proposer les autres, montrer les traductions, regarder une image de chaque écran dans chaque langue pour voir ce qui déborde.
- **Site :** afficher les langues de chaque jeu, peut-être un filtre. À voir avec son plan.

Estimé, pas mesuré : l'effort, et le risque de textes qui débordent.

## Questions

1. A, B, C ou D ? (recommandation : C, et D plus tard si le besoin se montre)
2. Langue fixée au démarrage, ou changeable pendant le jeu ? (recommandation : au démarrage)
3. Le joueur choisit-il sa langue une fois pour tous les jeux, dans les options de la console, ou aussi jeu par jeu ? (recommandation : une fois pour tous ; un jeu reste libre d'offrir son propre menu)
4. Un état sauvegardé en français, ouvert par un joueur anglais : garde-t-il le français ? (recommandation : oui, sinon les textes déjà en mémoire se mélangent)
5. Le titre et la jaquette ont-ils aussi une version par langue ? (recommandation : non pour le titre, qui fait l'adresse du jeu sur le site ; la jaquette plus tard)
6. Quelles polices fournir pour les autres alphabets : grec, cyrillique, japonais ? (recommandation : aucune pour la v0, le jeu apporte la sienne ; à étudier avec la taille en mémoire vidéo)
7. L'agent propose-t-il plusieurs langues de lui-même, ou seulement si le joueur le demande ? (recommandation : il le propose une fois, quand le jeu est fini)
8. Si elle est retenue, la faire dans la même étape que P8g ? (recommandation : oui, les deux posent la même question des parties rejouées)

## Réponses de l'utilisateur, 2026-12-31

1. **C** : `languages=` dans `cart.txt`, et `language()`.
2. Fixée au démarrage du jeu.
3. Une fois pour tous les jeux : celle de l'ordinateur, modifiable dans OPTIONS.
4. Un joueur n'ouvre que ses propres états ; s'il a changé de langue depuis, l'état ouvert reprend dans la sienne.
5. Un seul titre et une seule jaquette.
6. Aucun autre alphabet pour la v0.
7. L'agent propose des traductions une seule fois, quand le jeu est fini.
8. Avec P8g, dans la 0.2.0.

## Hors périmètre

- Traduction automatique par la console ou par le site.
- Voix enregistrées, sens d'écriture de droite à gauche.
- Langue de la console elle-même : ses menus sont en anglais (`console-style`) ; une question à part.

## Sources

- Code et fiches du projet cités dans le contexte, lus le 2026-12-31. Aucune source extérieure pour l'instant : regarder plus tard comment d'autres consoles donnent la langue au jeu.
