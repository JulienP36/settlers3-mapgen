# Portage Rust de Settlers III MapGen

Décision de Julien, 8 décembre 2026. La cible est une application et un
moteur en Rust, livrés sans Python. La référence de comportement est la
2.1 DEV_1_R4. Le nouvel agencement peut changer, avec les mêmes fonctions,
les mêmes règles de génération, les mêmes profils et les formats existants.
Companion sert de référence pour l’interface et le mode de développement.
`egui/eframe` est le choix de départ pour le prototype.

## Étape 0 — point de reprise du 8 décembre 2026

1. Repartir du dépôt `JulienP36/settlers3-mapgen`. Le 8 décembre,
   `main` est à `b51607683a31b4d642d5adb06a8391e379dd3476`
   (release `v2.0`) et `dev` à
   `669d49ffaa4e0784624bc1a2afb670d47ebbd17a`. Revérifier la pointe de
   `dev` avant de préparer le premier commit sur `rust-port`.
2. Garder l’archive R4 exacte pour les fixtures et la parité
   fonctionnelle. Les références privées sont conservées dans le point
   de reprise et restent hors GitHub.
3. Créer `rust-port` avec le premier lot de code et le workflow
   Windows dédié. La CI produit l’artefact d’essai, distinct d’une
   Release. Après validation d’un ensemble cohérent, reprendre sur `dev`.
4. Commencer par le lecteur EDM et ses comparaisons R4 ci-dessous, puis
   le premier écran. Rust et Cargo sont absents de l’environnement local
   vérifié à cette étape. La compilation et le test Windows sont à faire.

Ce point fixe le périmètre et les références. À chaque jalon, consigner le
commit réellement testé, l’artefact, le résultat et la prochaine étape
dans le snapshot et le TODO. Les anciens chantiers Python sont consultables
comme historique de la R4.

## Étape 1 — lecteur et rendu carré

- Branche `rust-port` créée depuis `dev` au commit
  `669d49ffaa4e0784624bc1a2afb670d47ebbd17a`. Premier commit Rust
  `afa2672adc6c16bac0c9c8b97fc8c059f7cdbe56`.
- Le module `rust/` lit la grille native et restitue les coordonnées des
  départs en ordre d’origine. Le rendu RGB est carré, avant projection et
  marqueurs. L’outil `mapgen-inspect` expose les sorties brutes pour la
  vérification.
- Cargo 1.85.1 sous Linux : cinq tests passés, compilation optimisée réussie,
  grilles et rasters strictement identiques à la R4 sur Échappée 768 (12
  départs) et Wokkel 640 (4 départs). Les 65 536 couples terrain/objet
  statiques ont également été comparés à la R4.
