# Outils pour agents

La caractéristique principale de la console : un joueur décrit son jeu, un agent l'écrit, l'essaie et le corrige.

| Besoin | Outil | État |
|---|---|---|
| Vérifier sans lancer | `cart build` : erreurs avec fichier, ligne et colonne | ✓ TypeScript |
| Assembler | `cart build` pour TypeScript, `cart pack` pour un programme compilé ; librairies ajoutées d'elles-mêmes | ✓ |
| Jouer sans joueur | console sans fenêtre et entrées programmées | ✓ |
| Voir | capture PNG d'une image | ✓ |
| Entendre | rapport de ce qui a été joué et des défauts, fichier WAV | ✓ |
| Rembobiner | sauvegarder, restaurer, rejouer | ✓ |
| Sorties JSON | sur toutes les commandes | ◐ étape P8 |
| Planche d'images, différences | | ◐ étape P8 |
| Lire les variables du jeu, compter sprites et plans | | ◐ étape P8 |
| Créer images, sons et musique en texte | cartes par le programme du jeu | ✓ |
| Démarrer un projet, documentation courte pour LLM | | ◐ étape P8 |
| Montrer au joueur | page web locale ; page partageable plus tard | ◐ |
| Couche MCP et skill pour les agents des joueurs | | ◐ |

## Options de la console sans fenêtre

`headless CARTOUCHE.wasm`, puis :

| Option | Effet |
|---|---|
| `--frames N` | s'arrête à l'image N, 600 par défaut |
| `--inputs FICHIER` | entrées programmées, voir [input.md](input.md) |
| `--png FICHIER` | capture de la dernière image |
| `--sound-report FICHIER` | ce qui a été joué, saturation, voix coupées, silences, voir [sound.md](sound.md) |
| `--wav FICHIER` | le son de la partie |
| `--hashes FICHIER` | une empreinte par image, son compris, pour comparer deux exécutions |
| `--save-at N`, `--save FICHIER` | écrit un état à l'image N |
| `--load FICHIER` | part d'un état |
| `--rewind-to N` | à la fin, revient à l'image N, rejoue et compare |
| `--history` | mesure le coût d'un historique image par image |

Les messages du jeu sortent sur la sortie d'erreur. Le code de retour n'est pas nul si le jeu échoue.

## Fonctions du contrat

Aucune : voir `log` et `fail` dans [cpu.md](cpu.md).
