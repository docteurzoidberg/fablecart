---
kind: plan
status: in-progress
created: 2026-12-30
updated: 2027-01-01
---
# Plan : Documentation

État des étapes : ○ à faire · ● en cours · ✓ fait · ✗ abandonné

## Objectif

Une documentation pour les personnes, écrite dans le dépôt en français et en anglais, qui reste vraie quand la console change. Elle accompagne quelqu'un depuis le lancement
d'un jeu qu'il n'a pas créé jusqu'à la publication du sien, avec ou sans agent.

## Décisions

Réponses de l'utilisateur du 2026-12-30.

- Q1 — **Lecteurs : les créateurs**, avec un agent et aussi sans. Les joueurs sont considérés comme des créateurs : la documentation couvre donc aussi « lancer un jeu qu'on n'a pas créé ».
- Q2 — Des pages Markdown **dans le dépôt** d'abord. Le site, qui a son propre projet, les reprendra.
- Q3 — En français et en anglais, **écrites en français puis traduites**. Un skill vérifie que les deux pages existent et que la documentation suit le socle.
- Q4 — Plan maintenant. Les pages s'écrivent **au fur et à mesure**, quand on repasse sur une partie qui mérite d'être documentée.
- Plan, dossier `docs/guide/` et liste des pages acceptés ; DC1 vient après D1 de `plan-desktop-app.md`.
- Q5 — Des images, faites par un script, jamais des captures à la main.

## Règles

- **Une page décrit ce qui existe.** Ce qui est prévu ne s'écrit pas au présent ; l'installation et la runtime attendent d'exister.
- Une page est courte et répond à une question. Le détail reste dans `docs/spec/`, le guide des agents dans `AGENTS.md` : y renvoyer, ne pas recopier.
- Chaque exemple de code est compilé et joué par un script. Une commande citée est une commande qui a été lancée.
- Les deux langues changent dans le même commit.
- Quand une étape d'un autre plan change ce que voit un créateur, elle met à jour sa page, ou en ajoute une à la liste de DC2.
- Avant de dire qu'une page est finie : le contrôle de DC1, puis `tools/check.sh`.

## Étapes

### ✓ DC1 — Le cadre et le contrôle

- Dossier `docs/guide/`, une page `NAME.fr.md` et sa traduction `NAME.md`, avec un sommaire. Le noter dans le tableau des langues de `CLAUDE.md`.
- `docs/guide/follows.json` dit de quels fichiers du socle chaque page dépend, tels qu'ils étaient à la dernière relecture.
- Script `tools/check_guide.py`, ajouté à `tools/check.sh`. Il signale : une page sans sa jumelle ; deux pages de structure différente ; une fonction, une commande ou une option qui n'existe
  plus ; un exemple qui ne compile pas ; un lien cassé ; une page dont un fichier suivi a changé depuis sa relecture.
- Skill `console-docs` : quand écrire une page, comment, relire la traduction (le script ne voit pas une traduction fausse), lancer le script et traiter ce qu'il signale.
- Images : `tools/build_images.py` en fait aussi pour les pages.
- Une première page pour essayer l'ensemble : « Lancer un jeu ».

**Fait quand :** la page « Lancer un jeu » existe dans les deux langues, et le script échoue quand on retire une jumelle, renomme une fonction citée ou casse un exemple.

### ○ DC2 — Les pages, au fur et à mesure

Une page est cochée quand elle passe le contrôle et que l'utilisateur l'a lue.

| Page | Peut s'écrire | État |
|---|---|---|
| Lancer un jeu qu'on n'a pas créé | maintenant, dans le navigateur ; complétée après D3 de `plan-desktop-app.md` | écrite, à lire par l'utilisateur |
| Est-ce sans danger ? (cartouches inconnues, compiler les sources d'un autre) | maintenant pour le navigateur | ○ |
| Installer la console | écrite pour Linux, Windows et Mac ; le chemin par l'agent s'ajoute quand `fablecart-studio` est public | à lire par l'utilisateur |
| Décrire son jeu à un agent, demander des changements, signaler un défaut | maintenant | ○ |
| Faire son premier jeu sans agent, pas à pas | maintenant | ○ |
| Dessiner : images, planches, palettes, plans | maintenant | ○ |
| Sons et musique | maintenant | ○ |
| Boutons, manettes, souris, plusieurs joueurs | après P8g de `plan-prototypes.md` (nom des boutons) | ○ |
| Garder les scores et la progression | maintenant | ○ |
| Un jeu qui tourne partout : la vitesse de la console | maintenant | ○ |
| Chercher un défaut : rejouer, regarder, écouter | maintenant | ○ |
| Partager son jeu | l'envoi du fichier, maintenant ; le site, après P8j de `plan-prototypes.md` et son ouverture | ○ |

Ordre par lots (accord de l'utilisateur dans la session du site, 2027-01-01), une fois la 0.2.0 en ligne sur le site :

1. De l'idée au site : « Décrire son jeu à un agent », « Partager son jeu » avec la publication sur le site, corrections de « Installer » et « Lancer un jeu » après sa lecture. Puis DC3, avec un invité.
2. Sans agent : premier jeu pas à pas, dessiner, sons et musique, boutons et manettes, garder les scores.
3. Est-ce sans danger, la vitesse de la console, chercher un défaut.

L'utilisateur relit le français avant la traduction. La session du site donne les faits de son côté et relit « Partager son jeu ». Le site prendra les guides de `main`, parfois plus récents que la version publiée :
sur `main`, ils décrivent donc toujours la dernière version publiée.

**Fait quand :** toutes les pages gardées sont cochées.

### ○ DC3 — Essai par une personne

Quelqu'un qui ne connaît pas Fablecart suit les pages seul, avec un agent puis sans. Ce qui l'a arrêté corrige la page, ou la console.

**Fait quand :** cette personne a lancé un jeu puis fait le sien, sans aide, et ses remarques sont traitées.

## Suivi

Une ligne par étape (le résultat) ; le détail va dans `plans/journal.md`.

- 2026-12-30 — plan créé, après les réponses de l'utilisateur aux cinq questions de cadrage.
- 2026-12-30 — DC1 faite : contrôle, skill et page « Lancer un jeu » ; console play accepte un fichier
- 2026-12-30 — Page « Installer la console » écrite et essayée avec la vraie 0.1.0.

## Reprise

*Mise à jour : 2027-01-01*

- **Où on en est :** DC1 faite. Deux pages écrites : « Lancer un jeu » et « Installer la console », à jour pour la 0.2.0. Ordre des autres fixé, en trois lots (DC2).
- **En cours, non terminé :** rien.
- **Prochaine action :** lot 1, quand la 0.2.0 est en ligne sur le site ; demander alors à la session du site les faits de son côté (invitation, compte, clé, mise à jour, retrait, effacement).
- **En attente de l'utilisateur :** sa lecture de `docs/guide/play-a-game.fr.md` et de `docs/guide/install.fr.md`.
