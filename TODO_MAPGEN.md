# Settlers III MapGen — TODO

> Roadmap orientée **travail restant**. Reprise : PROJECT_WORKFLOW, index et
> snapshot courant. DEV10 complète validée le 13 octobre 2026 ; publication sur dev autorisée.

## Lot R64 — UI et imports SAV

- [x] Validation visuelle Windows R64 : tooltips bien placés et faux récifs
  terrestres absents des SAV chargés (Julien, 13 octobre).

- [x] R64 — corriger la position des tooltips : affichés loin de la souris, en haut
  à gauche de l'écran (retour Windows Julien). Revalider visuellement après fix.
- [x] R64 — rendre le catalogue d'objets contextuel format/terrain dans le rendu et
  les stats SAV : récifs carte 111–114→runtime 13–16 sur eau ; chantier 112/113
  sur terre. Préserver IDs bruts ; ne pas inventer la signification 111/114 terrestres.
- [x] R64 — conserver séparément objet courant byte 7 et original byte 14 ; cycles de
  croissance/abattage/cultures selon références et preuve, sans reconstruire
  le terrain initial depuis l'objet original.
- [x] R64 — vérifier le filtre terrain+objets SAV : marqueurs de chantier ignorés en
  tant que construction, sans réintroduire bâtiments/colons/piles/claims.
- [x] R65 — conversion SAV→nouvelle carte avec objets contextuels, starts, nations et alliances. Copie SAV inchangée.
- [x] R65 — lot validé par Julien ; partie générée en cours fonctionnelle. Fichiers SAV exacts et parcours éditeur non précisés.
- [x] Hydrologie : cas256/seed20260921 et trois autres seeds conformes avec Amélioré dans les deux moteurs ;28 tests dédiés PASS. Classique natif conservé, point clôturé.

## Historique clôturé — v1.9 (non prescriptif)

Historique dans CHANGELOG, history/ et bilan DEV9. R63 placements validée ;
Îles individuelles, Îles par équipeR 59 et ContinentalR 62 validés. Les anciennes
cases R35–R50 de validation de filtres/relief sont remplacées par ces retours,
sans inventer une validation en jeu de chaque ancien fichier exact.

## DEV10 — clôturée (bilan dans docs/DEV_10_CHECKPOINT.md)

- [x] R66 — test de connectivité hérité recadré sur Amélioré ; Classique natif inchangé.

- [x] Parcours éditeur→réexport→jeu confirmé déjà testé par Julien le 13 octobre.
  Fichiers/seeds exacts non précisés ; aucune attestation exhaustive inventée.
- [x] Évaluer bruit Custom par équations : faisable, essai numérique256/768 et intégration audités ; référence SETTLERS3_NOISE_FORMULA_REFERENCE.md.
- [x] V1 Formule autorisée par Julien et implémentée R66.
- [x] R66 — implémentation Formule validée pour la 2.0 par Julien après essai ;
  aucun défaut signalé, sans attestation individuelle de tous les scénarios.
- [x] Sprites reçus intégrés et contrôlés : quatre civilisations, cadenas et
  drapeau des départs. Auto-test du 13 octobre : 52 sprites présents, PASS.
- [x] Prochain lot cadré : bilan de clôture DEV10, contrôle du parcours éditeur,
  consolidation des livrables ; pas de nouvelle fonctionnalité Formule.
- [x] Bilan DEV10 consolidé ; checkpoint complet et push explicitement autorisés.

## Build Windows DEV10 — maintenance

- [x] Conditions du test desktop et cycle de vie Tcl corrigés ; CI isolée sans
  supprimer de tests. Contrôles locaux PASS, applications/natif inchangés.
- [x] Build Windows confirmé : 1306 tests et 4 subtests PASS, smokes PASS,
  portable construit et auto-test figé PASS. Run 38467559806 ; voir RELEASE_VALIDATION.

## DEV11 — clôturée et validée le 1er novembre 2026

Bilan : docs/DEV_11_CHECKPOINT.md. Push complet et publication 2.0 explicitement autorisés.

Checklist de clôture active : docs/RELEASE_2_0_CHECKLIST.md.
- [x] R15 : revue documentaire et ordre de qualification Windows clarifiés.

