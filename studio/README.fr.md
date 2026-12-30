[English](README.md) · **Français**

# Fablecart Studio

Décris un jeu à ton agent. Il l'écrit, il l'essaie, et tu y joues.

Ce dossier sert à faire des jeux avec [Fablecart](https://github.com/docteurzoidberg/fablecart/blob/main/README.fr.md), une petite console imaginaire : 320x240 pixels, 256 couleurs, une manette à 12 boutons. Il contient un guide pour ton
agent, des jeux dont il s'inspire, et un dossier vide pour les tiens.

> [!NOTE]
> La console change encore : un jeu fait aujourd'hui devra peut-être être corrigé après une mise à jour. Elle existe pour Linux, Windows et Mac.

## Commencer

Il te faut un agent qui peut lancer des commandes sur ton ordinateur, comme Claude Code.

**1. Copie ce dossier** sur ton ordinateur :

```bash
git clone https://github.com/docteurzoidberg/fablecart-studio
```

**2. Ouvres-y ton agent**, et dis-lui :

```text
Installe Fablecart.
```

Il te pose deux ou trois questions. Rien ne demande de droits d'administrateur, et c'est fait une fois pour tous tes jeux.

**3. Raconte-lui ton jeu**, comme à un ami :

```text
Fais un jeu où un chat vole des poissons sur un marché sans se faire voir des marchands.
```

**4. Joue, puis demande la suite :**

```text
Fais-moi jouer.
Les marchands sont trop rapides. Et ajoute un chien qui se réveille quand je cours.
Mets de la musique, quelque chose de discret.
```

## Tes jeux

Chacun a son dossier dans `games/`. Nous n'y mettons jamais rien : `git pull` apporte un nouveau guide et de nouveaux exemples, et laisse tes jeux tranquilles.

Un jeu fini est un seul fichier, dans le dossier `dist` du jeu. Envoie-le à un ami, qui l'ouvre avec Fablecart. Il ne peut qu'appeler la console : il ne lit aucun fichier et n'accède pas au réseau.

## Exemples

Ton agent les lit pour apprendre. Tu peux y jouer en ligne, ou les transformer : « fais-moi un jeu comme Swarm, mais avec des poissons ».

{{EXAMPLES}}

## Plus tard

| Tu veux | Dis |
|---|---|
| La nouvelle version de la console | « Mets Fablecart à jour » |
| La version d'avant | « Reviens à la version précédente de Fablecart » |
| La retirer | « Retire Fablecart » : tes jeux restent |

## Sans agent

[Installe la console à la main](https://github.com/docteurzoidberg/fablecart/blob/main/docs/guide/install.fr.md). Crée ensuite un jeu avec
`fablecart new games/my-game --language typescript` : son `AGENTS.md` explique tout, aux personnes aussi.

Ce dossier est fabriqué par un script du [dépôt de la console](https://github.com/docteurzoidberg/fablecart) : les corrections et les questions vont là-bas. Licence MIT.
