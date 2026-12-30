---
kind: study
status: waiting
created: 2026-12-29
updated: 2026-12-30
---
# Étude : Le futur site web

> Étude seulement : aucun code, aucune modification du projet en dehors de ce fichier.

## Contexte

Le site de la version publique (étape G3 de `PLAN.md`). **L'étude avance à son rythme, sans attendre la v0** (précision de l'utilisateur, 2026-12-30) ; seul ce qui dépend du format des cartouches et
de la runtime se fixe d'après la spécification v0 (P9 de `plan-prototypes.md`). Fonctionnement, comptes et framework décidés ;
hébergement et contrôles à étudier.

Aujourd'hui, le site est une page statique faite par `tools/build_site.py`, servie par GitHub Pages. Tous les jeux se jouent sur la même page,
`play/?cart=../games/NOM.wasm`. Le lien du site montre une image et une description dans Discord (balises `og:`), mais un lien vers un jeu montre
celles du site : Discord et les réseaux ne lancent pas les scripts, ils ne lisent donc que ce qui est écrit dans la page.

## Contraintes

- Un auteur a un compte, créé par un lien d'invitation (2026-12-30 ; remplace le souhait du 2026-12-29, sans compte ni connexion). Publier reste au plus simple. Jouer ne demande pas de compte (à confirmer).
- Un auteur ne peut prendre ni le nom ni l'`id` d'un autre (demande du 2026-12-29). Avec des comptes, le site relie l'`id` d'un jeu au premier compte qui le publie : la signature de `PLAN.md` (G3) n'est
  peut-être plus nécessaire, à étudier.