- [x] R12 : lots et sprites acceptés pour la passe 2.0 par Julien le 29 octobre ; ajustements éventuels en 2.1.
- [x] R13 : corriger le plantage de finalisation des lots et traduire les contraintes de départs insulaires.
- [x] R13 : intégrer les dessins soleil/lune 20px fournis par Julien sans retouche.
- [x] R13 acceptée par Julien le 31 octobre ; correction des lots et sprites validés pour cette passe.
- [x] R14 : dernière capture des lots avec A/B intégrée sans retouche ; README FR/EN actualisés.


Décision du 14 octobre 2026 : aucune étape RC. Développement, corrections,
qualification du portable et essais utilisateur restent sur `dev` avant STABLE.
Le lot équipes/audit est autorisé le 14 octobre. Les autres sujets restent
des propositions ; Stats 2 conserve son échéance après 2.1.

- [x] R1 — équipes « ? » : nombre réglable (2 par défaut), tirage déterministe,
  effectifs équilibrés, équipes manuelles et joueurs « − » conservés ; GUI,
  lots, aperçus et exports reliés. Étape validée par Julien le14 octobre.
- [x] R1 — audit des surfaces sur 12 cartes : minerais/poissons adaptés au support ;
  quotas arbres/pierres/décors à la surface totale. Pas de saturation arbres/pierres
  mesurée ; aucun recalibrage automatique dans ce lot. Voir docs/DEV11_SURFACE_AUDIT.md.
- [x] DEV11 R3 — case globale de prorata des quotas, cochée par défaut ; OFF
  reprend la surface totale de carte. Pas de révision dédiée à cette seule case.
- [x] DEV11 R4 — retour Julien : case sans effet sur base Classique à100%. OFF
  active les remplacements globaux Custom ; ON garde les familles natives
  inchangées. Essai GUI ON/OFF réel reproduit et corrigé ; validation utilisateur
  R4 validée par Julien le 18 octobre : case fonctionnelle, quotas meilleurs.
- [x] DEV11 R4 — îles par équipe : même référence terre/océan corrigée que le
  Continental, gain atténué par nombre d’îles. Budgets solo/Continental conservés.
- [x] R3 — départs par équipes validés par Julien sur plusieurs essais le 18 octobre.
- [x] R5 — calibration indépendante sur la surface réelle de chaque contour
  insulaire avant les lacs, îles individuelles et par équipes ; aperçu et
  classification des deux moteurs utilisent les seuils locaux.
- [x] R5 — Continental sans adaptation insulaire automatique ; amplitude manuelle conservée.
- [x] R5 — défauts Amélioré, section Générateur : désert 50 %, boue 50 %.
  Réglages des profils enregistrés conservés ; validation utilisateur R5 à venir.
- [x] R6 — résolution des valeurs insulaires hors Tk, aperçu différé hors onglet,
  résultats obsolètes invalidés dès changement ; fluidité validée par Julien
  le18 octobre : lag disparu et paramétrage possible pendant l’aperçu.
- [x] Mini-audit Équilibré : 14 cartes / 92 départs, validité et espacement
  conformes sur cet échantillon ; aucune correction urgente proposée.
  Limites rivières/expansion et absence de quota par île documentées dans
  docs/RELEASE_2_0_SCOPE.md. Prochaine étape : brainstorm réorganisation UI.
- [x] Placement manuel et futur onglet Départs reportés après 2.0 ; inclure
  l’affectation de la même équipe à plusieurs joueurs. Périmètre à cadrer ensuite.
- [x] Aucun nouvel archétype avant l’après-2.0. Conserver les idées : deux
  continents, péninsules, détroits, mers intérieures, quasi-atoll.
- [ ] Préparer directement STABLE sur `dev` : portable, préférences et données utilisateur,
  intégrité et documentation/captures réelles, sans branche RC.
- [x] Reports bonus/minerais vérifiés contre le code : extension du forçage
  configurable (`center_extension_limit`, défaut 34), bonus gemmes/soufre et
  tooltips minéraux/bonus déjà présents ; ne pas les réimplémenter depuis un vieux TODO.

