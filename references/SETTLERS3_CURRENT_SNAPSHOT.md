# Settlers III MapGen — snapshot courant

État de travail le 9 décembre 2026 : **portage Rust, contours et départs insulaires**.
Référence de comportement : **2.1 DEV_1_R4 locale**.
Dernière version publiée : **2.0 STABLE**, issue de DEV11 validée.

## Publication et preuves

- DEV11 : c9a3cc79ad41dd75613a74dc99cc6c61faf65cc8, CI 41263715908 PASS.
- Main/STABLE : b51607683a31b4d642d5adb06a8391e379dd3476, CI 41265692484 PASS.
- Tag annoté v2.0 sur le commit main ; Release : https://github.com/JulienP36/settlers3-mapgen/releases/tag/v2.0.
- Branche rc supprimée après publication réussie, sur autorisation explicite.
- Deux ZIP publics : sources avec BAT, hors references/ ; portable x64 avec EXE et _internal.
- GitHub affiche les empreintes des deux ZIP publics. Les rapports techniques ne sont pas joints à la Release.
- Détails vérifiés : release_notes/V2_0_PUBLICATION_20261101/publication_verified.json.

Julien a autorisé la clôture DEV11 et toutes les opérations de publication.
Le portable R15 avait été construit et essayé sous Windows ; retour global
positif après les essais demandés. Les scénarios individuels ne sont pas tous
détaillés. Le build final est reconstruit et qualifié depuis son commit STABLE.
Le parcours éditeur→réexport→jeu avait été confirmé à la clôture DEV10.
Aucune nouvelle attestation exhaustive de jeu/éditeur n’est inventée.

## Révision locale et prochaine étape

- Décision Julien du 8 décembre : MapGen passe à un portage complet en Rust,
  interface et moteur, sans Python dans l’application livrée. Premier écran
  en `egui/eframe`, dans la continuité de Companion. La R4 reste le point
  de comparaison. Suivi dans `SETTLERS3_RUST_PORT.md`.
- Étape 1 validée sous Linux et Windows : lecteur EDM/MAP et rendu global carré en Rust
  sur `rust-port`, commit `afa2672adc6c16bac0c9c8b97fc8c059f7cdbe56`.
  La grille et le raster RGB concordent octet par octet avec la R4 sur les
  deux cartes de référence. Les 16 départs concordent dans leur ordre d’origine.
  CI Windows 47982848980 réussie. Suivi dans `SETTLERS3_RUST_PORT.md`.
- Premier visualiseur Rust sur `rust-port` (`fdadc23eef3ad7302223cb1271c799f50fc8fcd7`).
  Échappée 768 s’ouvre directement avec zoom, déplacement, projections et
  inspection des cases. Custom affiche Minerais, Poissons et Arbres, avec
  réglages de session et défilement indépendant.
- Candidate Windows x64 construite et contrôlée par le run 47984874207,
  artefact 16133979741. Le ZIP contient l’EXE portable et la fiche d’essai.
- Julien accepte le premier écran Windows le 8 décembre et autorise la
  suite. Retour général, sans mesure de fluidité.
- Premier bloc de génération Classique sur `rust-port`
  (`4839ed0b565690f22c788786a90e7b6397db8e9c`). Les hauteurs brutes et
  normalisées sont identiques à la R4 sur cinq cas. La vue Relief permet
  de choisir taille et graine et de retrouver le cadrage de la carte importée.
- Candidate Relief Windows x64 : CI 47986374084 réussie, artefact 16135625505.
  Le ZIP contient l’EXE portable et la fiche d’essai du relief.
- Julien confirme sur son poste Windows la sensation de calcul instantané
  de la première candidate Relief et donne le feu vert pour la suite.
- Sculpture et relaxation Classique sans miroir sur `rust-port`
  (`5625dc59d3b83bd95c1489e8331d7bf1938062f5`). La vue Relief compare
  les quatre champs de hauteurs, de Brut à Relaxé.
