# Journal

Historique détaillé des plans du projet : mesures, essais, raisons, écarts, cotes et décisions remplacées. Entrée la
plus récente en tête. **Pas relu par défaut** : on y cherche (`grep` sur l'identifiant d'étape ou un mot) la raison
d'une décision ou une ancienne valeur. L'état courant est dans les plans.

## 2027-01-02 — PLAN 0.3.0

Voxel Strike refait avec l'archive publiée 0.3.0 et envoyé à la même adresse (version 2 du jeu) : premier jeu de la série 0.3 sur le site. Le fichier en ligne est identique à celui construit ici.
Il rejoint `software/tests/published/` sous le nom `voxel-strike-0.3.0`, avec la partie la plus courte ; celui de la 0.2.0 y reste.

## 2027-01-02 — plan-contract-freeze 0.3.0

Version 0.3.0 publiée par GitHub le 2027-01-02 à 0 h 14, sans essai à blanc, du premier coup : 1 h 51 en tout.
Durées : contrôles 34 min (20 pour la 0.2.0, sans les jeux publiés), archives 57 min (38 pour la 0.2.0), essais 5 min. Le job `build` a pris 95 min, pour une limite de 120.
Vérifié comme un inconnu : six archives, empreintes, preuves d'origine, installation dans un dossier personnel vide, jeu écrit, joué et construit, mise à jour depuis la 0.2.0 ; puis le guide de `fablecart-studio` avec les
fichiers publiés, 57 contrôles réussis.
Le dépôt des joueurs est fait depuis l'étiquette, pas depuis la branche : celle-ci contenait déjà des fiches que l'archive n'a pas.

## 2027-01-01 — plan-documentation fiches

- **Demande de l'utilisateur** : relire `docs/spec/`, il pensait que des fiches n'étaient pas à jour. Douze fiches lues face au code. Limites, coûts et fonctions du contrat : justes. Autour : en retard.
- **Manquait** : la fenêtre (écran, menus, pause, états du joueur, isolement du jeu) n'avait aucune fiche. `window.md` ajoutée, avec sa ligne dans le guide des agents.
- **Faux** : « Montrer au joueur : page web locale », alors que la fenêtre est l'usage normal depuis la 0.2.0 ; le skill des joueurs marqué à faire ; l'outil interne `cart` cité à la place de `fablecart build` ; taille des états mesurée à nouveau (0,5 à 1,2 Mo pour nos jeux, 240 Ko pour un petit jeu en Rust).
- **Complété** : coûts du texte, des rectangles et de `read_image` ; son de la fenêtre ; C, C++, Lua et Python « avant la 1.0.0 » ; la promesse cite la 1.0.0. La marque ○ disait « proposé » pour des choses écartées exprès : elle dit « absent ».
- **Pourquoi c'est passé** : `check_spec.py` compare fonctions, constantes et options, et la relecture de la 0.3.0 cherchait des phrases fausses, pas une partie sans fiche.

## 2027-01-01 — plan-documentation DC2