- [x] R12 — lots : archétype Classique disponible ; copies contextuelles du générateur/archétype
  personnalisés présentes uniquement si actives à l’ouverture, allers-retours conservés.
  Réglages communs visibles, équipes/civilisations copiées, requêtes figées pour cache/génération.
- [x] R12 — quatre drapeaux et nouvelle pipette fournis par Julien intégrés sans retouche.
- [x] R12 — README FR/EN recentrés sur la 2.0 ; captures Windows R11 récentes intégrées.
- [x] Passe lots/sprites acceptée en R13 ; capture finale Windows fournie le 31 octobre et intégrée en R14.

## Fonctionnalités à planifier — sans échéance attribuée

- [x] R7 — presets complets dans l’onglet Configurations : générateur/archétype,
  taille, joueurs, civilisations, équipes, départs, miroir et seed facultatif.
  Collection locale auto-enregistrée ; import/export JSON unique avec masques.
  Validé par Julien le 19 octobre 2026 après essai : fonctionnement satisfaisant.
- [ ] Revoir une liste de configurations dans l’en-tête seulement lors d’un
  futur remaniement global ; aucun emplacement réservé pour le moment.

- [x] R8 — regroupe Validations, Pipeline et Métadonnées sous Diagnostic.
  Trois sous-onglets ; Statistiques reste directement accessible.
  Nom validé par Julien ; organisation provisoire acceptée par Julien le 22 octobre 2026.
- [ ] Après 2.0 : améliorer la lisibilité des trois vues Diagnostic : résultats
  structurés, libellés compréhensibles, problèmes/avertissements/informations
  distingués, causes et conséquences expliquées ; conserver le détail technique
  accessible pour approfondir, au lieu de restituer les processus internes bruts.

## Surveillance conditionnelle — ne bloque pas DEV10

- Reprendre les rares îles pauvres en montagne seulement avec un nouveau seed
  reproductible ; les archétypes déjà validés restent conservés.
- Surveiller les îles longues et fines : une surface importante peut masquer
  une faible largeur ; pas de règle supplémentaire sans cas reproductible.
- Intégrer de nouveaux sprites seulement à réception de nouveaux assets.

## Formats et recherches restantes — hors clôture DEV10

- [ ] Tokens d'empreinte non couverts et champs inconnus : audit non-terrain EXE.
- [ ] Bloc 9 live/SAV : registre de piles probable, records 14 octets vs 8 en MAP/EDM ;
  valider types/quantités/index en capturant création/mouvement/consommation.
- [ ] Valider la taille directe candidate contre la taille en jeu avant de
  remplacer l'heuristique ; flags byte 10 et lien registry bytes 2–3 restent partiels.
- [ ] Ne pas généraliser aux builds EXE non identifiés par hash ni aux capacités
  des tables à partir d'un simple compteur observé.
- [x] Équipes aléatoires « ? » implémentées R1 ; « − » = groupes natifs distincts.
- [ ] Terrains d’expansion et placements manuels : cadrage ultérieur.
  Algorithme de départs par équipes inscrit explicitement dans la 2.0 ci-dessous.

## v2.0 — reconstruction native Legacy, puis Custom

La **reconstruction complète des pipelines** est le périmètrev 2.0. Les moteurs
Legacy/Upgraded indépendants et les presets Custom sont implémentés ; histoire
dans CHANGELOG. Natif protégé, mineraisv 7 no-gap, géographie d'abord et bonus
hors quotas sont conservés. Maximum 768 ; Petites îles abandonné ; Archipel hors 2.0.

- [x] DEV11 R3 — choix **Par équipes** : chaque équipe de son côté, alliés
  espacés, sans attraction vers un centre commun ; effectifs pris en compte,
  sans imposer une superficie par joueur. Contrats insulaires conservés. Qualification/essai utilisateur R3
  distincts ; tirage des équipes « ? » reste le lot R1.

## Portage Rust — décision du 8 décembre 2026

**Priorité actuelle — parité complète avec la R4.** La progression par lots
est suspendue. Reprendre tous les parcours existants et à porter, en préservant
les capacités disponibles. Voir `references/SETTLERS3_AUDIT_PARITE_RUST_R4_20261210.md`.
La disposition A à deux rangées est approuvée et implémentée pour essai.
Évaluer séparément fonctionnement, parité et validation à l’usage.

