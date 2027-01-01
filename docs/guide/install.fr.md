[English](install.md) · **Français**

# Installer la console

La console sert à faire des jeux, et à lancer ceux qu'on t'envoie. Pour jouer en ligne, un navigateur suffit.

Elle existe pour Linux, Windows 10 et 11, et Mac à partir de macOS 13. Aucun droit d'administrateur n'est demandé.

## Avec ton agent

Le plus simple, si tu as un agent qui peut lancer des commandes sur ton ordinateur, comme Claude Code.

<picture>
<source media="(max-width: 600px)" srcset="../images/install-phone.fr.svg">
<img src="../images/install.fr.svg" alt="Tu copies le dossier, ton agent installe la console, tu décris ton jeu, tu joues." width="100%">
</picture>

1. Copie le [dossier des joueurs](https://github.com/docteurzoidberg/fablecart-studio/blob/main/README.fr.md). Il contient un guide pour ton agent, des exemples, et `games/`, où iront tes jeux :

```bash
git clone https://github.com/docteurzoidberg/fablecart-studio
```

2. Ouvre ton agent dans ce dossier, et dis-lui :

```text
Installe Fablecart.
```

Il te pose deux ou trois questions, et c'est fait une fois pour tous tes jeux. Tu peux maintenant [décrire ton jeu](describe-your-game.fr.md).

## À la main

1. Ouvre la [page de téléchargement](https://github.com/docteurzoidberg/fablecart/releases/latest) et prends le fichier `.tar.gz` de ton ordinateur :

| Ton ordinateur | La fin du nom du fichier |
|---|---|
| Linux, sur un PC | `linux-x86_64.tar.gz` |
| Linux, sur un ARM 64 bits | `linux-aarch64.tar.gz` |
| Windows, sur un PC | `windows-x86_64.tar.gz` |
| Windows, sur un processeur ARM | `windows-aarch64.tar.gz` |
| Mac récent, à processeur Apple | `macos-aarch64.tar.gz` |
| Mac plus ancien, à processeur Intel | `macos-x86_64.tar.gz` |

2. Ouvre un terminal dans le dossier où il est arrivé (sous Windows : PowerShell), puis tape les deux lignes de ton système.

Linux :

```bash
tar -xzf fablecart-*-linux-$(uname -m).tar.gz
fablecart/fablecart setup
```

Windows :

```powershell
tar -xzf (Get-Item fablecart-*-windows-*.tar.gz)
fablecart\fablecart.exe setup
```

Mac :

```bash
tar -xf fablecart-*-macos-*.tar*
fablecart/fablecart setup
```

3. Réponds à la question. `setup` propose de rendre la commande `fablecart` disponible : si tu acceptes, tu peux la taper de n'importe où, dans un nouveau terminal.

Rien ne change hors du dossier de la console sans ta réponse. Le dossier décompressé et le fichier téléchargé peuvent être supprimés.

La console est rangée ici. Si tu as refusé la commande, tape ce chemin complet :

| Système | Chemin |
|---|---|
| Linux | `~/.local/share/fablecart/current/fablecart` |
| Windows | `~/AppData/Local/Fablecart/current/fablecart.exe` |
| Mac | `~/'Library/Application Support/Fablecart/current/fablecart'` |

## La mettre à jour

Dis à ton agent « Mets Fablecart à jour », ou tape :

```bash
fablecart update
```

L'ancienne version reste installée, au cas où un vieux jeu en aurait besoin. La réponse donne la commande pour revenir en arrière. Lancée depuis le dossier d'un de tes jeux, elle vérifie aussi qu'il marche encore.

## La retirer

Dis à ton agent « Retire Fablecart », ou tape :

```bash
fablecart uninstall
```

Elle montre les versions installées et te demande lesquelles retirer. Réponds `all` pour tout retirer.

## Si ça ne marche pas

| Ce que tu vois | À essayer |
|---|---|
| « command not found », ou « is not recognized » | ouvre un nouveau terminal, ou tape le chemin complet donné plus haut |
| « already exists and is not ours » | un autre programme s'appelle déjà `fablecart` sur ton ordinateur : garde-le, et tape le chemin complet |
| « cannot download » | vérifie ta connexion, puis recommence : rien n'a été changé |
| « this console was made for the processor… » | l'autre fichier pour Windows est fait pour ton ordinateur : prends celui que le message nomme, et refais l'installation. Tes sauvegardes restent |
| « is damaged » | le téléchargement est arrivé abîmé : recommence, rien n'a été changé |
| Windows ou Mac dit que le programme est inconnu ou que son auteur n'est pas vérifié | c'est vrai : la console n'a pas de signature payante. Décompresse-la avec les lignes ci-dessus, dans un terminal, et non d'un double-clic |
