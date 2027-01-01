[English](describe-your-game.md) · **Français**

# Décrire ton jeu à un agent

Tu racontes ton jeu, un agent l'écrit, et tu y joues. Tu n'as pas besoin de savoir programmer.

Avant de commencer : [installe la console avec ton agent](install.fr.md#avec-ton-agent). Ensuite, ouvre toujours ton agent dans le dossier `fablecart-studio`.

## Raconter ton jeu

Une phrase suffit :

```text
Fais un jeu où un chat vole des poissons sur un marché sans se faire voir des marchands.
```

À partir de cette idée, un agent a fait Cat Burglar, tout seul :

<img src="../images/cat-burglar.gif" alt="Le jeu Cat Burglar : un chat roux vole des poissons sur un marché, le jour puis la nuit, sans entrer dans la lumière des marchands" width="100%">

L'agent choisit le reste et te montre vite quelque chose à essayer. Si tu as déjà des idées, dis-les, surtout celles-ci :

| Ce qui l'aide | Par exemple |
|---|---|
| Qui on est, et ce qu'on fait | « on est un chat, on vole des poissons et on les ramène à ses chatons » |
| Comment on gagne, comment on perd | « six marchés à vider ; si un marchand nous attrape trois fois, c'est perdu » |
| Comment on le voit | « vu de dessus », « vu de côté », « on suit l'avion de derrière » |
| L'ambiance | « la nuit, plutôt drôle, avec une musique discrète » |
| Combien on est | « tout seul », ou « à deux, un au clavier et l'autre à la manette » |

La console est petite, et c'est voulu : une image de 320x240 pixels, 256 couleurs, douze boutons, de 1 à 4 joueurs devant le même écran. Un jeu n'a pas accès à internet : pas de parties en ligne, pas de
classement mondial.

## Jouer

```text
Fais-moi jouer.
```

Le jeu s'ouvre dans sa fenêtre. Les touches sont dans [Jouer en ligne](play-a-game.fr.md#les-boutons).

<picture>
<source media="(max-width: 600px)" srcset="../images/loop-phone.fr.svg">
<img src="../images/loop.fr.svg" alt="Tu décris ton jeu, ton agent l'écrit, la console y joue seule et répond avec des images, des sons, des valeurs et des erreurs jusqu'à ce que ça marche, puis tu joues." width="100%">
</picture>

L'agent a déjà essayé le jeu avant toi : il y joue sans fenêtre et regarde les images. Mais il n'entend pas la musique, et il ne sait pas si c'est amusant. C'est ce que tu es le seul à pouvoir lui dire :
trop dur, trop long, un bruit désagréable, un moment que tu as aimé.

## Demander des changements

Dis ce que tu vois et ce que tu ressens. Comment le réparer, c'est son travail.

| Plutôt que | Dis |
|---|---|
| « c'est nul » | « je perds toujours au même endroit, devant le deuxième marchand » |
| « change la vitesse » | « les marchands sont trop rapides, je n'ai pas le temps de me cacher » |
| « améliore les graphismes » | « je confonds les boîtes et les murs » |
| dix demandes à la fois | deux ou trois, puis rejoue |

Avant un grand changement, demande une copie : « garde une copie du jeu comme il est maintenant ». S'il ne te plaît plus, tu pourras y revenir.

## Signaler un défaut

Quand tu ouvres le jeu par ton agent, la console enregistre tes boutons. Dis seulement ce qui s'est passé, et quand :

```text
Le jeu s'est figé quand j'ai pris le pont.
```

L'agent peut rejouer **ta** partie, image par image, et voir ce que tu as vu. Dis-le-lui avant de demander autre chose : une partie enregistrée ne se rejoue bien qu'avec le jeu qui a servi.

Pour qu'un défaut ne revienne pas, ajoute : « fais un test pour ça ».

## Reprendre plus tard

Ouvre ton agent au même endroit, même des semaines après :

```text
On continue le jeu du chat. Montre-moi où on en était.
```

## Le finir

Quand il te plaît, demande ce qui lui manque pour être montré :

- **un titre, ton nom d'auteur et une phrase** qui dit ce qu'on y fait. Tout le monde les lira : choisis un nom que tu veux bien montrer ;
- **une couverture**, l'image qui donne envie d'y jouer ;
- **d'autres langues** : l'agent propose les traductions, relis celles que tu comprends.

Puis :

```text
Le jeu est fini : fais-moi le fichier à envoyer.
```

C'est un seul fichier, dans le dossier `dist` du jeu. Envoie-le à un ami : [Jouer avec la console](play-with-the-console.fr.md#un-fichier-reçu-dun-ami) lui dit comment l'ouvrir.

## Si ça ne marche pas

| Ce qui arrive | Dis à ton agent |
|---|---|
| Il ne trouve pas la console | « installe Fablecart » : il vérifie ce qui manque |
| Aucune fenêtre ne s'ouvre | « ouvre le jeu dans mon navigateur, avec --browser » |
| Il dit que tout va bien, et tu vois un défaut | « rejoue ma dernière partie et regarde les images de ce moment » |
| Le jeu ralentit | « il ralentit quand il y a beaucoup de monde : regarde sa charge et rends-le plus léger » |
| La manette ou le son ont un problème | décris-le : ce sont deux choses qu'il ne peut pas essayer lui-même |
| Le jeu ne marche plus après une mise à jour de la console | « mon jeu ne marche plus depuis la mise à jour : répare-le, ou reviens à la version précédente de Fablecart » |
| Il tourne en rond | « arrête-toi, dis-moi ce que tu as essayé », puis demande plus petit |