- [x] Disposition A sur deux rangées validée visuellement par Julien.
- [ ] Réexport d’un EDM/MAP ouvert : valider les fichiers de conversion
  dans l’éditeur et en jeu, avec deux alliances sur Îles par équipe.
- [x] Maquettes Rust des 17 figures approuvées par Julien le 11 décembre.
- [ ] Valider le premier rendu Rust sous Windows : barres verticales, palettes
  R4, descriptions au survol, liaison à la vue, export PNG et comparaison A/B.
  Le centre d’export complet reste à reprendre.
- [x] Maquettes Rust de Session approuvées par Julien.
- [ ] Valider sous Windows le stockage persistant, les limites, la reprise des
  imports et des générations, ainsi que la comparaison A à D à cadrage commun.

**12 décembre — reprise ergonomique, maquettes validées par Julien.**

- [x] Base des maquettes : écran principal, graphiques défilants, Session
  à écran unique, stockage repliable, sélection multiple, menus contextuels,
  glisser-déposer, comparaison et préférences d'affichage.
- [ ] Valider la candidate ergonomique Windows : zoom d'interface natif et
  option DPI Windows, séparateur redimensionnable, dialogues natifs,
  historique (tri, renommage, actions groupées), quatre emplacements permanents,
  permutation et raccourcis, graphiques en colonne et trois densités.
- [x] Maquettes compactes Session et échelles de graphiques validées par Julien
  le 13 décembre ; implémentation conforme réalisée et testée sous Linux.
- [x] Candidate ergonomique R2 validée globalement par Julien le 14 décembre
  (retour Windows positif ; éventuels ajustements mineurs à l’usage).
- [ ] Session : quand Julien fournira le sprite punaise 16 × 16 transparent,
  remplacer le carré d’épinglage par ce sprite, dans une colonne dédiée
  triable et les actions d’épinglage. Faible priorité.
- [x] Centre d’export : les trois maquettes du 14 décembre validées par Julien,
  implémentées (carte, analyses, sélection Session). Formats cumulables,
  récapitulatif, conflits, préférences, PNG, rapports et comparaison.
- [x] Centre d’export validé fonctionnellement par Julien sous Windows le 14 décembre.
- [x] Fenêtres natives indépendantes pour Session et les trois centres d’export :
  dimensions et positions mémorisées, redimensionnement libre, carte principale
  accessible. Retour global positif de Julien et feu vert pour Configurations.
- [x] Maquettes Configurations (collection, enregistrement, import) approuvées
  par Julien le 15 décembre ; implémentation Rust réalisée.
- [x] Configurations : retour Windows global positif de Julien, avec capture
  de trois profils R4 importés (deux personnalisés signalés à porter).
- [ ] Reste à qualifier individuellement sous Windows les parcours qui ne
  sont pas attestés par ce retour global.
- [x] Maquettes Génération par lots acceptées globalement : quatre lignes,
  aperçu, états, seed commun et comparaison A–D.
- [x] Projection des aperçus Lots approuvée : sprites Companion 16 × 16 seuls,
  choix commun initialisé depuis la carte principale, puis indépendant.
- [x] Lots Rust implémentés : 1–4 requêtes standards, base figée, cache,
  annulation de la file, aperçus et affectations A–D synchronisées.
- [x] Julien approuve les maquettes de parité des aperçus Lots/Session.
- [x] Aperçus interactifs Rust : loupe à cinq états, survol différé, fenêtre
  épinglée, déplacement, molette, fermeture, taille mémorisée, marqueurs
  réglables et contour canonique des départs.
- [x] Candidate Aperçus (`1a8929f`, build Windows livrée) jugée satisfaisante
  par Julien le 15 décembre ; validation globale, sans recette individuelle
  attestée de chaque interaction.
- [x] Générateur Rust : maquettes Grille et Liste latérale approuvées.
  Le sélecteur est mémorisé dans l’onglet. Les huit sections partagent leur
  état d’ouverture et la navigation défile jusqu’à la section choisie.
  Sprites de Julien, dont la rivière du 16 décembre, le rocher et le champignon.