- Candidate Windows x64 avec sculpture et relaxation : CI 47988241186
  réussie, artefact 16134818895 téléchargé et contrôlé.
- Classification primaire Classique sans miroir sur `rust-port`
  (`65b9b0c8cf6c9f9b762c2e4efd064cc255565c7c`). La vue Terrains
  utilise la palette R4, le survol montre les hauteurs et l’identifiant
  primaire. Sept cas concordent avec la R4 sur les grilles et le RGB.
- Candidate Terrains Windows x64 : CI 48100529706 réussie, artefact
  16187161578 téléchargé et contrôlé.
- Routage natif des rivières Classique sans miroir sur `rust-port`
  (`706d35cc944df660ed362ad3e06e4ceb6c2ef2fe`). La vue Rivières
  se compare à Terrains. Sur sept cas, terrain, RGB, marqueurs,
  variantes, compteurs et PRNG concordent avec la R4.
- Candidate Rivières Windows x64 : CI 48106299122 réussie, artefact
  16187908021 téléchargé et contrôlé.
- Transitions structurelles Classique sans miroir sur `rust-port`
  (`084b32e824580c74bb5a6c6493a86e8b69804412`). La vue Transitions
  affiche côtes, profondeurs, raccords de roche et de neige. Sept
  comparaisons terrain/RGB/PRNG réussies et deux témoins indépendants.
- Candidate Transitions Windows x64 : CI 48108067475 réussie, artefact
  16188804522 téléchargé et contrôlé.
- Julien a essayé la candidate Transitions le 8 décembre et donne le feu
  vert pour continuer. Il demande de privilégier le portage des fonctions,
  avec une refonte du design plus tard.
- Surface Classique sans miroir sur `rust-port`
  (`6a6fe32511c2990580839edd65969ac023806c0b`). Familles de terrain,
  variantes et bordure finale contrôlées sur sept cas.
- Candidate Surface Windows x64 : CI 48113422289 réussie, artefact
  16193030438 téléchargé et contrôlé.
- Objets, minerais et poissons Classique sans miroir sur `rust-port`
  (`0b62609104136fe901fd3c4f4250e5e936aaa9de`). Sept cartes identiques à
  la R4 pour les objets, drapeaux, ressources, rendu, compteurs et PRNG.
  Deux cas recoupent la sortie complète de `generate_primary_terrain`.
- CI Windows réussie, run 48144563132. L’artefact 16207237272 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Départs natifs Classique sans miroir sur `rust-port`
  (`b86cba8f63f7bc28b2afef38e9e56b9598c65dfb`). Le rendu montre les repères sur la carte avant
  création des villes. Sept cas R4 et six témoins natifs vérifient les
  coordonnées, slots désactivés, PRNG et effets simulés des villes.
- CI Windows réussie, run 48150772393. L’artefact 16209188630 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Miroir natif Classique sur `rust-port` (`eac10f1150cefbfe8f333fccf3cd89e7a6223a4e`).
  Les trois modes sont raccordés de la relaxation à la sélection des
  départs. Dix-huit cas concordent avec la R4. Les témoins indépendants
  couvrent la relaxation et les trois modes de sélection groupée.
- CI Windows réussie, run 48178902896. L’artefact 16225227742 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Automatique, Éloignement, Équilibré et Par équipes sur terrain Classique
  continental (`e07a80301c3679ce535994f05cfa0fce33995ba7`). Le nouveau menu conserve Classique
  par défaut. Équilibré choisit les positions avant les objets et vérifie
  les dégagements finaux. Dix-neuf cas concordent avec la R4.
- CI Windows réussie, run 48223757045. L’artefact 16247038447 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Contours et calibration des Îles individuelles et par équipe
  (`16e088c71dbfa475dbeb3342002eb07b6e8323d5`). Onze témoins R4 sont identiques. Le
  sélecteur dédié concorde sur six grilles étiquetées de la R4, incluant
  les groupes inégaux. L’onglet Îles affiche la géographie avant lacs.