- **Schémas sur téléphone** : chaque schéma a une version `-phone`, étroite et haute, montrée sous 600 points de large par `<picture>` (`tools/build_diagrams.py`). GitHub garde la règle (essayé par son API).
- **Écran de PC inchangé** (demande de l'utilisateur) : README et quatre pages du guide, deux langues, à 1920, 1280 et 700 points de large, images identiques au pixel près avant et après.
- Seul écart voulu : le schéma d'architecture disait « Fenêtre sous Linux, essai » ; il dit « Fenêtre : Linux, Windows, Mac ».
- **Guide pas encore branché** : le site en ligne montrerait `<picture>` comme du texte. Forme convenue avec sa session : une `<source media="(max-width: 600px)" srcset="../images/NOM">`, puis le `<img>` habituel, une balise par ligne, sans ligne vide. Elle prévient quand le site la lit.

## 2027-01-01 — plan-contract-freeze 0.3.0

- **Relecture** : exemple du README faux (planche absente, message d'erreur et charge anciens), feuille de route en retard, coût des sprites tournés sous-estimé dans le guide des agents (8 à 15 %, et non 12), avertissement des valeurs impossibles absent de la fiche des outils, fiche du processeur qui oubliait la partie perdue de Voxel Strike (60 attentes), plans en retard.
- **Essais des archives** : uConsole 46 contrôles, Linux PC sans réseau 57, vrai Windows 43 avec les évasions, aucun échec. Appels les uns dans les autres : 776, 243 et 156 sur Windows comme sous Linux, sans fenêtre et dans la fenêtre.
- **Trouvé par le vrai Windows** : `tools/trial.py` lisait le guide des agents sans préciser l'UTF-8 ; le signe « ◐ », ajouté au guide depuis la 0.2.0, l'arrêtait. GitHub aurait échoué au même endroit après une heure.
- **Un échec non expliqué** : juste après l'essai Windows, la page servie au port 8690 n'a pas répondu pendant 40 s sous Linux. Jamais revu : quatre essais entiers, puis 150 lancements et 600 pages sans perte ; le code du serveur n'a pas changé depuis la 0.2.0. WSL partage ses ports avec Windows : piste, pas preuve.
- **Publication directe** (accord de l'utilisateur) : l'étiquette part sans essai à blanc, puis `main` une fois la version sortie. Mac et Windows ARM ne sont essayés que par GitHub.

## 2027-01-01 — plan-contract-freeze CF7

- **Spécification** : fiche `docs/spec/contract.md` et son jumeau, validée par l'utilisateur. Elle part aussi dans `sdk/docs/` des jeux. `check_spec.py` compare sa liste de 66 fonctions avec `contract.rs`.
- **Engagement par version** (idée de l'utilisateur) : un jeu garde ce que lui donnait la console qui l'a fait. Remplace la règle proposée d'abord, qui gelait aussi les erreurs et les limites. Le site joue déjà chaque jeu avec la dernière console de sa série ; la fenêtre et `play` jouent tout avec la console installée, qui devra donc distinguer les jeux par `*console` à la première correction. Rien n'est construit, rien n'en a encore besoin.
- **Test instable de `software/net`** : Linux perd la réponse 10 fois sur 4000 quand l'autre côté ferme aussitôt après avoir répondu à un envoi en cours, mesuré sans notre code ; jamais en 300 fois quand il attend 50 ms. Le faux serveur ferme maintenant comme un vrai : 60 passages sans échec.
- **Vérification complète** : 703 contrôles réussis sur 705, 23 min. Les deux échecs, dans `command.mjs`, viennent de l'horloge de WSL, qui recule de plus d'une seconde environ toutes les 30 s ce jour-là : `cargo` prend un fichier qui vient de changer pour un ancien. Cause confirmée en datant un fichier de 3 s en arrière. L'essai date maintenant ses fichiers une minute en avance : 117 contrôles, trois passages sans échec. `check.sh` entier n'a pas été relancé après cette correction et celle des fiches ; GitHub le fera avant la publication.
- **Aussi** : règle sur L et R dans le guide des agents, numéro 0.3.0, notes de version, images du README refaites. Cinq images étaient en retard depuis la 0.2.0 (noms des boutons, souris de Sound Room).

## 2027-01-01 — plan-contract-freeze CF6

- **Collection** : `software/tests/published/`, dans le dépôt (décision de l'utilisateur, 2027-01-01) : les onze `.wasm` téléchargés du site, 22 fichiers de boutons, et `fingerprints.json` (21 Ko). 12 Mo en tout.
- **Essai** : `software/tests/published.mjs`, lancé par `tools/check.sh`. Images et sons d'un côté, coûts et tours de l'autre, une empreinte pour 250 images : un échec dit où regarder. 22 parties, 125 026 images, dans les deux hôtes, en 5 min 45. `--add` n'écrit que les empreintes absentes.
- **Preuve** : un pixel changé dans l'image 700 fait échouer les trois jeux essayés (Swarm, Airship, Cat Burglar), dans les deux hôtes, avec « frames 500 to 749 ». Cœur remis en état, identique octet par octet.
- **Empreintes** : les mêmes que celles relevées à la fin de CF5, donc aux coûts définitifs.
- **Trouvé en chemin** : un essai qui plantait en route finissait en réussite, car `finish` arrête le programme dans un `finally`. Six essais corrigés (`broken`), tous rejoués : aucun ne cachait de problème. Le délai du navigateur dépend maintenant du nombre d'images.
- **Site** : sa session a déjà préparé la 0.3.0 (maximum du cœur, `memory_full`, retrait de `sprite` et `sprite_ex`), essayée avec une copie de notre cœur. La prévenir à la publication, ou si le cœur, les messages ou la liste des fonctions changent.

## 2027-01-01 — plan-contract-freeze CF5

- **Fonctions** : la liste est dans `software/core/src/contract.rs` (66 noms et leurs types). Une fonction inconnue, ou appelée avec d'autres nombres, est refusée au contrôle dans les deux hôtes et par `prepare_cart`, donc aussi par le site. Avant, la page acceptait de mauvais types que le natif refusait. Un essai natif importe toute la liste ; `check_spec.py` compare les noms.
- **Trous trouvés** : les images (4 Mo), les sons (2 Mo) et la sauvegarde (64 Ko) avaient déjà une limite, pas les descriptions. Une planche de 1024×1024 coupée en 1×1, 1 Mo qui se compresse en 1 Ko, faisait un million d'images ; un même PNG nommé par mille lignes était copié mille fois. Limites : 1 Mo de texte par jeu, 16 Mo ouverts par un fichier d'images, 524 288 choses décrites. Comptées avant de prendre la mémoire.
- **Écrits** : `log` 64 Ko par image, `watch` 64 Ko, 4096 événements de son par image, 4 Mo de messages par rapport, avertissement coupé à 500 octets.
- **Maximum du cœur** : 4096 pages (256 Mo), dans `core/build.rs`. Mesuré dans Node, états compris : de 3 à 19 Mo pour les onze jeux publiés (205 pages au plus, 299 pour la page complète du Benchmark), 232 Mo pour une cartouche qui prend tout ce qu'elle peut. Mémoire pleine : l'export `memory_full` permet un message clair. Valeur donnée à la session du site, qui écrivait déjà 4096 elle-même et devra accepter un cœur qui la déclare.
- **Profondeur des appels** : un jeu TypeScript s'arrêtait après 500 à 600 appels en natif, 1250 dans Chromium, 1557 dans Firefox. Pile du moteur ramenée de 512 à 256 Ko, pile native portée à 1 Mo : 776 appels dans les trois, avec la ligne de l'erreur. Le programme de Windows reçoit 8 Mo de pile (1 Mo par défaut), option vérifiée dans `fablecart.exe`, à essayer sur un vrai Windows avec les archives de la 0.3.0. En C : 33 000 appels en natif, 6000 dans Chromium, 86 000 dans Firefox ; la fiche promet 1000. Écart gardé : `JSON.parse` de milliers de listes imbriquées dépasse la pile, avec un message clair.
- **Essais** : cartouches `greedy`, `deep`, `deep-ts` ; onze jeux publiés rejoués, mêmes images qu'avant CF3, seul le son de trois parties change, comme après CF4.
- **Test instable, sans lien avec CF5** : `a_refusal_before_the_end_of_the_file_is_read` (`software/net`, inchangé depuis la 0.2.0) échoue dans 3 passages sur 30 avec « Peer disconnected » : l'explication d'un refus envoyée avant la fin du fichier est parfois perdue. Jamais reproduit sous `strace` (80 passages), cause non trouvée. À régler avant la vérification complète de CF7.
- **Pour les notes de la 0.3.0** : un jeu TypeScript reconstruit peut s'appeler 776 fois au lieu de 1250 dans Chromium, et au lieu de 500 dans la fenêtre.

## 2027-01-01 — plan-contract-freeze CF4

- Mesures sur l'uConsole (natif, Chromium, Firefox, sans fenêtre ; temps bruts dans l'archive locale), coût choisi sur l'hôte le plus lent, à 2 points par nanoseconde au moins, comme les autres.
- Dessin des sprites agrandis sans angle : chaque colonne et chaque ligne cherche sa place dans l'image une seule fois. Mêmes pixels que le dessin tourné sur 6000 cas. Par pixel : 2,9 à 4,1 ns contre 9,7 ns en natif. Coût : 12 points par pixel du cadre (42 avant) ; tourné, toujours 42.
- Fonctions comptées : 1000, puis 1 point par octet, pour `resource_read`, `load`, `plane_tiles` (2 octets par case) et `plane_bitmap` (76 800) ; `play_music` 3000.
- Trouvé en mesurant : `load` copiait la sauvegarde deux fois en natif (104 µs pour 64 Ko, 16 maintenant), et `plane_bitmap` redemandait sa mémoire au système à chaque appel (197 µs, 18 maintenant). Dans la page, chaque lecture d'un fichier le copiait en entier : il n'est demandé qu'une fois.
- Outil : en mode rapide, les temps de la page ne comptaient plus le dessin depuis que l'image est faite à part ; `worker.js` corrigé. Onze essais de plus dans `tools/speed` ; `add_file.py` donne un fichier à la cartouche des essais.
- Jeux publiés, avant et après : 125 026 images identiques. Charge moyenne : Voxel Strike 71 à 67 % (images au-dessus de 100 % : 125 à 53), Small Time 70 à 68 % (30 à 9), Swarm 153 à 145 %, les autres presque inchangés ; aucun jeu n'est plus lourd de plus de 1 point.
- Le son de trois parties sur 22 se décale après la première image où le jeu attend moins (Swarm, Voxel Strike) : l'empreinte ordinaire mêle image et son. Pour CF6, prendre les empreintes avec les coûts définitifs.
- Scènes de `demos/benchmark` remplies de nouveau (`amounts.ts`).

## 2027-01-01 — plan-contract-freeze CF3

- Cœur : couleurs (0 à 255, `set_color` aussi 0xffffff au plus), plans, priorités, lignes de `scroll_line`, retournements, origines, images de `set_tile` et `set_map`, listes de couleurs, zoom d'un texte, boutons, parties de la souris : hors limites, rien ne se passe et `warn` nomme la fonction et la valeur. `cursor` et `show_map` rendent une erreur.
- Restent sans avertissement : ce qui est dessiné hors de l'écran, les cellules hors d'une carte. Les mesures sans limite (zoom, hauteur du sol, volume, pan, mélange de palettes) prennent la valeur permise la plus proche : c'est écrit dans la fiche `video.md`.
- `sprite` et `sprite_ex` retirées du cœur, des deux hôtes et de la page ; en Rust, `sprite` est une fonction du SDK sur `sprite_full`. TypeScript n'a jamais utilisé les deux. Nouveaux messages avec la ligne dans `setMap`, `loadPixels` et la priorité de `sprite`.
- Essais : `tests/carts/impossible` (C) appelle chaque fonction avec des valeurs impossibles, joué par `compare.mjs` : mêmes images, même travail et mêmes états dans les deux hôtes. Les onze fichiers publiés, téléchargés du site, joués avec les 22 parties de leurs tests (125 026 images) avant et après : empreintes et points identiques.
- Site : ses jeux sont rejoués avec la dernière console de leur série. La version qui retire ces fonctions doit donc ouvrir une série (0.3.0), jamais 0.2.x. À dire dans les notes de version : un jeu en Rust de la 0.2.x qui appelle `sprite` ou `sprite_ex` est à reconstruire, `sprite_ex` devient `sprite_with`.
- Mémoire (CF5) : le site écrit déjà un maximum de 4096 pages dans `console_core.wasm` et s'arrête si le cœur en déclare un. Lui donner la valeur en pages avant la version.

## 2027-01-01 — plan-contract-freeze CF2

- Départ du hasard : `Console::insert_seed(u32)`, 0 = départ habituel. La fenêtre et la page le tirent au lancement d'une vraie partie ; les enregistreurs écrivent `seed N`. `run` et `test` gardent le départ fixe, sauf une ligne `seed N` ou `--press "seed 2; 30 a"`.
- Essais ajoutés : `typescript.mjs` (`seed.inputs`, mêmes images dans les deux hôtes, toutes différentes du départ habituel), `live.mjs` (deux vraies parties dans la page, chaque enregistrement redonne son nombre), `window.mjs` (deux parties différentes, partie avec `seed` rejouée à l'identique). Tests des onze jeux et démos réussis.
- Voxel Strike avait son propre générateur : passé à `random` de la console, parties des tests enregistrées de nouveau. Il attend 12 tours sur 16 700 images, tous au chargement. Benchmark garde son générateur.
- Fiches : copiées en anglais dans `sdk/docs/` par `fablecart new` et `renew`, sans les paragraphes « Code: » ; tableau dans `AGENTS.md` ; `check_spec.py` refuse une fiche qui renvoie à un fichier du dépôt ; `command.mjs` contrôle les liens et le tableau.
- Relecture des fiches contre le code : hauteur de `floor` (1 à 1024) et sa formule, `scroll_line` sans effet pendant `transform` et `floor`, zoom d'un sprite (64 au plus), taille de `draw_pixels`, fréquence de `load_sample` (1000 à 48 000), `last_error` (sons et images) manquaient ; connexion et publication sur le site encore notées comme non ouvertes.

## 2027-01-01 — plan-prototypes P9

Page des démos de GitHub Pages retirée (accord de l'utilisateur). La branche `gh-pages` ne contient plus qu'une petite page qui envoie chaque ancien lien vers le même jeu sur le site, et le reste vers la liste des jeux ; essayée dans Chromium sur six adresses. Ancien contenu de la branche : commit `99f8a45`. `play/version.txt` y reste exprès : une ancienne page gardée par un navigateur le lit, voit une autre version et se recharge.

Retirés : `tools/build_site.py`, `tools/publish_site.sh`, `tools/site/`. Ce que les archives et `fablecart-studio` en utilisaient est dans `tools/published.py`. `tools/check.sh` n'a pas été relancé en entier : seuls les documents, les imports, les licences et `build_studio.py` ont été essayés.

Piège de zsh : `$c:refs/heads/…` transforme la variable (`:r` retire l'extension) ; écrire `${c}:refs/heads/…`.

## 2027-01-01 — plan-prototypes P8

Lignes du Suivi déplacées ici :

- 2026-12-30 — Ordre accepté : T5c, T6, nouveau jeu par un agent neuf depuis fablecart-studio, D3, P8g, puis P9.
- 2026-12-30 — P8h avancée avant T6 : le chat voleur essaiera le code déménagé (demande de l'utilisateur).
- 2026-12-30 — P8h : organisation de software/ acceptée ; headless devient une partie de la commande fablecart.
- 2026-12-31 — Ordre : P8d, P8i, P8j, D3, D5 (Windows), P8g avant la fin de D3, P9.

## 2027-01-01 — plan-prototypes P9

Défaut de la pause dans la page de jeu (0.1.2 et 0.2.0), mesuré par la session du site le 2027-01-01 : pause à 1,0 s, reprise à 1,75 s, nouvelle pause à 2,77 s ; Chromium 4 fois sur 4, Firefox 2 sur 4. Cause lue dans
`software/web/main.js` : `update()` sort avant `seen = buttons` pendant la pause, et `poll` donne ensuite l'ancienne valeur à `pause.watch`. Correction proposée, pas essayée : `seen = [0, 0]` dans `onResume`. Écrire d'abord l'essai qui échoue.

## 2027-01-01 — plan-desktop-app D5

- **0.2.0 publiée** : 1 h 20 chez GitHub, aucun échec. Vérifiée depuis des dossiers vides : empreintes et preuves justes, jeu écrit, joué dans la fenêtre et construit, mise à jour depuis la 0.1.2 en 1,3 s, retour à la 0.1.2.
- La branche `window` (ouverte pour D3 et D5) et `next` (gardée pour une 0.1.2) sont fusionnées ; la règle des branches n'a plus d'objet et sort des Décisions.
- **Premier jeu sur le vrai site** : Benchmark fait avec la 0.1.2, pour essayer ensuite une vraie mise à jour. Essayée d'avance par la session du site : la sauvegarde passe de la page 0.1.2 à la 0.2.0, parce que le stockage du
  navigateur dépend de l'adresse du site et de l'`id` du jeu, pas du dossier de la page.
- `prototypes/` supprimé du disque (3,8 Go de restes compilés), mesures brutes gardées dans l'archive locale.

## 2027-01-01 — plan-desktop-app D5

- **Windows ARM** : le système traduit nos programmes de PC, et son traducteur lit le registre. Le processus d'un jeu, sans aucun droit, s'arrêtait avant sa première ligne (0xc0000017). Trouvé en retirant les murs un par un chez
  GitHub. Avec le droit `registryRead`, le jeu démarre, mais il lit aussi le registre du joueur : écarté par l'utilisateur, au profit d'une archive `windows-aarch64` (cible `aarch64-pc-windows-gnullvm`).
- Les 14 évasions de Windows sont jouées par `trial.py --walls` à chaque passage, sur les deux processeurs.
- Menus refaits après la validation : FPS, CONTROLS, BOOTSPLASH, vraies touches dans les pastilles. Dans `options.txt` : `fps=` et `bootsplash=`.

## 2026-12-31 — plan-desktop-app D5b

- **Mac, chez GitHub** : la fenêtre se compile pour les deux processeurs ; sur un Mac à processeur Apple, 33 essais joués, dont les évasions (toutes refusées par le bac à sable du système), les cinq pannes et le menu. Personne n'a vu l'image ni entendu le son.
- Deuxième passage arrêté par l'essai de la commande : son dossier de joueur factice empêchait la console de raccourcir son chemin en `~/…`. Défaut de l'essai, pas de la console ; reproduit ici puis corrigé.

## 2026-12-31 — plan-desktop-app D3f, D5b

- **uConsole** : l'archive ARM passe tout `tools/trial.py`. Installation en 5,2 s, moteur TypeScript traduit compris ; premier jeu TypeScript ouvert en 2,7 s sans cette traduction, 0,27 s avec. Fenêtre en OpenGL, plein écran, son ALSA sans coupure.
- **Trois jeux complets**, 3000 images chacun, écran de 59,9 Hz : Voxel Strike 7,6 ms de calcul et 2,8 ms d'affichage par image, Small Time 8,2 et 3,9, Lantern Keep 4,5 et 4,4. Durée exacte, au plus 4 images manquées, attente la plus longue 51 ms. 38 °C au plus. Dossier effacé ensuite.
- **`prototypes/` supprimé.** `p10-speed` devient `tools/speed` : il mesure la fenêtre de la console, avec les programmes des archives. Relancé, il propose 1 à 4 objets de plus par scène du benchmark ; les nombres actuels sont gardés.
- **Mac** : premier essai chez GitHub refusé par l'éditeur de liens, faute de `__isPlatformVersionAtLeast`, une fonction du compilateur d'Apple que SDL emploie et que Rust n'ajoute pas. `software/window/build.rs` l'ajoute.

## 2026-12-31 — plan-desktop-app D5, D5b

- **Horloge de WSL** : elle recule d'environ 1,5 s toutes les 30 s sur cet ordinateur. `fablecart build` comparait des dates pour savoir si le dernier essai était celui de cette version, et pouvait taire « jeu trop lourd ». Il compare maintenant l'empreinte de la cartouche jouée (`out/reports/played.sha256`). Confirmé en écrivant le jeu juste avant un recul.
- **Même cause, pas corrigée** : en Rust, `cargo` compare aussi des dates ; une source écrite juste après une compilation peut être crue inchangée, et l'ancien jeu est joué.
- **Windows** : archive de 26,3 Mo, tout `tools/trial.py` passé, cinq pannes rattrapées. Personne n'a encore vu la fenêtre ni entendu le son.
- **Mac** : SDL demande les fichiers d'Apple. Les deux programmes sont compilés sur un Mac de GitHub (travail `mac-window`), puis mis dans les archives.

## 2026-12-31 — plan-desktop-app D3d, D3e, D3f, D5

Écrit d'affilée, sur la branche `window`, pas encore commité.

- **D3d et D3e** : vérification complète passée, sauf deux points corrigés ensuite. Le guide `play-a-game` suivait des fichiers modifiés : relu et corrigé dans les deux langues. `software/tests/command.mjs` échouait en Rust parce que l'horloge de WSL recule d'environ 0,7 s de temps en temps : cargo croyait la source inchangée. L'essai attend maintenant avant d'écrire une source en Rust.
- **Accident** : en corrigeant cet essai, l'encodage d'un fichier a été perdu ; la cartouche abîmée n'était plus refusée, et une vraie fenêtre est restée ouverte dix minutes sur l'écran de l'utilisateur, avec une ligne dans son `played.txt` (retirée, il n'y avait rien d'autre). Cet essai a maintenant son propre dossier de joueur, ni écran ni son, et une limite de temps. Noté dans le skill `console-check`.
- **Deux programmes** au lieu d'un : `fablecart-window` (écran, son, joueur) et `fablecart-game` (code du jeu, aucun droit). Sans rien de l'écran dans le second, Windows peut lui fermer aussi cette partie. Ce qui dépend du système est dans `software/window/src/game/system/`.
- **Archives Linux** : en-têtes d'Ubuntu 22.04 (`tools/linux_headers.py`), glibc 2.31 ou plus récente. 26,8 Mo sur PC, 23,9 Mo sur ARM. SDL laissait `udev` de côté sans le dire ; le contrôle des bibliothèques l'a vu.
- **Windows** : jeton AppContainer sans aucune capacité, créé avec `CreateAppContainerToken`. La voie habituelle écrit un profil dans le compte de l'utilisateur ; celle-ci ne laisse rien. S'ajoutent un « job » d'un seul processus, la liste exacte des handles, l'interdiction de lancer un programme et l'accès à win32k fermé. Sans administrateur.
- **Essayé sur le Windows de l'utilisateur**, sans fenêtre ni son : 14 tentatives réussies sans les murs, les 14 refusées avec. Lantern Keep et Voxel Strike donnent la même image que sous Linux après 180 images (0,4 et 1,1 ms par image).
- **Reste lisible** depuis un jeu échappé, vu dans l'essai séparé : les fichiers de Windows ouverts à tous les programmes (`win.ini`) et la liste des noms de « pipes ».

## 2026-12-31 — plan-desktop-app D3d

ONLINE, écrit et essayé sur le site local (14 jeux) et, en lecture seule, sur `https://fablecart.tppt.eu` (liste vide).

- **Écrans** dans le cœur (`shell/online.rs`) : demande en cours, site muet, liste, téléchargement, mise à jour. **Réseau** dans la fenêtre (`window/src/online.rs`) : un fil d'exécution par demande, le menu n'attend jamais ; quitter un écran arrête sa demande.
- **Ce qui vient du site n'est pas cru** : identifiant, empreinte et chemins contrôlés, toujours le site choisi par le joueur quelle que soit l'adresse écrite dans la liste, 8 Mo au plus, empreinte comparée avant d'écrire, jaquette lue dans un processus sans droits.
- **Plus de `curl`** (demande de l'utilisateur) : `software/net`, avec `ureq` et `rustls`, sert ONLINE, `login`, `publish` et `update`. Décompresser une archive demande encore le `tar` du système.
- **Choix de `ring`** pour le chiffrement : la bibliothèque le dit ancien, faute de résister à un ordinateur quantique. Gardé, car l'autre choix demande plus d'outils pour compiler pour chaque système, et ce qui voyage est public, sauf une clé que le joueur peut changer.
- **Certificats** : ceux du système sous Linux et Windows, ceux de Mozilla fournis avec la console sur Mac.
- **Piège** : quand le site refuse un fichier avant de l'avoir reçu en entier, `ureq` perd la réponse que `curl` lisait. `net/src/refusal.rs` la garde, avec un essai.
- **Mesuré** : téléchargement réel chez GitHub (avec redirection) ; certificats expiré, inconnu et d'un autre nom refusés ; envois avec `Content-Length` et `User-Agent: fablecart`.
- Un port fermé ne répond pas du tout sur cet ordinateur (WSL) : un site absent se voit au bout de dix secondes.

## 2026-12-31 — plan-desktop-app D3d

Deux corrections pendant l'attente des avis sur les écrans.

- **Imports d'une cartouche dans la page** (signalé par la session du site). `checkImports` cherchait les fonctions avec `provided[from]?.[name]`, qui suit les prototypes de JavaScript : `console_v0.constructor` ou `toString.constructor` étaient acceptés. Reproduit avec la vraie page et le vrai cœur dans Node ; la 0.1.1 a la même ligne. Corrigé par `Object.hasOwn` dans la page. Le cœur refuse en plus tout import qui ne vient ni de `console_v0`, ni d'une librairie de la cartouche. Un nom inconnu de `console_v0` reste refusé par les deux hôtes, pas par le cœur seul. Essais : `compare.mjs` (cinq imports, deux hôtes) et `loader.rs`. La fenêtre et `fablecart run` n'étaient pas touchés.
- **Essai du parcours des menus** : il échouait selon la vitesse de l'ordinateur. Sans traduction gardée, un jeu s'ouvre en 740 à 875 ms, et la touche suivante partait à 800 ms, parfois avant que le jeu écoute. L'horloge des touches attend maintenant la fin de l'ouverture, et une seule touche part à la fois. Passé fenêtre figée 6 s et ordinateur surchargé.

## 2026-12-31 — plan-desktop-app D3d

- Menu en jeu : `core/src/shell/pause.rs`, sur la dernière image du jeu assombrie. Palette partagée : 152 couleurs pour l'image d'un état, 64 pour le jeu derrière. Ouverture du menu : 3 ms sur le PC.
- Un état est demandé au processus fermé entre deux tours (`Request::Save`, `Request::Load`) ; un état refusé laisse la partie continuer. Fichiers : `data/states/ID/auto.state` et `1.state` à `4.state`, petite image 160×120 puis l'état habituel.
- L'enregistrement de la partie (`out/played/N.inputs`) s'arrête quand le joueur reprend un état : il commence avec le jeu et ne saurait pas le rejouer. À reprendre en D4 (« y compris après un Load »).
- Perdre le premier plan ouvre aussi ce menu, à la place du message PAUSED.
- Pas encore là : OPTIONS, REPORT (D4), TOOLS, et l'écran d'un jeu qui s'est arrêté, toujours un simple texte.

## 2026-12-31 — plan-desktop-app D3c

- Le menu est dessiné par `software/core/src/shell`, sur une console à lui : tous les hôtes montreront la même chose. L'hôte trouve les jeux, les ouvre et donne les boutons.
- La carte et la jaquette de chaque cartouche sont lues dans un processus sans droits par cartouche. Jaquette réduite à 160×120 et 216 couleurs (coupe médiane) : écart de 21 niveaux au plus sur celle de Cat Burglar.
- Jeux cherchés dans le dépôt du joueur (reconnu à `.claude/skills/fablecart-setup`), sinon dans le dossier courant : `dist/`, `games`, `examples`, `demos`, 200 au plus. Un jeu sans `dist/` se lance par `out/game.wasm`. Dernier joué en premier : `data/played.txt`.
- Question avant un jeu fait pour une série plus récente (nombre du milieu), réponse sûre choisie d'avance.
- Piège : les boutons encore tenus en entrant dans un jeu comptaient comme un appui ; `Screen::forget` les ignore jusqu'à ce qu'ils soient relâchés.
- Aller-retour menu, partie, menu essayé sans écran : option `--type`, seulement dans la version d'essai (`--features trials`).

## 2026-12-31 — plan-desktop-app D3b

Les programmes traduits pour le processeur sont gardés après la première ouverture, dans `translated/` à côté de `versions/`. Le moteur TypeScript est le même dans tous les jeux : le premier ouvert suffit pour les autres.

| Jeu | PC, avant | PC, après | uConsole à 600 MHz, avant | uConsole à 600 MHz, après |
|---|---|---|---|---|
| Lantern Keep | 0,32 s | 0,07 s | 4,73 s | 0,56 s |
| Cat Burglar | pas mesuré | 0,07 s | 4,81 s | 0,56 s |
| Small Time | 0,36 à 0,42 s | 0,15 s | 5,92 s | 1,73 s |
| Voxel Strike (Rust) | 0,07 s | 0,02 s | 0,94 s | 0,19 s |
| Voxel Flight | pas mesuré | pas mesuré | 4,95 s | 0,64 s |

- **uConsole :** écran éteint, donc 600 MHz au plus au lieu de 1500 : un pire cas. À pleine vitesse, le 2026-12-30, l'ouverture sans rien garder prenait 2,4 à 2,9 s. Un passage par ligne avant, deux après.
- **Place :** 3,2 à 3,7 Mo pour le moteur, 0,2 à 0,4 Mo pour un jeu en Rust ou la bibliothèque voxel. 200 Mo au plus, les plus anciens oubliés.
- **Deux moteurs :** un jeu avec la bibliothèque voxel réserve moins de mémoire au moteur, qui est alors traduit une seconde fois.
- **Sécurité :** le nom est l'empreinte SHA-256 du programme, du processeur et de la version de wasmtime. Seul le processus sans droits charge ce code. La fenêtre n'accepte une traduction qu'avant la première instruction du jeu, sinon un jeu pourrait en glisser une fausse pour un autre. Un fichier abîmé est refusé et refait.
- **Écart au plan :** le moteur n'est pas livré déjà traduit. L'archive ARM est compilée depuis un PC, qui devrait traduire pour un autre processeur, et l'archive grossirait. J'avais proposé d'y renoncer ; l'utilisateur ne veut pas d'une première ouverture longue. `setup`, `update` et `use` appellent donc `fablecart prepare`, qui traduit les deux moteurs : 0,76 s sur le PC. Estimé à 10 s sur l'uConsole à 600 MHz (deux ouvertures de 4,8 s), à mesurer en D3f.
- **Essayé :** installation dans un dossier personnel temporaire, avec et sans la fenêtre, puis tout retiré ; premier jeu TypeScript et premier jeu voxel ouverts sans rien traduire.

## 2026-12-31 — plan-desktop-app D3a

La fenêtre `software/window` joue un jeu dans un processus sans droits, et `fablecart play` l'ouvre. `--browser` garde la page, qui sert aussi de secours quand la fenêtre ne peut pas s'ouvrir (code de sortie 3).

- **Vérification complète :** 584 contrôles réussis, 0 échec, dont l'image comparée à celle de la console sur quatre jeux, la partie enregistrée rejouée à l'identique, la sauvegarde retrouvée, 13 évasions refusées et cinq pannes provoquées.
- **Essai de l'utilisateur** dans la vraie fenêtre, avec Cat Burglar : image et son fluides, pause avec Échap et en changeant de fenêtre, progression retrouvée. Manette pas essayée.
- **Écart :** la fenêtre attendait 12 s au plus, trop peu pour préparer un gros jeu sur un petit ordinateur (vu avec un programme non optimisé). 90 s pour l'ouverture seule, 12 s ensuite.
- **À savoir :** les essais d'isolement se compilent dans `target/trials`, pour que le programme livré ne contienne jamais leur code.

## 2026-12-31 — plan-prototypes P8

Version 0.1.2 publiée. Un passage d'essai (43 minutes), puis la publication, tous deux réussis du premier coup sur les six ordinateurs.

- Vérifiée depuis un dossier personnel vide sous Linux : empreintes des cinq archives, preuves de GitHub, installation, mise à jour depuis la 0.1.1, jeu écrit, joué et construit.
- `fablecart-studio` : dix exemples, avec Cat Burglar.
- `login` et `publish` passent encore par `curl` ; la 0.2.0 s'en passera (`plan-desktop-app.md`).

## 2026-12-31 — plan-prototypes P8

Préparation de la 0.1.2, demandée par l'utilisateur après un défaut signalé par la session du site.

- **Imports d'une cartouche dans la page :** `checkImports` suivait les prototypes de JavaScript, et acceptait `console_v0.constructor` ou `toString.constructor`. Corrigé dans la page (`Object.hasOwn`) et dans le cœur (seulement la console et les librairies de la cartouche). La 0.1.0 et la 0.1.1 sont touchées ; la page des démos ne lit que ses propres jeux.
- **Relecture des textes :** la commande du README sans agent donnait encore le chemin du dépôt compilé ; numéros de version de la fiche des cartouches ; notes de version, qui disent maintenant ce qui change.

## 2026-12-31 — plan-prototypes P8j

Essai commun avec le vrai site, lancé en local par sa session (2026-12-31), avec un compte créé par l'utilisateur et sa clé tapée dans son terminal.

- Fausse clé refusée. Chat voleur envoyé : l'adresse est montrée d'abord, puis version 1 après l'accord ; le fichier servi a la même empreinte que celui construit ici.
- Même fichier : rien n'est renvoyé. Description changée : version 2 sans redemander l'adresse ; la sauvegarde du joueur survit.
- Jeu d'un autre (Lantern Keep) : refusé. Jeu retiré : page 410 ; republié : version 3, même adresse, accord redemandé (gardé : le jeu redevient visible de tous).
- Clé changée : l'ancienne est refusée, la nouvelle marche. `logout` efface la clé.
- Un jeu qui plante n'est pas envoyé : essayé seulement contre le faux site (`software/tests/site.mjs`).
- Pas essayé : blocage après cinq fausses clés (429), coupure du réseau, `login` tapé sous Windows ou sur un Mac.
- Le site sert encore la page de la 0.1.1 : pas de pause. La nouvelle page reste à essayer dans le vrai site avant de publier.

## 2026-12-31 — plan-toolchains T2

**Rust manquant** (2026-12-31), `software/command/src/rust.rs`. Trois cas : Rust absent, cible WebAssembly absente, cible absente sans `rustup`. `fablecart new --language rust` prévient et crée le jeu quand même ; `fablecart build` explique au lieu de
montrer l'erreur du compilateur. Chaque message dit de demander à la personne avant d'installer. Docker n'est pas proposé tant que l'image de T3 n'existe pas. Essais dans `software/tests/site.mjs`, avec de faux programmes.

## 2026-12-31 — plan-prototypes P8j

**`login`, `publish`, catégorie, limite de 8 Mo** (2026-12-31), écrits d'après l'API du projet du site, essayés seulement contre un faux site local (`software/tests/site.mjs`). Code : `software/command/src/site.rs`.

- La clé est tapée dans un terminal et ne s'affiche pas (bibliothèque `rpassword`, ajoutée). Elle est gardée dans `data/account.json` de la console installée, lisible par la personne seule. `curl` la reçoit par son entrée, pas en argument, et ne suit aucune redirection. Un
  agent qui lance `login` reçoit la commande à donner à la personne.
- `publish` : clé vérifiée, tests du jeu, construction, cartouche finale jouée 10 secondes, essai demandé au site, puis envoi. Un nouveau jeu n'est envoyé qu'avec `--agreed ADRESSE`, l'adresse que l'essai vient de donner : un agent ne peut donc
  pas accepter sans l'avoir vue. Une mise à jour part tout de suite.
- **Le site n'est pas ouvert** : la commande n'a pas d'adresse par défaut (`SITE` dans `site.rs`), il faut `--site`. Le guide des agents et celui des joueurs ne parlent pas encore de publier.
- `category` : absente d'un nouveau `cart.txt`, `demo` dans nos sept démos ; le site des démos la lit au lieu de `kind` dans `games.json`.
- Reste : l'essai commun avec le vrai site local, et `login` tapé sous Windows et sur un Mac.

## 2026-12-31 — plan-prototypes P8i

**Page de jeu.** La pause arrête le worker entre deux images (`pause.js`) ; ce qui la termine est caché au jeu jusqu'à ce que le bouton soit relâché. Souris tenue par le jeu : elle est redemandée avant la reprise, donc le jeu ne voit jamais
qu'il l'a perdue. `start.js` n'est pas un module : il parle même quand un bloqueur refuse un autre fichier. Essais : `software/tests/page.mjs` (Chromium, politique stricte, fausse page de site) et un essai à la main avec
Firefox 162 et Chromium : départ à la souris, au clavier et relance, sans pause au départ ; plein écran demandé par la page du site ; Échap réel. Pas essayé : vraie manette, téléphone, Safari.

## 2026-12-31 — plan-prototypes P8d

**Chat voleur, « Cat Burglar », écrit par un agent neuf** (2026-12-31, version 0.1.1, 30 minutes). Il est parti de `fablecart-studio` cloné, a installé la console par téléchargement sans difficulté, puis écrit six marchés, un chien, des
pigeons, des étoiles, une couverture et cinq tests, dont une victoire complète de 20 300 images jouée par un robot. Charge : 47 % en moyenne, 2 images au-dessus de 100 %. Le jeu est dans la copie locale du dépôt des joueurs, pas dans ce dépôt.

Ce qui l'a gêné, vérifié puis corrigé dans le guide des agents :
- limite d'une image : elle est dite en secondes, le rapport compte en pour cent ; le guide donne maintenant l'équivalent (12 000 %, 6 000 à 30 images par seconde) ;
- un essai avec le robot fausse la charge et remplit le journal ; seul l'enregistrement rejoué compte ;
- `tint=` teinte aussi les textes et le score ; boucles autour de `rect` ; sprites de la fenêtre au-dessus d'un fond dessiné ; auteur ; scène d'une seule image pour la couverture.

Idées non construites, à choisir par l'utilisateur : agrandir une image de `--shots` ; écrire les boutons d'un robot directement en fichier `--inputs` ; détailler « code of the game » par fonction ; des couleurs que `tint=` laisse intactes.

## 2026-12-31 — plan-toolchains T5b

**Publication de la 0.1.1.** Essai à blanc (passage 52872940031) puis publication (52878516714), 2026-12-31 :

- Premier passage de la publication arrêté sur le Mac Intel de GitHub : tests de Small Time au-delà de 300 s. La machine entière était plus lente (première étape : 3,1 s contre 1,2 s à l'essai à blanc,
  où ces tests avaient pris 225 s). Relancée seule, avec les mêmes archives : tout passe, publication faite. Limites élargies pour la suite (900 s par commande, 45 minutes par machine).
- Vérifié sur ce PC, dans des dossiers personnels vides : empreinte, preuve d'origine, installation neuve identique à l'archive, jeu créé, essayé et assemblé ; 0.1.0 mise à jour en 0.1.1, retour, puis
  de nouveau 0.1.1.
- Pas vérifié : la 0.1.1 sur l'uConsole, la fenêtre et le son sur un Mac.

## 2026-12-31 — plan-prototypes P8b

**Décisions sur les planches, polices et cartes, déplacées du plan** pour l'alléger ; toujours en vigueur :

- 2026-12-29 — Plusieurs fichiers de planches permis : tout fichier dont le nom finit par `sprites.txt` est vérifié et mis dans la
  cartouche d'office ; le jeu choisit ensuite lesquels charger et libérer.
- 2026-12-29 — Polices à largeur fixe. Un jeu qui veut une largeur variable place ses lettres lui-même, un appel à `text()` par lettre.
- 2026-12-29 — Point d'ancrage d'un sprite : choisi dans le code, à chaque appel, et non dans la planche (choix de l'utilisateur). Par
  défaut, coin haut gauche en 0,0.
- 2026-12-29 — Cartes de tuiles en fichiers texte, un caractère par tuile. Les murs ne sont pas marqués dans le fichier : c'est l'affaire
  du jeu.

## 2026-12-31 — plan-prototypes P8

**Décisions construites, déplacées du plan** pour l'alléger ; toujours en vigueur, décrites dans les fiches :

- 2026-12-29 — Rapports d'essai regroupés dans `out/reports/` (`run.json`, `log.txt`, `sound.txt`), pour ne plus confondre avec `sounds.txt`
  (idée de l'utilisateur).
- 2026-12-29 — Animations : `anim PLANCHE.NOM frames=…`, n'importe où dans le fichier de la planche ; l'ancienne écriture, liée à la ligne
  au-dessus, disparaît (demande de l'utilisateur).

## 2026-12-31 — plan-prototypes P8b

**Décisions sur les cartes et les images nommées, déplacées du plan** pour l'alléger ; toujours en vigueur :

- 2026-12-29 — Cartes : légende partagée `tiles PLANCHE "#"=0 …` pour toutes les cartes de la planche, et `mapCells("hall", "L")` qui rend les
  cases d'un caractère (accord de l'utilisateur).
- 2026-12-29 — Image nommée : `image PLANCHE.NOM frame=N`, utilisable par `sprite("door.open")` et `image("castle.stone")` (accord de
  l'utilisateur). Toutes les décisions de ce jour sont construites, et Lantern Keep est converti.

## 2026-12-31 — plan-prototypes P8d

**Décision déplacée du plan** pour l'alléger ; tout est construit :

- 2026-12-29 — Après la réécriture des deux jeux (décisions de l'utilisateur). Corriger : dessins lisibles dans le fichier publié, couverture alourdie,
  images de `fablecart test` écrasées, guide incomplet et message trompeur. Ajouter :
  `image NOM.x at=0,0 size=7x6` (plusieurs tailles par fichier) ; `palette day navy=65:16203a` (couleurs nommées, lisibles par le code) ; `palette night
  from=day tint=60688a` et fondu entre deux palettes ; taille d'une image lisible par nom ; noms d'images dans `tiles` ; zoom et couleurs pour le texte d'une
  police. Le décalage d'un pixel des images impaires, validé aussi, n'était pas un défaut : règle gardée (journal, P8d). Plus tard : objets placés au pixel sur une carte, commande pour comparer deux versions d'un jeu.

## 2026-12-31 — plan-prototypes P8b

**Décision sur les modèles en cubes, déplacée du plan** pour l'alléger ; toujours en vigueur :

- 2026-12-29 — Un format de fichier dédié aux modèles en cubes (voxels) est ajouté au socle (décision de l'utilisateur, après la réécriture de Voxel
  Strike). Dans `sprites.txt` : `model NOM file=assets/models/NOM.txt size=9x5 materials=LISTE`, avec `view=front depth=N` pour un objet dessiné de face ;
  une couche après l'autre, de haut en bas ; nombre de couches déduit du fichier ; `drawModel("NOM", x, y, z, options)` ; cubes lisibles par le jeu.
  Matières : une lettre, une couleur, nuances calculées ou données. Elles utilisent les palettes existantes (idée de l'utilisateur) : `palette day 88=shades(ffe048)`
  calcule 8 nuances, ou elles sont écrites une à une ; `materials ship r=80 y=88` donne la première des 8 couleurs de chaque lettre. Liste de matières
  choisie au dessin si besoin ; `fablecart build` signale deux matières qui se chevauchent. Syntaxe validée par l'utilisateur.
  Une seule pose par modèle pour commencer ; les modèles animés seront étudiés ensuite.

## 2026-12-31 — plan-prototypes P8h

**Énoncé de l'étape, déplacé du plan** pour l'alléger :

- Gardés, relus et nettoyés, pas réécrits de zéro (environ 12 000 lignes) : cœur, page web, partie commune de la console sans fenêtre, moteur TypeScript et assembleur de cartouches, SDK, commande `fablecart` et ses
  modèles, librairie voxel, et leurs tests. Une partie à la fois, avec un commit pour chacune.
- Chaque partie donne les mêmes empreintes d'images et de sons avant et après, et les cartouches de `games/` et `demos/` restent identiques à l'octet près.
- **Organisation de `software/`** (accord de l'utilisateur, 2026-12-30) :
  - `core/` : le cœur ; `web/` : fait tourner une cartouche dans le navigateur (`fablecart play`, démos, futur site) ; `native/` : la fait tourner sur l'ordinateur (commande et runtime) ;
  - `command/` : la commande `fablecart`, avec `templates/` ; `runtime/` : la fenêtre et les menus, à l'étape D3 ; `cart/` : ce qui assemble une cartouche ;
  - `languages/rust/` et `languages/typescript/` : les fonctions de la console dans chaque langage, et le moteur de TypeScript ;
  - `libraries/voxel/` : `src/` (le calcul, une seule fois, en Rust) et un sous-dossier par langage (`typescript/`, `rust/`) ; `tests/` : essais communs et leurs petits jeux.
- `headless` disparaît comme programme : `fablecart run` et `fablecart test` jouent eux-mêmes, sans fenêtre et toujours liés statiquement. Nos essais, qui l'appellent avec ses options avancées, passent par
  la commande.
- À suivre : scripts de `tools/`, archives, site, fiches, guide, skills, `CLAUDE.md`, README. `prototypes/README.md` devient la documentation de `software/`.

## 2026-12-31 — plan-toolchains T5b

**Windows.** Archive compilée depuis Linux, 19,4 Mo. Essai complet sur le Windows de l'utilisateur, dans un dossier temporaire effacé ensuite : 0 échec, du premier jeu à la désinstallation. `small-time.wasm` publié sous Windows est
identique à celui de Linux. Le `PATH` du compte n'a pas été modifié : cette partie ne s'essaie que chez GitHub (`--real-path`).

**Défaut trouvé et corrigé.** `uninstall` échouait sous Windows (« Access is denied ») : le programme se cherchait par `current` après en avoir retiré la jonction, et ne se croyait plus dans le dossier à effacer. Il se met maintenant de côté
avant de retirer les liens. Les chemins des réponses s'écrivent avec `/` sur tous les systèmes.

**Mac.** Archives compilées depuis Linux, jamais lancées. Le programme pour processeur Apple porte bien la signature gratuite, sans laquelle il ne démarre pas ; Intel n'en a pas besoin. Sans réglage, le compilateur demandait macOS 15 :
ramené à 13, comme `tsc`.

**Skill sans script.** `download.sh`, `download.ps1` et `compile.sh` retirés. Les commandes de vérification de l'empreinte ont été essayées sous Linux et Windows, avec un bon fichier et un fichier abîmé ; pas celle du Mac.

## 2026-12-30 — plan-toolchains T6

**Contenu de `fablecart-studio`, prêt sur le PC, pas encore créé sur GitHub.** Textes dans `studio/` ; `tools/build_studio.py` les réunit avec les neuf exemples (tous nos jeux et démos, sauf le benchmark, qui n'est pas un
modèle) : 249 fichiers, 1,4 Mo. Il refuse de finir si les deux langues diffèrent, si un lien ou une commande n'existe pas, ou si un chemin personnel reste. Un seul skill, `fablecart-setup` ; `AGENTS.md` y renvoie par son
chemin, pour les agents qui ne connaissent pas les skills de Claude Code. Le guide pour écrire un jeu reste celui que `fablecart new` met dans chaque jeu.

**Deux chemins d'installation.** `download.sh` : empreinte vérifiée, et preuve d'origine quand `gh` est là et connecté ; sinon il dit qu'elle n'a pas été vérifiée. `compile.sh DOSSIER` : clone la version, puis lance
`tools/build_here.sh`, qui nomme tout ce qui manque sans rien installer. Seulement à partir de la version qui suivra la 0.1.0, car le script n'existait pas avant.

**Essais.** `tools/studio_trial.sh` : 17 essais sur 17 (téléchargement abîmé, installation, jeu neuf, jeu tiré d'un exemple avec son propre `id`, mise à jour, retour, retrait qui garde les jeux). Compilation complète sur PC, deux cœurs :
4 min 50 s, 1,7 Go sur le disque, un jeu créé et lancé ensuite.

**Reste.** Raccourcis après D3. Essai par un vrai agent neuf, avec le chat voleur. Dépôt privé à créer, avec l'accord de l'utilisateur.

## 2026-12-30 — plan-toolchains T6b

**Première version publiée : 0.1.0.** Archives fabriquées par GitHub, identiques à l'octet près à celles du PC. 495 essais chez GitHub, puis 45 essais d'archive et d'installation sur chacune des deux machines, PC et ARM.
Le parcours complet prend 20 à 25 minutes : outils 30 s, essais 13 à 15 min, archives 4 à 7 min, installation 2 min. Une image à nous ne gagnerait que les 30 s ; fabriquer les archives pendant les essais gagnerait
environ 6 min (estimation). L'utilisateur préfère laisser comme cela.

**Deux passages à blanc ratés**, pour la même raison, qui n'était pas la console : `rmSync` effaçait le profil de Chrome pendant que ses derniers processus y écrivaient. `maxRetries` ne suffit pas, car il ne relit pas le
dossier. Reproduit (4 échecs sur 4), puis corrigé par `software/tests/remove.mjs`, qui recommence l'effacement entier (0 échec sur 4).

**uConsole.** `install_trial.sh` : 31 essais sur 31, 24 s. Vrai téléchargement depuis GitHub : 17,6 Mo en 2,6 s, installation, jeu créé, retrait. Tout effacé ensuite.

**Vrai parcours sur PC**, dans un dossier personnel factice : questions de `setup`, commande dans un nouveau terminal, `update`, `uninstall`. `gh attestation verify` accepte les deux archives et refuse un autre fichier.

**Défaut trouvé dans la 0.1.0, corrigé pour la suivante.** Une mise à jour ratée laissait le dossier `.new`, et `uninstall --all --data` laissait alors le dossier `fablecart`. Sans gravité : la mise à jour suivante l'efface.

## 2026-12-30 — plan-toolchains T6b

**Construit.** `software/command/src/install.rs` : `setup`, `update`, `use`, `uninstall`, et `renew` pour un jeu. Aucun accès au réseau dans le programme : `curl` ou `wget`, puis `tar`, ceux du système. Empreinte SHA-256 comparée à
celle de la « Release ». `current` change d'un coup (`rename`). Une seule bibliothèque ajoutée, `sha2`.

**Choix de détail, à confirmer.** `fablecart use VERSION` pour revenir en arrière. Le guide `AGENTS.md` d'un jeu n'est pas remplacé, car l'auteur a pu y écrire : le nouveau va dans `out/AGENTS.md`, et la réponse le dit.

**Essais.** `tools/install_trial.sh`, 31 essais dans un conteneur sans réseau : deux fausses versions servies par un petit serveur local, téléchargement abîmé refusé, retour en arrière, retrait qui garde `data/`.
`tools/check.sh` : 495 essais, 0 échec.

**Publication.** `.github/workflows/release.yml` : une étiquette `vN` compile, lance `tools/check.sh`, essaie les archives sur un PC et un ARM de GitHub, puis publie avec une preuve d'origine. Lancée à la main, elle ne publie rien.
Actions et outils fixés par leur empreinte ; `fetch-vendor.sh` contrôle maintenant ses téléchargements.

## 2026-12-30 — plan-toolchains T6a

**Version.** Section `res:*console` de la cartouche, écrite par `cart --console` quand la commande `fablecart` l'appelle. Les petits jeux des essais n'en ont pas : leurs fichiers n'ont pas changé. `fablecart play FICHIER`
essaie d'abord de charger une cartouche d'une autre version, pour répondre clairement ; la page ajoute « made with Fablecart N » à son message.

**Fiche.** `card::parse` pour l'auteur (chaque faute donne sa ligne), `card::played` pour le joueur (une ligne inconnue ou fausse est ignorée, les autres comptent). Avant, une seule ligne inconnue rendait
la fiche entière vide : un joueur, 60 images par seconde, pas de souris, sans aucun message.

**Descriptions.** 160 caractères au plus. Les textes de `tools/site/games.json` sont passés dans les `cart.txt` ; `build_site.py` les y lit.

## 2026-12-30 — plan-prototypes P8h

**Fait.** Quatre commits : cœur, page et console sans fenêtre ; TypeScript, assembleur, voxel et son ; commande `fablecart` ; documents. Un seul projet Rust (`software/Cargo.toml`), un seul script de
construction (`software/build.sh`), un seul dossier de résultats (`software/build/`), un script par sorte d'essai. Les six `check.sh` des prototypes ont disparu : `tools/check.sh` appelle tout.

**`headless` disparu.** `fablecart run` joue lui-même. `fablecart run FICHIER.wasm` joue une cartouche telle quelle, avec toutes les options d'avant : nos essais, le site et les images du README s'en servent.
Une erreur de la console elle-même donne encore une réponse en JSON. `panic = "abort"` a été retiré pour cela.

**Preuves.** 17 cartouches rejouées avant et après : empreintes d'images et de sons, travail de chaque image, WAV, rapports et messages identiques (119 fichiers). Moteur TypeScript recompilé : même fichier.
7 des 10 jeux et démos identiques à l'octet près. Voxel Strike, Voxel Flight et Benchmark contiennent la librairie voxel, qui écrit le chemin de ses sources dans ses messages d'erreur ; compilée avec les anciens
noms de dossiers, elle redonne exactement l'ancien fichier. `tools/check.sh` : 492 essais, 0 échec.

**Écart.** `p10-speed` reste jusqu'à la fin de D3 : il remplit les scènes du benchmark quand un coût change, et mesure un petit ordinateur (P10). `p1-empty-cart` supprimé.

**Archives.** Refaites sans le programme `headless` : 19,5 Mo sur PC, 17,5 Mo sur ARM. 14 essais sur 14 dans un conteneur Linux sans réseau (PC). L'archive ARM n'a pas été réessayée sur l'uConsole depuis le déménagement.

**À voir.** Relancé, `p10-speed/build.sh` remplit la scène `paths` du benchmark avec 910 objets au lieu de 913. Le déménagement n'y est pour rien : l'ancien et le nouveau programme comptent le même travail. Cause non cherchée ; `amounts.ts` laissé tel quel.

## 2026-12-30 — plan-toolchains T5c

**Fait.** Le programme `console` s'appelle `fablecart` ; `new` n'écrit plus de lanceur, `games/build.sh` non plus. Une cinquantaine de fichiers changés : commande, guide de l'agent, tests des jeux, SDK, fiches,
README, guide, skills, archive.

**Chemin donné à l'agent.** `places::typed()` l'écrit dans `AGENTS.md` d'après l'endroit où est le programme : `~/…` au lieu du dossier de l'utilisateur, et `current` au lieu du numéro de version quand
ce lien existe. Un chemin avec une espace est mis entre guillemets. Si le jeu vient d'un autre ordinateur, le guide dit de demander au joueur où est Fablecart.

**Autres changements.** `TESTS.md` accepte `fablecart run`, avec ou sans chemin devant. Hors du dossier d'un jeu, l'erreur dit d'y aller : le lanceur s'y plaçait tout seul.

**Contrôles.** `tools/check.sh` : 492 essais passés, 0 échec. Nouveau : le dossier d'un nouveau jeu ne contient ni lanceur ni dossier personnel, dans les deux langages. Archives refaites : PC, 14 essais sur 14 sans réseau,
cartouches de Small Time et de Lantern Keep identiques à l'octet près à celles du dépôt.
Archive ARM essayée sur l'uConsole : 14 sur 14, mêmes cartouches ; le guide de l'agent y donne `~/…/fablecart`, sans nom d'utilisateur.

## 2026-12-30 — plan-prototypes P8b

Cahier des charges d'origine, sorti du plan le 2026-12-30 (construit depuis, voir `docs/spec/pictures.md`).

`loadSprites("sprites.txt")` charge tout ce que le fichier décrit ; le jeu y accède ensuite par des noms :

- `sheet NOM file= size=LxH` : planche découpée en images, pour les sprites et les tuiles ; `image("world", 3)` donne un numéro ;
- `anim NOM frames= speed= loop=` : `sprite("hero.walk", x, y, { since })`, sans état caché dans le socle ;
- `font NOM file= size= chars=` : `text(message, x, y, couleur, "title")`, dessinée dans le plan image, hors des 512 sprites ;
- `palette NOM couleurs…` ou `palette NOM from=AUTRE N=couleur…` : `usePalette("night")` remplace les couleurs, pas les images ;
- `colors NOM numéros…` : liste de couleurs, `sprite("enemy.walk", x, y, { colors: "red" })`, ou pour un plan entier. Le pixel `n`
  prend le numéro `n` de la liste ; la couleur 0 reste transparente ;
- `sprite("tree", x, y, { origin: "bottom" })` : les 9 points de l'image, `topleft`, `top`, `topright`,
  `left`, `center`, `right`, `bottomleft`, `bottom`, `bottomright` (`bottom` : milieu du bas ; côtés ajoutés le 2026-12-29),
  ou des coordonnées `[8, 31]`. Ce point reste fixe en rotation et en zoom, et se retourne avec l'image. Sans `origin`, règle
  actuelle : placé par le coin, tourné autour du centre. Vaut aussi pour les images de `loadImage()` ;
- `map NOM file= sheet= "#"=3 "o"=7` : carte dessinée dans un fichier texte, montrée par `showMap(plan, "level1")`. Caractères toujours
  entre guillemets, car `#` ouvre un commentaire ; pas de commentaire dans le fichier de la carte. `getTile` rend un numéro d'image,
  à comparer à `image("world", 3)`. Plus tard, peut-être : fichier de numéros venu d'un éditeur (Tiled).

Plusieurs fichiers possibles (`sprites.txt`, `level1.sprites.txt`…), chargés et libérés par `loadSprites` et `unloadSprites`.
`fablecart build` les vérifie tous, même non chargés par le jeu : planche absente ou taille fausse (fichier et ligne), nom de planche,
d'animation ou de police en double dans le jeu, PNG cité par personne (avertissement). Il les met dans la cartouche en Rust comme en
TypeScript ; aujourd'hui, un jeu Rust inclut ses fichiers lui-même. Une seule palette générale calculée pour tout le jeu ; un niveau
peut déclarer la sienne.

Planches en texte (agents) ou en PNG (dessinateurs) ; `fablecart build` convertit les PNG en numéros de couleurs. Une couleur de PNG
absente des palettes prend une entrée libre, la même dans toutes ; au-delà de 256, refus qui nomme les fichiers. Limite de 1024
images gardée, écrite à un seul endroit ; les cases vides d'une planche ne comptent pas ; l'erreur dit combien d'images sont chargées
et par quelles planches. Limite de 4 Mo de mémoire vidéo contrôlée, après vérification des jeux actuels. Ordre : planches, palettes et polices en texte, puis animations, puis PNG.

## 2026-12-30 — plan-toolchains T5a

**Construit.** `tools/build_archive.py` fait `dist/archive/fablecart-0.1.0-linux-{x86_64,aarch64}.tar.gz` et leurs empreintes ; `tools/archive_trial.sh` essaie une archive avec ce qu'elle contient et
rien d'autre. `console` cherche ses fichiers à côté d'elle (`places.rs`), ou dans les prototypes quand elle y est compilée ; aucun chemin n'est écrit dans le programme. Nouveau : `console --version`.

**Choix.** Programmes liés statiquement avec musl (`cargo zigbuild`, par Nix) : la même archive va sur tout Linux, NixOS compris. `tsc` 7.1.2 officiel, déjà statique, vérifié par l'empreinte de npm.
Archive sans date ni nom d'utilisateur ; refusée si un fichier contient un chemin personnel. Licences de tout ce qui est compilé dans `THIRD-PARTY.txt`.

**Tailles.** PC : 19,7 Mo, 54,1 décompressés. ARM : 17,8 et 48,8.

**Essais.** Conteneur Alpine sans réseau, sans Rust ni Node, et uConsole (NixOS) : 14 essais sur 14 des deux côtés, dont les tests de Small Time et de Lantern Keep. Leurs cartouches sont identiques à
l'octet près à celles du dépôt, sur les deux machines. uConsole : 7 min 49 s pour tout l'essai. La page est servie, mais aucun navigateur n'y a été ouvert. Rust n'a pas été essayé depuis l'archive.

**Contrôle complet.** 380 essais passés, 2 échecs, puis ces deux parties relancées seules : tout passe (25 et 196).
- Son en direct : 3 coupures pendant qu'une indexation de la machine prenait plus de 5 cœurs (cause probable) ; 0 coupure au calme.
- Parties jouées dans le navigateur : `console play` écrivait sa réponse ligne par ligne, et le test n'en a lu que le début. Défaut plus ancien que T5a ; la réponse part maintenant d'un seul bloc.
Archives refaites après cette correction : PC essayé de nouveau, 14 sur 14 ; ARM recompilée, pas relancée sur l'uConsole.

**À savoir pour la suite.** Le lanceur `./console` d'un jeu garde le chemin exact de la console : supprimé par T5c.

## 2026-12-30 — plan-desktop-app D2

**Choix de l'utilisateur.** Animation 1 CHECK, icône 1C (cartouche rouge, F en couleurs), menus LIST (parmi SHELF, LIST et TILES), une charte graphique pour toutes les interfaces.

**Construit.** `prototypes/p13-boot` et `prototypes/p14-menus` (maquettes jetables, en cartouches), `tools/build_icon.py`, skill `console-style`. Les images des menus viennent de vraies parties
(`make_pictures.py`, 92 images en 216 couleurs, plus celles de l'interface).

**Vu en dessinant, à garder pour D3 :** une cartouche n'est jamais jaune, car la sélection ne se verrait plus ; un message court se met en haut, où aucun menu n'a de boutons ; après l'arrêt d'un jeu,
B ne fait rien, car il n'y a plus rien derrière ; `TOOLS` n'apparaît que pour un jeu qui a ses sources ; toutes les jaquettes d'un écran partagent 256 couleurs avec l'interface.

**CHECK** a repris les couleurs de la charte ; les premières restent dans la maquette pour comparer.

## 2026-12-30 — plan-documentation DC1

**Construit.** `docs/guide/` (sommaire et page « Lancer un jeu », dans les deux langues), `tools/check_guide.py`, skill `console-docs`, dessin des touches et de la manette tiré de
`gamepads.js` par `tools/build_diagrams.py`. Le contrôle est dans `tools/check.sh`, avec `--self-test` : onze erreurs glissées dans une copie du guide, toutes trouvées, et deux copies
justes, acceptées.

**Fichiers suivis.** `docs/guide/follows.json` garde l'empreinte des fichiers dont dépend chaque page. Quand l'un change, le contrôle échoue jusqu'à une relecture (`--reviewed`). Les dates de
git ont été écartées : elles changent avec un clone ou une fusion.

**Manque trouvé en écrivant la page :** personne ne pouvait ouvrir une cartouche reçue. `console play FICHIER.wasm` ajoutée (accord de l'utilisateur), sans rien enregistrer.

**README.** Schémas Mermaid remplacés par des SVG : GitHub coupait leurs textes et posait ses boutons dessus. La section « Faire un jeu avec ton agent » annonce le dépôt des joueurs.

**Essai fragile :** `a_loop_that_never_ends_is_stopped_by_its_work` échoue quand le PC est chargé (noté dans le skill `console-check`).

## 2026-12-30 — plan-desktop-app D1

**Construit.** `prototypes/p12-isolated` : une fenêtre SDL3 (compilée dans le programme) et, à part, un processus sans droits qui contient wasmtime, le cœur et la cartouche. Messages
par deux tubes, image et son par une mémoire partagée scellée. Le processus se ferme (Landlock, puis liste d'appels système permis) avant de lire le premier octet de la cartouche. La
fenêtre vérifie chaque réponse et attend au plus 12 s.

**Isolement**, sur le PC et sur l'uConsole (`--probe`) : 13 tentatives (lire, écrire, effacer, se connecter, écouter, lancer un programme, envoyer un signal, lire la mémoire d'un autre…).
Toutes réussissent sans les murs, toutes sont refusées avec. Cinq pannes volontaires (`crash`, `hang`, `garbage`, `endless`, `half`) : la fenêtre continue, sur les deux machines.

**Même image** que l'hôte sans fenêtre pour les trois jeux, à l'image 700 (`compare_pictures.py`).

**Mesures sur l'uConsole**, plein écran 1280x720, sans son audible, sur secteur, 3000 images par jeu, `p11-window` puis `p12-isolated` :

| Jeu | Calcul moyen | Dessin moyen | Images manquées | Trous de son | Aller-retour |
|---|---|---|---|---|---|
| Voxel Strike | 7,25 → 7,91 ms | 2,24 → 2,81 ms | 0 → 0 | 2 → 2 | 0,22 ms |
| Small Time | 7,68 → 8,29 ms | 3,34 → 3,92 ms | 2 → 1 | 0 → 1 | 0,20 ms |
| Lantern Keep | 4,45 → 4,68 ms | 3,79 → 4,48 ms | 5 → 6 | 2 → 2 | 0,23 ms |

Un seul passage par programme. SDL2 passait par PipeWire, SDL3 a choisi ALSA.

**Ouverture.** La traduction en code machine se faisait sur un cœur. Avec tous les cœurs (`parallel-compilation` de wasmtime), sur l'uConsole : Voxel Strike 1,0 → 0,5 s, Small Time
7,1 → 2,9 s, Lantern Keep 6,7 → 2,4 s (l'essai d'après est sans fenêtre visible). Suite dans D3 : moteur TypeScript traduit d'avance, identique dans tous ces jeux.

**Pièges.** wasmtime veut un fichier en mémoire (`memfd`) pour ses mémoires : refusé dans le processus, donc `memory_init_cow(false)`. SDL laisse de côté sans rien dire une bibliothèque
qu'il ne trouve pas : la première version ARM n'avait ni X11 ni ALSA, `build-arm.sh` le contrôle maintenant. `cargo-zigbuild` donne son propre fichier d'options à CMake : le nôtre passe
avant et le charge.

**Taille.** 12,7 Mo sur PC, 9,1 Mo sur ARM. SDL3 3.4.14, wasmtime 52.0.1.

## 2026-12-30 — plan-virtual-speed V5

**Fait.** Le travail au-dessus de 100 % est dû : le jeu attend un tour chaque fois qu'un tour entier est dû (`core/src/pace.rs`). Mêmes tours dans la page, sans fenêtre et dans la
fenêtre d'essai. `fps=30` dans `cart.txt`, avertissement « too heavy » dans `console run` et `console build`, jeu bloqué arrêté par ses points.

**Limite de `init`.** 2 secondes ne suffisaient pas : la démo des plans calcule 6,5 s de console au chargement, Small Time 0,8 s, les autres moins de 0,7 s. `init` a donc 10 secondes, et
son travail n'est pas dû. Choix de Claude, à confirmer par l'utilisateur. Le compteur part de -(10 - 2) secondes. Une boucle sans appel se compare à ce qui restait au début de sa fonction :
lire le compteur global à chaque tour de boucle coûtait environ 5 % sur Voxel Strike.

**uConsole et PC**, sans fenêtre : empreintes et tours identiques pour la scène trop lourde (600 images), Voxel Strike avec défaite (8000), Small Time et Lantern Keep (5000 chacun).

**uConsole, fenêtre native, plein écran, sans son audible.** Scène trop lourde : 11,86 s pour 711 tours (11,87 s sur PC). Voxel Strike avec défaite : 134,6 s pour 8068 tours. Trois jeux :
0, 2 et 5 images manquées sur 3000. Attention : le compteur d'images montrées compte aussi l'image répétée pendant une attente. Avec `--pictures 30`, montrer prend 1,59 ms en moyenne au lieu de
1,81 : gain petit, consommation toujours à mesurer. Résultats bruts (série v5) dans l'archive locale, hors git. Dossier effacé de l'uConsole.

**Contrôles.** `tools/check.sh` : 473 réussis, 0 échec.

## 2026-12-30 — plan-virtual-speed V5

**Règles comparées avant de coder.** Deux façons d'appliquer Q1 (une image trop lourde dure plus longtemps), simulées sur les points des cinq parties enregistrées :

- **stricte** : chaque image dure sa charge arrondie au tour au-dessus (105 % = 2 tours) ;
- **avec report** : `retard = max(0, retard + charge − 100 %)`, et un tour d'attente à chaque fois que le retard atteint 100 %. Les images légères remboursent.

| Partie | Tours ajoutés, stricte | avec report |
|---|---|---|
| Lantern Keep, victoire (7 120 images) | 9 | 0 |
| Small Time, partie gagnée (17 300) | 30 | 0 |
| Small Time, partie perdue (12 000) | 4 | 0 |
| Voxel Strike, victoire (15 800) | 137 | 14, dont 12 au chargement |
| Voxel Strike, défaite, sol lissé (10 500) | 260 | 68, dont 48 au chargement |

Charge constante, images par seconde : 105 % = 30 (stricte) ou 57 (report) ; 130 % = 30 ou 46 ; 150 % = 30 ou 40 ; 210 % = 20 ou 29.
Le retard ferait partie de l'état de la console (sauvegardes d'état).

## 2026-12-30 — plan-virtual-speed V4

**Les trois jeux allégés, sans changer leurs règles.** Parties enregistrées rejouées avant et après : même son et mêmes images, à quelques points près (4 au plus sur 76 800
dans les images comparées de Small Time ; 7 images différentes sur 26 300 dans Voxel Strike).

| Jeu | Charge moyenne avant | après | Images au-dessus de 100 %, avant | après |
|---|---|---|---|---|
| Small Time, partie gagnée | 131 % | 70 % | 16 669 sur 18 047 | 30 sur 17 300 |
| Small Time, tour de la ville | 128 % | 63 % | 11 234 sur 12 059 | 71 sur 12 000 |
| Voxel Strike, victoire | 80 % | 71 % | 951 sur 15 800 | 125 |
| Voxel Strike, défaite | 78 % | 70 % | 541 sur 10 500 | 213, dont 180 avec le sol lissé (option) |
| Lantern Keep | 34 à 43 % | 33 à 39 % | chargements de niveau | chargements de niveau |

- **Paysage en cubes, 50 à 235 % selon la direction : pas la direction.** Un modèle juste à côté de l'œil, à cheval sur le plan le plus proche, faisait lancer un rayon par point de l'écran.
  Dans `look`, deux lampes étaient pile à gauche et à droite au départ. Boîte coupée au plan le plus proche : 273 → 57 %, images identiques. Les piles de cubes cachées ne calculent plus
  rien d'autre que leur hauteur.
- **Moteur TypeScript** : compilé en `-O2` au lieu de `-Os`, et noms d'options de `sprite` mémorisés. Environ 15 % de points en moins, cartouche de 330 Ko plus grosse (80 Ko une fois compressée).
- **Small Time** : ombres dessinées dans le sol (`make_shade.py`) au lieu d'un second plan plein écran ; `scroll` sans zoom ; arbres, immeubles et parkings proches seulement ; voitures et piétons
  rangés par carrés ; fenêtres groupées en un rectangle ; plan des panneaux caché en jeu.
- **Voxel Strike** : 32 rangées de sol inventées d'un coup toutes les 36 images, maintenant 2 par image ; tri des 4 000 cubes d'un boss à chaque tir remplacé par la recherche des plus proches ;
  faces peintes par additions.
- **uConsole, fenêtre native** (avec `rate_limit_us` = 1500) : Small Time montre 2997 images sur 3000 (2750 avant), Voxel Strike 2997, Lantern Keep 2997. Calcul de Small Time 13,7 → 10,0 ms.
- **Étalon** : cinq scènes re-remplies pour le nouveau moteur ; 100 % valent toujours 10 à 13 ms. Aucun retard jusqu'à 100 %.
- **Reste** : pointes de Voxel Strike à 130 % (explosions : beaucoup de sprites agrandis) et 138 % avec le sol lissé. Piste pour le socle : un sprite agrandi sans être tourné coûte autant qu'un sprite tourné.

## 2026-12-30 — plan-virtual-speed V3

**Limite et coûts réglés sur l'uConsole, fenêtre native, plein écran.** Les 100 % restent à 20 millions de points (accord de l'utilisateur).

- **Table de coûts** : opérations sur flottants 3 → 4, `draw_pixels` ×2, chargement d'image ×3. Points par jeu : Voxel Strike 0,38 ns, Small Time 0,50, Lantern Keep 0,44 (cible 0,5).
  À 5 pour les flottants, Voxel Strike serait compté trop haut (0,35). Laissés trop hauts, car les jeux complets tombent juste : petites boucles TypeScript, petits rectangles, sprites droits.
- **Étalon `demos/benchmark`** : sept pages (48 fonctions du SDK, 13 de la bibliothèque de paysages, 19 réponses vérifiées), puis cinq scènes remplies par `standard.py`.
  Charge pleine, sans fenêtre : uConsole 10,6 ms en moyenne (de 9,2 à 12,1), PC 1,8 ms. Soit 1,6 et 9,2 fois ce que la console autorise.
- **Durée des essais** : 2 s étaient trop courtes, chaque essai héritait de la vitesse du processeur du précédent. Passés à 10 s, mesurés sur les 2 dernières.
- **Cause des retards à 100 %** : processeur resté à 600 MHz (relevé pendant une scène à 27 ms par image). `schedutil/rate_limit_us` = 6442450, défaut du noyau corrigé dans
  Linux 6.12.54 (commit f97aef092e19, trouvé par la session uconsole-nixos). Essai avec 1500, commande lancée par l'utilisateur :

| Charge | Scènes à plus de 20 retards, machine telle quelle | avec 1500 | Retards par scène avant | après |
|---|---|---|---|---|
| vers 75 % | 1 sur 20 | 0 sur 10 | 4,6 | 0 |
| vers 100 % | 3 sur 20 | 0 sur 10 | 5,2 | 0 |
| vers 115 % | 14 sur 20 | 1 sur 10 | 47,9 | 6,9 |
| vers 135 % | 10 sur 20 | 6 sur 10 | 59,8 | 59,3 |

- **Jeux** (images montrées sur 3000) : Voxel Strike 2995, Lantern Keep 2992, Small Time 2597 ; avec 1500 : 2998, 2996, 2750.
- **PC, plein écran par WSL** : aucun retard notable jusqu'à 135 %. À 155 %, des retards sans rapport avec le calcul (moins de 3 ms sans fenêtre).
- **Chromium sur l'uConsole** : en retard dès 9 ms de calcul environ (mesuré avec des essais de 2 s).
- **Essais au-dessus de 16,7 ms sous 100 %** : `read_anywhere_128k` 27 ms et `read_anywhere` (1 Mo) 90 ms, que le compteur ne peut pas voir ; `clear` à 84 % une fois à 17,4 ms, sans doute le même blocage du processeur (12 ms à l'autre passage).
- **Abandonné** : demander une vitesse minimale au noyau (`--speed`, `sched_setattr`), propre à Linux et presque sans effet.
- `live.mjs` ferme maintenant ses navigateurs même quand un essai échoue : cinq Chromium étaient restés ouverts.

Mesures, dans l'archive locale, hors git : `results-standard-window*.json`, `results-after-*.json`, `results-final-*.json`, `results-held-*.json`.

## 2026-12-30 — plan-virtual-speed V2b

**Une image de jeu par image d'écran, dans la page** (`web/pace.js`, même méthode que `p11-window/src/pace.rs`, demande de l'utilisateur). Au-delà de 0,5 % d'écart avec
60 Hz, l'horloge décide comme avant. uConsole, fenêtre ouverte, 3000 images de jeu ; images en retard = plus de 25 ms entre deux images montrées :

| Navigateur, jeu | Montrées avant | après | En retard avant | après |
|---|---|---|---|---|
| Firefox, Voxel Strike | 2762 | 2917 | 189 | 57 |
| Firefox, Lantern Keep | 2870 | 2980 | 88 | 16 |
| Firefox, Small Time | 1180 | 1132 | 640 | 841 |
| Chromium, Voxel Strike | 2680 | 2704 | 275 | 288 |
| Chromium, Lantern Keep | 2781 | 2919 | 164 | 75 |
| Chromium, Small Time | 919 | 1085 | 798 | 956 |

- **Firefox** : cause des images manquées confirmée. Les retards restants suivent presque tous un travail de plus de 16,7 ms (médiane 22 ms avant un retard, 11 ms sinon).
- **Chromium** : les retards commencent dès 12 ms de travail, calcul et envoi de l'image compris (29 % en retard entre 12 et 14 ms, 1 % entre 8 et 10). Il lui faut sans
  doute 4 à 5 ms pour afficher ensuite (déduit). **À prendre en compte en V3** : c'est lui le plus lent, et 100 % = 10 ms sans fenêtre est peut-être trop haut.
- **Small Time**, au-dessus de la limite, saccade un peu plus qu'avant : quand il est en retard, il calcule jusqu'à 4 images de suite avant d'en montrer une. Avant, au
  bout de 250 ms, l'horloge abandonnait le retard. Rattraper garde la vitesse, ne pas rattraper garde la fluidité : règle à choisir en V5, Small Time à alléger en V4.
- Une simulation de plusieurs règles de rattrapage a été essayée et écartée : elle ne reproduit pas les mesures.

Mesures : `results-pace-firefox.json`, `results-pace-chromium.json`. Une seule série par navigateur : les petits écarts ne sont pas significatifs.

## 2026-12-30 — plan-prototypes P8

**Suivi détaillé du 28 et du 29 décembre**, sorti du plan pour l'alléger :

- 2026-12-28 — P8 : commande console, guide pour agents et jeux de départ prêts ; reste l'essai par un agent neuf
- 2026-12-28 — P8 : essai lancé par deux agents neufs, « un jeu à la GTA (le premier) » en TypeScript et un shoot'em up voxel en Rust
- 2026-12-28 — P8 : l'agent neuf en Rust a livré un jeu de tir en voxels complet, vérifié ; 18 blocages relevés
- 2026-12-28 — P8 : Voxel Strike rejoint le dépôt, le site et le README (accord de l'utilisateur), avec le prompt simplifié
- 2026-12-28 — Publié : dépôt public docteurzoidberg/fablecart, site des démos sur GitHub Pages, 5 jeux ouverts en ligne dans Chromium.
- 2026-12-28 — Agent neuf en TypeScript : Small Time livré, trois parties rejouées par la session, 0 avertissement ; avis du joueur attendu.
- 2026-12-28 — Small Time rejoint le dépôt, le site et le README (demande de l'utilisateur) ; partie gagnée ajoutée aux contrôles, 141 essais réussis.
- 2026-12-28 — Correction des blocages des deux agents commencée (accord de l'utilisateur) : objets en voxels, journal, enregistrement, réponse d'échec, guide.
- 2026-12-28 — Blocages communs corrigés : objets en voxels, parties enregistrées, journal, réponse d'échec, guide ; 160 essais réussis.
- 2026-12-29 — P8 : avis de l'utilisateur sur Voxel Strike : « super » ; aucun changement demandé.
- 2026-12-29 — P8 : grands textes écartés pour l'instant ; `text()` reste tel quel dans le socle (décision de l'utilisateur).
- 2026-12-29 — P8 : minuscules, accents et ponctuation ajoutés à la police du socle ; même image en Rust et en TypeScript, 160 essais réussis.
- 2026-12-29 — P8b ajoutée au plan : planches, polices, animations et palettes décrites dans `sprites.txt` (accord de l'utilisateur sur la forme).
- 2026-12-29 — P8c ajoutée au plan : manette de la Super Nintendo, 1 à 4 joueurs (accord de l'utilisateur) ; sauvegardes et fiche du jeu à trancher.
- 2026-12-29 — P8c : sauvegarde du joueur et fiche `cart.txt` décidées (accord de l'utilisateur) ; plus rien à trancher pour P8b et P8c.
- 2026-12-29 — P8b construite : même démo en Rust et TypeScript, mêmes empreintes dans les deux hôtes ; reste l'avis de l'utilisateur
- 2026-12-29 — P8c construite : jeu à deux, sauvegarde et `cart.txt` ; 226 essais réussis ; vraie manette pas encore essayée
- 2026-12-29 — Essai du guide lancé : un agent neuf écrit un jeu de plateforme à deux joueurs avec les nouveaux formats
- 2026-12-29 — Agent neuf : Lantern Keep livré (TypeScript, 6 niveaux, deux joueurs), 4 parties rejouées par la session sans avertissement ; format à juger par l'utilisateur
- 2026-12-29 — Format revu avec l'utilisateur, point par point : dossiers, animations, cartes, images nommées, miniature, code caché ; construction lancée
- 2026-12-29 — P8b et P8c : format revu construit en entier, code caché compris ; Lantern Keep converti, mêmes images et mêmes parties qu'avant ; 247 essais réussis
- 2026-12-29 — Format validé par l'utilisateur ; ajoutés à sa demande : `assets/`, miniature de Lantern Keep, `tests/TESTS.md` et `console test`

## 2026-12-30 — plan-virtual-speed V2b

**Boutons de l'uConsole**, essayés par l'utilisateur en plein écran : A, B, Select, Start et Entrée font ce qu'il faut dans Voxel Strike ; le son paraît bon. Lus sur
`/dev/input/js0` : Select = 8, Start = 9, comme dans `pads.txt`. X et Y non vérifiés : aucun des trois jeux ne s'en sert. L'écran titre de Voxel Strike ne nomme que
les touches du clavier (« RIGHT SHIFT ») : avec une manette, rien ne dit que c'est Select. À voir avec les runtimes natives : donner au jeu le nom des boutons du joueur ?
Dossier effacé de l'uConsole.

## 2026-12-30 — plan-virtual-speed V2b

**Mesures sur l'uConsole**, plein écran 1280x720, son compris, sur secteur, 3000 images de jeu par jeu (`results-aarch64-native-window.json`) :

| Jeu | Calcul moyen (fenêtre native, Chromium, Firefox) | Images montrées (native, Chromium, Firefox) | Trous du son (native) |
|---|---|---|---|
| Voxel Strike | 8,0 ; 9,0 ; 9,4 ms | 2996 ; 2680 ; 2762 | 1 |
| Small Time | 13,6 ; 16,3 ; 17,8 ms | 2834 ; 919 ; 1180 | 3 |
| Lantern Keep | 7,6 ; 7,4 ; 8,8 ms | 2996 ; 2781 ; 2870 | 2 |

Montrer l'image : 1,1 à 1,3 ms, contre 1,3 à 2,1 ms dans les navigateurs. L'utilisateur trouve le jeu nettement plus fluide que dans le navigateur.

**Pourquoi.** L'écran a 59,9 images par seconde et le jeu 60. `pace.rs` mesure le rythme de l'écran et, s'il est à moins de 0,5 % de 60, calcule une image de jeu par
image d'écran ; le son suit. `worker.js` ne regarde que l'horloge : quand les deux rythmes se croisent, un tour n'a pas d'image et le suivant en a deux. C'est l'explication
probable des images manquées sans calcul long (V1b) ; à prouver en appliquant la même méthode à la page.

**Calcul plus long que sans fenêtre** (Lantern Keep : 3,9 ms sans fenêtre, 7,6 ms avec) : sans doute parce que le processeur baisse sa fréquence quand il attend l'écran
(réglage `schedutil`). Pour V3, mesurer aussi la fréquence. Une image à moins de 100 % reste dans les 16,7 ms.

**PC.** La carte son de WSL se bloque après une vingtaine de secondes, même sans notre programme : le son ne s'y juge pas.

## 2026-12-30 — plan-virtual-speed V2

**Fait.** La console compte aussi son propre travail (`core/src/work.rs`, 13 sortes : clear, rect, textes, sprites, plans, voix…), au même endroit pour les deux hôtes. `console run`
rend `load` : moyenne, image la plus lourde, images au-dessus de 100 %, travaux les plus chers. `console play --load` l'affiche sous l'image. Avertissement quand plus de
1 % des images dépassent (et plus de 2 images) : un chargement seul n'avertit pas. `games/check.mjs`, ajouté à `tools/check.sh`, compare les trois jeux dans le
navigateur et sans fenêtre : mêmes images, mêmes points, même charge.

**Unité.** 1 point vaut environ 0,5 ns sur l'uConsole, et non 1 ns comme prévu : une addition y prend moins d'une demi-nanoseconde et les coûts restent entiers.
Table ajustée sur les 42 essais et les trois jeux, en prenant l'hôte le plus lent, à partir du nombre d'instructions de chaque sorte (version jetable du compteur).

**100 %** = 20 millions de points, soit 10 ms sans fenêtre, au lieu de 12,5 ms (Q4) : fenêtre ouverte, le calcul prend 2 à 3 ms de plus. Provisoire jusqu'à V3.

| Jeu (3000 images) | Charge moyenne | Image la plus lourde | Images > 100 % | Temps réel / compte (natif, Chromium, Firefox) |
|---|---|---|---|---|
| Voxel Strike | 68 % | 659 % (chargement) | 84 | 0,84 ; 1,02 ; 0,95 |
| Small Time | 131 % | 330 % | 2637 | 1,01 ; 1,01 ; 1,24 |
| Lantern Keep | 44 % | 174 % | 5 | 0,87 ; 1,02 ; 1,32 |

**Écarts connus, pour V3.** Mémoire lue dans le désordre : 8 fois plus lente que comptée, 25 fois dans Firefox. Flottants en chaîne : 1,7 fois. Une petite boucle TypeScript
semble comptée trop haut (10 000 tours : 64 %) : ajouter cet essai au benchmark, son temps sur l'uConsole est seulement estimé depuis le PC. Une première table donnait 64 points au
saut par une table : juste sur les trois jeux, mais la petite boucle montait à 118 % ; ramené à 16. `draw_pixels` et `load_image` sont 2 à 3 fois plus lents
en natif que dans les navigateurs : sans doute la copie des blocs dans l'hôte natif, à regarder avec la runtime native.

**Trouvé en route, pour V4.** La bibliothèque `voxel` en cubes passe de 50 à 235 % selon la direction du regard (jeu d'essai `p8-agent/look`, regard droit dans un axe au départ) ;
le temps sur le PC suit (environ 0,8 et 3 ms). Cause pas encore cherchée.

## 2026-12-30 — plan-virtual-speed V1b

**Outil.** `prototypes/p10-speed` : 42 petits essais et les trois jeux rejoués (3000 images), sans fenêtre, dans un navigateur sans fenêtre, puis fenêtre ouverte à vitesse
normale (demande de l'utilisateur : une fenêtre cachée ne montre aucune image). Résultats bruts dans l'archive locale, hors git.

**uConsole, calcul moyen par image, avec le compteur.** Entre parenthèses, les images montrées sur 3000, fenêtre ouverte et son actif (muet).

| Jeu | Sans navigateur | Chromium caché | Firefox caché | Chromium ouvert | Firefox ouvert |
|---|---|---|---|---|---|
| Voxel Strike | 6,0 ms | 6,9 ms | 6,5 ms | 9,0 ms (2680) | 9,4 ms (2762) |
| Small Time | 13,2 ms | 13,2 ms | 16,2 ms | 16,3 ms (919) | 17,8 ms (1180) |
| Lantern Keep | 3,9 ms | 4,5 ms | 5,8 ms | 7,4 ms (2781) | 8,8 ms (2870) |

- S'y ajoutent 1,3 à 2,1 ms pour donner l'image au navigateur. Coût du compteur : +3 à +10 % sans navigateur, +1 à +5 % dans Chromium, +2 à +3 % dans Firefox.
- PC : 1,3 / 2,7 / 1,0 ms sans navigateur ; 1,7 / 3,8 / 1,2 ms dans Chromium (un seul passage, autre compilation en cours).
- Mêmes points, image par image, dans les trois hôtes sur les trois jeux.
- Écart entre points et temps : flottants environ 3 fois trop peu comptés, lecture au hasard en mémoire 5 à 13 fois ; 2 à 4 ms de dessin et de son pas encore comptés (V2).

**Images manquées sans calcul trop long.** Voxel Strike dans Chromium : 320 images non montrées, mais 14 calculs seulement au-dessus de 16,7 ms. La plupart ne viennent donc pas du
calcul. Piste, non vérifiée : le rythme de `worker.js` suit l'horloge et non l'écran (59,90 Hz sur l'uConsole).

**Sprites hors de l'écran.** Coupés avant le dessin : 0,75 µs avant, 0,16 µs après ; sprite tourné 16x16 : 10,2 puis 6,6 µs ; tourné 64x64 : 125 puis 74 µs. Images identiques.
Dans ce dernier passage, Small Time et Lantern Keep ne comptent pas : l'écran s'est éteint et le processeur est descendu à 600 MHz.

**Page figée dans Firefox.** Vu par l'utilisateur pendant l'essai. Le fil principal de la page attendait `AudioContext.outputLatency`, lu chaque seconde par `speaker.js` pour un texte
sous le jeu (pile lue avec gdb). 2 blocages sur 12 ouvertures avant, 0 sur 12 après. Première explication, fausse : les téléchargements d'un profil neuf ; ils ralentissaient la
mesure, d'où un profil gardé et calme dans `speed.py`. Site corrigé le 2026-12-30 (version `24f959ab28ce`) : ce seul fichier changé, à partir du site déjà en ligne.

**Ménage.** Dossier d'essai, rapports de plantage laissés par Chromium dans `~/.config/chromium` (malgré le profil à part) et dossier vide `glib-2.0` effacés ; veille rétablie.

## 2026-12-29 — plan-prototypes P8f

**Construit.** Clé `debug` de `cart.txt`. Le cœur refuse les messages du jeu (`log`, et `console.log` en TypeScript) et le dit une seule fois. Avec `debug=yes`, ils vont dans la
console du navigateur d'un joueur, et sur la page avec `console play`. Les avertissements de la console suivent le même chemin dans la page, mais restent toujours dans
`console run`. `watch()` ne change pas : il n'écrit rien chez le joueur. Une cartouche sans `cart.txt` (essais du socle) garde ses messages.

**Voxel Strike.** Il écrivait les boutons de sa démo pour refaire l'essai de la victoire : maintenant derrière `RECORD_DEMO`, à `false`.

## 2026-12-29 — plan-prototypes P1 à P7

**Lignes du Suivi, P1 à P7, remplacées dans le plan par une seule.**

- 2026-12-28 — P1 faite : dépôt git local, licence MIT, cartouche Rust vide compilée et chargée
- 2026-12-28 — son absent de la spécification, signalé par l'utilisateur ; spécifié dans l'étude (D12), critères de P7 précisés
- 2026-12-28 — P2 faite : 600 images identiques en natif, Chromium et Firefox ; jeu bloqué arrêté dans les deux hôtes
- 2026-12-28 — P3 presque faite : TypeScript identique partout, erreurs à la bonne ligne ; reste la mesure sur téléphone
- 2026-12-28 — P3 close : mesure sur téléphone reportée en P10 à la demande de l'utilisateur
- 2026-12-28 — P4 faite : retour en arrière exact en 1 à 6 ms, états échangeables entre natif et navigateur
- 2026-12-28 — P5 faite : modèle des plans validé par l'utilisateur, 0,5 à 1,4 ms par image sur PC
- 2026-12-28 — P6 faite : même librairie voxel de 28 Ko pour Rust et TypeScript, images identiques, 1,2 à 3,1 ms par image
- 2026-12-28 — P7 construite : même son partout, 0,2 ms par image, 34 ms d'attente ; reste l'écoute par l'utilisateur
- 2026-12-28 — P7 validée à l'écoute par l'utilisateur sous Firefox : rendu et retard bons, aucune coupure ; Chrome mesuré seulement sans écran

## 2026-12-29 — plan-prototypes P8e

**Panne en ligne, 2026-12-29.** Tous les jeux restaient sur « loading » dans le Firefox de l'utilisateur. Cause : une extension y bloque tout fichier nommé
`fullscreen.js`, et la page ne démarre pas s'il manque un script. Un navigateur neuf ne montrait rien. Première explication donnée, à tort : le cache.

**Corrigé.** Fichier renommé `whole-screen.js` ; message clair si un script est refusé. Second défaut trouvé en cherchant : pendant dix minutes, un navigateur pouvait
mélanger anciens et nouveaux scripts. Chaque version du site a maintenant son dossier, et une vieille page se recharge une fois d'elle-même.

## 2026-12-29 — plan-prototypes P8d

**Liste des démos, telle que choisie.**

- Démos techniques choisies par l'utilisateur (2026-12-29), une par capacité, dans `demos/` : son (la salle actuelle, avec les voix qui bougent), voxels (le
  vol, avec ou sans textures), 2D simple (le tir, avec explosions et sons), couleurs (le village : jour, nuit, eau et feu par la palette seule), plans (à
  refaire, sans voiture : un dirigeable, de côté, puis d'en haut avec rotation et zoom, puis en perspective), nuée (512 sprites tournés et agrandis, avec le
  temps de calcul). Objets en cubes et duel restent des essais ; labyrinthe 3D plus tard.

## 2026-12-29 — plan-prototypes P8e

**Construit.** `core/src/mouse.rs` : place, mouvement, capture et curseur ; quatre fonctions (`mouse`, `capture_mouse`, `cursor`, `show_cursor`), 66 en tout. Clics :
boutons 12 et 13 du joueur 1. États passés à `FCS3`. Page : `web/mouse.js`, `web/whole-screen.js`. Entrées programmées : `mouse`, `move`, `uncaptured`.
Guide des agents : partie « The mouse ».

**Choix faits en construisant.** Position -1 tant que la souris n'a pas bougé. La flèche prend la couleur la plus claire et la plus sombre de la palette. Le clic
qui donne la souris à un jeu n'est pas transmis au jeu. Un clic plus court qu'une image est vu quand même (vaut aussi pour le clavier). Une règle comme
`9-5 a`, avant muette, est refusée.

**Vérifié.** 348 essais. `look/` et Sound Room à la souris : mêmes images et mêmes états dans les deux hôtes. Vraie page dans un navigateur sans écran : capture, perte,
retour, puis partie enregistrée rejouée. Les mouvements pendant la capture y sont simulés : sans écran, Chromium en invente.

**Pas essayé.** Vraie souris, plein écran, retard du curseur, Firefox et Safari, trackball de la uConsole.

## 2026-12-29 — plan-prototypes P8d

**Les six démos, la bannière et le README (validés par l'utilisateur le 2026-12-29).**

- `demos/`, un dossier par démo, même structure qu'un jeu (`demos/build.sh --test`) : `voxel-flight` (textures, cubes, lisse),
  `airship` (défilement, rotation et zoom, sol en perspective), `living-colors` (une image peinte une fois, 221 couleurs qui
  vivent), `swarm` (512 sprites, quatre formes), `rock-shooter` (le code le plus simple), `sound-room` (les notes défilent).
- Dessins faits par un script Python par démo (`make_art.py`, `make_blocks.py`, `make_score.py`).
- `demos/check.mjs` : chaque démo donne les mêmes images et les mêmes sauvegardes dans le navigateur et sans fenêtre (600 images).
- Temps de calcul moyen sur ce poste : de 0,25 ms (`rock-shooter`) à 4 ms (`swarm`, maximum 8,6 ms), pour 16,7 ms par image.
- Limites rencontrées : un jeu n'a pas d'horloge, donc `swarm` ne peut pas afficher son temps de calcul (il est dans le rapport de
  `console run`) ; un jeu ne peut pas lire les notes de ses musiques, `sound-room` en a une copie faite par `make_score.py` ;
  1024 images en tout, donc `airship` charge et décharge ses planches entre deux vues.
- Bannière : une première version (fond de Voxel Strike, trois cartouches) n'a pas plu à l'utilisateur ; l'étagère est choisie parmi
  six propositions. Écartées : veillée au coin du feu, lettres-fenêtres, phrase qui devient un jeu, dirigeable, livre ouvert. Site : les trois jeux et les
  six démos ; les anciennes démos restent comme essais dans `prototypes/`.

## 2026-12-29 — P8d : essai des textures sur les cubes du sol

Une texture par couleur du sol : une image pour le dessus, une pour les côtés, deux
fois plus haute si les cubes du dessous sont différents. Dessinée avec les couleurs vues d'en haut (les 3 plus claires d'une matière) ; les côtés
s'assombrissent seuls. Pas d'arêtes sur les cubes texturés. Images sans texture inchangées (démo de vol et objets, 600 images chacune).

Médiane de 12 parties de 600 images, sans fenêtre, sur PC. « Clignote » : part des pixels de l'écran qui changent pour une seule image.

| Variante | Vol haut | Vol bas | Clignote, haut | Clignote, bas |
|---|---|---|---|---|
| sans texture | 1,11 ms | 1,30 ms | 5,9 % | 8,6 % |
| couleur unie au loin | 1,05 ms | 1,13 ms | 5,5 % | 11,6 % |
| texture entière partout | 1,08 ms | 1,14 ms | 5,5 % | 11,4 % |
| de moins en moins de pixels au loin | 1,14 ms | 1,21 ms | 5,0 % | 11,4 % |

La couleur unie au loin se voit : les talus de terre redeviennent verts d'un coup. La dernière variante n'a pas de rupture. 

**Construit pour de bon** (accord de l'utilisateur, à condition que rien ne change sans texture). `texture grass top=blocks.grass side=blocks.turf` dans
`sprites.txt`, 62e fonction du contrat (`texture`), 15 textures au plus, sol seulement. La librairie relit les textures à chaque image : rien à garder dans un
état. Sans texture, un code à part s'exécute, le même qu'avant.

| Sans texture, médiane de 20 parties | Avant l'essai | Version finale |
|---|---|---|
| vol haut | 1,126 ms | 1,109 ms |
| vol bas | 1,315 ms | 1,298 ms |

Images sans texture : 2 400 sur 2 400 identiques (vol, objets), Voxel Strike 26 300 sur 26 300, Small Time 17 300 sur 17 300, sons compris. Avec textures : 1,27 ms en
vol haut, 1,32 ms en vol bas. `tools/check.sh` : 269 réussis. Démo : `p6-voxel/textures`.

## 2026-12-29 — P8d : corrections, ajouts, modèles en cubes, jeux dans `games/`

**Correction abandonnée : le décalage d'un pixel n'était pas un défaut.** Point 1 de la liste de Small Time, classé à tort « confirmé ». Essai fait : positions en
nombres à virgule et centre arrondi vers le bas. Résultat : aucune image identique dans Voxel Strike (0 sur 26 300), 398 sur 17 300 dans Small Time. La règle déjà
en place met le pixel du milieu exactement au point demandé, et des images paires et impaires posées au même point bougent ensemble. Règle remise, expliquée
dans les SDK et le guide. La table de l'agent dans Small Time imitait seulement l'arrondi de son ancien code.

**Corrections faites.** `cart publish` remplace `cart hide`, pour les deux langages et pour `source=open` : commentaires retirés de tous les textes, `cart.txt`
compris ; `sprites.txt`, dessins, cartes, modèles et PNG convertis compressés (deflate, bibliothèque `miniz_oxide`) ; couverture
réécrite en couleurs indexées. `console test` range chaque test dans `out/tests/NN-titre/`. Message clair quand rien n'est chargé. Guide complété.

| Jeu | Publié avant | Publié après |
|---|---|---|
| Lantern Keep | 835 993 octets | 799 437 octets |
| Small Time | 971 457 octets | 883 664 octets |
| Voxel Strike | 222 508 octets | 182 278 octets |

**Six ajouts faits**, avec la syntaxe validée : plusieurs tailles par fichier, couleurs nommées, `tint=` et `mix_palettes`, taille d'une image par son nom, noms dans
`tiles`, texte agrandi et recoloré (`text_full` remplace `text_font`). Aussi `80=shades(e83c3c)`, demandé par le format des modèles.

**Modèles en cubes faits** : `materials` et `model` dans `sprites.txt`, `view=front depth=N`, avertissement quand deux matières se chevauchent. Quatre
fonctions du contrat : `model`, `materials`, `model_size`, `read_model` (61 en tout). `drawModel("drone", x, y, z, { size, angle, pitch, roll, flash, materials })`.
Limites : 128 cubes par côté, 65 536 en tout. Une librairie peut livrer un `NOM.js` : fonctions à noms et options par-dessus celles à nombres.
`material` de la librairie voxel disparaît : un cube porte la première des 8 couleurs de sa matière. `drawModelImage` reste pour ce qu'un jeu calcule ou casse.

**Voxel Strike** utilise ce format pour ses 12 modèles dessinés. Ses 6 nuances par matière sont rangées dans 8 entrées, donc interface, eau et étoiles ont changé
de numéros de couleur, pas de couleurs. Il garde son propre peintre (raison dans l'entrée suivante) et ses boss, qui sont des formules.

**Jeux dans `games/`** : `lantern-keep`, `small-time`, `voxel-strike`, avec `games/build.sh --test`. Lantern Keep ajouté au site construit sur ce poste.

**Vérifié.** Images et sons identiques aux originaux : Voxel Strike 26 300, Small Time 17 300 ; Lantern Keep 21 300 images identiques avant et après les changements
du socle. `tools/check.sh` : 261 réussis, 0 échec. Les exemples du guide se construisent tels quels (un conflit de nom trouvé et corrigé ainsi). Plans de
tuiles mesurés sans fenêtre : 4 plans plein écran 1,3 ms par image, 2 ms tous tournés, coût de base du jeu vide compris. Non essayé : navigateur de l'utilisateur, manette, oreille.

**Choix faits seul, à confirmer :** 8 nuances fixes par matière ; nom de couleur sur la même entrée dans toutes les palettes ; zoom du texte entier de 1 à 16 ;
sons laissés lisibles dans le fichier publié ; dessins compressés, donc cachés au premier regard mais pas secrets.

**Remarques des agents laissées de côté :** `icon` avec une liste de couleurs, animation liée à la distance, lecture d'une couleur de la palette, lettre d'une case, nombre
d'images d'une planche.

## 2026-12-29 — P8d : Small Time réécrit pour les formats actuels

Par un agent, dans `console-trials/small-time` ; vérifié ensuite par la session principale : 17 300 images et les sons de la partie enregistrée identiques à
l'original, `console test` 3 tests passés, 2 laissés à une personne. L'agent a comparé 60 000 images de plus sur 7 autres parties, toutes identiques. TypeScript de
4 059 à 3 307 lignes. Fichier publié de 885 690 à 971 457 octets, avec `source=open`. Temps par image selon l'agent, remesuré sur machine chargée : 1,86 puis
2,21 ms en moyenne, pire image de 7,6 puis 5,0 ms. Non essayé : navigateur, manette, son à l'oreille.

Manques et gênes, à trier avec l'utilisateur avec ceux de Voxel Strike. (V) : rencontré aussi par l'agent de Voxel Strike. (✓) : confirmé dans le code.

1. `origin` : x et y sont arrondis vers le bas avant de retirer le centre, donc une image de taille impaire peut être décalée d'un pixel (✗ : après essai, ce n'est pas un défaut, voir l'entrée du dessus) ;
2. `text` avec une police n'a ni zoom ni liste de couleurs ;
3. une marque de carte ne donne qu'une case, pas une position au pixel, et impose le fond de sa case ;
4. une seule taille d'image par fichier : 32 fichiers de dessins (V) ;
5. `tiles` refuse les noms d'images : numéros écrits à la main ;
6. pas de palette calculée d'après une autre, comme une nuit (V : fondu entre deux palettes) ;
7. syntaxes utiles non documentées, dont `colors red 17=8 18=9` (V) ;
8. taille d'une image et lettre d'une case illisibles depuis le jeu (V pour la taille) ;
9. dessins en texte limités à la couleur 35 (V) ; `planeColors` aide, mais le guide n'en parle pas ;
10. tableau des vitesses du guide sans les plans de tuiles ;
11. `console test` écrase les images d'un test par celles du suivant (✓) ;
12. pas de noms de couleurs dans le code (V) ; `icon` sans liste de couleurs ; animation liée au temps seulement ; `./console new` crée le dossier à côté du
    lanceur ; message trompeur quand un nom d'image est faux.

Confirmé aussi pour les deux jeux : le fichier publié contient les dessins et les descriptions en clair, commentaires compris, `cart.txt` aussi ; la couverture
est réécrite en RVBA, donc plus lourde que l'originale.

## 2026-12-29 — P8d : Voxel Strike réécrit pour les formats actuels

Par un agent, dans `console-trials/voxel-strike` ; vérifié ensuite par la session principale : 26 300 images et les sons des deux parties enregistrées
identiques à l'original, `console test` 3 tests passés, 1 laissé à une personne. Fichier publié de 174 442 à 222 508 octets (couverture, icône, dessins en
texte). Rust de 2 555 à 2 385 lignes. Vitesse sans différence visible (mesures de l'agent, machine chargée). Non essayé : navigateur, manette, son à l'oreille.

Resté dans le code, avec sa raison : boss et mine (formules), ciel (mélange de deux palettes), sol, lueur de la lave, peintre de modèles (`drawModel` de la
librairie voxel donne un dessin différent : perspective, lumière, pas d'arêtes).

Manques et gênes relevés par l'agent, à trier avec l'utilisateur :

1. pas de format de modèle voxel : `drawModel` veut toutes les couches dans une image de 256 lignes au plus ;
2. pas de fondu entre deux palettes, ni de lecture d'une couleur ;
3. couleurs sans nom, donc numéros recopiés entre `sprites.txt` et le code ;
4. syntaxes utiles non documentées : `palette game 64=… …` (suite), `colors x 1=64 2=67` ;
5. numéros de palette non donnés et choix des couleurs d'un PNG : règles non documentées, conflit possible avec `set_color` ;
6. dessins et descriptions publiés en texte brut, commentaires compris ; PNG de couverture deux fois plus gros une fois publié ;
7. `read_image` peu commode en Rust ; nombre d'images d'une feuille inaccessible au code ;
8. une seule taille d'image par feuille ; feuille texte limitée aux 35 premières couleurs ;
9. guide : taille de l'icône absente, mauvais chemin vers `voxel.d.ts` dans `sdk/voxel.rs` ;
10. une commande pour comparer deux versions d'un jeu serait utile (`compare.sh`).

## 2026-12-29 — plan-prototypes P8b

**Format revu, construit.** Dossiers `game/{src,sheets,maps}`, `out/reports/`, `dist/TITRE.wasm` ; `anim` et `image` nommés `PLANCHE.NOM`, `tiles`
partagé par les cartes, `mapCells` / `map_cells` (55e fonction du contrat) ; `cover=`, `icon=` en PNG, `source=`.

**Code caché.** `console build` compile chaque script en bytecode par `compiler.wasm`, le même QuickJS que le moteur, exécuté par `cart hide` avec
`wasmi` : rien ne dépend du PC. Le bytecode n'est lisible que par le moteur construit avec lui, d'où les deux fichiers toujours faits ensemble. Un jeu
caché donne les mêmes empreintes que le jeu d'essai (démo dans les deux hôtes ; Lantern Keep sur 5000 images en natif).

**Lantern Keep converti.** Sauvegardes identiques sur trois parties ; partie à deux : mêmes valeurs suivies, mêmes sons, mêmes 9 images. `world.ts`
passe de 138 à 97 lignes, les 9 fausses tuiles « marques » disparaissent. `sprites.txt` passe de 93 à 117 lignes, plus courtes. Reste une table des
images du château dans `light.ts`, pour trouver les quarts de tuiles.

**Choix faits, à confirmer par l'utilisateur.** Small Time est en `source=open` (son code est déjà public) ; PNG d'icône de 256×256 au plus ; nom du
fichier de `dist/` tiré du titre ; `build` signale l'absence de miniature.

**Pas essayé.** Lantern Keep dans un navigateur, une vraie manette, le son à l'oreille.

## 2026-12-29 — plan-prototypes P8b

**Essai du format par un agent neuf.** Lantern Keep, hors du dépôt : 20 fichiers `.ts`, un `sprites.txt` de 93 lignes, 11 dessins,
7 cartes. Quatre parties enregistrées rejouées par la session, sans avertissement. Ni le son, ni le navigateur, ni une manette n'ont été essayés.

**Ce qui a coincé, vérifié dans les fichiers.** 1. Légende des cartes répétée 7 fois, 21 entrées par ligne. 2. Placer lanternes et fantômes
depuis la carte : 9 images « marques » et une table inverse de `getTile`, car le jeu ne voit que des numéros d'images. 3. Longues palettes
enchaînées par `from=` : l'agent n'a pas vu que des lignes de même nom se suivent (absent du guide). 4. Animations d'une image pour nommer
une case.

**Signalé par l'agent.** Limite de 2 s d'`update` absente du guide ; enregistrement du robot à convertir à la main ; pas de fonction pour savoir
si une seconde manette est branchée ; `image()` hors de la planche arrête le jeu alors que la doc parle de -1 ; un essai sans `--shots` efface
les images du précédent ; sous-dossiers et commentaires des entrées non documentés.

## 2026-12-29 — plan-prototypes P8b

**Résultat.** Planches, animations, polices, palettes, listes de couleurs et cartes décrites dans `*sprites.txt`, lues par le socle seul : le
constructeur et la commande `console` appellent le même lecteur, donc un seul message par faute. Démo : `prototypes/p8-agent/pictures`,
en Rust et en TypeScript à partir des mêmes fichiers, mêmes empreintes sur 600 images dans les deux hôtes et après retour en arrière.

**Vérifié.** Fichier et ligne donnés pour une planche absente, un nom en double, une taille fausse ; PNG oublié signalé. Limite de 4 Mo
appliquée ; les jeux actuels passent dessous.

**Choix faits, à confirmer par l'utilisateur.** Les planches prennent les derniers numéros d'images, `loadImage` garde les premiers.
`usePalette` remplace les 256 couleurs. Couleur -1 pour une police qui garde ses propres couleurs. Une couleur `colors` incomplète laisse le
reste inchangé. Les jeux de départ de `console new` utilisent maintenant `sprites.txt`.

## 2026-12-29 — plan-prototypes P8c

**Résultat.** Boutons X, Y, L et R, 1 à 4 joueurs, sauvegarde de 64 Ko, fiche `cart.txt`. Démo : `prototypes/p8-agent/duel`.

**Vérifié.** Mêmes empreintes dans les deux hôtes et après retour en arrière. Vraie partie dans la page, joueur 1 au clavier et joueur 2 sur une
manette **simulée** par le navigateur : la partie enregistrée se rejoue, avec sa sauvegarde. Sauvegarde relue après fermeture de la page
et par une autre version du jeu. Un jeu sans `id` en reçoit un. **Pas vérifié :** une manette réelle.

**Choix faits, à confirmer par l'utilisateur.** Touches S, D, E et R pour X, Y, L et R. `cart.txt` à la racine du projet. `icon=PLANCHE:NUMÉRO`.
Moins de manettes que de joueurs : clavier pour le joueur 1, manettes pour les suivants. La sauvegarde fait partie des états.

**Compatibilité.** `small-time` ne se compilait plus : il donnait un état à chaque bouton du type `Button`, qui a grandi. Une ligne corrigée.
Le critère « les jeux actuels se compilent sans changement » n'est donc pas tenu pour ce jeu ; les autres n'ont pas changé.

## 2026-12-28 — plan-prototypes P8

Correction des blocages signalés par les deux agents, avec l'accord de l'utilisateur. 160 essais réussis.

- **Objets en voxels** (librairie `voxel`) : `material`, `drawModel`, `drawCube`, `look` (caméra sans paysage). Un objet est une image
  découpée en couches. Un rayon par pixel avance de cube en cube ; la profondeur de chaque pixel du paysage est gardée, donc une
  colline cache la moitié d'un objet. 30 objets de 30 pixels : 2,2 ms ; un objet plein écran : 1,6 ms ; paysage : 1,0 à 1,3 ms.
  Librairie : 41 Ko. `project` est juste jusqu'à 400 cases (avant : 128). `load` déclaré en Rust.
- **Parties du joueur** : `console play` enregistre les boutons dans `out/played/N.inputs`, jusqu'à l'image du plantage. Bug provoqué dans
  Chromium, rejoué sans fenêtre à la même image 316. Seule la page servie peut écrire.
- **Rapport** : mêmes clés quand la compilation échoue ; journal coupé à 200 messages avec un avertissement, complet dans
  `out/log.txt` ; plus grand nombre de sprites ; `out/sound.wav` seulement avec `--wav`.
- **Commande** : `--help` partout, plus d'erreur avec `| head`.
- **Guide** : ordre des sprites, taille des cartes, carte vers écran avec zoom, coûts mesurés, rejouer une partie, robot pour prouver
  une victoire.

Piège : `format!` réserve de la mémoire, ce qui arrête une librairie. Les navigateurs d'essai sont lancés avec `--mute-audio` : même
sans fenêtre, Chromium jouait sur les haut-parleurs de l'utilisateur.

Restent, non corrigés : plus grande taille de texte, images placées par leur centre, réglage passé à un essai (`--set`),
transparence, sauvegardes du joueur, filtre des valeurs suivies, relief qui cache un sprite. Le guide corrigé n'a pas encore été essayé
par un agent neuf.

## 2026-12-28 — plan-prototypes P8

Essai de l'agent neuf en TypeScript : `city`, titre **Small Time**, ville vue de dessus, 8 missions, 4 vies, police, 8 modèles de
voitures, jour puis nuit. Vérifié par la session principale : trois parties enregistrées rejouées sans erreur ni avertissement
(gagnée à l'image 16105 puis recommencée ; perdue à 9653 et à 12408, puis recommencées) ; 2,2 ms par image en moyenne, 7,1 ms au
pire ; écran titre, début et première mission vus dans Chromium. Pas encore joué par une personne : difficulté, conduite et
musique non jugées.

Blocages relevés par l'agent (son rapport, non vérifiés un par un) ; **en gras, ceux déjà signalés par l'agent Rust** :
- commande : **journal coupé à 200 lignes sans le dire** ; **pas de moyen d'enregistrer une partie jouée** (il a écrit un robot, puis
  un convertisseur) ; pas de réglage passé à un essai (`--set`) ; `out/sound.wav` écrit à chaque essai (83 Mo pour un long) ;
  rapport trop long, pas de filtre des valeurs suivies ; **JSON différent quand la compilation échoue** ; `run --help` refusé ;
  la durée d'un essai annoncée n'est vraie que pour les courts ;
- documents : **ordre des images de même priorité** ; formule carte → écran avec zoom ; taille maximale d'une carte de tuiles ;
  **repères de coût par image** ;
- fonctions : une seule taille de texte (chaque agent refait une police pour ses titres) ; images placées par le coin mais tournées
  autour du centre ; pas de transparence ; pas de sauvegarde du joueur.

## 2026-12-28 — plan-prototypes P8

Arrêt brutal de WSL à 20 h 10 pendant l'essai de `city` : erreur matérielle du processeur (Machine Check Exception, processeur
logique 3), pas un programme du projet. Dépôt intact ; l'agent a été coupé et reprend ses fichiers. Avant le commit, sur place :
`tools/check.sh`, 140 essais réussis ; site de 5 jeux, 4 Mo, sans chemin personnel.

## 2026-12-28 — plan-prototypes P8

Essai de l'agent neuf en Rust : `voxel-shooter`, un jeu de tir en voxels vu de derrière l'avion, où les ennemis
explosent en cubes.

**Résultat.** Un jeu complet, « Voxel Strike » : 3 niveaux, 3 boss, explosions en cubes, écran de titre, victoire et défaite.
Environ 2 600 lignes, 17 minutes de travail, 24 exécutions, une seule compilation refusée. Partie gagnante rejouée par la session
principale : 15 800 images, aucun avertissement, 1,3 ms par image en moyenne, 8,4 ms au pire ; jeu vu dans Chromium. La victoire
vient d'un pilote automatique, pas d'un humain.

**Blocages relevés par l'agent**, non encore vérifiés un par un :

- Librairie `voxel` : `load` absent des déclarations Rust ; `project` faux au-delà de 128 cases environ ; perspective non décrite ;
  rien pour dessiner un objet en voxels ou un cube (300 lignes écrites par l'agent, le plus gros coût) ; un sprite ne peut pas être
  caché en partie par le relief.
- Console : ordre des sprites non dit dans le guide ; pas de budget de temps indiqué ; nombre de sprites absent du rapport ; une seule
  police, trop petite sur un paysage.
- Commande : journal coupé à 200 lignes sans le dire ; aucun moyen d'enregistrer une vraie partie en entrées programmées ; réponse
  d'une compilation refusée de forme différente ; erreur « Broken pipe » avec `| head` ; rapport long ; planche trop petite pour
  juger les détails.

## 2026-12-28 — plan-prototypes P8

Documents publics en deux langues, à la demande de l'utilisateur : README refait (bannière et extraits de parties par
`tools/build_images.py`, exemple de jeu et rapport réels), fiches et `prototypes/README.md` en anglais avec un jumeau `.fr.md`.
`CLAUDE.md` et les skills sont passés en anglais. `tools/check_spec.py` contrôle les deux langues : fonctions, constantes et
options dans chacune, et même structure (titres, lignes de tableau, marques d'état, blocs de code). Essayé avec quatre
fautes volontaires, toutes trouvées. Il ne voit pas une traduction fausse.

## 2026-12-28 — plan-prototypes P8

Préparation de la publication, demandée par l'utilisateur pendant l'essai des agents.

**Problème trouvé.** Le lecteur web, la librairie `voxel` et les jeux qui l'embarquent contenaient des chemins de l'ordinateur,
donc le nom de l'utilisateur : le compilateur Rust les écrit dans les messages d'erreur. L'option `trim-paths` de cargo n'est pas
encore stable (1.100.1).

**Correction.** `--remap-path-prefix`, dans `prototypes/wasm-env.sh` pour les prototypes et dans la commande `console` pour les
jeux des joueurs. Un essai par langage et `tools/build_site.py` contrôlent les fichiers compilés.

**Site.** Page statique de 4 démos, 3,8 Mo. Un lien ne peut pas faire charger un jeu d'un autre site. Vol en voxels vu dans
Chromium depuis un sous-dossier, comme sur GitHub Pages.

**Contrôles**, sur une copie du dépôt pour ne pas gêner les agents : 139 essais réussis.

## 2026-12-28 — plan-prototypes P8

Première partie : les outils et la documentation. **L'essai par un agent neuf reste à faire.**

**Construit.** Commande `console` (`new`, `build`, `run`, `play`) dans `prototypes/p8-agent/tool`, à réponses JSON ; guide
`AGENTS.md` et jeu de départ pour TypeScript et pour Rust. `console run` assemble, joue 600 images et rend son rapport en
moins d'une seconde : 0,9 s en TypeScript, 0,7 s en Rust, cartouche déjà compilée une fois.

**Ajouté à la console.** `watch(nom, nombre)` pour suivre les variables du jeu ; avertissements écrits une fois pour les
fautes sans effet visible (image jamais chargée, dessin sur un plan qui n'est pas une image, caractère absent) ; captures
multiples et planche. Kit Rust documenté, avec un trait `Game`, une macro `game!` et `sprite_with`.

**Contrôles.** `tools/check.sh` : 137 essais réussis, dont 29 pour la commande. Les deux jeux de départ donnent le même
rapport. Page du joueur vue dans Chromium, touches comprises.

**Écart à l'étude (D10).** Pas de condition d'arrêt, de différence entre deux images ni de compte des sprites : à ajouter si
l'agent en a besoin. La couche MCP viendra après l'essai.

## 2026-12-28 — plan-prototypes P7

Son construit dans le cœur (`sound.rs`, `sound_text.rs`), porté dans les deux hôtes et les deux kits ; salle d'essai dans
`prototypes/p7-sound`, musique et bruitages dans les deux jeux de tir. **L'écoute par l'utilisateur reste à faire.**

**Résultat.** Mêmes images et même son sur 600 images en natif, Chromium et Firefox 162 : l'empreinte d'une image comprend
désormais le son. Retour en arrière exact, états échangés entre hôtes. `tools/check.sh` : 108 essais réussis.

**Mesures.** Salle d'essai, jeu compris : 0,2 ms par image en natif, dans Chromium et dans Firefox. État : 761 Ko.
Écoute en direct de 8 s dans Chromium sans écran : 34 ms d'attente dans la console, aucune coupure. Le retard ajouté par le
navigateur et la carte son n'est pas mesuré ici ; la page l'affiche.

**Choix faits.** Un fichier `sounds.txt` par jeu pour les sons et les chansons. 9 fonctions, dont `last_error` qui donne la
raison d'un échec. Musique de priorité 3, bruitages 5. File d'attente de 2 images, allongée si le jeu prend du retard,
vitesse corrigée de 0,5 % au plus. `cart build` embarque les `.txt` et `.wav`.

**Défauts trouvés par les essais.** Vibrato qui débordait sur un son tenu longtemps ; état refusé quand un long échantillon
jouait ou qu'une voix venait de finir ; volume général doublé après lecture du rapport (4 % de volume moyen) ; échantillon
absent resté muet, devenu une erreur.

**Pas fait.** Flux libre d'échantillons, reprise d'une boucle au milieu d'un échantillon : proposés dans la fiche.

## 2026-12-28 — plan-prototypes P6

Librairie `voxel` et jeu de vol en Rust et en TypeScript, dans `prototypes/p6-voxel`.

**Résultat.** Le même fichier de 28 Ko, copié dans les deux cartouches, donne 600 images identiques entre le jeu Rust et le
jeu TypeScript, en natif, dans Chromium et dans Firefox 162. Retour à l'image 300 exact et états échangés entre natif et
Chromium. `tools/check.sh` : 85 essais réussis.

| Jeu | Natif | Chromium | Firefox | État sauvegardé |
|---|---|---|---|---|
| Rust | 1,5 ms par image | 3,1 ms | 1,2 ms | 431 Ko |
| TypeScript | 1,5 ms par image | 3,1 ms | 1,4 ms | 718 Ko |

**Choix faits.** Une mémoire par librairie, prise sur les 16 Mo ; fonctions à nombres seuls ; données par les images de la
console (`read_image`, `draw_pixels`). Un jeu compilé importe la librairie directement ; un script passe par
`library_function` et `library_call`, car son moteur est compilé d'avance. `cart build` et `cart pack` ajoutent d'eux-mêmes
les librairies importées. Format des états étendu à plusieurs modules.

**Changé en route.** Transfert porté de 64 à 128 Ko : une carte de 256×256 cases se remplit maintenant en une fois.
`console.log` écrivait une ligne par valeur ; il en écrit une seule.

**Cubes.** L'utilisateur a trouvé le premier rendu trop peu cubique, puis a demandé de garder les deux : `blocks(taille)`
choisit entre relief lissé (1,5 ms par image) et cubes (1,2 ms), touche C dans la démo. Les mesures du tableau datent du
relief lissé seul.

**Limites.** Ni grotte ni surplomb. Une librairie n'en appelle pas une autre. Une mauvaise valeur donnée à `load` est seulement signalée dans le
journal. La carte fait 256×256 et se répète.

## 2026-12-28 — plan-prototypes P5

Démo écrite, en attente de l'essai de l'utilisateur. Cœur : `prototypes/p2-abi/core/src/planes.rs` ; démo :
`prototypes/p3-typescript/game/planes` (trois scènes en TypeScript).

**Modèle essayé.** 4 plans qui défilent et un plan fixe, chacun éteint, image ou carte de tuiles ; défilement par ligne ;
priorité de chaque sprite ; rotation et zoom d'un plan ; sol en perspective. Les 26 fonctions sont dans `docs/spec/`.

**Vérifié.** 600 images identiques en natif, Chromium et Firefox 162. Retour à l'image 300 exact, états échangés entre
natif et Chromium. `tools/check.sh` : 63 essais réussis.

| Scène | Temps moyen par image, natif (Ryzen 5 5600G) |
|---|---|
| Défilement | 0,52 ms |
| Rotation et zoom | 1,35 ms |
| Sol en perspective | 1,13 ms |

Sur les trois scènes, jeu et console compris : 0,96 ms en moyenne dans Chromium, 1,45 ms dans Firefox, 5 ms au pire
(changement de scène). Une image dure 16,7 ms. État sauvegardé : 1,1 Mo, à cause des images.

**Corrigé en route.** La documentation de `transform` décrivait l'angle à l'envers : c'est celui de la caméra. Ponctuation
manquante dans la police. **Limites vues.** `setMap` plafonné par le transfert de 64 Ko ; mémoire vidéo de 4 Mo non
appliquée ; sprites sur un sol à projeter par le jeu.

**Ajouté à la demande de l'utilisateur.** Neuf fiches `docs/spec/`, contrôle `tools/check_spec.py`, commande unique
`tools/check.sh`, et trois skills : `console-check`, `console-contract`, `console-game`.

## 2026-12-28 — plan-prototypes P4

Ajouté aux hôtes de `prototypes/p2-abi` : contrôle des cartouches, sauvegarde et restauration.

**Résultat.** Sauver à l'image 300, jouer jusqu'à 600, restaurer et rejouer : 300 empreintes identiques en natif et dans
Chromium 159, pour le jeu Rust, le jeu TypeScript, les 1 000 sprites, l'essai d'horloge et de hasard, et une cartouche
faite exprès (variables WASM des quatre types, mémoire qui grandit après la sauvegarde). Un état natif se charge dans
le navigateur et inversement ; les deux fichiers sont identiques à l'octet. Contrôle négatif : sans restauration des
variables, le test échoue. Pas essayé sous Firefox.

| Cartouche | Taille d'un état | Sauver / restaurer, natif | Sauver / restaurer, Chromium | Mémoire modifiée par image |
|---|---|---|---|---|
| Rust | 97 Ko | 0,7 / 0,9 ms | 6,6 / 3,6 ms | 8 Ko |
| TypeScript | 392 Ko | 0,6 / 1,1 ms | 2,9 / 5,4 ms | 38 Ko |
| 1 000 sprites | 465 Ko | 1,0 / 1,5 ms | 3,0 / 4,4 ms | 88 Ko |

Garder chaque image d'un jeu TypeScript coûterait environ 2,3 Mo par seconde (mémoire du jeu seule, calculé) et 0,04 ms
par image en natif.

**Choix faits.** Le cœur réécrit la cartouche au chargement pour exposer ses variables et plafonner sa mémoire à 16 Mo.
Un état se charge toujours dans une instance neuve, car la mémoire WASM ne peut pas rétrécir. Les pages vides sont
omises. Les limites notées en P2 (mémoire, fonctions interdites) sont donc traitées.

**Coût.** Le cœur passe de 37 à 606 Ko (169 Ko compressé), presque entièrement à cause du vérificateur `wasmparser`.

**Trouvé en route.** Le vérificateur refusait SIMD sans l'option `simd` de `wasmparser` ; corrigé et testé.

## 2026-12-28 — plan-prototypes P3

Prototype `prototypes/p3-typescript`, avec les hôtes de P2. Mesure sur téléphone reportée en P10 (nommée P9b à cette date).

**Résultat.** Le jeu de P2 réécrit en TypeScript (deux fichiers) donne 600 empreintes identiques en natif, dans Chromium
159 et dans Firefox 162. Même chose pour 1 000 sprites, et pour un essai qui affiche `Date.now()`, `Math.random()`,
`Math.sin` et `Math.exp` (ce dernier pas essayé sous Firefox). L'assemblage se fait avec un `PATH` vide : ni Node, ni
compilateur C.

**Erreurs.** Type : `main.ts:6:25: error TS2345…`. Exécution : message, puis pile `enemy.ts:6:26`, `main.ts:10:8`,
identique dans les deux hôtes. `fetch` et un nom de bouton inconnu sont refusés avant le lancement.

**Temps moyen d'une image** (Ryzen 5 5600G ; une image dure 16,7 ms) :

| Jeu | Chromium | Firefox |
|---|---|---|
| Rust | 0,04 ms | 0,02 ms |
| TypeScript | 0,14 ms | 0,08 ms |
| TypeScript, 1 000 sprites | 0,46 ms | 0,55 ms |

**Tailles.** Moteur de script 721 Ko (286 Ko compressé), plus que les 503 Ko mesurés dans l'étude avec un autre paquet.
Le jeu lui-même ajoute 4 Ko. Vérification et assemblage : 0,06 s.

**Choix faits.** Types effacés par des espaces (`swc_ts_fast_strip`), donc pas de source map. Chaque fichier devient une
section `res:CHEMIN` de la cartouche, lue par deux nouvelles fonctions (`resource_size`, `resource_read`). `fail`
permet au jeu de s'arrêter avec un message ; le kit Rust s'en sert pour les `panic`. Les appels système de QuickJS sont
remplacés dans le moteur : horloge calée sur le numéro d'image, hasard de la console.

## 2026-12-28 — plan-prototypes P2

Prototype `prototypes/p2-abi`. Machine : Ryzen 5 5600G, WSL2 et Windows.

**Résultat.** 600 images avec les mêmes entrées : empreintes identiques en natif (wasmtime 52), dans Chromium 159 sans
fenêtre et dans Firefox 162 sous Windows. Le jeu utilise exprès des flottants, `sin`, `sqrt` et le hasard. Contrôle
négatif : une entrée décalée d'une image est détectée à l'image 61. Boucle infinie arrêtée en 2 s dans les deux hôtes,
contrat inconnu refusé dans les deux (Chromium et natif ; ces deux cas n'ont pas été essayés sous Firefox).

**Mesures.** 600 images, empreintes comprises : 48 ms en natif, 71 ms dans Chromium, 59 ms dans Firefox. Tailles : cœur
36 Ko, jeu 33 Ko, hôte natif 8 Mo. Aucune mesure sur téléphone.

**Choix faits.** La version du contrat est dans le nom du module importé (`console_v0`). Les fonctions à nombres vont
directement du jeu au cœur ; les blocs (sprite, texte, journal) sont copiés par la page, 64 Ko au plus. L'arrêt d'un jeu
bloqué se fait par `epoch` en natif et par un chien de garde de la page qui termine le Worker sur le web.

**Limites connues, à reprendre dans la spécification.** Les fonctions WASM refusées (GC, threads, SIMD relâché) et la
limite de mémoire de 16 Mo ne sont pas encore contrôlées. Le délai de 2 s est un temps réel : il dépend de la machine.
La compilation de l'hôte natif prend 1 à 3 minutes à cause de wasmtime.

## 2026-12-28 — plan-prototypes P1

Squelette créé avec `nouveau-projet` (partie Logiciel, visibilité « publié plus tard »), puis licence MIT, dossier
`prototypes/` et `PLAN.md` réécrit en chapeau (étapes G1 à G3). Cible `wasm32-unknown-unknown` installée par rustup
(rustc 1.100.1). `prototypes/p1-empty-cart` se compile, se charge dans Node 22 et ses exports `init` et `update`
s'appellent sans erreur. Aucun commit : dépôt initialisé seulement.