- [ ] Essayer les deux dispositions natives sous Windows. Minerais et Poissons
  sont modifiables depuis chaque mode. Une modification sélectionne
  Personnalisé ou le profil standard correspondant aux réglages obtenus.
  Rivières est raccordé au traceur et à la collection, avec le défaut de
  l’archétype, le choix Classique/Amélioré et le taux de 0 à 500 %.
  Terrains raccorde les cinq familles secondaires aux brosses natives et
  à la collection. Arbres raccorde les quotas, pousses, palmiers et forêts
  aux deux moteurs. Pierres de construction raccorde le quota, le stock
  actif et les groupes. Décorations raccorde les 17 taux, les récifs et
  le placement sur variantes d’herbe. Le mini-marais de départ est réglable
  sur les archétypes insulaires et enregistré dans les configurations.
  Les forêts et pierres de départ sont placées avant les objets globaux,
  avec quotas additionnels, réglages communs de placement et diagnostics.
  Les zones minérales insulaires se règlent par minerai avec formes
  hexagonale et organique, et trois modes de répartition. Les bonus
  lacustres et le placement non insulaire restent à porter.
- [ ] Raccorder les deux choix Personnalisé
  indépendants dès le portage effectif de leurs paramètres.
- [ ] Raccorder la collection Rust aux futurs paramètres Custom, bonus,
  archétypes, masques et formules dès leur portage ; relire les profils R4
  préservés.
- [ ] Parité des champs avancés du rapport R4 : compléter les statistiques
  encore absentes du noyau Rust (détails des composantes, voisinage et
  métadonnées spécifiques). Les rapports Rust exportent les métriques
  disponibles avec leur propre schéma versionné.
- [ ] Import SAV : afficher dans les formats disponibles après portage du
  lecteur Rust. Le glisser-déposer actuel couvre EDM et MAP.
- [x] Accord Julien pour reprendre la roadmap après la validation globale
  de l’ergonomie R2. Ordre immédiat : Export, puis Configurations et Lots ;
  détails de recette individuels encore ouverts lorsqu’ils ne sont pas attestés.

- [x] Étape 0 : fixer le périmètre, la reprise GitHub, les références R4 et
  la provenance du futur jeu de sprites.
- [x] Étape 1 — lecteur EDM/MAP et rendu global carré. Parité R4 confirmée
  sur Échappée 768 et Wokkel 640, pour la grille, l’ordre des départs et le
  raster RGB. Premier commit `afa2672` sur `rust-port`.
- [x] Étape 2 — premier écran `egui/eframe` avec zoom, déplacement, inspection
  des cases et panneau Custom dense. Navigation vérifiée sur un bureau Linux.
- [x] Étape 3 — ZIP d’essai Windows x64 produit et vérifié par GitHub Actions
  sur `fdadc23` (run 47984874207, artefact 16133979741).
- [x] Premier écran Windows accepté par Julien le 8 décembre (retour général).
- [x] Porter le semis, le raffinement et la normalisation Classique, avec
  aperçu des hauteurs à graine et taille réglables. Parité R4 sur cinq cas.
- [x] Porter sculpture et relaxation Classique sans miroir, puis comparer
  hauteurs, terrain temporaire et état du PRNG à la R4.
- [x] Porter la classification primaire Classique sans miroir et comparer
  les grilles, le rendu RGB et l’état du PRNG à la R4.
- [x] Porter les rivières Classique sans miroir et vérifier le terrain,
  les marqueurs, les variantes et le PRNG à la sortie du routage natif.
- [x] Porter les transitions structurelles Classique sans miroir après le
  routage (côtes, profondeurs et raccords de relief).
- [x] Porter les familles de terrain Classique sans miroir, leurs variantes
  et la normalisation de la bordure extérieure.
- [x] Porter les objets, minerais et poissons Classique sans miroir.
  Grilles, rendu et PRNG identiques à la R4 sur sept cas.
- [x] Porter le sélecteur de départs natif Classique sans miroir et ses
  effets de simulation. Repères par joueur dans l’aperçu.
