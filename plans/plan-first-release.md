---
kind: plan
status: planned
created: 2027-01-01
updated: 2027-01-01
---
# Plan : Première version publique, la 1.0.0

État des étapes : ○ à faire · ● en cours · ✓ fait · ✗ abandonné

## Objectif

Publier la 1.0.0, la version à partir de laquelle la promesse de `docs/spec/contract.md` prend effet : un jeu fait avec elle marchera toujours. Ce jour-là, la console
se programme en plusieurs langages, se joue sur téléphone, a ses outils de dessin et de musique et un guide pour se passer d'agent ; chacun peut publier sur le site.

**Elle n'est pas pour tout de suite** : elle demande que toute la plateforme soit mûre. Ce plan est un horizon ; les versions 0.x livrent ses morceaux un par un.

## Décisions

- 2027-01-01 — Doivent être prêts avant : le guide sans agent, les autres langages, le jeu sur téléphone, les outils de dessin et de musique.
- 2027-01-01 — Essais avant la sortie : deux invités et l'utilisateur.
- 2027-01-01 — Numéro : **1.0.0**. Avant elle, tout peut changer.
- 2027-01-01 — Le jour de la sortie, le site est **ouvert à tous** pour publier. Jouer l'est déjà.
- 2027-01-01 — La 1.0.0 **n'est pas pour tout de suite** : elle demande la maturité de la plateforme complète (console, outils, guide, site). Aucune date. Finir les étapes ne suffit pas : l'utilisateur juge quand elle est mûre.

## Règles

- Ce plan donne l'ordre ; le détail de chaque morceau reste dans le plan cité, qui fait foi pour son critère.
- Un manque du contrat trouvé en route est ajouté avant la 1.0.0, avec l'accord de l'utilisateur, et la fiche change dans le même commit.
- Chaque morceau fini sort dans une version 0.x, avec l'accord de l'utilisateur, et sert vraiment avant la 1.0.0. Ce qui se voit à l'écran est choisi par lui, sur maquettes.
- Un morceau qui bloque est soumis à l'utilisateur : il décide de l'attendre ou de sortir sans lui.
- `tools/check.sh` avant de dire qu'une étape est faite.

## Étapes

### ○ V1 — Premier essai par un invité

Étape DC3 de `plan-documentation.md`, avec la 0.3.0 et le guide actuel. Le premier invité passe tôt : ce qui l'arrête oriente la suite. Le second est gardé pour V7, avec un regard neuf.

**Fait quand :** il a lancé un jeu puis fait le sien avec un agent, sans aide, et ses remarques sont traitées ou rangées dans une étape.

### ○ V2 — Les autres langages

À décider avant ou avec cette étape : des démos qui couvrent toute la console et allègent les contrôles (brouillon `study-demo-coverage.md`, à reprendre avec l'utilisateur).

Étapes P11 de `plan-prototypes.md` et T4 de `plan-toolchains.md` : C, C++, Lua et Python. En premier parmi les gros morceaux, parce que lui seul peut révéler un manque du contrat.

**Fait quand :** les critères de P11 et de T4 sont remplis.

### ○ V3 — Jouer sur téléphone

Étude des contrôles tactiles, maquettes, puis P10b de `plan-prototypes.md` sur l'Android de l'utilisateur. La page du jeu est celle que montre le site : sa session est prévenue avant.

**Fait quand :** les trois jeux complets se jouent au doigt, et le critère de P10b est rempli.

### ○ V4 — Outil de dessin

Étape D6 de `plan-desktop-app.md`.

**Fait quand :** le critère de D6 est rempli.

### ○ V5 — Outil de musique

Étape D7 de `plan-desktop-app.md`, avec ce que D6 a appris.

**Fait quand :** le critère de D7 est rempli.

### ○ V6 — Guide sans agent

Pages du lot 2 de `plan-documentation.md` (DC2). Celles qui ne dépendent pas des outils s'écrivent dès maintenant, entre les autres étapes ; dessiner et composer attendent V4 et V5.

**Fait quand :** chaque page passe `tools/check_guide.py` et l'utilisateur l'a lue.

### ○ V7 — Essais complets

Le second invité et l'utilisateur suivent le guide, avec puis sans agent, sur des systèmes différents, téléphone compris ; un Mac si l'un d'eux en a un, car personne n'y a vu la fenêtre.

**Fait quand :** chacun a fait, publié et fait jouer un jeu, et aucun défaut bloquant ne reste.

### ○ V8 — Le site ouvert à tous

Dans le projet du site, avec ses propres décisions : création de compte sans invitation, signaler, contrôler et retirer un jeu, mentions légales. D'ici là, publier reste sur invitation.

**Fait quand :** la session du site dit que c'est prêt, et l'utilisateur accepte l'ouverture.

### ○ V9 — Publier la 1.0.0

Relecture complète (skill `console-release`), textes qui disent « tout peut changer » corrigés (`README.md`, `studio/`, contrat), jeux publiés refaits si besoin.

**Fait quand :** l'utilisateur a jugé la plateforme mûre ; la 1.0.0 est publiée et vérifiée, le site l'utilise et il est ouvert.

## Suivi

- 2027-01-01 — plan créé, d'après les réponses de l'utilisateur.

## Reprise

*Mise à jour : 2027-01-01*

- **Où on en est :** plan écrit, aucune étape commencée.
- **En cours, non terminé :** rien.
- **Prochaine action :** V1 dès que la 0.3.0 est publiée, puis V2. Pas de date pour la 1.0.0.
- **En attente de l'utilisateur :** son accord sur l'ordre ; le choix des deux invités et leurs systèmes.
