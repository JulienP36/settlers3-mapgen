# Sprites du visualiseur Rust

Dessins de Julien. Drapeaux, soleil, lune, drapeau vert, marteau et montagne
repris de Companion, branche `dev`, commit
`9edcb49601fec549f9b56bcbf988f659ee42ae50`, dossier `assets/divers/`.
Le bouton de recadrage est extrait du sprite `RECADRER` du même commit
dans `src/icones.rs`.

Le logo MapGen, le dé, l’ouverture, l’export et la vue globale chargent
directement les PNG déjà présents dans `assets/` de MapGen.

Les deux sprites de projection 16 × 16 (carrée et penchée) sont extraits
à l’identique des tableaux RGBA de `src/icones_divers.rs` de Companion,
commit `de48ff3bf9343ba7c51999937899ab974ea669dd`. Dessins de Julien,
réutilisation approuvée pour le portage de MapGen.

Les sprites de sections et de minerais de `generator/` proviennent des
dessins de Julien dans Companion (`dev`, `b42ef514`, `assets/divers/`).
`riviere.png` reprend pixel pour pixel le WebP 16 × 16 fourni le 16 décembre.
Le rocher de construction reste le dessin MapGen `heatmap/building_stones.png`.