- [x] Porter les trois modes miroir natifs du relief aux départs Classique.
- [x] Porter Automatique, Éloignement, Équilibré et Par équipes sur le
  terrain Classique continental. La sélection Équilibré précède les objets.
- [x] Porter les contours des Îles individuelles et par équipe, leur
  calibration avant les lacs et le sélecteur de départs sur grille étiquetée.
- [x] Porter le relief et les lacs intérieurs des deux archétypes insulaires,
  avec relaxation native et détail des plaines. Aperçu à côté des contours.
- [x] Classer le terrain insulaire par seuils locaux, porter les rivières
  Amélioré, les raccords et les départs avant les bonus. Port du profil
  standard des Îles individuelles et conservation de sa variante ondulée.
- [x] Enchaîner le mini-marais, les familles de terrain, les ressources et
  les objets des préréglages insulaires Legacy. Contrôles sur la carte finale.
- [x] Lot 1 — écran de génération commun, inspection et export EDM/MAP
  des moteurs déjà portés. Essai réel Windows, éditeur et jeu attendu.
- [x] Lot 2 — génération standard. Les moteurs Classique et Amélioré
  couvrent Classique, Continental et les deux archétypes insulaires, avec
  départs, exports et tirage reproductible des équipes. Ouverture en jeu
  et dans l’éditeur à confirmer sous Windows.
- [ ] Lot 3 — interface et analyse prêtes pour essai Windows. Les 16
  graphiques sont liés à la carte, incluant composantes, voisinage,
  distances et percentiles. Les calques Territoires, Chemins, Cultures
  et Carte thermique sont disponibles sur le périmètre EDM/MAP.
  Le masque initial provenant directement d’un SAV reste au lot 7.
- [ ] Lot 4 — générateur Custom et bonus optionnels.
- [ ] Lot 5 — historique, comparaison A/B, configurations et lots.
- [ ] Lot 6 — archétypes personnalisés, formules et masques.
- [ ] Lot 7 — lecture SAV et conversion en nouvelle carte.
- [ ] Lot 8 — préférences et finition de l’interface, puis qualification.
  R4 fixe la parité fonctionnelle. Companion et le wiki complètent les
  références de rendu, d’interaction et de règles du jeu.
  Voir `references/SETTLERS3_RUST_PORT.md`.
