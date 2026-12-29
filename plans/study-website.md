---
kind: study
status: draft
created: 2026-12-29
updated: 2026-12-29
---
# Étude : Le futur site web

> Étude seulement : aucun code, aucune modification du projet en dehors de ce fichier.

## Contexte

Étude à faire plus tard, pour la version publique (étape G3 de `PLAN.md`). Ce fichier rassemble en attendant les demandes de l'utilisateur ; rien n'est
comparé ni décidé.

Aujourd'hui, le site est une page statique faite par `tools/build_site.py`, servie par GitHub Pages. Tous les jeux se jouent sur la même page,
`play/?cart=../games/NOM.wasm`. Le lien du site montre une image et une description dans Discord (balises `og:`), mais un lien vers un jeu montre
celles du site : Discord et les réseaux ne lancent pas les scripts, ils ne lisent donc que ce qui est écrit dans la page.

## Contraintes

- Un auteur publie sans compte ni connexion, au plus simple (souhait du 2026-12-29).
- Un auteur ne peut prendre ni le nom ni l'`id` d'un autre (demande du 2026-12-29). Piste de la signature : `PLAN.md`, étape G3.
- Un jeu ne fait rien sur la machine du joueur en dehors de la console.

## Demandes

- 2026-12-29 — Un lien pour chaque jeu, avec sa propre balise `og:` : son titre, sa description, son image. Ce qui existe déjà : `cart.txt` contient le
  titre, l'auteur et `cover` (image de 320×240). Il manque une description.

## Options

Rien n'est comparé pour l'instant. Points à étudier, par exemple :

| Sujet | À comparer |
|---|---|
| Page de chaque jeu | page écrite d'avance à la publication, ou page faite par un serveur à la demande |
| Adresse d'un jeu | `id`, ou nom d'auteur et titre ; ce que devient l'adresse quand le titre change |
| Image de partage | `cover` seule, agrandie en pixels carrés, ou avec le titre et le nom du site |

## Recommandation

Aucune avant l'étude.

## Questions

À poser au début de l'étude : pour qui est le site, qui peut y publier, qui retire un jeu, et où il est hébergé.

## Hors périmètre

À fixer avec l'utilisateur.

## Sources

Aucune pour l'instant.
