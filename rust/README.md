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

L’onglet **Relief** expose les quatre grilles de hauteur du relief Classique
sans miroir, du champ brut au champ relaxé.
Le calcul s’effectue hors du fil de l’interface et le mode Carte conserve
sa position quand on revient de l’aperçu.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief 768 2026101010 raw.bin normalized.bin
```

Les deux sorties contiennent un octet par case, ligne par ligne. Le workflow
compare les empreintes des deux champs sur cinq cas calculés par la R4.
Le test du PRNG vérifie aussi son état après le semis grossier et chacun
des six raffinements.

Pour qualifier la sculpture et la relaxation et retrouver le terrain temporaire.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-finish 384 42 sculpted.bin relaxed.bin terrain.bin
```

La commande affiche le nombre de passes et les trois mots du PRNG. Chaque
fichier contient un octet par case en lignes. Les références du CSV dans
`rust/tests/fixtures` viennent de la R4. Deux cas, 384/42 et 768/2026093006,
concordent aussi avec les fixtures de relecture d’instructions
`tests/fixtures/native_terrain_r9` après relaxation en mode 0.

La vue **Terrains** applique la classification primaire Classique aux
hauteurs relaxées, avec les seuils R4 (eau 0, montagne 140, neige 190).
Elle conserve le terrain de sculpture `0x70` et la bordure de travail.
Les côtes et transitions apparaissent dans la vue dédiée, après le routage.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-terrain 384 42 terrain.bin rgb.bin
```

Les empreintes du terrain primaire (un octet par case) et de sa couleur
R4 (trois octets RGB par case) sont vérifiées sur les sept cas du CSV
`rust/tests/fixtures/classic-terrain.csv`.

La vue **Rivières** montre le routage natif Classique après la classification,
avant les transitions de côtes et de terrain. Le survol utilise le terrain
de cette passe.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-rivers 384 42 rivers
```

Le dossier de sortie contient les grilles de terrain, de marqueurs et de
variantes (un octet par case), plus le rendu RGB. La commande affiche les
trois mots du PRNG, les compteurs natifs et le nombre de cases rivière.
La CI compare ces sorties à `rust/tests/fixtures/classic-rivers.csv`.
Les cas 384/42 et 768/2026093006 recoupent aussi les champs indépendants
de relecture d’instructions après rivières.

La vue **Transitions** applique les passes structurelles Classique après
routage. Elle montre les côtes, les niveaux d’eau et les raccords rocheux et
enneigés. La bordure garde l’état intermédiaire de cette étape de la R4.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-transitions 384 42 terrain.bin rgb.bin
```

La commande affiche les trois mots du PRNG. Le CSV
`rust/tests/fixtures/classic-transitions.csv` vérifie les identifiants de terrain
et le rendu RGB. Deux cas recoupent les témoins natifs après transitions.

La vue **Surface** ajoute les familles désert, marais, boue et herbe sèche,
puis les variantes ponctuelles d’herbe et de roche. Elle représente le terrain
sans contenu avec la bordure extérieure en eau profonde.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-surface 384 42 surface
```

Le dossier contient les identifiants avant normalisation du bord
(`before.bin`), puis le terrain, les hauteurs et le RGB de l’aperçu.
Le placement du contenu utilise l’état antérieur dans l’ordre R4.
La sortie texte donne trois mots du PRNG puis trois compteurs de variantes.

La vue **Contenu**, sélectionnée par défaut, ajoute les objets, minerais et
poissons Classique sans miroir. Le survol affiche les octets d’objet et de
ressource. Le rendu global montre les objets et le panneau compte les cases
occupées par les minerais et les poissons. « Surface » affiche le terrain seul.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-content 384 42 content
```

La commande écrit `objects.bin`, `flags.bin`, `resources.bin` et `rgb.bin`.
Les sept témoins R4 de `tests/fixtures/classic-content.csv` vérifient ces
fichiers, l’état final du PRNG et les compteurs de placement. Le PRNG du
contenu reprend exactement après les pinceaux de variantes. La bordure
d’eau profonde est normalisée après le placement.


Dans **Relief**, « Joueurs » et « Civilisations » règlent les départs
Classique sans miroir. L’option « Choisir » applique les quatre empreintes
et simule le profil romain pour la sélection. La vue « Contenu » affiche les
repères par joueur et les numéros des slots restés sans départ. L’aperçu
montre la carte avant la création des villes.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-starts 384 42 2 0:1/1:1/255:1/3:1 starts
```

Le niveau de biens vaut 1 à 3. Chaque slot suit la syntaxe
`civilisation:type`, avec `255` pour « Choisir », `1` pour un slot standard
et `2` pour les renforts. Un argument supplémentaire accepte un fichier Area
brut à six octets par case sur carte neuve. La sortie texte contient les
positions `slot:x:y`, les slots désactivés et les trois mots finaux du PRNG.
Les fichiers binaires décrivent la simulation interne des villes.
`rust/tests/fixtures/classic-starts.csv` vérifie sept cas contre la R4.


Le menu **Miroir** active « Axe long », « Axe court » ou « Les deux ». Les
vues intermédiaires montrent les phases avant la copie des champs. La vue
« Contenu » affiche la carte symétrisée et les départs groupés selon les
règles natives. Les compteurs décrivent les cases affichées après copie.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-mirror 384 42 3 2 0:1/1:1/2:1/3:1 mirror
```

Le mode est placé avant le niveau de biens. Le diagnostic comprend
les champs de carte finaux et les champs simulés des villes préfixés
`sim_`. Les marqueurs directionnels restent ceux du routage avant
copie, conformément à la R4.


Le menu **Départs** propose aussi « Automatique », « Éloignement »,
« Équilibré » et « Par équipes » pour la géographie disponible. Sur
ce terrain, Automatique utilise Éloignement. Équilibré évalue l’accès
aux minerais dans un rayon de 75 cases HEX6, puis réserve les départs
avant de placer les objets. Par équipes répartit les joueurs sur le terrain
et attribue les points aux équipes choisies. Dans le panneau Équipes,
0 correspond à un joueur sans équipe.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-project-starts 512 2026100817 0 fair 4 starts
cargo run --release --locked --manifest-path rust/Cargo.toml -- --relief-project-starts 512 2026100817 0 teams 4 starts 1/1/2/2
```

Le diagnostic compare les départs, slots manquants, compteurs de candidats
et octets de contenu à la R4. Le raccordement des départs Îles à la carte générée suit le portage
du relief insulaire.


## Contours et départs insulaires

L’onglet **Îles** visualise la géographie source avant relief et lacs.
Il affiche les surfaces des contours, les joueurs affectés à chaque île et
la calibration d’amplitude, montagne et neige de la R4. Les joueurs sans
équipe ont chacun leur île dans le preset Îles par équipe.

```sh
cargo run --release --locked --manifest-path rust/Cargo.toml -- --island-layout 512 2026100817 teams 1/1/2/2 contours
cargo run --release --locked --manifest-path rust/Cargo.toml -- --island-starts 512 2026100817 teams 1/1/2/2 departure.area source-labels.bin
```

Le premier diagnostic écrit les labels des contours en octets, en
ordre des lignes. Le second prend l’Area brute à six octets par case à
l’étape des départs et les labels de cette géographie au même stade.
Son argument d’affectation contient un label d’île par joueur. Il renvoie
les positions, les slots manquants et les tailles des domaines candidats.
Le relief, les lacs et le raccordement à la génération insulaire restent
les étapes suivantes.
