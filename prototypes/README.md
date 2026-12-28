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
