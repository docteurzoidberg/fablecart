[English](agent-tools.md) · **Français**

# Outils pour agents

La caractéristique principale de la console : un joueur décrit son jeu, un agent l'écrit, l'essaie et le corrige.

## La commande `fablecart`

Une seule commande, dans le dossier du jeu, avec des réponses en JSON.

Code : `software/command`.

| Commande | Effet | État |
|---|---|---|
| `fablecart new DOSSIER --language typescript` (ou `rust`) | crée un jeu qui tourne déjà, avec son guide pour agents (`AGENTS.md`) et les fonctions de la console | ✓ |
| `fablecart build` | vérifie, puis fait `dist/TITRE.wasm`, le seul fichier à publier ; erreurs avec fichier, ligne et colonne | ✓ |
| `fablecart run` | assemble, joue sans fenêtre, rend un rapport | ✓ |
| `fablecart test` | lance les tests de `tests/TESTS.md` et les compare à leurs résultats attendus ; liste ceux qu'aucune partie ne peut prouver ; les images et rapports de chaque test sont dans son propre dossier de `out/tests/` | ✓ |
| `fablecart play` | assemble, ouvre le jeu dans une fenêtre jusqu'à ce que le joueur la ferme, et enregistre ses parties. Avec `--browser`, `--port N` ou `--load`, et là où il n'y a pas de fenêtre : le sert à son navigateur ; `--load` montre sous l'image la charge du jeu | ✓ |
| `fablecart play`, sans jeu dans le dossier | affiche le [menu de la console](window.fr.md#menu-de-la-console) : son démarrage, puis les jeux du dépôt du joueur, ou sinon du dossier, le dernier joué en premier. Chaque jaquette est lue dans un processus sans droits. Un jeu fait pour une série plus récente (nombre du milieu) demande avant de s'ouvrir. ONLINE montre les jeux du site avec leur jaquette, le plus récent en premier : A en télécharge un, compare son empreinte, le garde et le joue ; il reste ensuite dans OPEN, sans connexion. `--site ADRESSE` montre ceux d'un autre site | ✓ |
| `fablecart play FICHIER.wasm` | joue à une cartouche faite par quelqu'un d'autre, depuis n'importe quel dossier, sans rien enregistrer | ✓ |
| `fablecart login` | le joueur tape la clé de son compte sur le site, qui ne s'affiche pas ; elle est gardée avec la console installée, lisible par lui seul, et ne passe par aucun agent. `logout` l'oublie. Le site est `https://fablecart.tppt.eu` ; `--site ADRESSE` en choisit un autre, en `https`, ou en `http` sur `localhost` pour un essai, et `publish` s'en sert ensuite | ✓ |
| `fablecart publish` | lance les tests, joue la dernière cartouche pendant dix secondes, demande au site un essai, puis envoie le jeu. Un nouveau jeu attend que le joueur accepte son adresse, qui ne change jamais : `--agreed ADRESSE` | ✓ |
| `fablecart --version` | donne la version de la console | ✓ |

**L'archive.** `tools/build_archive.py` fait un fichier par sorte d'ordinateur, pour Linux sur x86-64 et ARM 64 bits, Windows sur x86-64 et ARM 64 bits, et Mac à processeur Apple ou Intel. Tous sont compilés sous Linux, sauf la fenêtre du Mac. Décompressée n'importe où, sans droits d'administrateur, elle contient la
commande, ses outils, le compilateur de TypeScript, le moteur des scripts, les librairies, la page qui joue un jeu et les modèles de projets. Sous Linux, la commande et ses outils sont liés statiquement : ils n'ont besoin
d'aucune bibliothèque du système, donc tout Linux les lance, NixOS compris. La fenêtre fait deux programmes de plus, `fablecart-window` et `fablecart-game` : sous Linux, il leur faut la glibc 2.31 (2020) ou plus récente et les bibliothèques de l'écran ; là où ils ne démarrent pas, `play` sert la page. Sous Windows, une archive faite pour un autre processeur dit laquelle prendre. Sous Windows et Mac, tout n'utilise que ce que chaque ordinateur possède. Ils n'ont pas de signature payante. La commande trouve le reste à côté d'elle, et son dossier peut être déplacé. Le guide d'un nouveau jeu (`AGENTS.md`) donne à l'agent son chemin
complet, sans le nom de l'utilisateur : le dossier d'un jeu se partage tel quel. `tools/trial.py` essaie une archive sur un ordinateur qui n'a rien d'autre, sur les trois systèmes. Publiée avec chaque version (✓).

Rapport de `fablecart run` : erreur avec sa ligne, avertissements, messages, évolution des valeurs suivies par `watch`, images
demandées et planche qui les réunit avec leur numéro, sauvegarde du joueur, sons joués, plus grand nombre de sprites, temps par image, charge (moyenne, image la plus lourde, secondes perdues,
travaux les plus chers, voir [cpu.fr.md](cpu.fr.md)). Il est
rendu même si le jeu plante, et garde les mêmes clés quand le jeu ne compile pas. Il liste 200 messages ; `out/reports/log.txt` les a tous, jusqu'à 4 Mo.

Avertissements : image jamais chargée, [valeur qui n'existe pas](video.fr.md#valeurs-qui-nexistent-pas), dessin sur un plan qui n'est pas une image, caractère absent de la police, plus de
512 sprites, son coupé, refusé ou saturé, image figée plus de 2 secondes, plus de 1 % du temps perdu par un jeu trop lourd (répété par `fablecart build`), messages absents du rapport (✓). Les cinq premiers viennent du cœur
et s'écrivent aussi dans le journal du navigateur, une fois chacun.

## Besoins couverts

| Besoin | Outil | État |
|---|---|---|
| Se souvenir de quoi tester | `tests/TESTS.md`, facultatif, écrit par l'agent ou le joueur : ce que chaque test vérifie, comment le lancer, le résultat attendu | ✓ |
| Vérifier sans lancer | erreurs avec fichier, ligne et colonne | ✓ TypeScript et Rust |
| Assembler | `fablecart run`, `test` et `play` le font à chaque fois ; librairies ajoutées d'elles-mêmes ; `fablecart build` pour le fichier à publier | ✓ |
| Jouer sans joueur | console sans fenêtre et entrées programmées | ✓ |
| Voir | capture PNG d'une image | ✓ |
| Entendre | rapport de ce qui a été joué et des défauts, fichier WAV | ✓ |
| Rembobiner | sauvegarder, restaurer, rejouer | ✓ |
| Rejouer la partie du joueur | enregistrée par `fablecart play` dans `out/played/N.inputs`, jusqu'à l'image où elle s'arrête | ✓ |
| Sorties JSON | sur toutes les commandes de `fablecart` | ✓ |
| Planche d'images | une seule image à regarder pour 24 captures au plus | ✓ |
| Différence entre deux images, plans affichés | | ○ |
| Lire les variables du jeu | `watch(nom, nombre)` dans le jeu | ✓ |
| Créer images, animations, polices, cartes, sons et musique en texte | [pictures.md](pictures.fr.md), [sound.md](sound.fr.md) ; fichiers PNG acceptés aussi | ✓ |
| Démarrer un projet, documentation courte pour LLM | `fablecart new`, `AGENTS.md` | ✓, éprouvé par trois agents neufs, en Rust et en TypeScript |
| Montrer au joueur | sa [fenêtre](window.fr.md), ou une page de son navigateur avec `--browser` ✓ ; publication sur le [site](https://fablecart.tppt.eu) par `fablecart publish`, sur invitation ✓ | ✓ |
| Skill pour les agents des joueurs | `fablecart-setup`, qui installe et met à jour la console, dans `fablecart-studio` | ✓ |
| Couche MCP | | ◐ |

## Installer, mettre à jour, retirer

Sans droits d'administrateur. `fablecart setup`, lancé depuis l'archive décompressée, copie la console dans `~/.local/share/fablecart` sous Linux, `%LOCALAPPDATA%\Fablecart` sous Windows, et
`~/Library/Application Support/Fablecart` sous Mac :

| Élément | Rôle | État |
|---|---|---|
| `versions/N/` | une console entière par version : toutes sont gardées, pour qu'une vieille cartouche en trouve une qui la joue | ✓ |
| `current` | mène à la version en service ; les guides des jeux la nomment | ✓ |
| `data/` | ce que les jeux gardent pour leur joueur : aucune mise à jour n'y touche. Écrit par la fenêtre : sauvegardes, états, derniers jeux joués, options | ✓ |
| `translated/` | programmes des jeux, déjà traduits pour ce processeur pour qu'ils s'ouvrent aussitôt : le moteur de TypeScript à l'installation de la console, les autres à leur première ouverture. 200 Mo au plus ; refait s'il manque. Seulement pour la même version | ✓ |
| `data/played.txt` | quand chaque jeu a été joué pour la dernière fois, pour l'ordre du menu : une ligne chacun, secondes puis chemin | ✓ |
| `data/options.txt` | ce que le joueur a choisi dans OPTIONS, `nom=valeur` : plein écran, volume, 60 ou 30 images par seconde, ce qui ouvre le menu en jeu, langue des jeux, animation du démarrage. Ce qui n'est pas compris garde sa valeur habituelle | ✓ |
| `data/online/SITE/` | les jeux téléchargés depuis le menu, `ID.wasm` : seulement des jeux entiers, avec l'empreinte donnée par le site | ✓ |
| `data/states/` | les états de chaque jeu, dans un dossier à son identifiant : `auto.state`, écrit quand le joueur quitte, et `1.state` à `4.state`. Une petite image, puis le fichier habituel d'un état | ✓ |

| Commande | Effet | État |
|---|---|---|
| `fablecart setup` | installe ; la réponse dit ce qu'il reste à demander à l'utilisateur | ✓ |
| `fablecart setup --command`, `--path` | ajoute le lien `~/.local/bin/fablecart` ; ajoute ce dossier au `PATH` de bash, zsh ou fish. `--no-command` retire les deux. Sous Windows, `--command` ajoute `current` au `PATH` du compte, et `--path` est inutile | ✓ |
| `fablecart update` | télécharge la dernière version, vérifie son empreinte, puis donne à chaque jeu son nouveau `sdk/` et rejoue ses tests. Prend aussi une version, ou une archive déjà là | ✓ |
| `fablecart use VERSION` | revient à une version installée, ou repart en avant | ✓ |
| `fablecart uninstall` | liste les versions installées, avec leur date et leur taille ; `VERSION…` en retire, `--all` les retire toutes avec la commande, et `--data` aussi la progression du joueur | ✓ |
| `fablecart renew` | dans le dossier d'un jeu : son `sdk/` et ses tests à nouveau, appelée par `update` et `use` | ✓ |
| `fablecart prepare` | traduit le moteur de TypeScript, appelée par `setup`, `update` et `use`. Sans la fenêtre, elle ne fait rien | ✓ |

- Rien ne change hors de ce dossier sans `--command` ou `--path` : un agent demande d'abord à l'utilisateur. Dans un terminal, `setup` et `uninstall` posent la question eux-mêmes.
- Une commande `fablecart` qui n'est pas la nôtre n'est jamais remplacée.
- Quand une cartouche faite par une autre version ne se lance pas, `fablecart play` nomme la version installée qui saurait la jouer. Elle n'est jamais lancée sans demander.
- Les téléchargements viennent des « Releases » du dépôt public, compilées par GitHub, avec une preuve de leur origine que contrôle `gh attestation verify` (✓). `tools/trial.py` essaie tout cela dans un dossier à lui.
- Pour ne rien exécuter de compilé ailleurs : `tools/build_here.sh` compile la console depuis ses sources et l'installe au même endroit (✓ Linux, WSL et Mac). Pas sous Windows même.
- Les joueurs ont leur propre dépôt, `fablecart-studio` : guide de leur agent, skill `fablecart-setup`, exemples, et un dossier pour leurs jeux. `tools/build_studio.py` le fabrique depuis `studio/`,
  `games/` et `demos/`, et `tools/trial.py --studio` suit son guide (✓, public depuis le 2027-01-01).

## Options pour jouer une cartouche telle quelle

Pour les essais de la console : la cartouche est jouée telle quelle, depuis n'importe quel dossier, et une erreur va dans la sortie d'erreur. Un agent qui fait un jeu n'en a pas besoin.

`fablecart run CARTOUCHE.wasm`, puis :

| Option | Effet |
|---|---|
| `--frames N` | s'arrête à l'image N, 600 par défaut |
| `--inputs FICHIER` | entrées programmées, voir [input.md](input.fr.md) |
| `--png FICHIER` | capture de la dernière image |
| `--sound-report FICHIER` | ce qui a été joué, saturation, voix coupées, silences, voir [sound.md](sound.fr.md) |
| `--wav FICHIER` | le son de la partie |
| `--json FICHIER` | le rapport complet de la partie |
| `--log FICHIER` | tous les messages du jeu, avec leur image |
| `--shots LISTE`, `--shots-dir DOSSIER` | captures, par exemple `60,120,200-260/20`, et planche qui les réunit |
| `--hashes FICHIER` | une empreinte par image, son compris, pour comparer deux exécutions |
| `--picture-hashes FICHIER` | la même chose pour ce que le joueur voit seulement, pour comparer deux versions d'un jeu |
| `--save-at N`, `--save FICHIER` | écrit un état à l'image N |
| `--load FICHIER` | part d'un état |
| `--rewind-to N` | à la fin, revient à l'image N, rejoue et compare |
| `--start-save FICHIER`, `--end-save FICHIER` | sauvegarde du joueur que le jeu trouve au départ, et celle qu'il laisse à la fin |
| `--language NOM` | langue du joueur, parmi celles du jeu ; la première du jeu sans cette option |
| `--history` | mesure le coût d'un historique image par image |
| `--points FICHIER` | écrit le travail de chaque image, en [points](cpu.fr.md) |
| `--turns FICHIER` | écrit la durée de chaque image, en tours de la console : plus d'un pour un jeu [trop lourd](cpu.fr.md) |
| `--times FICHIER` | écrit la durée de chaque image, en microsecondes |
| `--uncounted` | ne compte pas le travail, pour mesurer ce que le compte coûte |

Les messages du jeu sortent sur la sortie d'erreur. Le code de retour n'est pas nul si le jeu échoue.

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `watch(name, len, value)` | suit un nombre du jeu pour le rapport ; sans effet pour le joueur |

Voir aussi `log` et `fail` dans [cpu.md](cpu.fr.md).
