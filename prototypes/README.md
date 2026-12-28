# Prototypes

Code d'essai jetable de la phase d'étude (`plans/plan-prototypes.md`) : un dossier par étape. Il sert à mesurer et à
décider, et n'est jamais repris tel quel dans `software/`.

## p1-empty-cart

Cartouche Rust vide, pour vérifier la chaîne de compilation. Prérequis :

```bash
rustup target add wasm32-unknown-unknown
```

Compilation, depuis la racine du dépôt :

```bash
cargo build --release --target wasm32-unknown-unknown --manifest-path prototypes/p1-empty-cart/Cargo.toml
```

Résultat : `prototypes/p1-empty-cart/target/wasm32-unknown-unknown/release/empty_cart.wasm`.

## p2-abi

Contrat minimal entre un jeu et la console, exécuté dans le navigateur (Web Worker) et sans fenêtre (wasmtime).

| Dossier | Rôle |
|---|---|
| `core/` | cœur de la console, le même code dans les deux hôtes |
| `native/` | hôte sans fenêtre : entrées programmées, empreintes, capture PNG |
| `web/` | lecteur web |
| `cart-sdk/` | fonctions de la console pour les jeux Rust |
| `carts/` | `shooter` (le jeu), `hang` (boucle infinie), `future` (version de contrat inconnue) |
| `tests/` | entrées programmées, serveur local, comparaison des deux hôtes |

Vérification complète, avec Node 22 et un Chrome ou Chromium :

```bash
CHROME=/path/to/chrome ./prototypes/p2-abi/tests/check.sh
```

Jouer, après cette vérification, sur `http://localhost:8640/?cart=shooter` :

```bash
node prototypes/p2-abi/tests/server.mjs
```

Exécution sans fenêtre, avec capture de la dernière image :

```bash
cd prototypes/p2-abi && ./target/release/headless target/wasm32-unknown-unknown/release/shooter.wasm --inputs tests/shooter.inputs --png shot.png
```
