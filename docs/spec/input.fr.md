[English](input.md) · **Français**

# Entrées

| Élément | Valeur | État |
|---|---|---|
| Boutons | 12, ceux de la Super Nintendo : gauche 0, droite 1, haut 2, bas 3, A 4, B 5, START 6, SELECT 7, X 8, Y 9, L 10, R 11 | ✓ |
| Joueurs | 1 à 4, chacun ses boutons ; plus d'un s'annonce dans [cart.txt](cartridge.fr.md) | ✓ |
| Clavier du joueur 1 | flèches, X pour A, C pour B, S pour X, D pour Y, E pour L, R pour R, Entrée pour START, Maj droite pour SELECT | ✓ |
| Lecture | une seule fois, au début de l'image : l'état ne change pas pendant `update` | ✓ |
| Manettes | celles du navigateur, boutons aux mêmes places que sur la console ; le stick gauche sert aussi de croix | ✓ |
| Qui joue avec quoi | avec moins de manettes que de joueurs, le clavier est le joueur 1 et les manettes les suivants ; sinon la première manette est le joueur 1 | ✓ |
| Souris et clavier lus par le jeu | prévus | ◐ |
| Tactile et sticks | plus tard | ◐ |

## Entrées programmées

Une règle par ligne, pour rejouer une partie sans joueur (✓). Les règles qui se chevauchent s'ajoutent :

```text
# première-dernière image, puis boutons ; un seul numéro pour une seule image
20-60 right
30-32 right+a
70 a
90-120 right+2:left+2:a   # 2: est le joueur 2
```

`console play` écrit les mêmes règles d'après ce que fait le joueur (✓) : sa partie se rejoue alors exactement, sans lui. Une
ligne `save BASE64` contient la sauvegarde qu'avait le joueur au départ.

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `button(button)` | 1 tant que le bouton est tenu ; 16 de plus au numéro du bouton pour le joueur 2, 32 pour le joueur 3, 48 pour le joueur 4 |
| `button_pressed(button)` | 1 sur la seule image où il est enfoncé |
