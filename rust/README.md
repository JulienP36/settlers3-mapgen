# Portage Rust de Settlers III MapGen

Le premier jalon couvre la lecture des grilles EDM et MAP, les coordonnées
des départs dans l’ordre des joueurs et le rendu carré de la vue globale.
La référence est MapGen 2.1 DEV_1_R4. Le lecteur et son outil de vérification
sont écrits en Rust et utilisent uniquement sa bibliothèque standard.

Depuis la racine du dépôt, avec Rust et Cargo installés.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
cargo run --release --locked --manifest-path rust/Cargo.toml -- tests/fixtures/imported_goods_r49/1-768-Echappee.edm
```

Les options `--area-out CHEMIN` et `--rgb-out CHEMIN` écrivent respectivement
la grille native (six octets par case) et les pixels RGB du carré (trois octets
par case), tous deux dans l’ordre des lignes. Le workflow Windows compare leurs
empreintes à celles de la R4 pour l’EDM 768 et le MAP 640. Les tests Cargo
vérifient également les départs et les bords du format.

## Premier écran

```sh
cargo run --release --locked --manifest-path rust/viewer/Cargo.toml
```

Le visualiseur `egui/eframe` réutilise le raster validé comme texture. La
navigation transforme les quatre sommets de la carte. La lecture de case
applique la transformation inverse. Le panneau Custom reprend les réglages
Minerais, Poissons et Arbres du profil Amélioré de la R4 pour l’essai de
l’interface. Ces réglages restent locaux à la session.

Le workflow de `rust-port` produit le ZIP d’essai Windows x64 avec
l’exécutable et la fiche d’essai. Échappée 768 est intégrée à l’exécutable.

## Première étape du moteur Classique

L’onglet **Relief** expose le bloc natif des hauteurs, avant sculpture et
relaxation. Chaque calcul produit le champ brut puis le champ normalisé.
Le calcul s’effectue hors du fil de l’interface et le mode Carte conserve
sa position quand on revient de l’aperçu.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief 768 2026101010 raw.bin normalized.bin
```

Les deux sorties contiennent un octet par case, ligne par ligne. Le workflow
compare les empreintes des deux champs sur cinq cas calculés par la R4.
Le test du PRNG vérifie aussi son état après le semis grossier et chacun
des six raffinements.
