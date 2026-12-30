[English](install.md) · **Français**

# Installer la console

La console sert à faire des jeux, et à lancer ceux qu'on t'envoie. Pour jouer en ligne, un navigateur suffit.

Pour l'instant, elle existe pour **Linux**, sur un PC ou sur un ordinateur ARM 64 bits. Sous Windows, elle marche dans WSL. Windows et Mac viendront plus tard.

## L'installer

1. Ouvre la [page de téléchargement](https://github.com/docteurzoidberg/fablecart/releases/latest) et prends le fichier `.tar.gz` de ton ordinateur : `x86_64` pour un PC, `aarch64` pour un ARM.
2. Dans un terminal, va dans le dossier où il est arrivé, puis :

```bash
tar -xzf fablecart-*-linux-$(uname -m).tar.gz
fablecart/fablecart setup
```

3. Réponds aux questions. `setup` propose d'ajouter la commande `fablecart` à tes terminaux : si tu acceptes, tu peux ensuite taper `fablecart` de n'importe où.

Aucun droit d'administrateur n'est demandé. Tout est rangé dans `~/.local/share/fablecart`, et rien d'autre ne change sans ta réponse. Le dossier décompressé et le fichier téléchargé peuvent être supprimés.

Si tu as refusé la commande, tape son chemin complet : `~/.local/share/fablecart/current/fablecart`.

## La mettre à jour

```bash
fablecart update
```

L'ancienne version reste installée, au cas où un vieux jeu en aurait besoin. La réponse donne la commande pour revenir en arrière. Lancée depuis le dossier d'un de tes jeux, elle vérifie aussi qu'il marche encore.

## La retirer

```bash
fablecart uninstall
```

Elle montre les versions installées et te demande lesquelles retirer. Réponds `all` pour tout retirer.

## Si ça ne marche pas

| Ce que tu vois | À essayer |
|---|---|
| « command not found » | ouvre un nouveau terminal, ou tape le chemin complet donné plus haut |
| « already exists and is not ours » | un autre programme s'appelle déjà `fablecart` sur ton ordinateur : garde-le, et tape le chemin complet |
| « curl or wget is needed » | installe `curl` avec l'outil de ton système, puis recommence |
| « is damaged » | le téléchargement est arrivé abîmé : recommence, rien n'a été changé |