- [ ] **Faible priorité, idéalement lors de la qualification du lot 8** — étudier
  un export de captures de diagnostic inspiré de Companion. Un ZIP local
  regrouperait la fenêtre telle qu’affichée, des PNG des panneaux et vues clés
  (Génération, calque actif, Départs valides, Graphiques, Diagnostic), et un
  rapport avec version, taille de fenêtre, échelle d’affichage, thème, carte et
  graine/réglages quand disponibles. Première passe limitée à MapGen et au
  contexte nécessaire à la reproduction. Étendre ensuite aux panneaux complets
  et variantes hors écran si le besoin se confirme, en préservant la page, les
  replis et le cadrage de l’utilisateur. Utile aussi pour les revues de maquettes
  et les écarts visuels Windows. Montrer une maquette du bouton et du contenu
  du ZIP avant implémentation.
  [Référence Companion](https://github.com/JulienP36/settlers3-companion/blob/86ac3de3d7ef6c8f143d556a04101c9d267a6f9d/src/capture.rs).

## v2.1 — travaux de la référence Python

- [x] R3 : intégrer le sprite lune redessiné par Julien le 23 novembre 2026.

- [ ] R2 — passe interne d’optimisation prête pour essai Windows : candidats
  minéraux, comptages, survol des graphiques, préférences et callback de
  progression. Bilan : docs/CODE_REVIEW_2_1_DEV1_R2.md.
### Études techniques prévues pour 2.1 — décision Julien du 18 novembre

Les quatre pistes issues de la revue R2 font partie du travail à étudier pour
la 2.1. Après validation de leurs conclusions, les améliorations retenues
seront implémentées dans cette version. Leur inscription ne vaut pas
validation de la solution technique ni validation utilisateur de R2.

- [ ] Découpage du contrôleur Custom : définir les responsabilités et les
  interfaces, puis extraire progressivement les blocs retenus.
- [ ] Séparation calcul/interface : étudier le cycle des tâches, les échanges
  avec Tk, la fermeture et l’annulation avant de déplacer les calculs.
- [ ] Copies de configurations et empreintes : mesurer le coût avec masques,
  puis proposer une réduction compatible avec la mutabilité des données.
- [ ] Boucles natives coûteuses : mesurer les options d’accélération et
  établir l’équivalence des cartes, départs et flux aléatoires.

Chaque étude doit préciser le bénéfice attendu ou mesuré, le coût, les risques
et les critères de non-régression. Pas d’optimisation sans intérêt démontré.
Les moteurs Classique et Amélioré restent indépendants ; leurs résultats
doivent être conservés. Détails techniques : docs/CODE_REVIEW_2_1_DEV1_R2.md.

- [x] R3 : rapport « Départs valides » partagé entre inspecteur et rendu,
  calcul de validité sans champs de sélection et tables de couleurs indexées.
- [ ] R3 : valider sous Windows la vue Départs valides, le rendu et le sprite
  lune avec les scénarios de DEV_CANDIDATE_NOTES.md.
- [ ] R4 : vérifier sous Windows le zoom continu à la molette et au curseur,
  le déplacement et le redimensionnement de la vue. Le signalement R3
  reproduit une temporisation déjà présente en R2.
- [ ] Pistes moteur mesurées le 24 novembre : limiter l’extraction des
  formes de marais de départ à leur rectangle, et examiner le parcours
  HEX6 commun de distance au rivage. Qualifier le gain sur la génération
  complète selon la revue R2.

- [ ] Correction locale Amélioré : le quota global par minerai ne peut plus
  devenir négatif ni attribuer un reliquat au soufre désactivé. Cas signalé :
  Continental 768, 13 joueurs, seed 1596900407, départs Par équipes, Custom.
  Correction des arrondis distincte du problème de pose sur support morcelé.

- [ ] Continental : essai utilisateur de l’ajustement facultatif des seuils
  montagne/neige à l’amplitude manuelle, préparé localement. Décocher restaure
  les seuils saisis. L’adaptation à la taille des îles reste séparée.
- [ ] Continental : reproduire le retour en jeu sur un départ légal mais trop
  pentu et peu propice à la construction. Comparer les zones constructibles
  accessibles autour des départs sur la même carte. Si le défaut est confirmé,
  évaluer une préférence de placement ciblée en conservant les règles de
  validité, l’espacement et le Classique natif.

- [x] Audit issu de DEV8 (20 septembre, R29/R30), repris en DEV11 R1 : docs/DEV11_SURFACE_AUDIT.md.
- [x] DEV11 R2 — quotas par supports implémentés ; référence médiane de cinq
  Continental768/12P, arrondi fractionnaire par seed et estimations explicites.
  Validation utilisateur R2 en attente. Passes natives conservées.
- [x] DEV11 R2 — décors Custom/Legacy : remplacement à la granularité des
  sous-familles modifiées, familles inchangées conservées. Essai utilisateur attendu.


- [ ] Lire le todo personnel de Julien au débutDEV 1 ; le demander s'il manque.
- [ ] Fiabiliser pose minérale Amélioré sur montagnes morcelées, quotas/supports
  légaux conservés ; repli insulaire n'est pas correction générale.
- [ ] Réglage boutons sprite+texte / sprite+tooltip / texte.
- [ ] Tester personnalisation des couleurs joueurs ; aucune mise en œuvre actuelle.
- [ ] UI responsive/rafraîchissements/clignotements : passe avec mesures si requis.

## Mise à jour dédiée Statistiques (Stats 2) — après v2.1

- [ ] Distances centres/bordures, alliés/adversaires ; valeurs actuelles conservées.
- [ ] Contenu, organisation, visuels interactifs : inventories, familles runtime,
  distributions et références corpus ; cadrage au démarrage, pas chantier immédiat.
- [ ] Joueurs/stocks, entités filtrées (slots 255 libres/recyclés), bâtiments et
  progression : champs observés vs hypothèses explicités. Ne pas déduire chantier
  définitivement bloqué depuis un seul instantané ; santé de siège reste inconnue.
- [ ] Graphiques→Vue, légendes/clic persistant, multi-cartes 3+ si utile.
- [ ] Réévaluer Comparaison/A-B, labelsJ 1–J 20, loupe/inspecteur près du curseur.
- [ ] RésolutionPNG et carte topographique/classes d'altitude éventuelles.
- [ ] Garder deux rayons configurables pour ressources proches.

## ENDGAME et idées sans échéance

- [ ] Hors 2.0, bien plus tard : éditeur de formules dédié, inspiré de l'éditeur
  de masques, avec visualiseur et explications améliorées. V1 R66 acceptée.

- [ ] Mode éditeur après générateur : modifier uniquement données comprises,
  placement des unités/bâtiments/piles avec validité distincte de terrain+objets.
- [ ] Replay par instantanés : tick du jeu, pause/vitesse, réutilisation d'indices,
  événements courts manqués ; aucune resimulation exacte promise sans ordres/RNG.
- [ ] Formes/espacement de forêts et groupes de pierres, poissons/lacs bonus
  plus paramétrables seulement si besoin établi.
- [ ] RelireDE/ES, packs langues/thèmes et commandes rebindables.
- Nombre de zones par minerai : déprogrammé indéfiniment ; reprendre seulement
  sur demande explicite. Pixel art manuel dédié à planifier.

## Publication 2.0 autorisée — sans étape RC

- [x] Fonctionnalités gelées ; ressources/exports/settings et données utilisateur de recette qualifiés,
  intégrité et lancement sans dépendances à télécharger ; ZIP source et Windows portable.
- [x] Présentation courante des README français/anglais actualisée en R14/R15 ;
  historique détaillé conservé dans CHANGELOG et les références du ZIP.
- [x] Captures réelles et icônes acceptées ; About/Topics vérifiés le 1er novembre.
- [x] Notes et snapshot synchronisés avant promotion DEV10 ; nom sans suffixe R.
  Publication sur dev autorisée ; main/tags/releases exigent instruction explicite.

## Décisions de clôture — 20 octobre 2026

- [x] R9 — ancien lanceur/script de mise à jour retirés, documentation actualisée.
  Aucun check automatique, notification, téléchargement ou remplacement en un clic.
  Téléchargement manuel GitHub ; futur bouton manuel dans À propos sans échéance.
- [x] Portable Windows R15 construit, rapports PASS et essai accepté le 1er novembre : lancement direct .exe avec icône, sans installation
  de Python ni téléchargement de dépendances ; pas de lanceur .bat inutile.
- [x] R10 — quatre BAT source/build examinés et conservés : lancement, dépendances,
  installation de Python et compilation. Code retour du lanceur de build corrigé ;
  aucun BAT dans le portable. Détails : docs/WINDOWS_LAUNCHERS.md.
- [x] R9 — dessins 16×16 et 64×64 retrouvés et intégrés, ICO multi-tailles.
- [x] Répartition acceptée le 27 octobre : petite pour 16/20/24, grande pour 32 et plus.
- [ ] Plus tard : Julien dessinera une version intermédiaire de l’icône ;
  non bloquant pour la 2.0, aucune modification artistique à produire ici.
- [x] Passe d’essai Windows R15 acceptée globalement : petite/grande version selon
  l’affichage réel ; vérifier Explorer, raccourcis, fenêtres, Alt+Tab, barre des
  tâches et Gestionnaire des tâches là où Windows permet cette présentation.
- Suppression de rc : étape automatique du workflow 2.0 après publication réussie ;
  autorisation reçue, pointe protégée contre un changement concurrent.
- [x] R11 — audit source entre versions : chemins communs, préférences, configurations
  et masques ; corrige l’oubli du filtre de départs dans la sauvegarde GUI.
- [x] Passe de conservation des données du portable R15 acceptée globalement par Julien le 1er novembre ; détails des cas individuels non précisés.

## Invariants

HEX 6, transitions et profils Legacy/Upgraded séparés ; inconnus restent inconnus.
Aucune image inventée. SAV copié inchangé. La documentation n'est pas une
implémentation ; validations automatiques, Windows et en jeu restent distinctes.