- Un jeu ne fait rien sur la machine du joueur en dehors de la console.
- **Technique** (demande de l'utilisateur, 2026-12-30) : site en TypeScript, construit et servi dans Docker, avec une image en plusieurs étapes : une pour construire, une pour faire tourner, qui ne contient
  que le nécessaire. **Nuxt 4** et base SQLite pour commencer (2026-12-30). Rangement des cartouches : à choisir avec lui.

## Demandes

- 2026-12-29 — Un lien pour chaque jeu, avec sa propre balise `og:` : son titre, sa description, son image. Ce qui existe déjà : `cart.txt` contient le
  titre, l'auteur et `cover` (image de 320×240). La description, courte et facultative, est ajoutée pendant T6 de `plan-toolchains.md` (accord du 2026-12-30).
- 2026-12-30 — Envoyer ses jeux sur le site, et un catalogue. Le menu de la runtime les liste dans « Online », quand le site existe (`plan-desktop-app.md`).
- 2026-12-30 — L'icône de Fablecart sert aussi au site (`assets/icon`) ; charte graphique : skill `console-style`.
- 2026-12-30 — La documentation (`docs/guide/`) sera montrée sur le site ; elle s'écrit d'abord dans le dépôt (`plan-documentation.md`).

Ce que la v0 apportera : la version de la console notée dans la cartouche, donc un site qui sait si un jeu est trop récent pour sa page de jeu.

## Options

Points à étudier, ou déjà choisis :

| Sujet | À comparer |
|---|---|
| Page de chaque jeu | page écrite d'avance à la publication, ou page faite par un serveur à la demande |
| Adresse d'un jeu | `id`, ou nom d'auteur et titre ; ce que devient l'adresse quand le titre change |
| Framework TypeScript | les pages des jeux doivent arriver complètes du serveur, balises `og:` comprises : Discord ne lance pas les scripts |
| Base de données | **SQLite dans un volume pour commencer** (choix de l'utilisateur, 2026-12-30) ; accès par Drizzle, ou SQL direct |
| Lecture d'une cartouche reçue | cœur de la console en WebAssembly appelé par le serveur, pour n'avoir qu'un seul lecteur, ou lecture écrite à part |
| Image de partage | `cover` seule, agrandie en pixels carrés, ou avec le titre et le nom du site |

### Framework : Nuxt 4 retenu

| | Pour nous | Contre nous |
|---|---|---|
| **Nuxt 4** (4.7.1) | pages rendues par le serveur, API et fichiers dans le même projet ; module de traduction `@nuxtjs/i18n` ; un seul programme Node à faire tourner | Nuxt 5 est en alpha depuis le 15 décembre 2026 : une migration viendra ; beaucoup de conventions |
| **SvelteKit** (3.7.0) | mêmes capacités, moins de code envoyé au navigateur (connaissance générale, pas mesuré) | nouveau langage de composants à apprendre |
| **Hono** (5.0.7) et pages HTML écrites par le serveur | le plus léger et le plus stable dans le temps ; presque rien dans le navigateur | formulaires, traductions et construction à assembler soi-même |

Astro (7.5.5) est écarté : fait d'abord pour des sites de contenu, alors que le nôtre a des comptes, une API et des envois de fichiers.

## Recommandation

**Nuxt 4** (accord de l'utilisateur, 2026-12-30), avec ces précautions :

- rester en 4.x : Nuxt 4 est maintenu au moins six mois après la sortie de Nuxt 5 ; n'utiliser aucune option annoncée comme retirée, pour que le passage soit court ;
- la page qui joue un jeu reste celle de la console, en JavaScript simple, servie telle quelle et hors de Vue : même code que `fablecart play`, et aucun risque pour la vitesse des jeux ;
- pas de bibliothèque d'interface toute faite : l'allure suit la charte (`console-style`) ;
- l'accès à SQLite passe par un seul dossier du code, pour pouvoir changer de base plus tard ;
- à essayer avant de décider : `better-sqlite3` (module à compiler, qui dépend de la glibc de l'image) contre le SQLite intégré à Node.

## Questions

Cadrage, réponses de l'utilisateur du 2026-12-30 :

1. **Qui publie** : sur invitation au début. Chaque joueur reçoit un lien d'invitation, qui lui permet de créer son compte.
2. **Visibilité** : un jeu est visible tout de suite tant que le site est sur invitation. Plus tard, une modération le valide avant.
3. **Publier** : par la commande d'abord (`fablecart publish`).
4. **Hébergement** : décidé, mais étudié hors du dépôt. Rien ici sur le serveur, son installation, son adresse ou ses accès.
5. **Autour d'un jeu**, au début : page, lien de partage, catalogue avec recherche ; ni notes, ni commentaires, ni scores.
6. **Langues** : anglais et français. Celle du navigateur par défaut, puis celle que le visiteur choisit, gardée ; petit menu déroulant avec des drapeaux.

Comptes, demandes de l'utilisateur du 2026-12-30 :

7. **Invitations** : l'utilisateur seul les fait.
8. **Inscription** : l'invité ouvre le lien, choisit un nom d'utilisateur et reçoit une clé. Elle est vérifiée à chaque publication et relie la cartouche à son compte.
9. **Profil** : une page où l'on change son image. Tant qu'il n'y en a pas, le site en fabrique une.

Proposé par Claude, accepté par l'utilisateur le 2026-12-30 :

10. La clé est un long code tiré au hasard, et non une vraie signature : bien plus simple, et suffisante puisque le site vérifie chaque envoi. Le site n'en garde qu'une empreinte. Montrée une seule fois.
11. La même clé ouvre la page de profil : ni mot de passe, ni adresse de courriel, donc presque aucune donnée personnelle. Clé perdue ou volée : l'utilisateur fait un lien qui en donne une nouvelle et
    annule l'ancienne.
12. Sur le PC de l'auteur, la clé est tapée par la personne dans `fablecart login`, gardée hors des dossiers de jeux, jamais dans la conversation avec l'agent ni dans une cartouche.
13. Lien d'invitation : une seule utilisation, et une durée limitée (7 jours).
14. Image de profil fabriquée : petit dessin en pixels tiré du nom, dans les couleurs de la charte. Image envoyée : taille limitée, et refaite par le site avant d'être montrée.
15. Le nom d'utilisateur ne se change pas pour le moment : les adresses des jeux en dépendent.
16. À la connexion, une case « rester connecté sur ce navigateur » (demande de l'utilisateur). Sans elle, la connexion s'arrête à la fermeture du navigateur. Le navigateur ne garde pas la clé, mais un
    jeton de connexion ; annuler la clé, ou « se déconnecter partout » sur la page de profil, le coupe (proposé).

Fonctionnement, accord de l'utilisateur le 2026-12-30 :

17. **Adresse d'un jeu** : `/u/PSEUDO/JEU`, fixée à la première publication ; un changement de titre ne casse aucun lien.
18. **Nouvelle version d'un jeu** : elle remplace l'ancienne sur la page ; le site garde les anciennes, pour revenir en arrière.
19. **Retrait** : par l'auteur ou par l'utilisateur. Le jeu disparaît tout de suite ; ses fichiers sont effacés 30 jours plus tard.
20. **Limites** pour commencer : 16 Mo par cartouche, 50 jeux par joueur ; faciles à changer. Nos cartouches font de 0,2 à 1,2 Mo.
21. **Code** : dépôt à part et privé, `fablecart-site`. La page de jeu et le cœur viennent d'une version publiée de la console (dossier `player/` de l'archive), jamais recopiés à la main : le site dit
    quelle version il utilise.

Règles du site :

- **Contenus** (décision de l'utilisateur, 2026-12-30) : pas de liste d'interdits tant que le site est sur invitation, seulement un mot de confiance sur la page d'invitation. Texte choisi :
  « Ici, pas de règlement, juste de la confiance. Publie ce que tu serais fier de montrer à tout le monde. » / « No rulebook here, just trust. Publish what you would be proud to show anyone. »
  Une vraie liste de règles est à écrire avant l'ouverture au public.
- **Signalement d'un jeu** : quand les inscriptions s'ouvriront à tous, pas avant (décision de l'utilisateur, 2026-12-30).
- **Propriété** (accord du 2026-12-30) : un jeu reste à son auteur, qui autorise le site à le montrer et à le laisser télécharger.
- **Compte supprimé** (accord du 2026-12-30) : ses jeux partent avec lui, avec les mêmes 30 jours de délai qu'un jeu retiré.
- **« Online »** dans la runtime (accord du 2026-12-30) : montre le catalogue avec les jaquettes, télécharge un jeu, le garde pour y jouer sans connexion, et propose ses mises à jour.

Encore à étudier, avec l'utilisateur :

22. Pages du site et leur contenu. Les **maquettes** sont la première étape du futur plan du site, pas de l'étude (décision de l'utilisateur, 2026-12-30) : accueil, catalogue, page d'un jeu, profil,
    selon la charte (`console-style`).
23. Sauvegardes, mise en place et mises à jour : hors du dépôt.
24. Mentions légales et données personnelles : ce que la loi demande à un site qui publie les créations des autres (à vérifier).
25. Changement d'adresse du site, à prévoir dès le début : l'ancienne renvoie vers la nouvelle et transmet la progression gardée par le navigateur (faisabilité à vérifier). La runtime et
    `fablecart publish` lisent l'adresse à un seul endroit.

**Avant d'ouvrir les inscriptions à tous** : liste de règles, signalement d'un jeu, modération avant publication, limites revues.

Encore à étudier, par Claude :

26. Contrôle d'une cartouche reçue : lecture par le cœur de la console, essai sans fenêtre avant de la montrer ou non.
27. Protection contre les abus : détail hors du dépôt.
28. Comment le dépôt du site suit la charte de ce dépôt ; essais du site.

## Hors périmètre

À fixer avec l'utilisateur.

## Sources

Vérifiées le 2026-12-30 (résultats de recherche, pages non lues en entier) :

- versions : registre npm ;
- Nuxt 5 en alpha, Nuxt 4.7, durée de maintien : <https://nuxt.com/changelog>, <https://nuxt.com/docs/community/roadmap> ;
- SQLite dans Nitro, le serveur de Nuxt : <https://nitro.build/docs/database> ;
- `better-sqlite3` et glibc : <https://content.nuxt.com/docs/deploy/server>.
