---
kind: study
status: done
created: 2026-12-30
updated: 2026-12-30
---
# Étude : La page de démos (archivée)

> Fait et en ligne depuis le 2026-12-28. Tiré de `study-website.md`, qui ne décrit plus que le vrai site.

## Contexte

En attendant le vrai site, une page fixe montre nos jeux et nos démos, choisis à la main : <https://docteurzoidberg.github.io/fablecart/>.

- `tools/build_site.py` l'écrit dans `dist/site`, d'après `tools/site/games.json`. Il refuse de finir si un fichier contient un chemin personnel.
- `tools/publish_site.sh` contrôle, montre ce qui partirait, et n'envoie qu'avec `--push`, sur accord de l'utilisateur. GitHub Pages la sert.
- Mode d'emploi et pièges rencontrés (bloqueurs de publicité, versions mélangées par le navigateur) : skill `console-check`.

## Contraintes

Aucun programme ne tourne derrière : ni compte, ni envoi de jeu, ni catalogue qui se remplit seul.

## Options

Sans objet : la page est faite.

## Recommandation

Elle reste en ligne telle quelle jusqu'à l'ouverture du vrai site. Aucun travail prévu, sauf y ajouter un jeu ou une démo.

**À savoir :** tous les jeux se jouent à la même adresse, `play/?cart=../games/NOM.wasm`. Dans Discord, un lien vers un jeu montre donc l'image et le texte de la page entière : les réseaux ne lancent pas les
scripts, ils ne lisent que ce qui est écrit dans la page. Le vrai site donne une page à chaque jeu.

## Questions

Aucune.

## Hors périmètre

Le vrai site : `plans/study-website.md`.

## Sources

Journal, entrées du 2026-12-28 au 2026-12-30.
