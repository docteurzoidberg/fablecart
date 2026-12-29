---
kind: study
status: done
created: 2026-12-29
updated: 2026-12-29
---
# Étude : Souris, doigt et capture

> Étude seulement : aucun code, aucune modification du projet en dehors de ce fichier.

## Contexte

La fiche `docs/spec/input.md` prévoit une souris, sans rien en dire. Aujourd'hui le jeu ne lit que 12 boutons par joueur, sur 16 bits, une
fois au début de chaque image. Un jeu se rejoue à l'identique à partir de ces boutons. Essai prévu dans la démo Sound Room (demande de
l'utilisateur).

## Contraintes

- Tout ce que le jeu lit est enregistré, rejoué, et identique dans les deux hôtes.
- L'agent voit ce que voit le joueur, sans fenêtre.
- La uConsole a une trackball, vue comme une souris ; le téléphone n'a que le doigt.

## Décisions de l'utilisateur (2026-12-29)

1. Clic gauche et clic droit, lus comme des boutons : `button("click")`, `button("rightclick")`. Molette et clic du milieu plus tard.
2. Curseur dessiné par la console, avec une flèche par défaut. Un jeu peut le remplacer par un sprite, animé ou non, et en changer quand il veut.
3. Ligne `mouse=yes` dans `cart.txt`.
4. Doigt et téléphone : hors de ce travail, étude dédiée plus tard, avec une manette dessinée à l'écran. La marque `touch` n'existe donc pas.
5. Capture étudiée et construite tout de suite. Une future runtime pour PC la donnera sans clic : la règle vient des navigateurs, pas de la console.
6. Bouton plein écran sur la page, image agrandie d'un nombre entier de fois.
7. Position arrêtée au bord de l'image ; un glisser commencé dans l'image continue dehors (proposé, non contesté).

## Options

| Sujet | Option | Pour | Contre |
|---|---|---|---|
| Curseur | dessiné dans l'image par la console | pixels du jeu, vu par l'agent, même chose partout | suit la main avec une image ou deux de retard (estimé, à mesurer) |
| Curseur | image donnée au navigateur | aucun retard | absent des captures, à refaire pour chaque hôte, animation à la main |
| Doigt | confondu avec la souris | rien à faire | un effet de survol reste allumé après le toucher |
| Doigt | clic, plus une marque `touch` | même code pour les deux, et le jeu peut s'adapter | une valeur de plus |
| Capture | absente | plus simple | pas de jeu à la première personne à la souris |
| Capture | demandée par le jeu, donnée au clic suivant | c'est la règle des navigateurs | le jeu doit gérer la perte (Échap) |

## Recommandation

- **Curseur** : dessiné par la console, en dernier, au-dessus de tout. La flèche prend la couleur la plus claire et la plus sombre de la palette
  en cours. Il est caché pendant une capture et tant que la souris n'a pas bougé.
- **Doigt** : reporté (décision 4).
- **Capture** : `captureMouse(true)` la demande ; la page l'obtient au clic suivant et l'explique au joueur. `mouse().captured` dit si elle est
  active, `dx` et `dy` donnent le mouvement depuis l'image précédente, sans dépendre de la taille de la fenêtre. Échap ou un changement de
  fenêtre la retire : le jeu se met en pause.
- **Sans fenêtre** : la capture est donnée aussitôt, et les mouvements s'écrivent dans le fichier d'entrées.

## Questions

Plus aucune : réponses dans les décisions.

## Hors périmètre

Molette, clic du milieu, plusieurs doigts, plusieurs souris, clavier lu par le jeu.

## Sources

Vérifiées le 2026-12-29.

- Capture : https://w3c.github.io/pointerlock/ et https://developer.mozilla.org/en-US/docs/Web/API/Element/requestPointerLock : geste du
  joueur obligatoire, sortie toujours possible par Échap, refus juste après une sortie par Échap, perte en changeant de fenêtre.
- Navigateurs (données de compatibilité de MDN) : Chrome 37, Firefox 50, Safari 10.1, Chrome Android 144 ; absente de Safari sur iPhone.
- Souris, stylet ou doigt : https://developer.mozilla.org/en-US/docs/Web/API/PointerEvent/pointerType