- Compilation, tests et comparaison des empreintes réussis sous Windows
  dans [GitHub Actions](https://github.com/JulienP36/settlers3-mapgen/actions/runs/47982848980).
- Reprendre à l’étape 2 sur la pointe de `rust-port`. Construire le premier
  écran à partir de la grille et du raster testés. Garder la projection,
  les marqueurs et la navigation dans la couche d’affichage.

## Étapes 2 et 3 — premier écran et essai Windows

- Code du visualiseur sur `rust-port` au commit `7c975cdde52eedce93e9376d97b88351cee303c5`.
  La candidate Windows utilise le commit `fdadc23eef3ad7302223cb1271c799f50fc8fcd7`,
  qui lie statiquement le runtime C.
- Échappée 768 intégrée. Projections carrée et oblique, zoom à la molette
  ancré au pointeur, déplacement, départs et inspection des six valeurs de
  la case. Dépôt d’un fichier EDM/MAP avec conservation du point de vue.
- Panneau Custom réglable et défilant. Minerais, Poissons et Arbres reprennent
  les valeurs du profil Amélioré de la R4. Les valeurs sont modifiables pendant
  l’essai d’interface et ne pilotent pas encore de génération.
- Linux : ouverture effective de la fenêtre, zoom, survol de la même case
  avant/après zoom, déplacement, défilement Custom indépendant et redimensionnement.
- CI Windows réussie : https://github.com/JulienP36/settlers3-mapgen/actions/runs/47984874207.
  Les sept tests Rust et la parité R4 des deux fixtures passent. ZIP
  `Settlers3MapGen-Rust-Windows-x64.zip` (artefact 16133979741, SHA-256
  `ddc8d759f78ee0d984871f8eec710ac3978ca741c53846c482d6eca4162735e0`).
  Archive téléchargée et vérifiée : EXE Windows x64 et fiche d’essai.
  Retour général positif de Julien le 8 décembre, avec autorisation de
  poursuivre. Aucune mesure de fluidité communiquée.

## Étape 4 — premier bloc de relief Classique

- Commit `4839ed0b565690f22c788786a90e7b6397db8e9c` (`rust-port`).
  Port des trois mots PRNG, du semis natif, des six échelles de raffinement
  et de la normalisation des hauteurs.
- Comparaison directe à la R4, octet pour octet, des champs bruts et normalisés
  sur 64/0, 256/1, 512/2026100817, 768/2026101010 et 768/4294967295, notés
  taille/graine. Contrôle du PRNG après le semis et chacun des six raffinements
  sur 768/2026101010. Les témoins viennent de `native_terrain.py` de la R4.
- Bureau de test Linux : lancement, calcul, passage Brut/Normalisé, changement
  de graine et retour à la caméra de la carte vérifiés. Zoom, déplacement,
  projection, défilement et redimensionnement de l’écran Carte revérifiés.
- Les 14 cas Python de relecture d’instructions passent sur la R4 de référence.
  Mesure locale du bloc de hauteurs 768/2026101010, après échauffement et hors
  affichage et entrées/sorties : médiane 2,06 ms sur 40 calculs Rust optimisés,
  contre 955 ms sur 5 calculs Python R4.
- CI Windows réussie : https://github.com/JulienP36/settlers3-mapgen/actions/runs/47986374084.
  Neuf tests Rust, cinq comparaisons du relief et deux comparaisons EDM/MAP
  réussies. ZIP Windows x64 téléchargé et contrôlé (artefact 16135625505).
- La suite du moteur reprend sculpture et relaxation à partir de ces
  champs et des relectures indépendantes dans `tests/test_native_instruction_parity.py`.
  La classification, les rivières, les contenus, les départs et l’export
  d’une carte générée restent à porter.

## Étape 5 — sculpture et relaxation Classique sans miroir

- Julien confirme la réactivité de la candidate Relief du 8 décembre sur
  son poste et autorise la suite.
- Commit `5625dc59d3b83bd95c1489e8331d7bf1938062f5`. Port du parcours des deux
  traces de sculpture, consommation des marques et correction itérative
  des pentes en place. L’aperçu conserve Brut, Normalisé, Sculpté et Relaxé,
  et indique le nombre de passes de relaxation.
- Les six cas de `rust/tests/fixtures/classic-relief-finish.csv` vérifient
  hauteurs sculptées et relaxées, terrain temporaire, nombre de passes
  et trois mots du PRNG. Les cas 384/42 et 768/2026093006 concordent
  avec les grilles taille/seed de relecture d’instructions après relaxation
  et le témoin R4. Les essais UI Linux couvrent les quatre vues, le changement
  de graine et le retour à la même caméra de carte.
- Mesure locale du semis jusqu’à la relaxation en 768/2026101010, après
  échauffement, hors affichage et entrées/sorties : médianes de 36 ms en
  Rust optimisé (20 calculs) et de 3,02 s sur la R4 Python (3 calculs).
- Dix cas locaux supplémentaires (128 à 768) concordent avec la R4.
  CI Windows réussie : https://github.com/JulienP36/settlers3-mapgen/actions/runs/47988241186.
  L’artefact 16134818895 contient l’exécutable Windows x64 et la fiche d’essai.
- Continuer par la classification des terrains Classique sans miroir.
  Les variantes miroir, les rivières, contenus et départs restent à porter.

## Étape 6 — classification primaire Classique sans miroir

- Commit `65b9b0c8cf6c9f9b762c2e4efd064cc255565c7c`. Applique les seuils
  de la R4 par défaut (eau 0, montagne 140, neige 190). Préserve les cases
  de sculpture `0x70` et la bordure de travail. Aucune modification des
  hauteurs relaxées ni de l’état du PRNG.
- Sept cas de `rust/tests/fixtures/classic-terrain.csv` vérifient la grille
  des identifiants, les octets RGB de la palette R4 et l’état (passes et
  PRNG). La vue Terrains montre cette étape avant les rivières et transitions.
- Bureau de test Linux : couleurs, survol, bascule vers les hauteurs,
  changement de graine et retour à la carte vérifiés.
- CI Windows réussie : https://github.com/JulienP36/settlers3-mapgen/actions/runs/48100529706.
  Dix tests Rust et comparaisons de parité réussis. L’artefact 16187161578
  a été téléchargé et contrôlé (exécutable Windows x64 et fiche d’essai).
- Continuer par le routage natif à partir des hauteurs relaxées, du terrain
  primaire et de l’état du PRNG. La R4 efface marqueurs et variantes avant
  cette étape. Les témoins indépendants après rivières sont dans
  `tests/fixtures/native_terrain_r9`.

## Étape 7 — routage des rivières Classique sans miroir

- Commit `706d35cc944df660ed362ad3e06e4ceb6c2ef2fe`. Porte le scan natif
  au taux par défaut, le choix du tracé, les branches, l’élargissement
  aval et le filtre d’adjacence avant transitions. Les hauteurs ne sont
  pas modifiées par cette passe.
- Sept cas de `rust/tests/fixtures/classic-rivers.csv` vérifient terrain,
  marqueurs, variantes, RGB, compteurs et état du PRNG à la R4. Les cas
  384/42 et 768/2026093006 recoupent les témoins indépendants de relecture
  d’instructions après rivières (hauteurs, marqueurs, terrain et PRNG).
- Bureau de test Linux : les champs de hauteur et les coordonnées restent
  identiques entre Rivières et Terrains. À 768/2026101010, la case
  (134,91) affiche `0x60` après routage et `0x10` avant.
- CI Windows réussie : https://github.com/JulienP36/settlers3-mapgen/actions/runs/48106299122.
  Onze tests Rust et comparaisons de parité réussis. L’artefact 16187908021
  a été téléchargé et contrôlé (exécutable Windows x64 et fiche d’essai).
- Continuer par les transitions structurelles Classique à partir des champs
  du routage. La R4 les applique avant les passes des familles de terrain.

## Étape 8 — transitions structurelles Classique sans miroir

- Commit `084b32e824580c74bb5a6c6493a86e8b69804412`. Porte les côtes sur
  deux rangées, les niveaux d’eau 0 à 7 et les raccords rocheux et enneigés.
  Cette passe correspond exactement à `_apply_structural_transitions`
  et garde la bordure intermédiaire. Aucun tirage aléatoire.
- Sept cas de `rust/tests/fixtures/classic-transitions.csv` vérifient les
  identifiants, le rendu RGB et l’état du PRNG à la R4. Les cas 384/42 et
  768/2026093006 recoupent les témoins indépendants à l’étape `structural`.
- Bureau de test Linux : la même case (4,91) sur 768/2026101010 affiche
  `0x07` dans Transitions et `0x00` dans Rivières, aux mêmes coordonnées.
- CI Windows réussie : https://github.com/JulienP36/settlers3-mapgen/actions/runs/48108067475.
  Douze tests Rust et comparaisons de parité réussis. L’artefact 16188804522
  a été téléchargé et contrôlé (exécutable Windows x64 et fiche d’essai).
- Continuer par les familles de terrain, variantes et finition du terrain,
  y compris la normalisation finale de la bordure extérieure.

## Étape 9 — familles et finition du terrain Classique sans miroir

- Commit `6a6fe32511c2990580839edd65969ac023806c0b`. Porte les familles
  désert, marais, boue, herbe sèche et leurs raccords, puis les trois
  pinceaux de variantes. Les coups de pinceau, expansions et érosions
  reprennent l’ordre natif et la consommation de PRNG R4.
- Sept cas de `rust/tests/fixtures/classic-surface.csv` vérifient la grille
  avant normalisation du bord, la grille avec bordure finale, les hauteurs,
  les couleurs, les trois mots du PRNG avant contenu et les compteurs
  des variantes. Deux cas (384/42 et 768/2026101010) concordent également
  pour le terrain et les hauteurs avec `generate_primary_terrain` de la R4.
- L’aperçu applique la bordure d’eau profonde et la hauteur périmétrique
  nulle. L’API moteur laisse l’étape Surface brute pour le futur contenu.
  Dans la R4, cette normalisation suit le contenu et les éventuelles copies
  miroir. Aucun orphelin de rivière n’est purgé dans ce parcours natif.
- Bureau de test Linux : à 768/2026101010 la case (202,91) affiche
  `0x10` dans Transitions puis `0x40` dans Surface au même emplacement.
- CI Windows réussie : https://github.com/JulienP36/settlers3-mapgen/actions/runs/48113422289.
  Treize tests Rust et comparaisons de parité réussis. L’artefact 16193030438
  a été téléchargé et contrôlé (exécutable Windows x64 et fiche d’essai).
- Continuer par le contenu natif Classique. Priorité aux fonctions et à
  la parité, design à revoir ultérieurement suivant l’accord de Julien.

## Étape 10 — objets, minerais et poissons Classique sans miroir

- Commit `0b62609104136fe901fd3c4f4250e5e936aaa9de` sur `rust-port`. Les
  passes d’objets fixes et groupés, les cinq familles de minerais et les
  poissons reprennent le PRNG à la sortie des variantes de surface. La
  normalisation finale du bord suit le placement.
- Les sept comparaisons R4 couvrent chaque octet d’objet, de drapeau
  d’objet et de ressource, ainsi que le rendu RGB, les compteurs et les
  trois mots finaux du PRNG. Les cas 384/42 et 768/2026101010 ont aussi
  été comparés à la sortie directe de `generate_primary_terrain`.
- « Contenu » affiche les objets et les compteurs. Le survol expose les
  octets natifs d’objet et de ressource. « Surface » sert à examiner le
  terrain seul. Le moteur produit les ressources même si la vue globale
  les montre uniquement via le survol et les compteurs.
- Bureau Linux, 768/2026101010 : 6 113 objets, 42 392 cases de minerais
  et 40 764 cases avec poissons. Au survol de la case (583,360),
  le terrain `0x18`, l’objet `0x00` et la ressource `0x00` s’affichent.
- CI Windows réussie, run 48144563132. L’artefact 16207237272 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Reprendre par les départs du parcours Classique. Le miroir, les profils
  et l’export restent à couvrir. La parité du contenu concerne les
  valeurs par défaut sans réservations et sans départs.

## Étape 11 — départs natifs Classique sans miroir

- Commit `b86cba8f63f7bc28b2afef38e9e56b9598c65dfb` sur `rust-port`. Le sélecteur redémarre le PRNG
  depuis le mot faible de la graine après le contenu et l’accessibilité
  finale. Il applique les empreintes des civilisations, le nivellement,
  les paliers de qualité et les effets temporaires de chaque ville
  sur la recherche des suivantes.
- « Choisir » exige la compatibilité des quatre empreintes et utilise la
  ville romaine pour les effets simulés. Un slot épuisé conserve son
  numéro. Les trois niveaux de biens et les renforts sont disponibles
  dans le moteur et l’inspecteur. L’aperçu utilise les biens moyens et les
  slots standard.
- Sept cas de `rust/tests/fixtures/classic-starts.csv` vérifient positions,
  slots désactivés, PRNG, hauteurs, occupation, objets et accessibilité
  simulés. Trois cas recoupent la façade complète R4 (384/42,
  768/2026101010, 768/4294967295). Six témoins natifs sans miroir de
  `tests/fixtures/classic_starts` concordent aussi pour les positions,
  slots, PRNG, occupation, hauteurs et objets.
- Bureau Linux, 768/2026101010. Les quatre départs sont affichés, le bouton
  « Départs » les masque. Le rendu utilise l’Area avant création des
  villes, comme le futur export MAP.
- CI Windows réussie, run 48150772393. L’artefact 16209188630 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Prochaine tâche du moteur. Porter le miroir natif de bout en bout,
  puis les autres algorithmes de départ, les profils et les formats.

## Étape 12 — miroir natif Classique

- Commit `eac10f1150cefbfe8f333fccf3cd89e7a6223a4e` sur `rust-port`. Les modes « Axe long », « Axe
  court » et « Les deux » utilisent la relaxation alternative, réservent
  les axes pendant le placement, puis copient le relief, les terrains,
  les variantes, les objets, les ressources et les drapeaux associés.
  Les marqueurs directionnels restent ceux du routage avant copie.
- Les départs suivent la marge, les distances et l’ordre des groupes
  de la R4. Les places sans départ gardent leur numéro. Les compteurs
  de l’aperçu sont calculés sur la carte après copie.
- Dix-huit comparaisons R4 vérifient les champs, le RGB, le PRNG, les
  positions, les slots désactivés et les effets simulés des villes.
  Trois témoins indépendants confirment la sélection des départs et un
  témoin indépendant confirme les hauteurs de la relaxation miroir.
  La façade de génération complète R4 concorde aussi pour les trois
  modes à 384/42.
- Bureau Linux, 768/2026101010, « Les deux » : quatre départs sur quatre
  et 34 passes de relaxation.
- CI Windows réussie, run 48178902896. L’artefact 16225227742 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Prochaine tâche du moteur. Porter les autres algorithmes de départ
  en respectant leur ordre R4, puis les profils et les formats d’export.

## Étape 13 — départs MapGen sur terrain Classique continental

- Commit `e07a80301c3679ce535994f05cfa0fce33995ba7` sur `rust-port`. Automatique résout
  vers Éloignement sur la géographie actuelle. Éloignement et Par équipes
  sélectionnent après le contenu natif et avant l’accessibilité finale.
  Par équipes répartit les places avant de les attribuer aux alliances,
  avec les montagnes et rivières de la même masse terrestre.
- Équilibré sélectionne sur les ressources avant les objets. Les places
  réservent les empreintes avec un halo de trois cellules et prolongent
  la réservation selon les axes du miroir. La validité finale tient
  compte des objets et du nivellement.
- Les sous-flux utilisent le même préfixe et les mêmes tirages que la R4.
  Dix-neuf cas vérifient positions, slots manquants, compteurs, PRNG natif,
  objets et ressources. Éloignement à 320/42 conserve 3 départs sur 6.
  Les témoins Classique et miroir restent identiques.
- Bureau Linux, 768/2026101010. Équilibré et Par équipes affichent
  4 départs sur 4. Le panneau Équipes est accessible. La CLI reproduit
  les témoins d’attribution à deux et trois alliances.
- CI Windows réussie, run 48223757045. L’artefact 16247038447 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Prochaine tâche du moteur. Porter les géographies insulaires et leur
  placement dédié. Les labels sont nécessaires à Îles et au routage
  insulaire d’Automatique, Éloignement et Par équipes.

## Étape 14 — contours et départs insulaires

- Commit `16e088c71dbfa475dbeb3342002eb07b6e8323d5` sur `rust-port`. Les sources Îles individuelles
  et Îles par équipe produisent les contours avant les lacs. Onze témoins
  R4 vérifient les labels cellule par cellule, centres, chenaux, quotas,
  tentatives de répartition et préréglages locaux amplitude/montagne/neige.
  Cas couverts jusqu’à 20 joueurs, avec équipe unique, groupes inégaux,
  joueur sans équipe et nouvelle tentative de construction.
- Le sélecteur spécialisé prend la grille et ses labels au stade des
  départs. Six cartes R4 complètes concordent pour les coordonnées,
  numéros de joueurs et tailles des domaines candidats. Un test Rust
  couvre les slots manquants et le repli d’espacement sur une carte
  contrôlée à trois îles.
- Bureau Linux, onglet Îles, 768/2026101010, six joueurs. Les six contours
  affichent 55 542 cases chacun, les chenaux font 12 cases et les seuils
  sont 140/200 à 100 % d’amplitude.
- CI Windows réussie, run 48236556348. L’artefact 16252701454 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Prochaine tâche du moteur. Porter les lacs intérieurs et le relief
  insulaire, de la distribution des hauteurs à la relaxation et au détail,
  puis brancher la classification locale, l’hydrologie et les départs
  sur la carte générée. Les modes Automatique/Éloignement et Par équipes
  doivent résoudre le chemin insulaire selon les labels R4.

## Étape 15 — relief et lacs intérieurs

- Version d’essai `89caee4500098eb05bc3420cdaaa1ae0afae96d9` sur `rust-port`.
  [CI Windows réussie](https://github.com/JulienP36/settlers3-mapgen/actions/runs/48240757393).
  Artefact 16253454868 contrôlé après téléchargement (empreinte GitHub,
  exécutable PE x64 et fiche d’essai).
- Essai de l’interface sous Linux avec 768, graine 42, deux joueurs. Deux
  lacs de 1 250 cases apparaissent et le basculement des vues fonctionne.
- Les îles individuelles utilisent le bruit par points milieux et les îles
  d’équipe le simplex local. Les grandes équipes combinent le champ continu
  et les crêtes déformées. Le relief garde la distance au rivage extérieur
  après le creusement des lacs. La relaxation et le détail des plaines
  précèdent la classification.
- Douze témoins R4 dans `rust/tests/fixtures/island-relief.csv`, de 256 à 768
  cases et jusqu’à vingt joueurs. Les empreintes vérifient les labels après
  lacs et les hauteurs après relaxation puis détail. La colonne `state`
  contient les comptes de lacs et de cases d’eau par île, les tentatives de
  relief par île, les passes de relaxation, les cases modifiées par le détail
  et ses passes de projection de pente. Le CLI écrit aussi les grilles
  intermédiaires brutes et côtières. Le calcul flottant utilise une
  implémentation portable pour fixer les arrondis Windows et Linux.
  Sur le témoin individuel 768/2026101010 à six joueurs, la case (120, 187)
  vaut 113 en Rust et 114 en R4 après relaxation et détail. La CI vérifie
  cet écart précis et compare toutes les autres cases par empreinte.
- Dans l’onglet Îles, « Contours » affiche les groupes et « Relief et lacs »
  affiche l’altitude et les bassins intérieurs. Le survol donne le label et
  la hauteur du terrain, ou indique le lac. Le calcul se fait en arrière-plan.
- Prochaine tâche du moteur. Porter la classification par seuils locaux et le
  routage hydrologique, puis brancher le sélecteur au terrain insulaire.
  Les couleurs de l’aperçu représentent les hauteurs et les seuils locaux.

## Étape 16 — terrain, rivières et départs insulaires

- Version d’essai `66bdb7ecd2a83b6dc575a17e23e4901fec100b13` sur `rust-port`.
  [CI Windows réussie](https://github.com/JulienP36/settlers3-mapgen/actions/runs/48247442626).
  Artefact 16257271495 vérifié après téléchargement (empreinte GitHub,
  exécutable PE x64 et fiche d’essai).
- L’aperçu précédent utilisait la source individuelle à points milieux
  (`large_islands_r21`). Elle reste disponible sous « Îles individuelles —
  relief ondulé ». Le préréglage individuel R4 (`large_islands`) utilise le
  simplex sans front à coût positif. Les îles d’équipe conservent le front
  et leur calibration selon la superficie.
- Les seuils de montagne et de neige sont appliqués par île. Le routage
  Amélioré reprend le balayage natif avec la politique R4 de score,
  d’égalité et de débit des embouchures. Les essais de secours utilisent
  des flux séparés sur les îles manquées. Les rivières orphelines sont
  retirées après les transitions, puis les départs sont choisis sur la
  grille au même stade que la R4.
- Treize témoins R4 de 256 à 768 vérifient la classification, le terrain
  après routage, les marqueurs et variantes, les raccords, les positions,
  les domaines candidats et l’état du PRNG. Le témoin individuel 768,
  graine 2026101010, donne six départs dans l’aperçu Linux.
- L’onglet Îles garde Contours et Relief et lacs. Terrain affiche les rives,
  les rivières et les départs. Le survol indique le terrain et sa hauteur.
  Le calcul est effectué en arrière-plan.
- Prochaine tâche du moteur. Porter l’enchaînement des bonus de départ,
  des familles de terrain et du contenu insulaire, puis les validations
  finales. Les positions de cette étape précèdent les bonus et le contenu.

## Étape 17 — contenu et contrôles des îles Legacy

- Version d’essai `7681622113e113e110ea1fb4b3d5dcec0f99d7d5` sur `rust-port`.
  [CI Windows réussie](https://github.com/JulienP36/settlers3-mapgen/actions/runs/48293171022).
  Artefact 16277248484 vérifié après téléchargement (empreinte GitHub,
  exécutable PE x64 et fiche d’essai).
- Aperçu testé sous Linux sur le préréglage individuel 768, graine
  2026101010, avec six départs, six mini-marais et onze contrôles réussis.
- Les trois géographies disponibles suivent le préréglage Legacy de la R4.
  Le mini-marais est le seul bonus de départ activé par ce préréglage.
  Sa forme vient du plan natif dans un domaine de travail. Le placement
  respecte la masse terrestre du joueur et la sélection de civilisation
  Asiatiques ou Choisir. Le terrain réservé et ses abords sont protégés.
- Les familles de terrain reprennent le flux natif des rivières. Le profil
  insulaire distribue les minerais selon Legacy et les poissons selon sa
  distribution uniforme, puis place les objets natifs avec dégagement.
  Le moteur contrôle les départs après les écritures finales.
- Neuf témoins vérifient les sept grilles de `island-content.csv` (réservation,
  terrain, hauteur, objets, ressources, drapeaux et accessibilité).
  La sortie texte vérifie les deux états du PRNG, les mini-marais par slot,
  les positions et onze contrôles regroupés de la R4. Comme dans la R4,
  le témoin ondulé 768, graine 42, deux joueurs, signale que le nombre
  de masses terrestres finales diffère du nombre d’îles demandé.
- « Contenu » affiche la carte finale. « Terrain » montre la grille avant
  les bonus, utilisée pour le choix des départs. Le panneau Civilisations
  permet de tester l’éligibilité au mini-marais.
- Restent les autres profils de génération, les bonus optionnels et
  l’export EDM/MAP.

## Étape 18 — génération, inspection et export de la carte

- Priorité validée par Julien. Le panneau commun « Génération » produit et
  inspecte les cartes Legacy Classique et insulaires. La carte est affichée
  avec ses départs et contrôles, puis exportable sans modifier la session.
  La R4 fixe le comportement. Companion éclaire le rendu et les interactions,
  le wiki et autres projets apparentés documentent les mécanismes du jeu.
- L’export reprend les scaffolds R4, la préparation United des hauteurs,
  les métadonnées joueurs, la miniature MAP RGB555, l’alignement et le
  checksum. L’EDM de test permet un résultat avec départs incomplets,
  l’EDM vide en retire tous. Le MAP normal demande des départs complets.
- Huit cas R4 concordent au niveau des grilles avant export, des positions
  et des fichiers complets. La CI rouvre les fichiers avec le lecteur
  Rust. Le bouton d’ouverture utilise l’association Windows. Le joueur
  peut également sélectionner le fichier dans l’éditeur ou le jeu.
- L’ouverture dans les applications Settlers III reste à essayer sur
  un poste Windows équipé. Suivre la fiche d’essai du ZIP.
- Suite validée. Génération standard Amélioré et Continental moderne,
  puis inspection, Custom, session/configurations/lots, archétype,
  SAV et finition.

## Périmètre MapGen et Analyst

- MapGen couvre la génération, l’inspection et la comparaison de cartes
  fixes. Il conserve les diagnostics de génération, les graphiques par carte
  et l’import SAV avec inspection à l’instant sauvegardé et conversion vers
  une nouvelle carte selon le contrat existant de `docs/MAP_EXPORT.md`.
- Analyst couvre la lecture d’une partie complète, la chronologie et les
  graphiques qui évoluent avec l’instant affiché. Companion sert de
  référence pour la réactivité du rendu, les panneaux et les interactions.
- La parité entre applications concerne les interactions utiles et le sens
  des mesures réellement comparables. Sur une carte neuve, un gisement
  décrit une ressource disponible. Dans une partie, un stock décrit un
  état du joueur à un instant donné. Conserver cette distinction dans
  les libellés, unités et couleurs.

## Première tranche

1. Lire l’EDM 768 de référence en Rust. Comparer la grille, les départs
   dans leur ordre d’origine et les pixels de la vue globale à la R4.
2. Afficher la carte au centre avec zoom, déplacement et lecture de la case
   sous le curseur. Réutiliser la texture pendant la navigation. Ajouter
   un panneau Custom avec les contrôles existants de Minerais, Poissons
   et Arbres pour représenter la densité réelle de l’interface.
3. Produire un ZIP d’essai Windows via GitHub Actions sur la branche de
   portage. Vérifier le zoom, le défilement et le redimensionnement avec
   la même carte affichée, puis reprendre les retours sur l’agencement.
4. Étendre le port à partir des cas R4. Comparer les contrôles de validité,
   les grilles, départs, sorties et profils existants. Pour Classique,
   contrôler également l’ordre des tirages et les états intermédiaires.
   Garder le calcul hors du fil de l’interface et mesurer les générations
   complètes sur les cas de référence.

## Références mesurées pour la première tranche

Archive R4 du 30 novembre 2026, SHA-256
`520777344e2625ed9ebad57d87cbfa546e81ded57e1e7f00db4f135256b1bba9`.
Les valeurs suivantes sont vérifiées avec `read_area`, `read_starts` et
`render_square_base` de la R4. Le raster RGB est carré, en vue globale,
sans projection ni marqueurs. Les empreintes portent sur les octets bruts
du fichier, de la grille ou du raster, respectivement.

Repères d’inspection pour `1-768-Echappee.edm`, coordonnées `(x, y)`
exprimées en cases. À `(100, 300)`, tous les canaux de la grille R4 sont
`[25, 16, 0, 255, 0, 0]`. À `(300, 100)`, ils sont
`[0, 7, 0, 255, 1, 0]`. Les deux premiers départs retournés par la R4
sont `(204, 562)` et `(538, 173)`.

| Fichier existant | Taille | Départs lus | SHA-256 fichier | SHA-256 grille R4 | SHA-256 RGB R4 |
|---|---:|---:|---|---|---|
| `tests/fixtures/imported_goods_r49/1-768-Echappee.edm` | 768 | 12 | `775e6a30681200f4c891a7b8ba055fa6d555b2c71a44db87ad1a63ef5ee3af3d` | `5e2f04ee1ad90b2cf09da630edd0af00e8c448f367a24f4e1164c28b43e2c216` | `70cffb09b24e1782d94f548457d8b0405b6c272632752ae13618d8c5568a9d04` |
| `tests/fixtures/imported_map_r50/Wokkel.map` | 640 | 4 | `73f6a338dfddc8d9cc3f4ef5d5a47d741a8cbef7d1399f0d8b408b575dba0707` | `a70b9d09f250c9c02210820bc367354356ccb48d167ee6ccf41b74951e421c0f` | `bb7907719d95888f6575a0742da6e0b438baf8956ec1cc162420d9c0831b2d89` |
