---
kind: plan
status: in-progress
created: 2027-01-01
updated: 2027-01-01
study: study-contract-freeze.md
---
# Plan : Dernières corrections du contrat avant le gel

## Objectif

Corriger dans `console_v0` ce qui ne pourra plus l'être après le gel, puis écrire la spécification v0. C'est le détail de l'étape P9 de `plan-prototypes.md`.

## Décisions

Réponses de l'utilisateur à l'étude, 2027-01-01 :

- 2027-01-01 — Le hasard est différent à chaque partie ; le départ est écrit dans la partie enregistrée, et les essais gardent le départ fixe.
- 2027-01-01 — Une valeur impossible ne fait rien, et l'auteur reçoit un avertissement qui nomme la valeur.
- 2027-01-01 — `sprite` et `sprite_ex` sortent de `console_v0`. En Rust, `sprite` s'écrit toujours pareil.
- 2027-01-01 — `resource_read`, `load`, `plane_tiles`, `plane_bitmap` et `play_music` comptent leur vrai travail, réglé sur l'uConsole.
- 2027-01-01 — L et R restent, mais un jeu ne les exige jamais : il offre toujours un autre moyen. C'est une règle du guide des agents, pas un refus de la console.
- 2027-01-01 — Un dessin plus rapide est essayé pour les sprites agrandis sans être tournés, avec exactement la même image. S'il n'est pas plus rapide sur l'uConsole, rien ne change.
- 2027-01-01 — P8b, P8c et P8d confirmées telles quelles. L'essai d'une vraie manette attend que l'utilisateur en ait une.
- 2027-01-01 — La vérification complète (`tools/check.sh`) tourne une fois, à la fin des étapes ; pendant une étape, seulement les essais de ce qui change.
- 2027-01-01 — Les jeux prennent leur hasard à la console ; le guide des agents le conseille avec sa raison, sans interdire un générateur à soi (paysage calculé, mesures). Voxel Strike est passé au hasard de la console ; Benchmark garde le sien, ses mesures doivent rester comparables.
- 2027-01-01 — Chaque jeu reçoit les fiches anglaises de la console dans `sdk/docs/`, et `AGENTS.md` dit laquelle ouvrir selon le besoin. Ce qui ne sert qu'au dépôt est dans des paragraphes « Code: », retirés de la copie.

## Règles

- Code, messages et commits en anglais ; fiches et guide dans les deux langues, dans le même commit. Le plan reste en français.
- Pas de commit, de version ni de publication sans l'accord de l'utilisateur.
- Prévenir la session du site avant un maximum de mémoire ou un changement du format des parties enregistrées.
- Prévenir l'utilisateur avant des mesures sur l'uConsole, et les autres sessions avant des mesures exactes.
- Ces changements donnent une version au numéro du milieu (`console-release`).

## Étapes

### ✓ CF1 — Base saine

Moteur de TypeScript refait dès que ses sources changent ; pause qui ne revient plus seule.

**Fait quand :** l'essai de la page qui montrait la seconde pause passe.

### ✓ CF2 — Hasard différent à chaque partie

Un départ tiré par l'hôte au lancement d'une vraie partie, écrit dans la partie enregistrée, gardé dans les états. `run`, `test` et les mesures gardent le départ fixe, sauf demande.

**Fait quand :** deux parties de Rock Shooter n'ont pas les mêmes rochers, chacune se rejoue avec les mêmes empreintes dans les deux hôtes, et les essais des jeux n'ont pas changé.

### ✓ CF3 — Valeurs impossibles et fonctions en double

Couleurs, entrées de palette, plans, priorités, retournements, origines, boutons et parties de la souris : hors limites, rien ne se passe et un avertissement le dit. Retrait de `sprite` et `sprite_ex`.

**Fait quand :** chaque fonction est essayée avec des valeurs hors limites dans les deux hôtes, et les onze jeux publiés donnent les mêmes images qu'avant.

### ✓ CF4 — Coûts

Compter les cinq fonctions oubliées ; essayer le dessin rapide des sprites agrandis ; régler les deux sur l'uConsole.

**Fait quand :** les coûts viennent de mesures sur l'uConsole, et la charge de chaque jeu publié est comparée avant et après.

### ✓ CF5 — Mémoire et contrôle des cartouches

Maximum de mémoire du cœur, d'après nos jeux en marche ; messages de `log` bornés ; fonction inconnue de `console_v0` refusée dès le contrôle ; profondeur des appels écrite dans la fiche.

**Fait quand :** une cartouche piégée est arrêtée avec un message clair dans les deux hôtes, et la session du site est prévenue.

### ✓ CF6 — Collection d'anciens jeux

Les onze fichiers publiés, gardés tels quels, avec les empreintes de leurs images et de leurs sons, rejoués par `tools/check.sh`.

**Fait quand :** la collection est rejouée dans les deux hôtes, et un changement volontaire d'un pixel la fait échouer.

### ○ CF7 — Spécification v0

Écrite à partir des fiches : ce qui est gelé, ce qui peut encore s'ajouter. Règle sur L et R dans le guide des agents. Vérification complète.

**Fait quand :** `tools/check.sh` réussit en entier, et l'utilisateur a validé la spécification.

## Suivi
- 2027-01-01 — CF1 : pause corrigée (25 essais de la page réussis), moteur de TypeScript refait dès que ses sources changent.
- 2027-01-01 — CF2 : deux parties ont un autre hasard, chaque enregistrement le redonne, dans la page et la fenêtre ; fiches copiées dans sdk/docs/ de chaque jeu.
- 2027-01-01 — CF3 : une valeur impossible ne fait rien et est nommée ; sprite et sprite_ex retirées ; les onze jeux publiés gardent les mêmes images et le même travail.
- 2027-01-01 — CF4 : les cinq fonctions sont comptées ; un sprite agrandi sans tourner coûte 12 points par pixel au lieu de 42 ; mêmes images pour les onze jeux publiés.
- 2027-01-01 — CF5 faite : 256 Mo au plus pour le cœur, descriptions et messages bornés, fonction inconnue refusée au contrôle, même profondeur d'appels en TypeScript partout.
- 2027-01-01 — CF6 faite : les onze jeux publiés sont dans le dépôt et rejoués dans les deux hôtes ; un pixel changé fait échouer l'essai.

## Reprise

*Mise à jour : 2027-01-01*

- **Où on en est :** CF1 à CF6 faites. Les coûts sont définitifs, sauf élément nouveau.
- **En cours, non terminé :** rien n'est commité. Vérification complète à lancer une fois, dans CF7.
- **Prochaine action :** CF7. D'abord le test instable de `software/net` (journal, CF5), puis la spécification v0, la règle sur L et R dans le guide des agents, les images du README et les notes de la 0.3.0, enfin `tools/check.sh`.
- **En attente de l'utilisateur :** son accord pour CF7, puis sa validation de la spécification. Pile de Windows : à essayer sur un vrai Windows avec les archives de la 0.3.0. La session du site attend d'être prévenue à la publication.