- CI Windows réussie, run 48236556348. L’artefact 16252701454 a été téléchargé
  et vérifié (SHA-256 GitHub, exécutable PE x64 et fiche d’essai).
- Relief et lacs des Îles individuelles et par équipe. Douze cas R4
  concordent pour les labels après lacs. Les hauteurs finales présentent
  un écart d’une unité sur une case de l’un des douze témoins.
  L’onglet Îles permet de basculer entre les contours et le relief avec les lacs.
- Build d’essai `89caee4500098eb05bc3420cdaaa1ae0afae96d9`, CI Windows
  48240757393 réussie. ZIP Windows x64 téléchargé et contrôlé.
- Terrain insulaire classifié, rivières Amélioré et départs avant les bonus.
  L’aperçu propose le préréglage individuel simplex et conserve la variante
  ondulée de l’itération précédente.
- Build d’essai `66bdb7ecd2a83b6dc575a17e23e4901fec100b13`, CI Windows
  48247442626 réussie. ZIP Windows x64 téléchargé et contrôlé.
- Contenu final des îles Legacy, mini-marais par civilisation, familles de
  terrain, ressources, objets et contrôles. Neuf témoins R4, dont un cas
  ondulé avec une alerte de topologie héritée et reproduite.
- Build d’essai `7681622113e113e110ea1fb4b3d5dcec0f99d7d5`, CI Windows
  48293171022 réussie. ZIP Windows x64 téléchargé et contrôlé.
- Lot 1 de la feuille de route révisée. Écran commun pour générer,
  inspecter et exporter les cartes Legacy Classique et insulaires.
  Huit témoins R4 concordent sur les fichiers EDM/MAP complets.
  Ouverture réelle dans l’éditeur et le jeu à confirmer sous Windows.
- Prochaine tâche. Génération standard Amélioré et Continental moderne.
  Voir l’étape 18 dans `SETTLERS3_RUST_PORT.md`.

- Lecture du 23 novembre : les apports du wiki, de Companion et d’Analyst
  sont recensés dans `SETTLERS3_SISTER_PROJECTS_REFERENCE.md`. Ils aident à
  recouper les observations en jeu sur les joueurs, l’économie et le terrain.

- Décision Julien du 18 novembre : les quatre pistes de revue (découpage
  Custom, séparation calcul/UI, copies/empreintes, boucles natives) sont à
  étudier pour 2.1 et à implémenter dans 2.1 si leurs conclusions sont
  validées. Cadrage dans TODO_MAPGEN, sans validation implicite de R2.


- R2 : entretien interne autorisé par Julien. Cartes et statistiques
  identiques à R1 dans cinq configurations comparées. Candidats minéraux,
  comptages et surbrillances optimisés ; callback de progression libéré et
  chargement des préférences numériques malformées fiabilisé.
- Revue : `../docs/CODE_REVIEW_2_1_DEV1_R2.md`.
- R3 : l’inspecteur et le rendu partagent le diagnostic « Départs valides »,
  qui évite les champs du sélecteur Classique. La colorisation et les
  miniatures utilisent des tables indexées. Sprite lune de Julien intégré.
  Comparaison R2/R3 et suite locale dans RELEASE_VALIDATION.md.
  Essai Windows attendu. Le rivage, les marais et la réactivité des lots
  restent dans le TODO.
- R4 : le délai du zoom n’est plus repoussé par chaque entrée. Le rendu
  réutilise l’aperçu composé et l’ancrage existant. Mesures Tcl/Pillow dans
  RELEASE_VALIDATION.md, essai Windows attendu.
- Qualification locale : 1452 tests couverts après reprise ciblée du contrôle
  documentaire, 4 skips Tk ; smokes et autotest PASS. Essai Windows attendu.

