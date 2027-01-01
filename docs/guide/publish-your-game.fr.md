[English](publish-your-game.md) · **Français**

# Publier ton jeu

Le [site de Fablecart](https://fablecart.tppt.eu) montre les jeux des joueurs. Chacun peut y jouer dans son navigateur, sans compte et sans rien installer. Pour y mettre les tiens, il te faut une invitation.

<picture>
<source media="(max-width: 600px)" srcset="../images/publish-phone.fr.svg">
<img src="../images/publish.fr.svg" alt="Une fois, tu crées ton compte et reçois ta clé. Ensuite, ton agent vérifie le jeu, tu acceptes l'adresse, et le jeu est en ligne." width="100%">
</picture>

Tu préfères l'envoyer à un ami seulement ? Il n'y a pas besoin du site : donne-lui le [fichier du jeu](describe-your-game.fr.md#le-finir).

## Créer ton compte

La personne qui tient le site t'envoie un lien. Il marche une seule fois, pendant 7 jours. Les comptes sont réservés aux adultes ; le site ne demande ni ton vrai nom, ni ton courriel.

1. Ouvre le lien et choisis **ton nom sur le site** : de 3 à 20 petites lettres sans accent, chiffres ou tirets. Il ne se change jamais, car il est dans l'adresse de tes jeux.
2. Copie **ta clé** et range-la tout de suite, dans un gestionnaire de mots de passe par exemple. Le site ne la montre qu'une fois.

> [!IMPORTANT]
> La clé ouvre ton compte. Ne la donne à personne, **pas même à ton agent** : il n'en a jamais besoin.

## Donner ta clé à la console

Une seule fois par ordinateur. Ouvre un terminal toi-même, sans passer par ton agent :

```bash
fablecart login
```

Colle ta clé, puis appuie sur Entrée. Rien ne s'affiche pendant que tu la colles, c'est normal. La réponse donne le nom de ton compte.

Si cette commande n'est pas connue, tape à sa place le chemin complet donné dans [Installer la console](install.fr.md#à-la-main).

## Publier

Dis à ton agent :

```text
Publie le jeu du chat sur le site.
```

Il lance les tests du jeu, l'essaie une dernière fois, puis te montre **l'adresse** qu'il aura. Rien n'est encore visible. Lis-la bien avant d'accepter : elle vient du titre, et elle ne change plus jamais, même si le titre change.

Quand tu dis oui, le jeu est en ligne aussitôt.

Tu peux le faire sans agent, depuis le dossier du jeu. La console te pose la même question :

```bash
fablecart publish
```

## Ce que tout le monde voit

- Le titre, ton nom sur le site, le nom d'auteur écrit dans le jeu, la description, la couverture, le nombre de joueurs et la date.
- **Le fichier du jeu** : n'importe qui peut le télécharger et le garder. Une copie déjà prise ne se reprend pas.
- Le site ne montre pas le code. Dans le fichier téléchargé, il n'est pas lisible directement, sauf si tu l'as demandé (`source=open` dans `game/cart.txt`). Ce n'est pas un coffre : n'y mets rien de secret.

Le jeu reste à toi. N'y mets ni les images, ni la musique, ni les personnages de quelqu'un d'autre sans son accord. Les [règles du site](https://fablecart.tppt.eu/legal) disent ce qui n'y a pas sa place.

## Le mettre à jour

```text
Publie la nouvelle version du jeu du chat.
```

Elle remplace l'ancienne aussitôt, à la même adresse. La progression des joueurs reste dans leur navigateur. Si tu changes ce que le jeu garde, dis-le à ton agent : « les anciennes sauvegardes doivent encore marcher ».

La nouvelle version est ratée ? Sur le site, va dans **Mon profil**, **Mes jeux**, **Autres versions**, puis **Montrer cette version**.

## Le retirer

Sur le site, dans **Mon profil**, **Mes jeux** :

| Bouton | Ce qui se passe |
|---|---|
| **Retirer** | le jeu disparaît tout de suite. Tu as 30 jours pour le **Remettre en ligne** ; ensuite ses fichiers sont effacés, mais son adresse reste à toi |
| **Supprimer mon compte** | tout disparaît, sans retour possible. Personne ne pourra reprendre ton nom |

## Si ça ne marche pas

Les messages sont en anglais. Rien n'est publié tant que l'un d'eux s'affiche.

| Ce que tu vois | À faire |
|---|---|
| « no key of the site on this computer », « Your key is needed » | [donne ta clé à la console](#donner-ta-clé-à-la-console) |
| « This key does not open any account » | recommence `fablecart login`, en copiant la clé entière |
| « Too many wrong keys » | attends une heure, et vérifie ta clé |
| Tu as perdu ta clé | sur le site, page **Connexion**, partie **Clé perdue**. Une nouvelle clé remplace l'ancienne |
| « This id belongs to the game of another player » | ton jeu est parti d'une copie. Dis à ton agent : « enlève la ligne id de cart.txt, et recommence ». Seulement si le jeu n'est pas déjà publié ! |
| « author is …, the name of another player » | choisis un autre nom d'auteur, ou laisse ton agent enlever la ligne |
| « the title needs a letter or a digit », « has at most … characters » | demande à ton agent de corriger le titre ou la description |
| « the cartridge has … bytes, 8388608 at most » | dis à ton agent : « le fichier du jeu doit faire moins de 8 Mo » |
| « the site only knows … for now » | ta console est plus récente que le site. Garde ton jeu comme il est, et recommence quand le site aura été mis à jour |
| « publish again tomorrow », « wait one minute » | tu as beaucoup publié : attends, rien n'est perdu |
| « at most 50 games » | retire un jeu de ton profil d'abord |
| « removed by the person who runs the site » | écris-lui : dans les [règles du site](https://fablecart.tppt.eu/legal), partie **Contact**, clique sur **Afficher l'adresse électronique** |