- Continental : ajustement global facultatif des seuils montagne/neige selon
  l’amplitude saisie. Case désactivée par défaut ; valeurs manuelles restaurées
  en décochant. Les calculs insulaires restent séparés.
- Amélioré : corrige les quotas négatifs après arrondi ; les allocations
  valides sont conservées. Cas `0x50: 0/-1` reproduit et corrigé sur seed
  1596900407 avec un profil de test, 768, 13 joueurs, départs Par équipes.
- Essai Windows attendu ; voir la feuille `DEV_CANDIDATE_NOTES.md`.
- Départ trop pentu : reproduire avec la carte ou sa configuration avant de
  retoucher le placement. Aucun changement de l’algorithme de départs en R1.

## Génération et contrats conservés

- Maximum 768×768 ; tailles >768 et Petites îles abandonnées.
- Moteurs Legacy/Classique et Upgraded/Amélioré indépendants, presets par le contrat Custom.
- Quatre archétypes : Classique natif, Continental moderne, Îles individuelles, Îles par équipe.
- Relief insulaire adapté à chaque contour réel ; Continental sans adaptation
  insulaire automatique. Référence des archétypes : `SETTLERS3_DEV8_ARCHETYPE_CURRENT.md`.
- Quotas par support compatible ; option de prorata OFF restaurée, profils sauvegardés conservés.
- Départs : Auto, Éloignement, Équilibré, Îles, Par équipes, Classique ; nations/équipes séparées.
- Filtre vert = éditeur/jeu, jaune = jeu seul ; bâtiments/colons/piles/claims hors filtre.
- Équipes indépendantes exportées séparément ; « ? » tire les équipes selon seed.
- Fair/Équilibré compare minerais et espacement, sans garantie par île ni ressources exclusives.
- Îles par équipe conserve les alliés sur la même île, avec placements insulaires compatibles.
- Presets globaux avec sources et masques embarqués ; seed facultatif, JSON unique.
- Lots : 1–4 variantes, copie d’ouverture figée ; Custom contextuel indépendant, réversible.
- Générateur/archetype détaillés communs au lot, pas quatre éditeurs complets.
- SAV→nouvelle carte conserve les données prises en charge, sans bâtiments/unités/événements de partie.
- Génération, ressources et sprites inchangés fonctionnellement lors de la promotion DEV11→STABLE.

## Données, ressources et discipline

Préférences/configurations/masques : %APPDATA%/Settlers3MapGen ; exports dans output
près du programme. Portable : décompresser entièrement puis lancer l’EXE,
garder _internal. Aucun Python ni téléchargement de dépendances requis à l’exécution.
Téléchargements de versions manuels ; updater supprimé. Aucun visuel inventé.
Dessins/sprites de Julien conservés, ICO multi-tailles issu des dessins 16/64.

Hashes protégés :
- config/legacy_768_v1.json : bdd091afeafcce88aa558d656e6d2728d101440368642e0c50568821d3f25c85
- data/SETTLERS3_NATIVE_768_STATIC_LIBRARY_v1.npz : fbc43b2bba99f995c659753ef423656dfd3b61df8308cc186a7cae72b5db3d4d

Lire PROJECT_WORKFLOW, REFERENCE_INDEX et le TODO avant reprise. Avant génération
ou formats natifs : SETTLERS3_PREGEN_READ_FIRST.md et références ciblées.
Pas de main/tag/Release ni réécriture d’historique sans autorisation explicite.
Les références restent dans les ZIP privés de reprise, hors Git et sources publiques.

## Reports

Lisibilité Diagnostic, futur onglet Départs/Joueurs et équipes en lot, améliorations
supplémentaires des lots et nouveaux archétypes après 2.0. Stats 2 après 2.1.
Éditeur avancé de formules et icône intermédiaire dessinée par Julien ultérieurs.
Périmètres historiques : index, docs/DEV_11_CHECKPOINT.md et CHANGELOG.
