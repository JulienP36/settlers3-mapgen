## Portage Rust — Aperçus interactifs — 15 décembre 2026

Miniatures Lots et encart Carte sélectionnée de Session : loupe à cinq états,
survol différé transparent, aperçu épinglé en fenêtre native, changement de
carte sans recréer la fenêtre, déplacement et redimensionnement à la molette.
Taille préférée persistante. Réglages indépendants des marqueurs et cercles ;
contour calculé depuis les offsets canoniques du territoire initial.
Candidate Windows `1a8929f` jugée satisfaisante par Julien le 15 décembre
(validation globale ; pas de recette individuelle attestée).

## Portage Rust — Génération par lots — 15 décembre 2026

Fenêtre indépendante à géométrie mémorisée pour une à quatre variantes.
Base de génération figée, seeds commun et individuels, file séquentielle,
réutilisation du cache de Session et annulation des tâches en attente.
Aperçus réels, projection commune locale avec les deux sprites de Companion,
affichage de la carte et affectations A–D synchronisées avec Session.
Les modes et archétypes standards sont disponibles ; les profils personnalisés
effectifs restent à raccorder à leur portage.

## Portage Rust — Configurations — 15 décembre 2026

Collection locale JSON persistante, onglet avec recherche, état actif/modifié,
chargement séparé de Générer, seed facultatif, vingt choix de civilisations et
équipes, enregistrement/remplacement/renommage/suppression et aperçu de fusion.
Import R4 sans perte des données ; seuls les préréglages reconnus et compatibles
avec le moteur Rust actuel sont chargeables. Les profils personnalisés sont
conservés pour la suite du portage. Fichier Rust distinct du fichier Python.
Retour Windows global positif de Julien, avec capture de profils R4 importés.

## Portage Rust — Fenêtres auxiliaires — 14 décembre 2026

Session et les trois centres d’export disposent de fenêtres natives indépendantes,
redimensionnables et maximisables, avec dimensions et positions mémorisées.
La carte principale reste accessible. Chaque export conserve les données de
la carte ou de la sélection présentes à son ouverture.

## Portage Rust — Centre d’export — 14 décembre 2026

Exports multiples EDM/MAP et PNG de carte, JSON/CSV des statistiques Rust,
sélection des graphiques PNG et comparaison, export groupé depuis Session.
Sélecteur de dossier natif, noms prévus, conflits confirmés et préférences.
Les écrivains EDM/MAP existants sont réutilisés ; rapport versionné Rust.
Essai utilisateur Windows attendu.

## Portage Rust — Ergonomie R2 — 14 décembre 2026

Candidate validée globalement sous Windows par Julien. Session compacte,
glisser-déposer avec aperçu, indicateurs de tri, aperçu large de la carte
sélectionnée, badges de comparaison A–D et échelles de graphiques ajustées.
Le centre d’export complet est le prochain lot à cadrer.

## 2.1 DEV_1_R4 — 30 novembre 2026

Les coups de molette et le curseur de zoom actualisent la carte pendant
le geste. Le rafraîchissement réutilise l’aperçu déjà composé et le point
d’ancrage courant.

## 2.1 DEV_1_R3 — 25 novembre 2026

La vue Départs valides réutilise le diagnostic de l’inspecteur pour le
rendu et calcule la validité native sans évaluer la qualité des départs.
Les tables indexées accélèrent la colorisation de la carte et des
miniatures. Le bouton de thème utilise le nouveau sprite lune de Julien.

## 2.1 DEV_1_R2 — 18 novembre 2026

Revue transversale et entretien interne sans nouvelle fonctionnalité.
Réutilisation ordonnée des candidats minéraux, comptage vectorisé des
composantes et des canaux de statistiques, calcul ciblé des surbrillances.
Libération du callback de progression et valeurs numériques de préférences
invalides remplacées par leurs défauts. Clés/imports redondants nettoyés.
Bilan, mesures et limites : docs/CODE_REVIEW_2_1_DEV1_R2.md.

## 2.1 DEV_1_R1 — 10 novembre 2026

Première révision locale de la 2.1. Continental peut ajuster les seuils
montagne/neige à son amplitude manuelle. L’option est désactivée par défaut
et sa désactivation restaure les seuils saisis. Amélioré répartit correctement
le reliquat des quotas minéraux lorsque les arrondis ordinaires ne permettent
pas une répartition valide.

## 2.0 STABLE — 1er novembre 2026

Nouveau socle de génération natif/Classique, modes Amélioré/Personnalisé,
archétypes Continental/Îles individuelles/Îles par équipe, éditeurs de relief
et masques, configurations complètes, équipes/départs, lots/cache/A-B,
sprites du propriétaire et premier portable Windows sans installation.
Import EDM/MAP/SAV et export EDM/MAP ; plafond 768, mises à jour manuelles.
Détails et limites : docs/RELEASE_2_0.md. DEV11 et recette Windows acceptés ;
publication finale autorisée. Aucun nouvel algorithme entre DEV11 et STABLE.

## 2.0 DEV_11 — 1er novembre 2026 (checkpoint complet)

Clôture globale et publication autorisées par Julien. Équipes/secteurs/quotas,
presets complets, Diagnostic, lots contextuels, sprites, conservation des données
et portable Windows validés selon docs/DEV_11_CHECKPOINT.md. Code fonctionnel
R15 conservé, métadonnées sans suffixe, publication STABLE préparée séparément.

## Validation du portable DEV11 R15 — 1er novembre 2026

- Construction Windows de Julien : SELFTEST et QUALIFICATION PASS ; ZIP et SHA-256 vérifiés.
- Passe d’essai du portable acceptée globalement par Julien, aucun défaut signalé.
- Bilan DEV11 prêt pour validation globale ; aucune modification de code/version ou publication.

## 2.0 DEV_11_R15 — 31 octobre 2026 (revue documentaire)

- Actualise VERSIONING, provenance des captures et présentation GitHub ; retire les anciens statuts de travail devenus périmés.
- Ajoute docs/RELEASE_2_0_CHECKLIST.md : étapes accomplies, build local Windows avant clôture DEV11, CI après push du checkpoint complet, publication STABLE séparée.
- Génération et comportement applicatif inchangés ; version et ressource Windows générée synchronisées. Aucun EXE, branche, push ou réglage GitHub modifié.

## 2.0 DEV_11_R14 — 31 octobre 2026 (documentation)

- Remplace la capture des lots par le PNG Windows R13 final fourni par Julien, sans retouche : résumé commun, cache et affectations A/B visibles.
- Actualise les légendes FR/EN et consigne l’acceptation de la passe R13 ; DEV11 reste ouverte.
- Code fonctionnel, génération et sprites identiques à R13 ; seules les métadonnées de version changent. Aucun EXE, branche ni push.

## 2.0 DEV_11_R13 — 29 octobre 2026 (candidate locale)

- Corrige `request` hors portée à la fin d’un lot ; métadonnées restaurées depuis chaque résultat.
- Traduit les incompatibilités de départs insulaires dans les quatre langues, ligne du lot et rapport ; trace technique originale conservée.
- Intègre les sprites soleil/lune 20px fournis par Julien, sans retouche.
- Passe R12 acceptée pour la 2.0, sous réserve du défaut ensuite signalé ; DEV11 reste ouverte, portable Windows à qualifier, aucun push.

## 2.0 DEV_11_R12 — 28 octobre 2026 (candidate locale)

- Complète les archétypes des lots avec Classique natif et Continental moderne distincts.
- Conserve les copies du générateur et de l’archétype personnalisés présentes à l’ouverture ;
  choix contextuels indépendants, allers-retours sans perte, réglages communs explicités.
- Fige configurations, civilisations et équipes pour la génération/cache de chaque tâche.
- Intègre les quatre drapeaux 18×18 et la pipette 24×24 fournis par Julien, sans retouche.
- Réécrit les README FR/EN autour de la 2.0 et des captures Windows récentes ;
  ancienne présentation et captures v1.8 conservées en références historiques.
- Aucun changement de génération, aucune branche ni push. Essai Windows et capture Batch finale à venir.

## 2.0 DEV_11_R11 — 27 octobre 2026 (candidate locale)

- Vérifie les chemins et la conservation des préférences, configurations et masques entre versions.
- Corrige le filtre des départs valides : sauvegardé dès sélection et conservé lors des autres changements de préférences.
- Documente changement de dossier/version, sauvegarde du dossier utilisateur et fichiers de sortie.
- Génération et dessins inchangés ; aucun push ni nouvelle branche. Windows réel reste à qualifier.

## 2.0 DEV_11_R10 — 27 octobre 2026 (candidate locale)

- Vérifie les quatre lanceurs BAT : rôles distincts, tous conservés dans les sources.
- Corrige le code retour du lanceur de compilation après succès.
- Distingue lancement source et portable dans les README FR/EN.
- Consigne la répartition des deux icônes acceptée ; dessin intermédiaire reporté, non bloquant 2.0.
- Aucun changement fonctionnel applicatif, aucune branche créée ni push.

## 2.0 DEV_11_R9 — 23 octobre 2026 (candidate locale)

- Retire l’ancien lanceur/script de mise à jour et les mentions actives associées.
- Conserve les deux dessins de Julien, 16×16 et 64×64, avec ICO multi-résolutions.
- Ajoute l’identité Windows stable avant création des fenêtres, pour le regroupement.
- Prépare la qualification du portable autonome et la conservation des données.
- R8 acceptée provisoirement ; aucun push, aucune modification de génération.

## 2.0 DEV_11_R8 — 21 octobre 2026 (candidate locale)

- Regroupe Validations, Pipeline et Métadonnées dans Diagnostic, avec trois
  sous-onglets traduits à chaud ; Statistiques reste directement accessible.
- Consigne les décisions de fin 2.0 et la future lisibilité des diagnostics.
- Contenu et génération conservés. R7 validée ; essai Windows R8 à venir.
- Aucun push.

## 2.0 DEV_11_R7 — 19 octobre 2026 (candidate locale)

- Nouvel onglet Configurations pour conserver et réutiliser tous les réglages
  de génération, y compris équipes/civilisations, compositions et masques.
- Seed facultatif (OFF par défaut), chargement sans génération et indication
  des réglages modifiés sans écraser les configurations enregistrées.
- Collection locale autosauvegardée ; import/export de toute la collection dans
  un seul JSON, fusion sans écrasement et suffixes pour les noms identiques.
- Génération et réactivité R6 conservées. R7 validée par Julien le 19 octobre 2026 après essai ; aucun push.

## DEV11 R4 — activation des quotas Classique et budget des îles d’équipe

## 2.0 DEV_11_R6 — 18 octobre 2026 (candidate locale)

- Corrige les blocages R5 à la sélection des îles et aux changements taille,
  joueurs et seed : valeurs effectives calculées par le worker, jamais dans Tk.
- Hors onglet Archétype : calcul différé ; sur l’onglet, demande temporisée,
  anciens résultats invalidés immédiatement et seule la dernière demande publiée.
- Une demande complète annulée reste à reprendre ; bascule automatique/manuelle
  attend une valeur effective correspondant aux paramètres actuels.
- Génération et calibration R5 conservées. Fluidité R6 validée par Julien
  le18 octobre : lag disparu, paramétrage fluide pendant l’aperçu ; aucun push.

## 2.0 DEV_11_R5 — 18 octobre 2026 (candidate locale)

- Relief : calibration indépendante par surface réelle de chaque île avant les
  lacs, seuils locaux partagés par aperçus et génération ; plages effectives UI.
- Continental : aucune adaptation automatique héritée des îles, réglages manuels conservés.
- Amélioré : défauts Générateur désert/boue à 50 %/50 %, valeurs enregistrées conservées.
- Départs par équipes et quotas validés par Julien ; TODO presets complets consigné.
- Validation Windows R5 à venir ; aucun push.

Décocher le prorata active les remplacements Custom même aux pourcentages100%
sur base Classique ; case ON et familles inchangées restent natives. Les îles
par équipe reprennent la référence continentale terre/océan corrigée, atténuée
par nombre d’îles. Budgets du Continental et des îles individuelles conservés.
Qualification dans DEV_CANDIDATE_NOTES.md ; aucun push.

## DEV11 R3 — placement par secteurs et option de quotas (16 octobre2026)

Nouveau choix Par équipes dans GUI/lots/CLI : équipes chacune de son côté,
alliés espacés, préférences montagne/rivière ; préserve les contrats insulaires.
Case globale « Adapter les quotas aux terrains compatibles », cochée par défaut,
OFF = quotas selon surface totale. Sérialisation/migration des profils et
estimations explicites en quatre langues. Classique natif et bonus conservés.
Qualification et essai utilisateur dans DEV_CANDIDATE_NOTES.md ; aucun push.

## DEV11 R2 — quotas selon supports et décors Custom (14 octobre2026)

Les quotas d’objets Amélioré et des remplacements Custom utilisent désormais
leurs supports compatibles au lieu de la surface totale de carte. Référence
médiane de cinq Continental768/12P ; arrondi fractionnaire par seed pour les
rares objets. Bonus par joueur et tentatives natives conservés. Stocks de pierres
liés aux ancres actives posées et à la moyenne réglée. Les décors Custom/Legacy
ne désactivent que les sous-familles modifiées. Estimations des pierres : support
réel d’une carte compatible ou référence estimée identifiée, en quatre langues.
Candidate locale à tester, qualification dans DEV_CANDIDATE_NOTES.md.

## DEV11 R1 — équipes aléatoires et audit des surfaces (14 octobre 2026)

Étape R1 validée par Julien le14 octobre ; DEV11 reste ouverte.
Départs par équipes ajoutés au TODO2.0 ; brainstorm quotas accepté, sans code. Joueurs… propose « ? » et
un nombre d’équipes (2 par défaut). Tirage reproductible par seed, équilibrage
des seuls joueurs « ? », alliances fixées et indépendants conservés. Même
résolution en GUI, lots, aperçus et CLI ; cache distingue le nombre demandé.
Export MAP/EDM avec groupes résolus et renumérotation native habituelle.

Audit des surfaces sur 12 cartes : ressources adaptées aux supports ; quotas
arbres/pierres/décors encore liés à la surface totale, sans recalibrage dans R1.
Voir docs/DEV11_SURFACE_AUDIT.md. Classique natif et géographies conservés.

## Maintenance DEV10 — build Windows validé (13 octobre 2026)

Build : https://github.com/JulienP36/settlers3-mapgen/actions/runs/38467559806
Code testé : `1ab194929af008d451d3be9623892361881ac08e`.

Le runner était en 1024×768 alors que les tests demandent jusqu'à 1800×1000.
Le bureau CI est désormais préparé en mode supporté 1920×1080 ; les tests
conservent le minimum normal 1080×720, le défilement sur les deux axes et
l'assertion de clic réelle. Les contrôles Custom partagent un interpréteur Tcl
réel par module, avec callbacks nettoyés. Chaque test créant une racine Tk est
exécuté dans son propre processus. La cause native des chargements successifs
Tcl/Tk n'est pas annoncée décodée ; aucune suppression ou tolérance d'échec.
Application, génération, presets, données et assets identiques au checkpoint.

Résultat Windows : 1245 tests de régression + 57 Custom/Tcl + 1 desktop +
3 messages = **1306 PASS**, **4 subtests PASS**, aucun échec ni skip.
Smokes : 36 validations Upgraded, 21 Legacy et checksum binaire PASS.
Portable construit ; auto-test de l'exécutable figé PASS (status et frozen
contrôlés par le script de build). Artifact `11850938652` publié avec ZIP,
SHA-256 et rapport SELFTEST.

ZIP : `SETTLERS3_MAPGEN_V2_0_DEV_10_WINDOWS_X64.zip`
SHA-256 : `377f311216bb2444358f3057edf7a5fe48293344de105ba2f8ddbb26ad4affd5`.
Les logs des tentatives précédentes restent dans GitHub Actions et l'historique
Git. DEV10 reste le checkpoint fonctionnel validé, sans nouvelle version Rx.

# DEV10 — checkpoint validé, issu de R66

Le 13 octobre 2026, Julien valide Formule pour la 2.0, confirme avoir déjà testé
le parcours export EDM→éditeur→réexport MAP→jeu, et autorise explicitement le
push de R66 en tant que DEV10 complète. Aucun blocage fonctionnel restant.
Les fichiers/seeds exacts du parcours manuel ne sont pas précisés.

## Périmètre livré

- Finitions UI, masques et sprites utilisateur ; tooltips corrigés.
- Relief adaptatif insulaire, Îles individuelles et Îles par équipe au prorata
  des effectifs ; lacs intérieurs, montagnes réparties et espacement des alliés.
- Nouveau Continental issu de la grande île, calibration terre/océan et
  départage des directions de rivières Amélioré. Classique reste natif.
- Audit des placements et filtres jeu/éditeur (vert/jaune), terrain seul ou
  terrain+objets ; import/export cohérents, équipes indépendantes par défaut.
- Préparation native des exports EDM/MAP, maximum 768 ; import SAV contextuel
  et conversion SAV→nouvelle carte sans restaurer le setup de partie.
- Source Custom Formule V1 : expressions bornées, exemples, erreurs locales,
  source principale/fusions et sauvegarde du profil.

## Validation

Les étapes géographiques, filtres, tooltips/SAV et Formule ont été acceptées
par Julien ; jeu fonctionnel confirmé et parcours éditeur confirmé testé.
Qualification R66 : 1304 PASS distincts consolidés, 2 skips, aucun échec restant
sur les contrôles exécutés ; suite générale et finitions ciblées séparées.
Huit générations des exemples livrés et roundtrip EDM/MAP contrôlés.
Contrôle final : 16 tests de métadonnées/packaging/maintenance PASS ; auto-test
source PASS, 52 sprites présents et hashes protégés exacts.
Les preuves détaillées restent dans les références du ZIP source.

Seules la version du checkpoint, ses métadonnées Windows, le test correspondant
et la documentation changent depuis R66. Aucun algorithme, asset ou preset modifié.

## Reports

Éditeur Formule dédié avec visualiseur et explications : hors 2.0, sans échéance.
Stats 2 : après 2.1. Recherches binaires/runtime et seeds rares : surveillance ou
lots futurs. Tailles >768 et Petites îles abandonnées. Archipel hors 2.0.
Build portable, installation propre, updater et préparation de Release relèvent
de la qualification RC/STABLE ; ils ne sont pas annoncés validés par ce push.

Publication autorisée uniquement sur `dev`, sans suffixe R. Aucun tag ni Release.

---

## Validation utilisateur R66 — 13 octobre 2026

Julien valide l'implémentation Formule pour la 2.0 après essai : elle lui semble
fonctionner correctement. Aucun défaut signalé. Ce retour accepte cette V1 ;
il n'atteste pas individuellement chaque scénario du protocole automatique.

Une interface dédiée, inspirée de l'éditeur de masques, avec visualiseur et
meilleures explications, est reportée hors 2.0, bien plus tard, sans échéance.
Pas de nouvelle fonctionnalité Formule à ajouter à DEV10.

Suite : bilan de clôture DEV10 et consolidation des livrables. Le parcours
éditeur→réexport→jeu reste à documenter séparément ; les validations de R65 et
R66 ne sont pas une attestation de ce parcours exact. Aucun push, tag ni Release.

# 2.0 DEV_10_R66 — source Formule

V1 approuvée : équations bornées utilisant bruits existants et coordonnées, saisie/exemples/erreurs dans source principale et fusions, sauvegarde Custom schema23. Test hydrologique hérité recadré sur Amélioré, algorithmes natifs inchangés. Qualification DEV10_R66_QUALIFICATION ; V1 validée pour la 2.0 par Julien après essai le 13 octobre 2026.

## Hydrologie — décision et contrôle du 13 octobre 2026

Julien demande de conserver Classique strictement natif, sans correction de son
comportement. Seul Amélioré doit éviter le souci observé. Point clôturé sans
modifier les algorithmes ni les tests de l’application.

Profil `continental_landmass_profile()` via alias `continental_legacy_blocks_profile`,
256, seed20260921 : les deux moteurs natifs produisent19 composantes dont1 sans
contact eau ; Amélioré produit16 composantes, toutes reliées à l’eau, sans case
rivière en mer ouverte (au moins5 voisins eauHEX6). Trois autres seeds
20260920/42/2026101010 passent également dans les deux moteurs Amélioré :
8 générations Amélioré conformes au total. Les28 tests dédiés rivières Amélioré
et départage des ex æquo passent, ainsi que2 subtests. Hashes protégés exacts.

Preuves : `hydrology_comparison.json` et `hydrology_tests.txt` dans
`references/dev_notes/DEV10_R65_QUALIFICATION/`. Ces contrôles ciblés suffisent
à clôturer le cas signalé ; pas une preuve universelle pour tous seeds.
L’échec général historique applique une contrainte de connectivité au défaut
Classique ; son périmètre doit être recadré à la prochaine maintenance des tests,
sans altérer l’algorithme natif pour satisfaire cette assertion. Les logs des
anciennes suites restent inchangés, pas de suite générale annoncée verte ici.

## Validation utilisateur — 13 octobre 2026

Julien valide le point R65 et indique : « je suis actuellement sur une partie
générée par notre programme et tout fonctionne correctement ». Lot accepté.
Le retour confirme la partie en cours ; il ne précise pas lesquels des quatre
exports SAV de test ont été ouverts ni le parcours éditeur→réexport exact.
DEV10 reste ouverte. Aucun code fonctionnel changé après validation.
Prochain travail : vérifier le cas hydrologique hérité Classique/Continental
et son équivalent Amélioré, avant de décider si une correction est nécessaire.

# 2.0 DEV_10_R65 — SAV vers nouvelle carte (13 octobre 2026)

Conversion contextuelle, civilisations/alliances conservées et refus avant écriture des IDs incertains. R64 validée par Julien ; validation Windows R65 attendue. Preuves : references/dev_notes/DEV10_R65_QUALIFICATION/.

## Validation utilisateur — 13 octobre 2026

Julien valide R64 : tooltips aux bons endroits et absence de faux récifs sur
terre dans les SAV chargés. Ces deux contrôles visuels sont confirmés sous
Windows. Aucun nouveau résultat éditeur/jeu, export ou hydrologique n'est déduit
de ce retour. DEV10 reste ouverte ; aucun code changé après cette validation.

# 2.0 DEV_10_R64 — tooltips et objets SAV

Les tooltips communs utilisent le pointeur en coordonnées écran, avec repli
au-dessus/à gauche près des bords. Le menu de départs ne s'appuie plus sur
son origine native Windows. Positionnement à confirmer sur le poste utilisateur.

Lecture SAV : objets actuels byte7 conservés ; objet original byte14 stocké
séparément en tableau session-only en lecture seule. Ni restauration des objets
consommés, ni écriture SAV, ni conversion d'export implicite.

Interprétation commune au rendu/compteurs/focus : récifs13–16 sur eau0–7 ;
112/113 terrestres = chantier ; 111/114 runtime inconnus. Croissance224–230,
216–222 et souches208–214 visibles ; animations d'abattage128–207 des variantes
0..4/6 reconnues, variante5 et trous7 restent non confirmés. Couleurs schématiques,
pas sprites du jeu. Le catalogue statique des EDM/MAP conserve son comportement.

Les graphiques décoratifs utilisent une projection dérivée séparée ; leurs
IDs canoniques ne sont jamais réécrits dans la carte et les listes d'objets
conservent les IDs réels. Le filtre terrain+objets ignore les marqueurs de
chantier sur copie, conformément à l'exclusion des bâtiments.

La génération, les presets et rivières ne sont pas modifiés. Export SAV→EDM/MAP
reste un lot séparé. Les distances restent pour Stats2. Maximum768, aucun push
ou EXE modifié. Qualification R64 :1251 tests passent,2 skips et1 échec hydrologique hérité ;
ils ne remplacent pas une validation visuelle Windows ou un lancement de jeu.

> Mise à jour du 13 octobre 2026 : Julien valide R63. Position des tooltips
> incorrecte (loin du curseur, en haut à gauche), à corriger. Cette passe est
> documentaire ; résultats ci-dessous conservés, aucun nouveau test en jeu revendiqué.

## 2.0 DEV_10_R63 — audit des placements et tooltips

Julien valide le nouveau Continental R62 le 12 octobre. Sa vignette de
noisemap a déjà été actualisée en R62. La révision des distances est reportée
à Stats 2, sans changement du graphique. R63 audite les cinq algorithmes de
départ : Auto, Éloignement, Équilibré, Îles, Classique.

Le libellé Îles remplace Îles — seul en FR/EN/DE/ES ; les anciennes valeurs des
lots restent compatibles. Le message de refus de Fair/Classique sur les îles
d'équipe recommandait à tort Équilibré : il recommande maintenant Auto,
Éloignement ou Îles. Tooltips traduits sur le choix principal, les entrées du
menu et le choix de chaque lot, avec explication des limites de chaque mode.
Les couleurs de thème et la langue courante suivent l'infrastructure UI.

66 cas contrôlés en Legacy/Upgraded : 58 générations complètes passent,
8 incompatibilités sont refusées comme prévu. Tailles 256/384/768, jusqu'à 20
joueurs ; affectations insulaires et groupes d'équipe vérifiés. 36 fichiers
EDM/MAP exportés et réimportés : PASS. 77 tests ciblés placements/tooltips
passent. La suite générale reste distincte de cette qualification ; les
anomalies héritées sont consignées dans le dossier de preuves. Les sources de
génération R62/R63 sont identiques par AST, sauf les trois textes de refus.
Hashes protégés et vignettes inchangés. Compilation et auto-test : PASS.

Référence : `references/SETTLERS3_START_ALGORITHMS_REFERENCE.md`. Preuves :
`references/dev_notes/DEV10_R63_QUALIFICATION/`. Candidate locale R63 :
présentation des tooltips à vérifier sous Windows ; aucun EXE ni push modifié.

## 2.0 DEV_10_R62 — calibration mer du nouveau Continental

Le 12 octobre, Julien accepte les rivières R61 et souhaite tester une mer
plus proche de Classique, en conservant les petits lacs du nouveau Continental.
La source `continental_landmass` agrandit son budget de contour avant relief
et lacs : +0 point en 256, +3 en 384, +2,25 en 512, +1,5 en 768 ; interpolation
linéaire entre ces tailles. Les sources Îles par équipe et Îles individuelles
conservent leurs budgets historiques. La correction est indépendante des
joueurs/équipes et ne force pas un quota d'eau final. La règle des lacs selon
la surface, leurs formes et leur recul côtier restent inchangés ; leurs
positions peuvent évoluer avec le nouveau contour. Les unités physiques de
relief et la calibration d'amplitude restent sur leur référence R61.

Comparaison Legacy des trois seeds 2026101204/2026101214/2026101224, eau 0..7
connectée au bord par HEX6, lacs et rivières exclus (pourcentage de toute la carte) :

| Taille | Classique | Continental R61 | Continental R62 |
|---:|---:|---:|---:|
| 256 | 46,05 % | 41,62 % | 41,62 % |
| 384 | 33,74 % | 36,82 % | 33,90 % |
| 512 | 26,38 % | 28,68 % | 26,40 % |
| 768 | 18,17 % | 19,60 % | 18,11 % |

Calibration expérimentale sur un petit échantillon, pas une égalité par seed.
R61 a été mesurée dans les deux moteurs ; R62 est comparée en Legacy et
qualifiée en génération complète dans les deux moteurs. Neuf générations
256..768 jusqu'à 20 joueurs : tous les starts, zéro échec dur. Lacs source
Continental contrôlés : 0/1/3/7 en 256/384/512/768. Roundtrips EDM/MAP en
384 Legacy/Upgraded et 768 Upgraded : PASS. Cinq comparaisons Area+starts
Classique/Îles individuelles/Îles par équipe sont bit-identiques à R61.
L'aperçu et la génération ont des hauteurs identiques dans les contrôles
384/512. La vignette déterministe Continental a été régénérée ; les autres
vignettes sont identiques. Auto-test, compilation et tests ciblés : PASS.
Fichiers natifs protégés inchangés. Preuves :
`references/dev_notes/DEV10_R62_QUALIFICATION/`.

Candidate locale R62 : validation visuelle utilisateur attendue. Suite pytest
complète indisponible (module absent), validation Windows/éditeur/jeu non
remplacée par ces contrôles. Maximum 768 ; aucun EXE ni push modifié.

## 2.0 DEV_10_R61 — départage des directions de rivières Amélioré

Les candidats de même score sont départagés par un classement déterministe
lié au seed, à la position et à l'étape du chemin, aux embouchures et pendant
le tracé. Un meilleur score garde sa priorité. Les filtres côtiers, les hauteurs,
les règles de quantité et les paramètres de longueur sont conservés ; aucun
tirage supplémentaire dans le PRNG natif. Les deux moteurs utilisent la même
politique. Le mode de rivières Classique conserve le choix natif.

Sur trois seeds Continental Upgraded 768, les premiers segments d'embouchures
des lacs orientés sud-est passent de 26/71 (36,62 %) en R60 à 20/81 (24,69 %)
en R61. Ce petit échantillon mesure les premiers segments, pas toutes les
orientations du tracé ; il ne démontre pas une isotropie parfaite. Les chemins
partent de l'eau et remontent le relief, ce qui ne représente pas directement
un écoulement sortant du lac.

Neuf générations complètes Continental/Îles par équipe/Îles individuelles,
256 à 768, jusqu'à 20 joueurs : tous les starts présents, zéro échec dur.
Exports et réimports EDM/MAP de deux cas vérifiés, état initial préservé.
Trois contrôles en rivières Classique : Area et starts identiques à R60.
Contrôles ciblés des égalités, des côtes, du relief et des quantités : PASS.
Compilation et auto-test du paquet : PASS. Les fichiers natifs protégés sont
inchangés. Preuves : `references/dev_notes/DEV10_R61_QUALIFICATION/`.

Candidate locale à comparer visuellement. Suite pytest complète indisponible
(module absent) ; validation Windows/éditeur/jeu attendue. Maximum 768,
aucun EXE ni push modifié. La validation des Îles par équipe R59 reste acquise ;
le nouveau Continental R60 et cet essai R61 restent à valider par l'utilisateur.

## 2.0 DEV_10_R60 — Continental issu du moteur de la grande île

Julien valide l’archétype Îles par équipe (géographie et placement R59) le
12 octobre. Le libellé perd son tiret dans les listes concernées, en quatre
langues, et la source du relief reçoit son aperçu déterministe (équipes 2+2).

La composition « Continental » remplace « Legacy par blocs » et devient le
profil nommé Continental. Classique reste le relief natif ; le moteur d’îles
validé est inchangé. Une seule masse terrestre utilise sa cible physique
continentale : 61,77 % source en 384 et 79,78 % en 768. La forme emploie la
croissance progressive R58. Le relief continu et ses crêtes réutilisent R57,
avec une échelle liée à la superficie (2 à 8 unités physiques, une par environ
60 000 cases), indépendante des joueurs et des équipes. Les petits lacs suivent
également la surface : aucun en 256, un en 384, trois en 512, sept en 768.

La source renvoie un champ commun pour aperçu, génération, fusions et masques.
Elle ne renvoie aucun contrat de départ insulaire : les départs continentaux
restent choisis par l’algorithme sélectionné et les équipes exportées gardent
leur sens normal. Aucun bonus de mini-marais par défaut dans le profil nommé
Continental ; marais naturels conservés, option bonus toujours activable.
Les miroirs natifs du continental sont conservés dans l’aperçu et la génération.

La clé source est `continental_landmass`. Les profils enregistrés avec
`legacy_blocks` / `legacy_derived` migrent vers elle ; la paire de seuils anciens
par défaut 98/125 migre vers 140/200. Les autres seuils sont conservés après la
migration historique de schéma. L’API `continental_legacy_blocks_profile` et la
clé de preset historique sont conservées comme compatibilité de chargement.

Six générations continentales Legacy/Upgraded en 256/384/512/768, jusqu’à 20
joueurs, plus une génération avec les deux miroirs : tous les starts et zéro
échec dur. Roundtrips EDM/MAP vérifiés. Tests de fusions et des quatre modes de
miroir, de migration et d’indépendance joueurs/équipes : PASS. Classique, Îles
individuelles et Îles par équipe gardent chacun leur Area/starts bit-identique
au contrôle R59. Les vignettes proviennent uniquement du code source réel.

Candidate locale R60 : rendu visuel interne vérifié sur les cartes générées ;
validation utilisateur du nouveau Continental attendue. Suite pytest complète
indisponible dans cet environnement. Maximum 768, aucun EXE ni push modifié.
Voir `DEV_CANDIDATE_NOTES.md` et `references/dev_notes/DEV10_R60_QUALIFICATION/`.

## Historique 2.0 DEV_10_R59 — Îles par équipe validées — éviter les départs alliés trop serrés

Le cas fourni, Legacy 768 / 12 joueurs / seed 1241516019 / équipes 3+9, reproduit
exactement les starts du fichier R58. P6 et P11 sont à 50 cases euclidiennes,
soit 40 HEX. Le diagnostic R58 n’utilise aucun repli compact dans ce cas : les
choix successifs favorables aux ressources ont laissé cette paire au minimum
légal. Les starts P1/P3 et P5/P11 sont également proches.

Après la recherche initiale, Îles — par équipe réévalue maintenant l’ensemble
de l’équipe. La somme des déficits quadratiques d’espacement entre alliés guide
des déplacements successifs, en commençant par les joueurs les plus serrés.
La cible de 65 à 130 reste souple ; le minimum éditeur 50 reste inchangé. Le pool
reste borné par l’enveloppe montagne/rivière du placement compact de référence
(+8 sur le pire éloignement et +12 sur la somme). Chaque déplacement doit réduire
strictement la pression totale des paires. Quatre passes maximum, arrêt sans
amélioration ; un placement serré reste autorisé si les alternatives sont mauvaises.

Sur le seed fourni : 12 starts, zéro échec dur ; distance minimale entre alliés
50 → 137,71 cases. P6/P11 passe de 40 à 477 HEX après redistribution. Le diagnostic
`spacing_refined_islands` expose les îles réévaluées. La géographie source R58
reste inchangée ; les bonus et objets suivent ensuite les nouveaux départs.

Le graphe devient « Distance au joueur le plus proche » (FR/EN/DE/ES), avec
rapports texte cohérents. Aucun calcul ni valeur n’est changé : le graphe
mesure encore max(0,distance HEX des centres − 70), sans exclure les alliés.
Les 12 lignes de la carte fournie sont strictement identiques à R58, dont les
zéros P6/P11. Le choix centres/bordures et alliés/adversaires est à réfléchir plus tard.

Onze générations Legacy/Upgraded 384/512/768 passent avec tous leurs starts
et zéro échec dur. Les dix masques sources comparés restent identiques à R58.
Voir les notes candidate et `references/dev_notes/DEV10_R59_QUALIFICATION/`.
Suite pytest indisponible ici ; validation visuelle, éditeur et jeu attendus.
Maximum 768, export et archétype indépendant Grandes îles préservés. Le nouveau
continental proposé reste un sujet suivant ; il n’est pas implémenté dans R59.

## Historique 2.0 DEV_10_R58 — croissance progressive des contours d’Îles par équipe

R57 a été validée par Julien sur les petits lacs, les montagnes réparties et les
départs. R58 remplace la sélection brute du contour, uniquement dans la voie
Îles — par équipe, par un front de croissance à coût positif guidé par le même
champ de bruit et le même garde territorial. Franchir un col ne rend plus
instantanément admissible toute une grosse dépression située derrière.
La préférence est intégrée au calcul source, sans élargissement correctif du
masque terminé. La finition connectée du quota exact reste celle du pipeline.

Les domaines, chenaux et surfaces proportionnelles aux équipes sont conservés.
Les contours changent pour un même seed ; relief, lacs et départs utilisent
ensuite ces nouveaux contours. L’aperçu et la génération partagent ce chemin.
Le signal de potentiel utilise une force de 2 et un coût de déplacement minimal
de 0,45 case ; le graphe emploie huit directions euclidiennes, puis le masque
retenu et les contrôles de composantes restent HEX6. SciPy est déjà une dépendance.

Seed fautif 984499091, Upgraded 768, 12 joueurs en équipes 3+9 : surfaces source
100 477 et 301 429 conservées ; l’annexe sud d’environ 5 500 cases reliée par les
seules plages disparaît. La carte complète possède 12 départs, aucun contrôle
dur en échec, et les roundtrips EDM/MAP conservent Area préparée et starts avec
checksums valides. Aucune garantie universelle de largeur minimale n’est ajoutée.

L’archétype indépendant Grandes îles garde sa construction historique.
Le continental reste une piste pour la suite : réutiliser le moteur physique
de la grosse île en séparant géographie, équipes et placement des départs,
sans bonus de marais imposé par l’archétype. Cette piste n’est pas implémentée.

Dix générations Legacy/Upgraded 384/512/768, dont 20 joueurs, passent tous les
contrôles durs. Treize configurations de masque vérifient proportions exactes
et chenaux ; le contrôle indépendant Grandes îles reste bit-identique à R57.
Voir `DEV_CANDIDATE_NOTES.md` et `references/dev_notes/DEV10_R58_QUALIFICATION/`.
Candidate locale : validation visuelle Windows et essai en jeu attendus ; suite
pytest indisponible dans cet environnement. Maximum 768 et formats inchangés.

## Historique 2.0 DEV_10_R57 — validée sur lacs, relief et départs — petits lacs, relief réparti et départs espacés

« Îles — par équipe » reçoit des bassins plus petits et plus nombreux selon la
surface réelle de chaque île : un par 60 000 cases, au maximum huit, avec une
cible de 0,25 % de l’île par bassin, bornée de 160 à 900 cases. Les centres
restent au-delà de la mi-profondeur depuis la côte et chaque bassin conserve
une large bande de terre avant la mer. Les contours extérieurs et le budget
terrestre proportionnel aux équipes restent ceux de R56.

Sur les îles partagées, la montée côtière du relief utilise une échelle absolue
plafonnée à 40 cases afin de laisser le champ continu former des montagnes
ailleurs qu’au centre. Son niveau moyen est compensé à la source selon le
changement moyen de progression (coefficient empirique 170). Aucun découpage
par joueur ni montagne attribuée à un joueur ; seuils et amplitude utilisateur
restent utilisés dans le calcul source partagé par l’aperçu et la génération.

Les départs privilégient toujours montagne et rivière. Parmi les candidats à
au plus +8 cases HEX6 du meilleur pire éloignement et +12 de la meilleure somme,
le choix favorise un espacement souple de 65 à 130 cases selon la surface par
joueur. La validité, l’emprise, le minimum éditeur de 50 et le repli maximin
restent contraignants. Le résultat complet de l’équipe est comparé à un
placement compact de référence : si le dernier joueur se retrouve trop loin
des ressources, l’équipe conserve ce placement compact. Ce repli est indiqué
par `resource_guard_islands`. Les distances retenues sont exposées en métadonnées.

Huit configurations Legacy/Upgraded, 384/768 et 4 à 20 joueurs passent tous
les contrôles durs avec tous les départs présents. Dans le cas Legacy 768/8,
seed 2026101015 : 7 lacs de 900 cases source au lieu de 3 de 3 529 ; espacement
minimal 138,84 au lieu de 50,04 ; montagnes 16,95 % de la terre au lieu de
13,44 %. Le test 768/20 atteint 96,19 de séparation minimale. Les contours
sources sont identiques sur les huit comparaisons. « Grandes îles » conserve
son Area et ses starts identiques sur le contrôle indépendant.

Candidate locale R57 : compilation, auto-test, tests unittest ciblés et campagne
de générations contrôlés. Roundtrips EDM/MAP : checksum, Area préparée et starts
conservés ; contrôle visuel interne sur un rendu de la carte réelle 384/4. Suite pytest complète indisponible ici (paquet
absent) ; validation Windows, éditeur et en jeu encore attendue. Maximum 768,
formats d’export et baselines protégées inchangés. Voir les notes candidate et
`references/dev_notes/DEV10_R57_QUALIFICATION/` pour les preuves reproductibles.

## Historique 2.0 DEV_10_R56 — couverture terre/eau adaptative et starts ressources

- « Îles — par équipe » fait varier la cible terrestre selon le nombre d’îles :
  la référence continentale mesurée pour une île, puis un retour progressif vers
  56,5 % quand le nombre d’îles augmente. Les surfaces restent proportionnelles
  aux tailles d’équipes. À 768, cibles sources : 79,78 % pour une île, 68,14 %
  pour deux, 62,32 % pour quatre et 59,41 % pour huit.
- « Grandes îles » garde son masque validé à 56,5 % ; l’adaptation ne concerne
  que les groupes explicites d’« Îles — par équipe ».
- « Grandes îles » garde aussi son ordre et son tirage de départ déterministes ;
  seule la voie par équipe privilégie les fronts montagne/rivière.
- Le choix des départs garde les critères de validité et l’espacement éditeur,
  mais favorise désormais la proximité simultanée aux montagnes et rivières de
  la même île. Les distances par joueur sont consignées en métadonnées ; les
  distances des ressources absentes sont neutres.
- Essais Legacy/Upgraded 384 et Legacy 768 (une équipe de 8/20, 4+4, 8 joueurs
  indépendants, 19+1) : starts complets et aucune validation dure en échec.
  L’aperçu 384/4 donne 91 084 cellules terrestres avec une équipe unique contre
  85 255 avec quatre îles indépendantes. `compileall` et auto-test application
  passent ; pytest indisponible. Vérification Windows/éditeur/jeu attendue.
- Régression Legacy « Grandes îles » 384/4, seed `2026093003` : mêmes starts et
  même SHA-256 Area que l’archive R55.
- Aucun changement d’export, d’EXE ou de limite 768 ; candidate R56 locale.

## Historique 2.0 DEV_10_R55 — lacs intérieurs selon la taille des îles

- Remplace le quota d’un lac par quatre équipiers : environ un bassin par
  125 000 cases de terre de l’île, maximum trois. Les petites îles n’en reçoivent
  aucun, même si leur équipe compte huit joueurs ; les grandes îles peuvent en
  recevoir même avec un effectif réduit.
- Place les centres à au moins 50 % de la profondeur maximale depuis la côte et
  garde chaque case du lac à au moins 35 %, avec une marge qui tient aussi
  compte du rayon du bassin. L’échelle du signal suit le rayon réel de l’île.
- Aucun changement aux reliefs montagneux, aux starts, aux autres terrains,
  ressources, objets, export ou maximum de 768.
- Essais Legacy 384/8, 512/8, 768/8, équipes 4+4 à 768 et groupe de 2 à 768 :
  aucune validation dure en échec. `compileall` et `run_gui.py --self-test` PASS.
  Pytest absent ; vérifications Windows/éditeur/jeu attendues.

## Historique 2.0 DEV_10_R54 — relief continu et continental pour Îles par équipe

- Supprime les zones de relief par joueur. Un champ continu couvre toute l’île
  partagée, sans centres ni secteurs correspondant aux joueurs.
- À partir de quatre équipiers, ajoute un signal de crêtes déformées à l’échelle
  de l’île. L’échelle de relief plafonne à huit joueurs ; elle ne continue pas à
  subdiviser les équipes plus grandes. Les lacs intérieurs restent indépendants
  du relief : un par quatre équipiers, maximum trois.
- Deux seeds Legacy 768/8 : 12,93 % et 12,47 % des terres en montagne, deux lacs,
  huit starts valides et aucune validation dure en échec. Legacy 768/20 (19 + 1
  indépendant) : 13,48 %, trois bassins demandés et vingt starts valides.
- Îles individuelles 384/4, seed 2026101015 : les tableaux hauteur, terrain,
  objets, ressources, flags et starts ont le même SHA-256 que R53 :
  ca92fb4d8b57a25627b96aa46567ce2f824d0e440c3fe2b30fa297d87756ab51.
- Vérification Windows, éditeur et jeu attendue. Maximum 768 ; exports et hashes
  protégés inchangés.

## Historique R53 — première répartition par régions de joueurs, remplacée par R54

R53 donnait un champ indépendant à chaque région interne liée à un joueur. Les
masses et les starts restaient valides, mais Julien a rejeté l’aspect découpé ;
R54 supprime cette méthode.

## 2.0 DEV_10_R52 — archétype Îles — par équipe

- Ajoute l’archétype « Îles — par équipe » aux moteurs Legacy, Upgraded et aux
  profils Custom. Chaque équipe positive partage une île dont la surface suit
  son nombre de joueurs ; chaque joueur sans équipe (« − » / valeur 0) reçoit
  sa propre île. La terre totale reste dans la cible insulaire existante.
- Place les coéquipiers sur leur île en les espaçant selon la règle éditeur
  existante. Le relief automatique se calibre sur la plus petite île réelle ;
  les contrôles d’amplitude et de seuils de l’onglet Archétype restent actifs.
- L’aperçu et le rapport des îles utilisent les équipes sélectionnées. Les
  stratégies Classique et Équitable sont refusées pour cet archétype, car elles
  ne garantissent pas le regroupement des coéquipiers. « ? » reste différé.
- Contrôles de génération réels : groupes 2/2 et 2/1/1 à 384, un groupe de 4,
  joueurs indépendants, groupes 4/2/2 à 768/8P, et 19/1 à 768/20P ; toutes les
  validations dures passent. Les deux modes Custom Legacy/Upgraded passent aussi.
- Aucun changement au format d’export ; limite 768 conservée. Vérification
  Windows, éditeur et jeu à effectuer sur cette candidate.

## 2.0 DEV_10_R51 — claims ignorés dans les deux filtres de départs

Les deux contextes ne prennent en compte que le terrain et les objets définis par
le contexte : « avant objets » retire les objets Area ; « carte actuelle » les
conserve avec leurs flags d’occupation. Les claims et anciennes métadonnées de
départs sont neutralisés sur une copie d’analyse, jamais dans la source. Wokkel.map
produit 44 718 zones vertes et 3 266 jaunes en « avant objets », puis 8 914
vertes et 5 812 jaunes en « carte actuelle ». SAV : la copie conserve ses objets
runtime et ne passe pas par la préparation d’export EDM/MAP. Génération, exports
et maximum 768 inchangés.

## Historique 2.0 DEV_10_R50 — carte vide pour le filtre des départs

R50 a fait ignorer les objets Area et les blocs privés 7/8/9 dans « avant objets »
et neutralisé sur copie les claims de départ des EDM/MAP. Wokkel.map affichait
44 718 zones vertes et 3 266 jaunes dans ce mode. Le contexte « carte actuelle »
conservait encore les claims : R51 complète cette correction.

## 2.0 DEV_10_R49 — départs sur les anciens EDM avec marchandises

Le bloc natif 9 contient des piles de marchandises, pas des bâtiments ou unités.
Sa présence seule ne désactive plus le diagnostic des départs importés.
Les gardes des blocs 7/8 (entités privées) et des territoires occupés restent actifs.
Les trois EDM Echappee fournis sont conservés comme fixtures de régression,
avec PlayerInfo et marchandises : 200, 200 et 120 piles.
Les contextes « avant objets » et « carte actuelle » sont vérifiés sur chacun.
Les règles de placement, de génération et d’export restent celles de R48.
Les SAV avec état de partie ne sont pas requalifiés par cette correction.
Validation visuelle sous Windows attendue sur ces trois fichiers.

## 2.0 DEV_10_R48 — départs éditeur et parité export/import

R47 n’est pas validée sur ce sujet : le test utilisateur expose une catégorie
oubliée, « éditeur accepté / position exacte jeu refusée ». Vert = admis par
l’éditeur ; jaune = position exacte admise par le jeu, refusée par l’éditeur.
Le survol et les badges signalent la recherche voisine possible si l’éditeur
accepte mais le contrôle exact du jeu refuse. Ce contrôle ne prouve pas un
refus de chargement ; l’initialisation native peut chercher une position voisine.
Aucune garantie de destination voisine ni de lancement complet n’est donnée.

Le filtre propose chaque civilisation avec « avant objets » (défaut) ou
« carte actuelle ». Même contexte explicite sur génération et import, aucune
dépendance au snapshot pour la vue utilisateur. Avant objets enlève les objets
et leur bit d’occupation, conserve les autres flags et rétablit le blocage terrain.
Les badges utilisent toujours les objets finaux, la nation et l’espacement.
Grille préparée avec la fonction exacte du writer, sur copie, cache invalidé
par contenu. Génération, Area originale, snapshots et exports restent inchangés.

Cas réel 2026101011 / Legacy / Continental / 4P / 768 : les deux EDM ont une
Area identique. J5 (265,404), Romain, est accepté par les deux EXE éditeurs.
Le helper jeu exact le refuse pour le relief ; recherche native mode 0 retient
(265,398) sur le banc neutre, arrêté avant la création de ville. Les couleurs
R47 omettaient 12 368 cases éditeur ; la préparation export change 20 411 hauteurs
et 308 flags par rapport à la génération, expliquant les écarts de réimportation.
Preuves : references/dev_notes/DEV10_R48_DEPARTS_ET_EXPORT.md.
Maximum 768 ; équipes « − » ; aucun push ni EXE. Essai Windows/jeu attendu.

## Historique 2.0 DEV_10_R47 — départs valides sur terrain définitif

Le filtre utilise désormais le terrain et le relief finaux. Les objets et leur
occupation restent ceux présents au placement : les ajouts ultérieurs ne ferment
pas les zones possibles. Le survol indique cette distinction. Les départs posés
restent contrôlés sur la carte finale complète, avec civilisation et espacement.
Correction des faux verts sur herbe sèche et désert apparus après la sélection.
Classique après contenu et imports analysent leur état actuel complet.
Vert/jaune = admissibilité locale jeu/éditeur dans le contexte indiqué ; aucune
certification du lancement complet d’une partie. Génération et exports inchangés.

Requalification directe dans les trois EXE originaux : 10 188 comparaisons exactes
(terrains/flags sur 256 valeurs, civilisations, claims, relief, bords, emprises,
espacement et points du seed signalé). Aucun code natif intercepté dans le helper
jeu/nivellement ni les prédicats éditeur. 11 fixtures d’emprises reconfirmées.
Seed 2026101010, 6 joueurs, 768, Îles individuelles / Îles — seul : aucun faux
vert sur herbe sèche ni zone désert pour toutes les civilisations, dans les deux
modes. Area et starts identiques à R46. Détails : docs/PLAYER_STARTS.md et
references/dev_notes/DEV10_R47_DEPARTS_TERRAIN_FINAL.md.
Maximum 768, équipes « − » et garde-fous internes conservés. « ? » différé.
Aucun push ni EXE ; essai visuel Windows et lancement en jeu attendus.

## 2.0 DEV_10_R46 — départs jeu/éditeur et aucune équipe

« − » signifie aucune équipe ; chaque joueur concerné reste exporté dans un
groupe natif distinct. Alliances positives inchangées. « ? » est différé au
futur lot Îles par équipe. Le filtre conservateur disparaît de l’interface,
ses garde-fous internes de génération sont conservés.
Vert : admissible localement pour le jeu et l’éditeur ; jaune : admissible
localement pour le jeu, refusé par l’éditeur. Les motifs sont disponibles au
survol. Le raster utilise le snapshot de sélection ; les badges des départs
posés utilisent la carte finale, la civilisation réelle et l’écartement éditeur.
Ces diagnostics locaux ne garantissent pas le lancement complet d’un MAP.
Aucun export bloqué ; génération et maximum 768 inchangés.
Qualification native : 500 cas United et 500 cas éditeur standard concordants,
11 fixtures d’emprises d’objets. Voir docs/PLAYER_STARTS.md et
references/dev_notes/DEV10_R46_DEPARTS_JEU_EDITEUR.md.
Validation visuelle Windows et essai en jeu restent à effectuer. Aucun push ni EXE.

## 2.0 DEV_10_R45 — export natif, équipes et Îles individuelles

Préparation export United complète sur copie : contexte côtes/marais (0x10),
correction des hauteurs, finalisation (0x20). Objets, claims et ressources conservés.
Part 3 corrigée : (équipe, contrôle), et non l’inverse. Zéro est une vraie équipe
native ; « aucune » dans MapGen devient un groupe distinct par joueur. Les
alliances positives sont compactées en groupes natifs contigus à partir de zéro.
Grandes îles devient Îles individuelles, sans changer sa génération ni les clés
persistées. Petites îles retirée des choix proposés et abandonnée. Futur archétype
Îles par équipe : surface au prorata des joueurs, chaque joueur sans alliance
formant son propre groupe. Aucun algorithme par équipe ajouté dans cette candidate.
Maximum 768 conservé. Comparaison starts jeu/éditeur après essai MAP <=768 ;
aucune catégorie jaune sans preuve. Validation Windows/jeu attendue.
Preuves : references/dev_notes/DEV10_R45_QUALIFICATION/ et
references/dev_notes/DEV10_R45_EXPORT_ET_EQUIPES.md. Aucun push ni EXE.

## 2.0 DEV_10_R44 — maximum 768 et reprise DEV10

Décision de Julien du 2026-10-10 : maximum 768×768 pour l’application.
Tailles 832–1024 retirées de la génération, du batch et de la CLI ; imports
supérieurs à 768 refusés avant remplacement de la session ; export MAP/EDM
supérieur à 768 refusé, y compris par appel direct. Classique, filtres natifs
et moteurs indépendants bornés à 768. Identité Grandes îles de R43 conservée.

Le code du jeu fourni réserve une grille 768 et conserve ce pas de ligne lors
du chargement 1024 : écrasement des données joueurs, erreur reproduite à
+FD0B6. Une nation corrompue observée conduit à l’adresse de la capture.
Julien confirme également qu’une 1024 créée dans United échoue. Investigation
mise de côté à sa demande ; aucun EXE modifié. Les tailles intermédiaires
n’ont pas toutes été essayées individuellement.

Prochains lots : préparation native complète des côtes/marais à l’export,
puis « aucune équipe », puis comparaison des validités jeu/éditeur des starts.
Ne pas annoncer « valide en jeu » ni ajouter une catégorie jaune avant essai.
L’export EDM ne sera pas bloqué pour un départ refusé par l’éditeur.
Voir docs/MAP_EXPORT.md et dev_notes/DEV10_MAXIMUM_768_20261010.md.
Aucun push ni EXE ; DEV10 reste ouverte.

## 2.0 DEV_10_R41 — 2026-10-09 — marais bonus et civilisations

## 2.0 DEV_10_R43 — Classique étendu et identité Grandes îles

Classique accepte désormais les tailles 832, 896, 960 et 1024, avec les mêmes
règles de sélection et garde de carte neuve. Les filtres natifs couvrent aussi
ces tailles. Legacy + Équilibré conserve l’archétype final : l’aperçu de sélection
ne remplace plus Grandes îles par Continental dans les métadonnées/export.
Retour R42 : crash 1024 c0000005 à s3_united.exe+0xFD0B6. Cause non établie,
MAP exact requis ; ne pas annoncer ce crash corrigé. La capture est disponible.
Équipes toujours reportées. Aucun push ni EXE ; DEV10 reste ouverte.


## 2.0 DEV_10_R42 — export MAP/EDM conforme à United

Correction native des hauteurs appliquée à une copie au moment de l’export,
version 11 pour Amazones/marchandises étendues, padding natif et miniature
RGB555 actualisée. Dimensions 832–1024 conservées. Voir docs/MAP_EXPORT.md.
Les équipes restent inchangées et seront le prochain lot. Les sprites R41
sont confirmés impeccables par Julien. TEST_01 est jouable selon son retour ;
les exports exacts R42 restent à tester dans le jeu et l’éditeur United.
Aucun push ni EXE ; DEV10 reste ouverte.


R41 : marais bonus uniquement pour Chinois et civilisation libre (255), sur la
masse terrestre du joueur, avec distances et garde-fous existants. Les slots
retenus des cartes partielles gardent leur civilisation. Diagnostics des bonus
manquants et validations par île adaptés. Quatre sprites civils originaux dans
le filtre Départs valides et les sélecteurs Joueurs, menus thémés.
R40 validée pour les départs : 2780/2780 sur 240 cartes ; relief conservé.
Cas 512/15/4156456048 confirmé : bonus J8 sur île voisine dans R40, corrigé ici.
Validation Windows/éditeur/jeu attendue ; aucun push ni EXE.
Voir docs/PLAYER_STARTS.md et DEV_CANDIDATE_NOTES.md.

## 2.0 DEV_10_R40 — 2026-10-09 — relief et tailles des îles

- Qualification étendue : 240 cartes, tous les 2780 départs placés ; un défaut de marais Classique/par île conservé au TODO.

R40 : amplitude du relief réduite directement à la source des petites Grandes îles,
selon la surface par joueur ; amplitude et seuils effectifs visibles dans Archétype,
avec adaptation automatique et réglages manuels. Les grandes îles restent à 100 %.
Graphique Taille des îles et statistiques des masses terrestres (continent unique inclus).
Nouveaux cadenas et drapeau vert originaux ; comptage des pierres globales conservé
lors des bonus tardifs Équilibrés. Validation Windows/éditeur/jeu attendue ; aucun push ni EXE.
Voir docs/ISLAND_RELIEF.md et DEV_CANDIDATE_NOTES.md.

## 2.0 DEV_10_R39 — 2026-10-09 — diagnostic des départs

R39 : le diagnostic conserve l’état exact au moment de la sélection des départs.
Équilibré avant objets, Classique après objets ; autres placeurs à leur appel réel.
Les cartes importées sans cet historique sont explicitement analysées à l’état actuel.
Filtres MapGen et natifs : refus terrain/bord, occupation/accessibilité, nivellement
séparés ; comptes successifs globaux et par île. Label commun « Filtre ».
Aucune modification du relief, des positions, des ressources ou de l’export.
Validation Windows/éditeur/jeu attendue ; aucun push ni EXE.

## 2.0 DEV_10_R38 — 2026-10-08

- Équilibré avant objets ; score limité aux cinq minerais accessibles.
- Carte conservée pour placements Îles/Éloignement incomplets.
- Vue Départs valides : critères MapGen/natifs, civilisations et survol.
- EDM de test explicite : joueurs incomplets ou aucun joueur ; MAP protégé.
- Globe et cadenas 16×16 originaux de Julien.
- Relief insulaire et sélection Classique inchangés ; validation Windows attendue.

# Changelog

## 2.0 DEV_10_R37 — 2026-10-08

- Équilibré : recherche complète à la distance souhaitée avant de comparer
  les ressources ; relâchement progressif quand les recherches ne placent pas tous les joueurs.
- Essai du pool admissible complet avant relâchement ; amélioration des
  ressources d’une solution de secours sans rapprocher les départs.
- Seed 2026100817, Continental 512/4p : minimum 65→141 en Legacy,
  68→148 en Amélioré ; quatre départs valides conservés.
- Un test ajouté pour cette seed dans les deux moteurs.
- Validité, terrain, bonus, autres algorithmes et interface inchangés.
- Qualification : references/dev_notes/DEV10_R37_QUALIFICATION.json.
- Validation Windows/éditeur/jeu à effectuer ; aucun push.


## 2.0 DEV_10_R36 — 2026-10-08

- Équilibré : pénalité souple de proximité adaptée à la terre accessible et
  au nombre de joueurs ; score de ressources inchangé.
- Cible souhaitée non obligatoire : préserver tous les joueurs si la place
  impose des départs plus proches. Minimum de validité et secours inchangés.
- Rapport : distance souhaitée et séparation minimale obtenue.
- Deux tests ciblés ajoutés ; qualification dev_notes/DEV10_R36_QUALIFICATION.json.
- Classique, Îles, Éloignement, terrain et interface inchangés.
- Validation Windows/éditeur/jeu à effectuer ; aucun push.


## 2.0 DEV_10_R35 — 2026-10-08

- Huit sprites de vues, trois filtres, blé actif et raisin conservé ; PNG inchangés.
- Icône fournie 16×16 pour fenêtre et application, sans redimensionnement.
- Équilibré dans Départs, batch et CLI (`fair`), distinct d’Éloignement (`balanced`).
- Sélection sur contenu global avant bonus : terre utilisable et accès terrestre
  aux montagnes, charbon et fer ; préférences sans seuil de rejet de qualité.
- Carte conservée et signalée si départs incomplets ; export incomplet bloqué.
- Classique, Îles — seul, géographie et montagnes conservés.
- Quatre tests ciblés ; détails et limites dans docs/PLAYER_STARTS.md.


## 2.0 DEV_10_R34 — civilisations communes et couleurs des joueurs

- Choix des quatre civilisations et Choisir disponible dans tous les algorithmes.
- Entrées transmises au cache, batch et CLI, puis exportées dans MAP et EDM.
- Carrés de couleur de 10 px devant les noms, palette existante J1–J20.
- Slots inactifs barrés/désactivés et configuration des vingt slots conservés.
- Algorithmes et reliefs inchangés ; contrôles conservateurs communs hors Classique.
- Choix des couleurs reporté à 2.1 ou après ; icône R33 conservée telle quelle.

## 2.0 DEV_10_R33 — fenêtre joueurs compacte et icône

- Deux listes de dix joueurs, colonnes Joueur / Civilisation / Équipe.
- Équipe numérique courte sur la même ligne, rappel commun « 0 : aucune ».
- Noms des slots inutilisés barrés ; sélecteurs désactivés uniquement pour ces slots.
- Hors Classique, civilisation libre affichée comme texte normal pour les joueurs actifs.
- Icône fournie intégrée au runtime et à la configuration du build Windows.
- Aucune modification des algorithmes, paramètres d’équipes ou formats.

## 2.0 DEV_10_R32 — équipes et libellés

- Choisir en français ; labels joueurs simples, sélecteurs inutilisés grisés.
- Îles — seul ; futur Îles — par équipe noté au TODO.
- Départs → Joueurs… : équipe 0 à 20 par joueur, pour tous les algorithmes.
- Équipes conservées au cache/batch/CLI et exportées dans MAP et EDM.
- Setup corrigé : type Choisir et équipes configurées, plus de valeurs cycliques.
- Aucun changement des positions, règles de validité ou relief insulaire.

## 2.0 DEV_10_R31 — Choose et slots inactifs

- Option Choose (255) vérifiée dans les deux éditeurs et conservée à l’export.
- Slots inutilisés grisés et identifiés ; configuration conservée pour leur réactivation.
- Validité pour les quatre civilisations sur Choose, filtre supplémentaire documenté.
- Nations fixes R30 et génération insulaire R28 conservées.
- Correction documentaire : les Asiatiques acceptent la boue, pas les marais.
- Trois cas fonctionnels ajoutés ; outils de recherche exclus du programme.

## 2.0 DEV_10_R30 — départs Classique

- Retrait complet du repli de relief R29 ; Grandes îles restauré à R28.
- Classique actif dans le menu principal, batch et CLI ; nations explicites
  exportées, placement après contenu global et bonus MapGen de départ désactivés.
- Sélection native et effets successifs de ville : mêmes positions et PRNG
  que le .exe sur neuf scénarios de référence, dont l’échec à un million d’essais.
- Carte conservée si le Classique désactive un slot ; export incomplet explicite.
- 13 cas de régression fonctionnels, aucun outil de recherche ajouté au programme.
- Validation Windows/éditeur/jeu ouverte ; souci des starts insulaires reporté.

## 2.0 DEV_10_R28 — recherche des départs insulaires

- Suppression de l’échantillonnage ; toutes les positions admissibles conservées.
- Marge de carte et dégagement devenus préférences ; contrôles obligatoires inchangés.
- Recherche avec retour sur les choix précédents en cas de conflit de séparation.
- Erreurs précises : terrain/occupation, relief ou combinaison de séparation impossible.
- Quatre tests fonctionnels ajoutés ; aucun port de recherche inactif.
- Le cas Grandes îles 384/8p/seed 42 reste refusé par le relief ; aucune parité Classique revendiquée.
- Rejet global encore présent, aucune validation Windows/éditeur/jeu ni push.


## 2.0 DEV_10_R27 — messages d’erreur

- Fenêtre thémée commune pour erreurs, avertissements et informations applicatives.
- Copier le message complet avec version, contexte et traceback, même replié.
- Résumé par opération, conseils pour accès/fichier/paramètres, cause originale conservée.
- Fenêtre non bloquante unique : répétitions comptées, messages distincts sélectionnables.
- Échecs de lots regroupés après exécution ; erreurs de callbacks également visibles.
- TODO : envisager un onglet Départs automatiques/manuels ; position actuelle provisoire.
- Aucun changement des règles de placement ni du rejet des générations.

## 2.0 DEV_10_R26 — correction de l’interface

R26 : correction du Générateur masqué par ses cadres de lignes ; contrôle de
la fenêtre Tk réelle ajouté. R25 refusée côté interface par Julien. Départs :
sélecteur en haut entre Archétype et Miroir, absence rapportée non reproduite.
À revoir ensuite : ne pas rejeter toute la génération faute de départ trouvé.
Voir DEV_CANDIDATE_NOTES.md.

## 2.0 DEV_10_R25 — candidate locale

- Départs principal, batch, cache et CLI raccordés ; un joueur par île conservé.
- Filtre actif de nivellement des domaines neufs 31×31, quatre profils de nation.
- Candidats incompatibles écartés sans modifier le relief ; refus si insuffisants.
- 144 contrôles natifs sur 36 starts de cinq MAP acceptés, avant création des villes.
- 384 appels natifs de qualification du masque ; aucune dépendance de recherche.
- Source reconstruite depuis R23 et le préfixe intact de R24 tronquée.
- Classique exact reste ouvert ; aucun push ni validation Windows/jeu revendiquée.

## 2.0 DEV_10_R24 — candidate locale

- Menu Départs : Automatique/Éloignement/Îles, moteur/cache/batch/CLI raccordés.
- Contrat un joueur par île et comportements R20 conservés.
- Nivellement/runtime non raccordés : essai provisoire retiré après refus de
  profils existants ; Classique exact reste indisponible.
- Placeurs continentaux mutualisés ; modules de recherche non raccordés,
  outils/fixtures et 171 tests associés retirés. Trois tests fonctionnels ajoutés.
- Comparaison détaillée des deux éditeurs avec le jeu : docs/PLAYER_STARTS.md.
- Aucun push ni validation Windows/éditeur/jeu revendiquée.

## Candidate locale 2.0 DEV_10_R23 — territoire et hauteurs des départs natifs

Poursuite autorisée après R22. Territoire/claims/frontières portés et isolés :
32 scénarios EXE exacts, 82 617 appels auxiliaires contrôlés, les quatre champs
exacts des 19 999 enregistrements d’influence. Application des hauteurs portée :
1 000 descripteurs et 32 copies/rafraîchissements natifs exacts.
1 153 tests PASS (813,66 s) ; 177 ciblés et 16 contrôles maintenance PASS.
Placeur actif R20 conservé ; construction/occupation/contexte/acteurs à finir
avant raccordement Classique exact et îles. Pas de parité complète revendiquée.
Référence : references/history/DEPARTS_NATIFS_TERRITOIRE_R23_20261006.md.
DEV10 ouverte, aucun push ; aucun nouvel essai visuel demandé pour ce lot.

## Candidate locale 2.0 DEV_10_R22 — sélection des départs natifs

Poursuite autorisée par Julien après R21. Sélection 0x5074B0 portée, isolée :
62 scénarios exacts (appels, slots, PRNG), 1 000 distances et 1 536 tirages exacts ;
quatre épuisements réels d’un million de tentatives exacts.
19 999 offsets ordonnés exacts contre l’initialiseur du jeu. Validité/ville
remplacées par callbacks contrôlés dans ces essais ; pas de parité complète.
Placeur actif R20 conservé. Raccordement runtime/ville, Classique et îles à suivre.
Suite : 1 095 réussis ; un attendu de version R21 corrigé, puis 130 tests PASS.
Référence : references/history/DEPARTS_NATIFS_SELECTION_R22_20261006.md.
DEV10 ouverte, aucun push ; aucun nouvel essai visuel demandé pour ce lot.

## Candidate locale 2.0 DEV_10_R21 — noyau des départs natifs

Retour Julien : rien de visible signalé dans R20, essais difficiles ; poursuite
explicitement autorisée. Pas de validation complète Windows/jeu déduite.
Noyau isolé : nivellement normal 0x4DA440, filtre 0x4D99E0 et richesse 0x5081A0.
1 000 comparaisons directes EXE : valeur et buffers 31×31 exacts ; 359 essais
sur les seuils de richesse exacts. Objets/flags/claim runtime fournis explicitement,
sans conversion supposée depuis Area. Le placeur actif reste celui de R20.
Tests : 1 027 réussis (574,50 s), dont 45 du noyau ; 16 contrôles maintenance réussis.
Aucune nouvelle commande UI, aucun changement de carte ou bonus dans ce lot.
Classique complet à raccorder après port sélection/PRNG/contexte/initialisation ;
variante îles obligatoire avec un départ par île. DEV10 ouverte, aucun push.
Référence : references/history/DEPARTS_NATIFS_NOYAU_R21_20261006.md ; qualification :
references/dev_notes/DEV10_R21_QUALIFICATION.json.


## Candidate locale 2.0 DEV_10_R20 — validité des départs

Autorisation du 2026-10-06 : correction terrain/objets et resets groupés.
Les placeurs continentaux filtrent désormais occupation/accessibilité, empreinte
normale et 70 offsets du contrôle éditeur. Grandes îles conserve un départ par
île et le même filtre ; séparation minimale 50 en coordonnées euclidiennes.
Les cellules utiles des tours sont protégées lors de la reprise des terrains
non archétypaux et des objets Legacy ; aucune peinture forcée d'herbe.
Contrôle final des départs : échec explicite en cas d'incompatibilité, sans
suppression silencieuse d'objets ni déplacement qui désynchroniserait les bonus.
Resets individuels : source/bruit/type de masque conservés ; dessin manuel
conservé avec remise à zéro des paramètres. Piles et reset global inchangés.
Les moteurs de terrain sans bonus et les assets protégés restent inchangés.

Exigence ferme : futur algorithme **Classique exactement identique au jeu**,
avec sous-algorithme pour les îles. Le placeur provisoire R20 n'est pas ce
Classique. Test de nivellement 0x4DA440 et sélection native complète à porter
et qualifier avant de déclarer la parité des départs. Aucun nouveau sélecteur
ni stratégie d'équilibrage livré ici. Risque : manque de candidats admissibles
sur une carte très dense ; échec explicite, pas de relâchement de sécurité.
DEV10 reste ouverte, aucun push. Validation Windows/éditeur/jeu attendue.
Audit : references/history/CONDITIONS_PLACEMENT_DEPARTS_20261006.md.
Qualification : references/dev_notes/DEV10_R20_QUALIFICATION.json.


## Candidate locale 2.0 DEV_10_R19 — catalogue allégé

R18 appréciée par Julien : « excellentes modifications ». Ajustements du catalogue
et du gap Copier seed/Importer autorisés le 2026-10-06, repris dans R19.
Catalogue : ligne unique Nom · Taille (Variable pour les modèles), sans retour
à la ligne ; noms longs tronqués selon la police, nom complet en infobulle.
Charger une copie et poubelle 24 × 24 sur la même rangée pour les fichiers custom,
avec 4 px d’écart. Suppression toujours confirmée, infobulle traduite et thémée.
Les messages des fichiers invalides restent visibles sur une ligne séparée.
Sprites originaux et reflow mesuré R18 conservés ; aucune relecture au resize.
Copier seed/Importer : gap de 7 à 4 px, identique aux autres boutons voisins.
Qualification : references/dev_notes/DEV10_R19_QUALIFICATION.json.
DEV10 ouverte ; aucun push ni EXE, génération/données natives inchangées.
R19 validée par Julien le 2026-10-06 ; étape 4 limitée à l’éditeur/catalogue clôturée. Aucun nouveau test ajouté.
974 tests PASS (856.51 s) ; Tk quatre langues/deux thèmes, compilation et packaging PASS.
Molette validée ; resets valides mais doivent conserver le bruit sélectionné (DEV10).
Exports/EDM/MAP et erreurs avec bouton Copier : chantier dédié DEV11 ou DEV12.
Ouverture 832–1024 validée globalement dans l’éditeur modifié Settlers United ; réexport vers le jeu non fonctionnel.
Future MAJ pixel art distincte du lot éditeur/catalogue et des dessins récents.

## Candidate locale 2.0 DEV_10_R18 — sprites et agencement adaptatif

R17 appréciée avec corrections demandées : réduction des sprites refusée et
agencement/repositionnement encore trop espacés. R18 reprend ces points.
Sprites originaux 24 × 24 conservés, y compris avec texte ; aucun redimensionnement.
Éditeur : annuler/rétablir, transformations et importer/exporter/catalogue
partagent padx 2/pady 1 ; boutons à padding (5,0,5,1), hauteur Tk mesurée 31 px.
Catalogue : libellés/actions regroupés à côté de la vignette, fiches compactes ;
colonnes calculées avec la largeur requise des fiches, sans seuil fixe ni plafond.
En français : fiche + marges 259 px, deux colonnes à 560 px, trois à 800 px.
En-tête, Session et barre Vue : demandes Tk et marges réelles remplacent les
seuils fixes ; en-tête recalculé après sa propre allocation, langues prises en compte.
À largeur minimale, les commandes globales passent sur une rangée supplémentaire.
Générateur/bonus : rangées indépendantes pour éviter les colonnes partagées qui
créaient des espaces ; réserve supplémentaire de 32 px supprimée, viewport mesuré.
Disposition automatique des previews et ses seuils de lisibilité conservés.
F11 55/45, infobulles et disponibilité PNG de R17 conservés.
DEV10 ouverte ; aucun push ni EXE. Génération et données natives inchangées.
Qualification : references/dev_notes/DEV10_R18_QUALIFICATION.json.
Validation visuelle Windows R18 attendue. Aucun nouveau test ajouté.
974 tests vérifiés : 918 PASS en suite complète ; 56 erreurs de simulateur corrigées, 57 tests concernés PASS en relance.
Compilation et contrôles de packaging PASS ; aucun changement applicatif après lancement de la suite.

## Candidate locale 2.0 DEV_10_R17 — calibration et catalogue compact

R16 jugée « pas trop mal » par Julien ; ajustements demandés repris dans R17.
Boutons à icône seule : enveloppe commune 30 × 31 px mesurée (dé +1 px),
sprite 24 × 24 et marges minimales ; soleil/lune 20 × 20 avec compensation.
Images accompagnées de texte : affichage 16 × 16, cache par taille, PNG originaux
inchangés ; hauteur identique aux boutons textuels (33 px dans le banc Tk).
Les dimensions finales des boutons textuels suivent la police et l’échelle Tk/OS.
Infobulles traduites pour dé (principal/lot), thème (action suivante/raccourci)
et suppression des slots A/B ; autres actions compactes conservées.
Annuler/rétablir : mêmes colonnes, padx 2/pady 1 que les transformations.
Catalogue : modèles « Variable », fichiers utilisateur avec taille réelle ;
actions à 8 px des libellés, sans colonne centrale extensible, grille conservée.
F11 : vue 55 % / onglets 45 %, maximisation et ancrage supérieur conservés.
Enregistrer l’aperçu PNG désactivé au démarrage, activé au chargement comme Exporter.
DEV10 ouverte ; aucun push ni EXE. Génération et données natives inchangées.
Qualification : references/dev_notes/DEV10_R17_QUALIFICATION.json.
Suite complète : 974 tests PASS (1016.70 s), aucun nouveau test.
Tk réel quatre langues/deux thèmes, mesures et actions du lot PASS.
Compilation, intégrité et self-test après extraction PASS.
Validation visuelle Windows R17 attendue.


## Candidate locale 2.0 DEV_10_R16 — agencement et sprites partagés

R15 acceptée par Julien avec ajustements d’agencement demandés, repris dans R16.
Annuler/rétablir espacés ; importer/exporter côte à côte, catalogue en dessous.
Catalogue : actions alignées et séparées, grille adaptative de 1 à 4 colonnes.
Le redimensionnement réutilise les fiches et images ; aucun PNG relu à cette occasion.
Éditeur/catalogue : fenêtres redimensionnables avec agrandissement natif disponible.
Sprites réutilisés dans les actions compactes (infobulles localisées), l’historique
et les dialogues d’export ; cinq dessins de minerais dans le filtre thermique.
Nouveau dessin original Recentrer la carte intégré : 33 PNG, 54 sprites/frames.
F11 configurable : maximise le programme et rétablit les deux séparateurs
(position naturelle sous les contrôles, proportion vue/onglets 3:2).
F11 ne modifie ni le zoom ni la position de la carte ; Ctrl+R recentre la carte.
Un déplacement manuel reprend la main sur le séparateur horizontal.
DEV10 reste ouverte ; aucun push ni EXE. Génération et données natives inchangées.
Qualification : references/dev_notes/DEV10_R16_QUALIFICATION.json.
Suite complète : 974 tests PASS (557.10 s), un nouveau scénario F11.
Tk réel : quatre langues/deux thèmes, catalogue peuplé, historique/exports PASS.
Compilation, intégrité des sprites/génération et self-test après extraction PASS.
Validation visuelle Windows R16 attendue.


## Candidate locale 2.0 DEV_10_R15 — lot complet de sprites

R14 validée par Julien le 2026-10-05, avec inversion des deux miroirs signalée.
R15 corrige leur action selon les dessins : miroir horizontal inverse haut/bas,
miroir vertical inverse gauche/droite. Les actions restent annulables.
Les deux lots du 2026-10-06 couvrent les 24 sprites de l’éditeur/catalogue.
Les 13 existants sont remplacés par les dernières copies : seule la gomme change ;
les 12 autres sont identiques. Onze nouveaux dessins, PNG originaux conservés.
Icône + libellé sur les actions restantes, catalogue et dialogues thémés.
Fermer est également accessible dans le catalogue ; comportements conservés.
32 PNG au registre commun (53 sprites/frames). Aucun sprite du lot ne manque.
Suite complète : 973 tests PASS (545.88 s), aucun nouveau test.
Tk réel : boutons/catalogue/dialogues/sauvegarde, miroirs/undo, quatre langues
et deux thèmes PASS. Éditeur 686 px de haut sur écran 1366×768.
32 ressources, PNG originaux, génération inchangée, compilation et self-test PASS.
R15 acceptée avec remarques UI, traitées dans R16.
DEV10 reste ouverte, aucun push ni EXE ; génération et données natives inchangées.


## Candidate locale 2.0 DEV_10_R14 — deuxième lot d’icônes

R13 validée explicitement par Julien le 2026-10-05.
R14 intègre huit nouveaux PNG originaux 24×24 : annuler/rétablir, inverser les
gris, miroirs horizontal/vertical, rotations gauche/droite et remplissage.
Icônes + texte, cache partagé et thèmes/langues conservés. Remplissage par clic
de la zone contiguë de gris identique (4 voisins), avec le gris choisi.
Un clic = une action annulable ; cliquer sur le même gris ne crée pas d’historique.
Le clic droit reste la gomme ; rayon/bord doux ne changent pas le remplissage.
Rotations ±90° sans interpolation, annulables. Vingt-et-un PNG au registre.
Deux nouveaux scénarios automatisés pour frontières/historique et taille 512.
Génération et données natives inchangées ; DEV10 ouverte, aucun push ni EXE.
Suite complète : 973 tests PASS (564.66 s), deux nouveaux scénarios.
Tk réel : remplissage/historique/rotations, quatre langues/deux thèmes PASS.
Écran 1366×768 : éditeur 665 px de haut ; 21 sprites et self-test PASS.
55 fichiers de génération et 13 PNG précédents identiques à R13.
Compilation, maintenance documentaire et hashes protégés PASS.
R14 validée par Julien ; miroirs inversés signalés, corrigés dans R15. Suite des dessins par petits lots.


## v2.0 DEV_10_R13 — premier lot d’icônes et rangement

R12 : vignettes jugées très bien par Julien ; calcul hors ligne confirmé.
R13 intègre le premier lot dessiné par Julien : pinceau, gomme, pipette, rond,
carré. Les cinq PNG RGBA 24×24 sont copiés à l’identique, sans redessin.
Icône et libellé dans les menus et la sélection ; comportements de dessin,
événements, langues et thèmes conservés. Images réutilisées entre éditeurs.
Les sprites fournis sont regroupés sous assets/sprites par usage : éditeur,
minerais, marqueurs de joueurs et interface. Treize PNG (34 sprites/frames),
chargeur commun, registre, provenance/hashes et packaging source/Windows adaptés.
Les huit PNG précédents sont déplacés byte pour byte. Le self-test contrôle
les treize ressources. Vignettes procédurales et captures restent distinctes.
Suite complète : 971 tests PASS (578.37 s), deux nouveaux scénarios.
Tk réel : outils/formes, quatre langues/deux thèmes et photos partagées PASS.
Treize ressources, huit anciens PNG exacts et génération inchangée : PASS.
Compilation/self-test/protected hashes PASS.
Guide : docs/SPRITES.md ; qualification : references/dev_notes/DEV10_R13_QUALIFICATION.json.
R13 validée explicitement par Julien le 2026-10-05 ; DEV10 ouverte, aucun push ni EXE.


## v2.0 DEV_10_R12 — vignettes des sources

R11 validée et fonctionnelle selon Julien le 2026-10-05.
R12 ajoute vingt vignettes fixes pour les bruits et compositions dans le choix
de source principale et les six fusions. PNG 64×64 affichés en 24×24 ;
échantillons réels, seed/réglages constants, sans fusions ni masques.
Ce sont des repères de sélection ; les aperçus de travail restent dynamiques.
Images partagées entre sélecteurs, réutilisées après changement de langue ;
aucune génération au démarrage ou à l’ouverture des menus. Menus thémés,
état désactivé et navigation clavier conservés ; sélection inchangée sans action.
Provenance et hashes : data/source_thumbnails/manifest.json ; reconstruction
hors interface : tools/generate_source_thumbnails.py. Aucune règle native modifiée.
Suite complète : 969 tests PASS (599.00 s), deux nouveaux scénarios.
Tk réel : sept sélecteurs, quatre langues, deux thèmes, menus sans recalcul PASS.
55 fichiers de génération identiques à R11 ; compilation/self-test/hashes PASS.
Qualification : references/dev_notes/DEV10_R12_QUALIFICATION.json.
Validation Windows R12 attendue ; DEV10 ouverte, aucun push ni EXE.


## v2.0 DEV_10_R11 — masquage exact et vues persistantes

R10 validée par Julien le 2026-10-05. R11 ajoute le lot autorisé :
Masquer, permissions exactes noir=0/blanc=100%, gris proportionnel, force
0–100% initialisée à 100% lors du choix et inversion conservée dans le profil.
Les permissions se cumulent ; sur une fusion elles bornent sa contribution,
et ne remplacent pas le champ par zéro avant Mélanger/Minimum/etc.
Les modulations existantes gardent leur ordre ; aucune ne réactive une zone
bloquée par une permission sur la même cible. Une fusion suivante peut agir
sur une source masquée ; cible Résultat pour masquer la composition entière.
Vues libres, fixées en haut (défaut), à droite ou automatiques ; préférence
persistante. Zone de réglages indépendante du panneau fixe ; auto selon la
largeur/hauteur réelle de l’onglet, avec hystérésis. Changer le placement ou
la taille redessine les champs en cache sans relancer la génération ni
reconstruire les réglages. Clic sur une vue : agrandissement thémé du dernier
champ calculé, statistiques et légende macro accessibles.
Vignettes 24×24 dans le menu de masques et sur la sélection ; formes calculées
une fois, dessins copiés dans le profil, PNG invalides exclus, caches bornés.
Vignettes fixes des bruits/compositions : lot suivant distinct, pas implémentées.
Six nouveaux scénarios ; suite complète : 967 tests PASS (588.60 s).
Tk réel PASS : défilement fixe, placements sans régénération, masques et caches.
Parité exacte R10/R11 sur quatre previews 384 ; deux cartes complètes masquées
Legacy/Amélioré et exports EDM/MAP (checksums) PASS. Compilation/self-test PASS.
Détails : references/dev_notes/DEV10_R11_QUALIFICATION.json.
R11 validée et fonctionnelle selon Julien le 2026-10-05.
DEV10 reste ouverte ; aucune publication Git ni construction EXE.


## v2.0 DEV_10_R10 — cibles des masques et dialogues centrés

R9 validée par Julien le 2026-10-05. R10 implémente l’étape 3 autorisée :
chaque masque cible Défaut (résultat), Source principale ou Fusion 1–6.
Source : avant les fusions ; fusion : sur son propre bruit avant mélange ;
résultat : après toutes les fusions. Les profils anciens gardent Défaut.
Plusieurs masques sur une cible suivent l’ordre de la liste. Les miniatures
source/fusion affichent leur masque ; une cible absente/désactivée est signalée
et sans effet, sans redirection. Le masque suit sa fusion réordonnée ; sa
suppression conserve une cible supprimée à réaffecter explicitement.
Les dialogues thémés sont centrés sur leur parent, après calcul de leur taille,
et bornés à l’écran. Aucun changement de générateur/format binaire demandé.
Cinq nouveaux scénarios fonctionnels. Suite complète : 961 tests PASS (557,36 s).
Tk réel PASS : cibles, édition, déplacement/suppression et dialogues centrés.
Parité exacte R9/R10 : quatre previews 384 avec/sans masques résultat ; deux
cartes complètes ciblées passent leurs contrôles obligatoires. Compilation,
hashes protégés, auto-test extrait, CRC/parité archive PASS. Qualification :
references/dev_notes/DEV10_R10_QUALIFICATION.json. Fonctionnement R10 confirmé par Julien le 2026-10-05.
DEV10 reste ouverte ; candidate source locale, aucun push ni build EXE.
Suite du lot masques : bilan des sprites existants et des dessins/taille à fournir
avec Julien, après validation de l’étape 3 ; réorganisation non faite ici.
Les menus « suite » restent centrés sur la branche actuelle.


## v2.0 DEV_10_R9 — éditeur et sélection directe des masques

R8 : fonctionnement confirmé par Julien, avec remarques UI reprises dans R9.
R9 : fenêtres et confirmations de masques sous une infrastructure commune de
thèmes sémantiques, y compris changement de thème sur les fenêtres ouvertes.
Les sélecteurs de fichiers natifs restent régis par le système. Nouveau masque
est déplacé dans le catalogue : nouveau document vide, confirmation des dessins
modifiés, nom et historique remis à zéro ; Effacer tout reste une édition annulable.
Fermer / Enregistrer dans mes masques / Appliquer au profil sur une ligne.
Éditeur redimensionnable, dessin carré centré, coordonnées adaptées sans changer
la résolution, rafraîchissements regroupés au prochain idle. Contour du pinceau
rond/carré et nom/états PNG et profil visibles séparément.
Mes masques est directement accessible dans le sélecteur de la couche : PNG
carrés valides, vérifiés progressivement ; invalides/rectangles restent au
catalogue avec diagnostic/cadrage. Actualisation à chaque ouverture du menu et
relecture du fichier choisi ; cache partagé borné. Grille, résolution et nom sont
copiés dans le profil, sans dépendance au fichier après sélection.
Étape 3 différée. Réorganisation des sprites lors du prochain ajout fourni par
Julien, avec inventaire des fichiers et dessins effectués par le code ; pas maintenant.
Préférence de collaboration : proposer spontanément des améliorations pertinentes,
en distinguant le lot actuel des idées pour plus tard.
18 tests ciblés PASS (1,44 s), deux nouveaux scénarios seulement ; compilation PASS.
Essais Tk réels sous Linux PASS : redimensionnement/dessin, boîte de nom et sauvegarde,
restauration du focus/grab, catalogue, exclusion PNG invalide et rectangle,
démarrage MainWindow et propagation clair/sombre sur l’éditeur ouvert.
956 scénarios vérifiés : suite complète (946 PASS), puis reprise des dix contrôles
UI/docs corrigés (10 PASS). Aucun échec restant. Auto-test de ressources PASS.
R9 validée par Julien le 2026-10-05 : tout fonctionne bien. Réserve mineure :
le dialogue de confirmation de sortie apparaît en haut à gauche de l’écran.
À corriger dans la prochaine révision : centrer les dialogues de l’éditeur sur
leur fenêtre parente, après calcul de leur taille, en restant dans l’écran utile.
Aucun code modifié pour cette prise de notes ; aucun push.


## v2.0 DEV_10_R8 — commandes de dessin et sauvegarde visible

R7 validée par Julien le 2026-10-04 : « c’est parfait, tout semble bien fonctionner ».
Retour complémentaire : l’étape 2 doit être enrichie avec un curseur de sélection
et des commandes de dessin ; ne pas passer à l’étape 3 dans cette candidate.
R8 ajoute un curseur de gris, un dégradé cliquable et une pastille de la valeur
choisie ; curseurs rayon/bord doux synchronisés aux champs, y compris la pipette.
Choix rond/carré, chacun dur ou doux. Nouveau masque remet une copie à zéro et
vide son nom, avec undo possible ; aucune application automatique au profil.
La sauvegarde existait en R7 : son bouton est désormais visible en bas près
 d’Appliquer au profil. Un nouveau nom enregistre un nouveau PNG utilisateur.
Boutons groupés sur deux colonnes pour limiter la hauteur de la fenêtre.
22 ciblés PASS (1,66 s), dont deux nouveaux tests, traces Tcl réelles et fichiers PNG.
Compilation PASS. Suite complète : 954 tests PASS (546.00 s). Archive : CRC, parité source et auto-test extrait PASS. Fonctionnement R8 confirmé par Julien ; remarques UI traitées dans R9.
Toute la génération et les données exactes R7. Aucun push, DEV10 reste ouverte.
Étape 3 ciblage/source dessinée différée. Étape 4 éventuelle : icônes dessinées
et fournies par Julien pour apporter de la couleur, sans asset généré par IA.
Qualification : references/dev_notes/DEV10_R8_QUALIFICATION.json.

## v2.0 DEV_10_R7 — catalogue et éditeur de masques

R6 validée et fonctionnelle selon Julien le 2026-10-04. R7 implémente les étapes
1 et 2 du brainstorm approuvé : dossier masks dans les données utilisateur,
catalogue avec miniatures, ouverture du dossier/actualisation, ajout/suppression
et protection des modèles fournis. PNG externe reconnu sur son contenu réel ;
fichier illisible, animé ou excessif écarté individuellement avec un motif.
Couleur convertie en gris, transparence sur noir, masque uniforme utilisable.
Rectangle : choix explicite entre marges noires, recadrage central et étirement.
Éditeur : gris 0–255, rayon, bord dur/doux, gomme, pipette, undo/redo par trait,
inversion, miroirs et rotation. Résolutions 64/128/256/512, profil portable à sa
résolution ; cache du catalogue borné, miniatures ajoutées au prochain cycle idle.
Appliquer au profil, enregistrer dans mes masques et exporter sont distincts.
Six comparaisons de calcul 64 × 64 exactes R6 ; moteurs/données natives inchangés.
159 ciblés profils/masques PASS (90,98 s) ; 21 ciblés UI/architecture PASS (1,48 s).
Huit nouveaux tests au total. Compilation PASS. Suite complète : 952 tests PASS (544.24 s). Archive : CRC, parité source et auto-test extrait PASS.
R7 validée par Julien le 2026-10-04 ; aucun push, DEV10 reste ouverte.
Étape 3 proposée par Julien : cibler source principale/fusion ou utiliser le dessin
comme source de relief autonome. À cadrer après validation R7, non implémentée.
Qualification : references/dev_notes/DEV10_R7_QUALIFICATION.json.

## v2.0 DEV_10_R6 — langue du rapport Statistiques

R5 acceptable pour le moment selon Julien le 2026-10-04 : « on va dire qu’on est bon
pour le moment ». Aucun détail de scénarios Windows fourni ; DEV10 reste ouverte.
R6 corrige le rapport resté dans l’ancienne langue sans régénération. Le callback
existait mais Tk ignorait ses écritures dans le champ Text désactivé. L’écriture
est maintenant temporairement autorisée, puis l’état lecture seule et le défilement
sont restaurés. Carte, widget et statistiques en cache conservés.
L’audit statique précédent avait conclu à tort que cette traduction fonctionnait.
Un seul nouveau test reproduit ce défaut avant correction, puis vérifie EN/DE/ES/FR.
75 ciblés PASS (1,56 s). Suite complète : 944 tests PASS (684.70 s). Archive : CRC, parité source et auto-test extrait PASS.
R6 validée et fonctionnelle selon Julien le 2026-10-04 ; aucun push de candidate.
Refonte complète Statistiques : mise à jour dédiée après 2.1, contenu enrichi,
organisation et visuels plus jolis et interactifs ; version précise non décidée.
Qualification : references/dev_notes/DEV10_R6_QUALIFICATION.json.

## v2.0 DEV_10_R5 — 2026-10-04 — démarrage R4 corrigé

- Corrige la boucle idle du layout d’un onglet masqué : une barre déjà griddée
  n’est plus reprogrammée indéfiniment parce qu’elle n’est pas visible à l’écran.
- Reproduit la boucle R4 avant correction, puis vérifie sa terminaison, y compris
  retrait/retour des barres. BAT et correctifs de séparateurs/délais R4 conservés.
- 193 ciblés PASS, deux scénarios nouveaux ; compilation PASS.
  Suite complète : 943 tests PASS (729.71 s). Archive : CRC, parité source et auto-test extrait PASS. Démarrage Windows à confirmer ; aucun push.

## v2.0 DEV_10_R4 — 2026-10-04 — séparateurs internes

- Supprime les limites fixes et le ratio de hauteur du séparateur supérieur ;
  inputs suivis à leur hauteur réelle, ou position manuelle en pixels, réductible à zéro.
- Retire les délais visuels fixes 24/100 ms lors des redimensionnements internes ;
  actualise au prochain cycle idle sans relancer de temporisateur à chaque mouvement.
- Garde les images Tk vivantes jusqu’à leur remplacement effectif dans les canvas.
- 220 ciblés PASS, cinq nouveaux scénarios ; compilation PASS.
  Suite complète : 941 tests PASS (684.16 s). Archive : CRC, parité source et auto-test extrait PASS. Rendu Windows à confirmer, aucun push.
- Note le bruit Custom via équations : faisabilité/intérêt à évaluer fin DEV10,
  programmation à décider alors ; aucune implémentation engagée.

## v2.0 DEV_10_R3 — 2026-10-04 — mises à jour UI

- Charge les modes et resets Générateur en place, dépendances rafraîchies
  après chargement complet ; sortie de champ inchangé sans passage en Custom.
- Évite les recalculs de relief pour les modifications Générateur seules.
- Retire callbacks et travaux de redimensionnement devenus obsolètes ; ne
  réapplique pas les dispositions inchangées. Restaure le dernier aperçu après
  les reconstructions de langue, qui restent autorisées.
- 179 ciblés PASS, dont 57 cas UI dans les quatre langues. Compilation PASS.
  Suite complète : 936 tests PASS (745.40 s). Archive : CRC, parité source et auto-test extrait PASS. Génération et ressources exactes R2.
- Validation visuelle Windows à venir ; aucun push, DEV10 reste ouverte.

## v2.0 DEV_10_R2 — 2026-10-04 — gemmes et soufre bonus

- Ajoute deux familles optionnelles au bonus de zones minérales, avec leurs
  sprites, activation, surface et quantité moyenne ; traductions existantes FR/EN/DE/ES.
- Étend Égal/Prorata/Par minerai et les calculs de surface aux cinq familles ;
  maximum total dynamique 4 100 cases pour cinq familles actives, 820 par cœur.
- Gemmes et soufre restent désactivés par défaut et dans les anciens profils.
  Sauvegarde, digest/cache, édition en place et reset Bonus raccordés.
- Réutilise le placement et les deux transitions rocheuses existants, ainsi
  que les protections des tours et le forçage commun R1 ; bonus hors quotas globaux.
- 191 ciblés PASS, douze poses et quatre cartes identiques à R1 avec nouveautés OFF.
  Quatre cartes avec cinq minerais/deux joueurs et huit exports MAP/EDM PASS.
- Archive R2 : CRC, parité source et auto-test extrait PASS.
- Suite complète : 879 tests PASS (545.70 s). Hashes protégés PASS. R2 validée par Julien le 2026-10-04 ; aucun push.

- Décision du 2026-10-04 : nombre de zones par minerai déprogrammé
  indéfiniment par Julien, reprise sur demande explicite uniquement.

## v2.0 DEV_10_R1 — 2026-10-04 — premier lot court

- Rend configurable l’extension maximale des centres des cinq bonus :
  2–512 HEX au-delà de la cible, 34 par défaut. La bande D±2 reste conservée,
  puis les couronnes sont essayées dans leur ordre habituel. Forçage OFF inchangé.
- Raccorde le réglage aux routes Legacy et Upgraded, profils sauvegardés,
  cache et reset Bonus ; le champ est désactivé lorsque le forçage est OFF.
- Complète les aides minérales/bonus FR/EN/DE/ES et corrige l’occupation :
  pourcentage du support montagneux compatible, hors bonus de départ.
- Qualification : 851 tests PASS, quatre cartes par défaut exactes DEV9 ;
  détails dans docs/DEV_10_PROGRESS.md.
- R1 validée par Julien le 2026-10-04 ; DEV10 avance par petits lots, pas de push.


## v2.0 DEV_9 — 2026-10-04 — Grandes îles validée

- Clôture DEV9 sur le périmètre Grandes îles, issu de R25 : formes, relief,
  proportions, intégration Archétype et rivières améliorées validés.
- Renomme la source alternative « Grandes îles — relief ondulé » dans les
  quatre langues, en conservant sa clé sauvegardée et son algorithme.
- Conserve les correctifs profils/UI, défauts Générateur et mini-marais unique.
- Transfère les anciens reports DEV9 hors périmètre à DEV10 ; Petites îles
  reste DEV10 ou DEV11, avec d’éventuels autres forks après bilan.
- Consolide la feuille de candidate dans `docs/DEV_9_CHECKPOINT.md`.
- Qualification R25 : 818 tests, sept cartes, quatre exports et ZIP extrait PASS.
  Finalisation : 41 ciblés, traductions et smoke/checksum PASS ; checkpoint `dev` sans R.

## v2.0 DEV_9_R25 — 2026-10-04 — finition montagneuse et calcul local

- Affine les directions du Simplex intérieur ; côtes source R24 conservées.
- Simplifie le calcul du placement et le polynôme du nouveau bruit.
- Conserve les réglages de proportions, neige 200, rivières et source R21.
- Grandes îles R25 validée le 2026-10-04 ; clôture globale DEV9 à décider.
- Renommage de la source R21 prévu au prochain changement, sans build dédiée.

## v2.0 DEV_9_R24 — 2026-10-04 — essai Simplex multi-échelles sans warping

- Remplace le bruit insulaire local actuel par du Simplex multi-échelles,
  pour les côtes et le relief intérieur ; aucune déformation par un autre bruit.
- Au plus six niveaux vectorisés dans les domaines locaux, détails atténués,
  échelle continue selon l’île ; pas de grille raffinée/paddée supplémentaire.
- Garde la construction des îles, les chenaux, la cible source et la calibration
  du relief. Neige 200, rivières R20, source R21 et contrôles R23 conservés.
- Les silhouettes et proportions effectives changent avec le bruit : candidate
  expérimentale à comparer sous Windows, aucun push DEV9.

## v2.0 DEV_9_R23 — 2026-10-03 — source R21 et réglages individuels

- Ajoute « Grandes îles — variante R21 » aux sources de relief, avec la
  géométrie et le bruit d’origine ; previews, fusions/masques et moteurs raccordés.
- Affine seulement les petites découpes de la source actuelle : filtrage local
  du champ côtier avant sélection et déplacements de contour légèrement réduits.
  Le preset garde cette source ; surfaces, chenaux, neige 200 et rivières R20 conservés.
- La molette respecte les états désactivé/lecture seule des champs numériques,
  ainsi que l’état réel des sélecteurs.
- Resets individuels source principale, fusion et masque ; autres éléments,
  nombre/ordre des slots et paramètres Générateur conservés.
- Qualification : `references/dev_notes/DEV9_R23_SAVED_RELIEF_AND_LOCAL_RESETS.md`.
  Candidate locale pour contrôle Windows, aucun push DEV9.

## v2.0 DEV_9_R22 — 2026-10-03 — bruit moins ondulé, pointes atténuées

- Essaie un raffinement local sans domain warp des coordonnées : une seule
  grille, deux orientations mélangées à 85/15 ; centres à quatre coins équilibrés.
- Réduit légèrement l’accentuation des pointes : 1,5→1,25 cellule sur le score,
  2,5→2,25 cellules sur le recul territorial ; conserve du détail sur les lacs.
- Surface source, placement et chenaux conservés ; rivières et neige 200 inchangées.
- Les silhouettes à seed identique changent avec le bruit alternatif. R22 à
  juger sous Windows ; R20 reste la base validée, aucun push DEV9.

## v2.0 DEV_9_R21 — 2026-10-03 — détail homogène des côtes et lacs

R20 validée, puis réserve utilisateur sur quelques contours encore lisses.

- Réutilise le détail fin du champ existant, pondéré par la pente locale du
  score, pour agir aussi sur les côtes libres et les contours de lacs.
- Correction avant sélection du masque ; surface source exacte, domaine sûr,
  chenaux et centres conservés. Aucun nouveau champ de bruit ni passe native.
- Rivières R20, seuil neige 200 et proportions source conservés.
- Rendu R21 à valider ; candidate locale, aucun push DEV9.

## v2.0 DEV_9_R20 — 2026-10-03 — côtes contraintes et rivières locales

R20 explicitement validée par l’utilisateur le 2026-10-03 : Grandes îles,
côtes et rivières retenues en l’état. Références synchronisées, code inchangé.

- Réutilise le détail fin du champ hiérarchique dans le recul depuis les
  territoires ; déplacement borné, domaine sûr et forme globale conservés.
- Amélioré : potentiel de longueur adapté à la surface terrestre HEX6
  connectée, pour les embouchures et branches ; admission/quantité inchangées.
- Neige reste 200 après annulation explicite de la demande de 195.
- Classique et raccordements R17 conservés ; candidate locale sans push.

## v2.0 DEV_9_R19 — 2026-10-03 — raffinement des formes insulaires

Retour utilisateur très positif ; conserver la base, affiner les côtes
contraintes, neige 195 demandée et scaling rivières sur nombreuses îles à étudier.

- Remplace les champs Simplex des côtes et du relief par un raffinement
  hiérarchique local inspiré des midpoints Classique, jusqu’à une cellule.
- Décalage, rotation et déformation de grille pour réduire les alignements ;
  largeur centrale, surfaces comparables et chenaux préservés.
- Calibration des hauteurs R18, neige 200, rivières R16 et défauts R17 conservés.
- Candidate locale à essayer sous Windows ; aucune validation visuelle implicite.

## v2.0 DEV_9_R18 — 2026-10-03 — formes et proportions Grandes îles

Retour utilisateur : proportions validées provisoirement ; différence visuelle
insuffisante. Recherche suivante : raffinement Classique pour les formes.

- Masque insulaire à 56,5 % avant les plages, pour viser 55–60 % de terre finale.
- Contours déformés sans champ de bruit supplémentaire ; relief davantage
  multi-échelle et montagnes petites îles renforcées.
- Compression douce des sommets et seuil neige du preset relevé à 200.
- Calcul des côtes/connexité limité aux territoires locaux pour réduire le coût.
- Classique, traceurs de rivière validés et bonus visibles R17 conservés.

## v2.0 DEV_9_R17 — 2026-10-03 — défauts Générateur cohérents

- Mini-marais Grandes îles activé dans la case visible ; passe cachée supprimée.
- Bonus unique configurable et désactivable, dans les deux moteurs.
- Classique choisit les rivières classiques ; tous les autres profils choisissent
  Amélioré. Choix manuel libre, synchronisation des contrôles en place.
- Algorithme R16 validé conservé ; suite recentrée sur tailles/formes et
  montagne/neige Grandes îles, Archipel hors 2.0, équilibrage départs ultérieur.

## v2.0 DEV_9_R16 — 2026-10-03 — rivières adaptées à la taille

- Amélioré : baisse de la cible des embouchures sur petites cartes, hausse
  sur grandes cartes ; surface terrestre réelle toujours prise en compte.
- Pénalité de longueur adaptée au côté de carte, sans découpe après peinture.
- Davantage d’occasions de nouvelles embouchures au-dessus de 512 ; branches
  au taux utilisateur, sans nouveau tirage RNG ni modification du relief.
- Classique, protections de côte, sinuosité et réglages UI R15 conservés.

## v2.0 DEV_9_R15 — 2026-10-03 — quantité générale des rivières

- Amélioré adapte les nouvelles embouchures à la taille et à la terre disponible,
  avec un frein progressif ; conserve le taux des branches et le trajet R14.
- Retire le facteur noise 0,4 pour Amélioré ; Classique reste inchangé.
- Grandes îles sélectionne Amélioré par défaut, sans reconstruire les onglets ;
  choix Classique libre ensuite, autres réglages conservés.
- Anciens profils et choix explicites préservés. Contrôle Windows requis.

## v2.0 DEV_9_R14 — 2026-10-03 — rivières améliorées sélectionnables

- Ajoute Algorithme Classique/Amélioré à la section Rivières du Générateur,
  disponible pour tous les archétypes dans les deux moteurs et enregistré dans les profils.
- Amélioré dérive du traceur natif : quitte l’eau après l’embouchure, favorise
  la sinuosité et pénalise progressivement les longs parcours, sans changer le relief.
- Reprises des îles sans rivière raccordées au choix actif ; orphelines nettoyées.
- Classique reste le défaut des presets et anciens profils. Validation Windows requise.

## v2.0 DEV_9_R13 — 2026-10-02 — profils en place et relief côtier

- Changer de profil de base actualise les contrôles existants sans recréer les
  onglets ; conserve les sections ouvertes et le défilement, et remet Solo à zéro.
- Profil personnalisé est absent des choix tant qu’un profil nommé est intact.
- Les trois profils du sélecteur principal utilisent le même chargement en place.
- Les bornes de la molette suivent les seuils relationnels du profil actuel.
- Grandes îles : variation fine sur les six premières rangées terrestres,
  projetée dans les pentes HEX6 existantes. Montagnes et contours conservés,
  traceur/taux/seuils inchangés. Moins de rivières côtières sur les témoins ;
  certains longs parcours subsistent, rendu Windows à valider.
- Classique et Continental conservent leurs champs et règles de génération.

## v2.0 DEV_9_R12 — 2026-10-02 — éditeur Archétype commun

- Ajoute Grandes îles au Profil de base commun et laisse choisir toutes les
  sources, distinguées entre compositions complètes et bruits simples.
- Raccorde fusions et masques insulaires au moteur et à la preview, avec la
  même interface et les mêmes opérations que les autres sources.
- Découple les seuils de la construction insulaire ; respecte les changements
  du Générateur, notamment rivière zéro et marais désactivés.
- Corrige l’affichage initial des cartes de masque et la hauteur de mer finale
  Amélioré avec seuil d’eau positif. Schéma 21 conserve les choix de source.
- Six cartes témoins reproduites exactement par les réglages de preset.
  739 tests PASS, quatre exports MAP/EDM relus ; compilation/auto-test source PASS.
  Aucun nouvel affinage des longs tracés. Validation Windows R12 requise.
- R11 restrictive rejetée ; ses validations techniques restent historiques.

## v2.0 DEV_9_R11 — 2026-10-02 — Grandes îles dans Archétype

- Identifie la source complète Grandes îles dans le profil et reprend les
  anciens profils sans modifier leurs seuils ni leur géographie.
- Affiche la carte Source principale avec le relief complet de preview,
  incluant la progression côtière, la relaxation et les ondulations des plaines.
- Conserve les seuils éditables ; n’expose plus de commandes continentales
  ignorées pour cette source. Aucune nouvelle vue masque ni modification
  des algorithmes R10. Le nombre de joueurs suit la demande de preview.
- Qualification R11 : 703 tests PASS, six cartes complètes et quatre previews
  identiques à R10 ; compilation et auto-test source PASS.
- Retour R10 : amélioration partielle, défauts de rivières sur petites cartes
  et le long des côtes encore ouverts. Validation visuelle R11 attendue.


## v2.0 DEV_9_R10 — 2026-10-02 — ondulations locales des plaines insulaires

- Ajoute un détail indépendant à échelles fixes en cases, borné par les écarts
  HEX6 et fondu avant les hauts piémonts ; côtes, montagnes et neige conservées.
- Conserve le noyau Classique R9, le traceur, son taux, les reprises et les
  seuils Rocky/Snow. Aucun plafond de rivière ni modification après tracé.
- Qualification : 21 tests ciblés PASS ; suite complète 679 PASS et une
  assertion de version actualisée, puis 16 contrôles de version/documentation
  PASS. Douze générations comparées, quatre exports MAP/EDM relus exactement.
- Mesures et qualification : `references/dev_notes/DEV9_R10_PLAIN_DETAIL.md`
  et `DEV9_R10_QUALIFICATION.json`. Validation visuelle Windows attendue.



Qualification R9 : **676 tests PASS**, 14 comparaisons natives exactes,
18 exports MAP/EDM contrôlés. Validation Windows R9 attendue.
## v2.0 DEV_9_R9 — 2026-10-01 — corrections du Classique et du traceur partagé

- Corrige raffinement/RNG, sculpture, préservation des contraintes natives
  0x70, scan rivière à zéro, premier pas maximal et reprises par direction.
- Accepte le terrain natif 0x70 et conserve son blocage jusqu’à l’export.
- Remplace les anciens hashes du port erroné par des fixtures indépendantes
  issues des instructions de l’EXE ; ajoute des cas ciblés de premier pas.
- Grandes îles garde formes et hauteurs R8 ; régression vérifiant qu’aucun
  relief Classique n’y est construit. L’affinage des plaines/rivières suit.
- Parité du noyau jusqu’aux transitions sur les cas documentés, neuf cartes
  complètes et leurs exports qualifiés. Voir les références R9 pour les
  résultats finaux de tests et les limites. Pas de validation Windows R9
  encore reçue ; candidate locale, références incluses, aucun push DEV9.

## v2.0 DEV_9_R8 — 2026-10-01 — pente côtière et bruit intérieur stabilisé

- Intègre le prototype de recherche : pente initiale basse mais non nulle,
  progression adaptée à chaque île et bruit intérieur recentré pour réduire
  les grandes couronnes plates et stabiliser les montagnes.
- Conserve géométrie R5, traceur et taux natifs, relaxation et previews communes.
  Aucun nouveau quota ou paramètre UI.
- Ajoute une protection de non-régression sur les portions de rivières à très
  basse altitude et les larges bandes côtières quantifiées.
- Retour utilisateur R8 : montagnes nettement meilleures, probablement proches
  de l’idéal sur quelques essais ; conserver cette base. Rivières toujours trop
  longues vers l’intérieur. Audit du mécanisme et essais locaux documentés,
  sans correction R9 intégrée. Audit Classique/jeu ajouté au TODO pour les lacs
  centraux des grandes cartes, planification éventuellement DEV10 à décider.
- 25 tests ciblés PASS ; 659 cas de non-régression vérifiés : suite complète
658 PASS / un échec de version documentaire, corrigé puis revalidé avec les
tests de maintenance et packaging. Compilation, auto-test source, exports et
hashes protégés PASS. Les 18 heightmaps et masques sont identiques au prototype.
ZIP livré contrôlé après extraction ; retour utilisateur partiel positif sur
les montagnes. Rivières et clôture DEV9 restent ouvertes.
  Candidate locale sans push, références incluses dans le ZIP.

## v2.0 DEV_9_R7 — 2026-10-01 — relief côtier continu

- Remplace plancher intérieur et enveloppe séparée par une progression
  continue depuis la mer, accélérant vers l’intérieur, avec bruit local
  borné sans écrasement des creux/sommets. Lissage natif et formes R5 conservés.
- Retire le masque de Contribution brute, sans le déplacer ; titres et ordre
  des aperçus habituels restaurés.
- Consigne le retour R6 (plateaux, amélioration limitée) et reporte l’étude de
  la quantité de rivières après validation de la heightmap. Taux inchangé.
- Cinq comparaisons conservent les contours R6 et réduisent les aplats
  intérieurs locaux mesurés ; trois cartes Amélioré passent leurs contrats.
  51 tests ciblés et **658 tests de non-régression PASS** ; compilation,
  auto-test source et exports vérifiés. Les 104 références sont incluses dans
  le ZIP, contrôlé après extraction avant livraison. Candidate locale sans push.

## v2.0 DEV_9_R6 — 2026-10-01 — terres basses côtières et relief intérieur

- Consigne la validation utilisateur des formes et du processus R5 pour la
  2.0, avec un départ par île confirmé sur ses essais ; contours inchangés.
- Élargit la progression douce depuis la mer et favorise le relief montagneux
  dans l’intérieur réel de chaque île, par la distance HEX6 à la côte.
  Le bruit détermine les massifs, sans sommet central imposé.
- Le masque d’Archétype montre le poids appliqué au relief ; la heightmap et
  la macro utilisent le constructeur réel avec relaxation native.
- Cinq comparaisons conservent les contours R5 ; hauteur moyenne des
  couronnes 4–10 environ divisée par deux et p95 côtier 6–7 → 3–4.
  Six cartes Amélioré 384/8, 512/15, 768/20 passent tous les contrats bloquants.
- **658 tests PASS**, compilation, auto-test source et relecture des exports
  PASS ; ZIP contrôlé après extraction avant livraison, avec les 102
  références actualisées. Candidate locale, aucun push. Le relief et les
  rivières restent à valider visuellement.


## v2.0 DEV_9_R5 — 2026-10-01 — contours et hauteurs côtières adoucis

- Infléchit les contours avant les limites réservées aux autres îles/bords,
  en conservant surfaces comparables et chenaux navigables.
- Applique réellement le masque progressif au relief : faibles variations
  près de la mer, puis réintroduction des détails vers l’intérieur. Adoucit
  le départ de la montée côtière et sa jonction avec les hauteurs libres.
  La relaxation native reste active ; le masque demeure visible dans Archétype.
- Comparaisons 384/4, 384/8, 768/20 : contacts directs de côte avec la limite
  stricte 13–18 % → 0 % ; hauteur maximale des trois premières couronnes 21 → 5–6.
  Cartes qualifiées : 51,97–52,49 % de terre, contrats par île PASS.
- Inscrit les échecs possibles de pose des minerais Amélioré au TODO 2.1.
- 658 tests de non-régression et auto-tests source/paquet extrait PASS ;
  références actualisées incluses. Formes/processus validés par l’utilisateur
  pour la 2.0 ; relief/rivières poursuivis en R6.

## v2.0 DEV_9_R4 — 2026-10-01 — masques et relief insulaire indépendants

- Répartit des centres aléatoires puis construit un masque par île, avec des
  surfaces comparables et environ 50 % de terre avant transitions côtières.
  Les îles ont des contours irréguliers et des chenaux réservés.
- Génère un relief continu propre à chaque île, puis utilise la relaxation
  native ; retire le relief continental jetable, le remappage des quantiles
  et le relèvement des montagnes après lissage. Réessaie localement le bruit
  lorsqu’une île manque de relief montagneux.
- Archétype affiche le masque, les hauteurs et la macro ; masque automatique
  non éditable. Les contrôles de source continentale sans effet sur les îles
  sont masqués pour cette candidate, conservés sur Continental.
- Autorise le repli minéral déjà existant pour le support insulaire à 768²,
  en conservant quotas et supports ; la calibration continentale reste stricte.
- Mesures Amélioré 384/8, 512/15 et 768/20 : 52,5–53,3 % de terre finale,
  une île/départ et montagne, marais, rivière par joueur ; contrats PASS.
  Candidate locale, validation visuelle Windows attendue.

## v2.0 DEV_9_R3 — 2026-09-30 — relaxation native des Grandes îles

- Applique au relief insulaire remappé la passe de relaxation mode 0 récupérée
  du jeu, après la formation des îles et avant la classification des terrains.
  La preview macro reprend le même passage quand le lissage natif est activé.
- Après cette passe, un léger dôme intérieur à pente douce rétablit un sommet
  montagneux uniquement si une petite île a perdu son seul relief au-dessus du
  seuil. Il n’élève pas les cellules océaniques et garde le profil de côte.
- Maintient un chenal d’eau d’au moins 8 cellules (ou 1,5 % de la taille) entre
  les îles et au bord de carte, pour éviter leur réunion après les transitions
  de côte.
- Vérifications génération : 384²/4 joueurs (43,4 % de terre), 512²/4
  (49,1 %), 768²/4 (47,4 %) et 384²/8 (24,5 %), avec les contrats de masse,
  montagne, marais, rivière et départs satisfaits. Les tests ciblés passent ;
  649 tests de la suite complète ont passé au premier passage et les deux tests
  restants ont ensuite passé après mise à jour de ces références.
- Compilation, self-test de l’application et self-test après extraction du ZIP
  PASS. Archive de 366 fichiers avec les 96 références et l’exemple R3.
- Candidate locale, sans push. Validation visuelle Windows encore attendue.

## v2.0 DEV_9_R2 — 2026-09-30 — îles autonomes

- Remplace le découpage d’un continent R1 par la création indépendante d’une île par joueur, avec large mer entre les côtes. Centres sans lien aux spawns, hauteurs dérivées et équilibrées à partir du relief natif, élimination des composantes satellites accidentelles.
- Un départ et un marais par île ; aperçu lié au nombre de joueurs ; relance du tracé natif dans les seules îles manquant de rivière. Le miroir reste désactivé.
- R1 est documentée comme essai rejeté dans `references/dev_notes/DEV9_R1_LARGE_ISLANDS.md`. 651 tests passent ; compilation et self-test des ressources PASS.


## v2.0 DEV_9_R1 — 2026-09-30 — candidate locale Grandes îles

- Première génération Grandes îles : relief continental natif découpé en une île comparable par joueur ; départ et marais sur chacune ; aperçu suivant le nombre de joueurs.
- Contrôles de séparation finale, montagnes, marais et diagnostic des rivières par île. Mode miroir indisponible pour ce preset pendant R1.
- Voir `DEV_CANDIDATE_NOTES.md` et `references/dev_notes/DEV9_R1_LARGE_ISLANDS.md`.


## v2.0 DEV_8 — 2026-09-30 — clôture DEV8 (candidate R86)

- Le sélecteur principal Archétype affiche désormais « Personnalisé » quand
  le profil actif ne correspond plus à Classique ou Continental. Il disparaît
  automatiquement quand un profil nommé est resélectionné.
- Le libellé d’état détaillé « Profil personnalisé » reste dans l’onglet
  Archétype et le feedback. Les traductions FR/EN/DE/ES sont complètes ; le
  mode, la géographie et les valeurs du profil ne changent pas.
- Validation : `python -m pytest -q` — **641 tests PASS** ; compilation,
  smoke-test (34 Upgraded + 18 Legacy, checksum PASS) et self-test du ZIP
  extrait PASS. Trois anciens tests d’aperçus mis à l’échelle ont été retirés ;
  les tests de génération complète par noisemaps restent conservés.
- L’utilisateur confirme la validation visuelle Windows R85. Avec le retour
  précédent sur les rivières Custom et les tests multi-tailles, DEV8 est
  terminée. Grandes îles et tout autre travail ouvert passent à DEV9.
- Le corpus R85 compacté comptait 92 références ; le journal consolidé ajouté
  en R86 porte le total courant à 93. Les tables exhaustives supprimées
  représentaient 84 355 086 octets, avec les données détaillées conservées dans
  l’archive R26.

## Audit documentaire — 2026-09-30

- Réduit le corpus local de références en supprimant cinq exports exhaustifs
  de cellules/composantes (84 355 086 octets décompressés) ; agrégats,
  manifestes, checksums, descriptions et mesures par carte/famille conservés.
- Déplacé le plan de reconstruction pré-implémentation et l’ancien comparatif
  minier R17 dans `references/history/`.
- Snapshot, index, TODO et références spécialisées actualisés après les
  retours sur hydrologie, tests multi-tailles et validation Windows. R86 ajoute
  ensuite l’état « Personnalisé » ; DEV8 est clôturée et la suite passe en DEV9.


## v2.0 DEV_8_R85 — 2026-09-29 — sélecteurs Mode et Archétype

- Renomme les choix du Mode en « Classique », « Amélioré » et « Personnalisé »
  sans changer les clés internes des générateurs.
- Le sélecteur principal Archétype permet maintenant de choisir le profil
  « Classique » natif ou le profil « Continental » dérivé de R82. Ils gardent
  tous deux la clé géographique interne `continental` ; choisir un profil ne
  change pas le Mode. Les emplacements Grandes/Petites îles restent présents
  mais non implémentés.
- Le choix du profil est synchronisé entre l’en-tête et l’onglet Archétype ;
  modifier un paramètre fait apparaître « Profil personnalisé » dans les deux
  et dans le retour d’état.
- Complète aussi les libellés allemands et espagnols des emplacements réservés
  Modificateurs du générateur par lot.
- Compilation, 10 contrôles ciblés, smoke-test (34 validations Upgraded,
  18 Legacy, checksum PASS) et auto-test d’application (7 ressources, hashes
  protégés inchangés) réussis. `pytest` n’est pas installé dans l’environnement.
- Références restaurées depuis l’archive utilisateur DEV7_R26, pages courantes
  mises à jour, historique du snapshot DEV7 conservé et corpus inclus dans le
  ZIP source R85. Validation visuelle Windows toujours requise.

## v2.0 DEV_8_R84 — 2026-09-29 — profils Archétype et réservations Modificateurs

- Remplace le sélecteur de profils d’essai par « Classique » (Legacy natif) et
  « Continental » (relief Legacy par blocs R82). Un profil modifié s’affiche
  comme « Profil personnalisé ».
- Le seed initial dépend de la date et de l’heure courantes. Dans l’onglet
  Archétype, les flèches font un pas de 1 et la molette un pas de 5.
- Retire les providers Cœur et Serpent, renomme Volcan en Dôme, et ajoute les
  providers Ellipse et Anneau. Le chargement d’anciens profils convertit les
  anciens noms vers les nouvelles formes.
- Conserve les emplacements « Modificateurs » dans l’en-tête et les lots,
  désactivés et sans effet sur la génération. Le champ vide reste réservé dans
  les contrats de requête et de cache.
- Le packaging source écarte les fichiers temporaires incomplets laissés à côté
  des scaffolds lors d’une écriture interrompue.
- Compilation et contrôles ciblés R84 PASS ; smoke du projet PASS avec 34
  validations Upgraded, 18 Legacy et checksum binaire valide. L’auto-test source
  passe avec ses 7 ressources. Les tests pytest restent indisponibles ici.
- Validation Windows encore nécessaire. L’archive source R84 a été reconstruite
  et vérifiée depuis la copie candidate disponible ; celle-ci ne contient pas
  l’arbre local `references/`.

## v2.0 DEV_8_R83 — 2026-09-29 — previews de composants Archétype

- Une fusion ou un masque inactif peut être ajouté ou réglé sans relancer la
  preview générale. Les miniatures brutes sont calculées en premier ; la
  preview complète n’est recalculée que si la composition active change.
- La génération de miniatures à 128×128 a été mesurée pour les 16 fournisseurs
  de bruit : 43 ms maximum par fournisseur, 35 ms pour six fournisseurs
  distincts ; six masques prennent 6 ms dans l’environnement de test.
- Le groupe des blocs natifs Legacy est replié par défaut. Les deux dernières
  lignes sont retirées de l’interface, sans supprimer leurs valeurs de profil
  ni leur prise en charge à l’exécution.
- La taille sélectionnée au lancement est désormais 512. Aucun résultat de
  génération ou moteur natif n’est modifié par cette candidate.
- Validation utilisateur reçue ; R83 reste le point de départ de la candidate
  R84.

## v2.0 DEV_8_R82 — 2026-09-29 — recalibration des hauteurs Custom

- Supprime l’intervalle vide 45–125 des ancres de « Legacy par blocs » :
  leur tirage couvre désormais 0–45, 45–125 et 125–255 sans saut de valeur.
- Réduit à 65 % les altitudes positives du seul champ Custom avant la
  normalisation native. La terre et les lacs restent issus des mêmes seuils
  d’eau ; les écarts de hauteur réellement consommés par les rivières baissent.
- Recale les seuils Custom visibles montagne/neige à 98/125 quand cette source
  est choisie avec les anciens seuils natifs inchangés. Les profils enregistrés
  en schéma antérieur migrent une fois leurs seuils ; les valeurs explicitement
  modifiées lors d’un changement de source restent respectées.
- Aucun changement du moteur Legacy natif, des providers de noisemaps complets
  ni du routage des rivières. Candidate locale à valider visuellement et en jeu.

## v2.0 DEV_8_R81 — 2026-09-29 — contours et pentes Custom

- Déforme doucement le champ Legacy par blocs avec un flot local sans direction
  privilégiée, fondu aux bords natifs. Les ancres, le raffinement natif et le
  placement spontané des lacs restent la base du relief.
- Rabote seulement les sommets au-dessus du voisinage et ralentit la montée
  des premières altitudes positives, avec une courbe continue. Le masque
  eau/terre n’est pas recalibré par quotas ni par position de joueurs.
- Le même traitement alimente les previews exactes et les moteurs Legacy et
  Upgraded, pour la source Custom uniquement. Legacy natif, providers complets
  et règles de rivières conservent leur code. Candidate locale à valider en jeu.

## v2.0 DEV_8_R80 — 2026-09-29 — formes moins alignées sur la grille

- Le centre de chaque carré du raffinement Custom combine désormais 25 % de
  la diagonale native et 75 % de la moyenne des quatre coins. Cette correction vise les
  traînées diagonales et les bassins rectangulaires observés en R79.
- Les essais de déformation spatiale ont été écartés : ils allongeaient certains
  lacs malgré des contours plus courbes. Aucun masque ni déplacement global du
  champ n’est ajouté.
- Seule la source `Legacy par blocs` change ; le Legacy natif et les autres
  sources restent inchangés. Previews et moteurs Legacy/Upgraded partagent ce
  relief. Candidate locale à valider visuellement sous Windows.

## v2.0 DEV_8_R79 — 2026-09-28 — nouveau champ continental Custom

- Repart de R76 et écarte les essais R77/R78 de transition en bandes et de
  compression du contraste, rejetés après essai utilisateur.
- Les ancres intérieures à pas fixe de 32 tirent toutes dans la même
  distribution aléatoire asymétrique : quelques creux profonds et davantage
  de relief moyen/élevé. Une seule couronne d’ancres plus basses relie ce
  champ au bord marin natif. Le raffinement midpoint et les
  seuils produisent côtes, montagnes et lacs ; aucune forme n’est estampée.
- Conserve les réglages Custom, les noisemaps complètes et la règle de masse
  terrestre unique. Le chemin Legacy natif et les règles des rivières ne
  changent pas. Candidate locale en attente d’essai Windows.

## v2.0 DEV_8_R76 — 2026-09-28 — cuvettes intérieures plus centrales

- R76 conserve la grille aléatoire 32 et le raffinement natif de R75, mais
  réduit la présence de basses ancres dans la bande proche des bords et élargit
  légèrement leur plage basse dans le cœur de la carte. L’eau n’est jamais
  placée directement : les cuvettes apparaissent par le raffinement.
- La variation des détails fins (échelles 4/2/1) part à 75 % pour la source
  Custom uniquement, ce qui réduit les petites poches d’eau sans lisser les
  grandes formes. Le réglage existant multiplie cette base ; Legacy natif
  conserve sa variation inchangée.
- Sur les mêmes cinq seeds, les previews rapides montrent moins de composantes
  lacustres que R75 et des lacs d’au moins 32 cases dans le carré central sur
  les trois tailles. La couverture montagneuse reste proche de R75.
- Les moteurs Legacy natif, Upgraded et leurs règles de rivières ne changent
  pas ; les sources noise-map complètes restent disponibles.

## v2.0 DEV_8_R75 — 2026-09-28 — relief Custom dérivé des ancres Legacy

- Remplace les ancres et formes spécifiques de R74 par la grille native de 32
  cases. Chaque ancre reprend les mêmes trois distributions d’altitude que le
  Legacy, puis le même raffinement midpoint natif s’exécute à partir de 16.
- Les montagnes, les cuvettes d’eau et la côte émergent du champ aléatoire ;
  aucun masque de silhouette, chaîne de montagnes ou lac n’est dessiné.
- Le chemin Custom ne conserve que la plus grande composante terrestre
  hexagonale pour supprimer les îles détachées. Legacy natif et ses empreintes
  restent inchangés ; les sources noise-map complètes restent disponibles.
- Les previews et les deux moteurs utilisent le même relief Custom. La
  correction des rivières reste reportée.

## v2.0 DEV_8_R74 — 2026-09-28 — génération Legacy Custom par blocs

- Remplace le prototype R73 de redistribution des hauteurs par `Legacy par blocs` : nouveau semis d’ancres, raffinement midpoint natif, puis blocs Custom de continent, chaînes montagneuses et bassins intérieurs avant sculpture/relaxation natives.
- Le nouveau chemin produit une seule masse continentale sans mise à l’échelle spatiale. Les seuils eau/montagne/neige et les réglages natifs de variation, raffinement, sculpture et relaxation continuent d’agir ; l’échelle générique est désactivée pour cette source.
- La preview exacte et la preview indicative utilisent le même champ que la génération. Les sources noisemaps complètes restent disponibles séparément. Le chemin Legacy natif et les règles de rivières ne changent pas.
- Les profils sauvegardés avec le choix R73 `legacy_derived` sont migrés vers `Legacy par blocs`.

## v2.0 DEV_8_R73 — 2026-09-27 — source de relief Legacy dérivée

- Ajoute la source `Legacy dérivé` : elle combine à 55/45 les valeurs du champ natif courant et d’un second champ Legacy calculé à la même taille, puis réassigne les hauteurs d’origine sur les cellules terrestres selon le score obtenu.
- Préserve exactement le masque eau/terre et l’histogramme du champ brut ; les reliefs sont déplacés sans scaling spatial. Les sources noise-map complètes restent disponibles séparément.
- Fait apparaître cette source dans les miniatures et la preview noise ; les blocs natifs sont actifs pour Native/Legacy dérivé et désactivés pour les providers complets.
- Vérification manuelle, seed `20260918` : champ brut modifié sur 49,0 % / 58,3 % / 69,6 % / 78,0 % des cellules à 256 / 384 / 512 / 768, masque et histogramme identiques. À 256, Legacy et Upgraded produisent le même relief dérivé ; le pipeline natif aval change 9 cellules du masque hauteur-eau après normalisation/relaxation.
- La sortie Legacy native reste conforme aux références dorées 256/384/768 ; `compileall`, le smoke test, la qualification des 17 sources non natives à 384, l’empaquetage et le self-test GUI après extraction passent. La suite pytest est indisponible dans l’environnement (`pytest` non installé). Les empreintes des ressources protégées restent inchangées.

## v2.0 DEV_8_R72 — 2026-09-27 — intensité de relaxation native

- Ajoute l’intensité de correction des pentes (0–100 %) après relaxation native : 100 % conserve le résultat Legacy, 0 % garde les hauteurs avant relaxation.
- Applique le réglage dans Legacy et Upgraded, dans les previews de hauteur/macro et dans la clé de cache ; les sources complètes noisemaps restent indépendantes.
- Documente que le réglage R71 des tentatives de sculpture contrôle un budget d’échantillonnage aléatoire, à effet local et dépendant du seed.


## v2.0 DEV_8_R71 — 2026-09-27 — sculpture native et tooltips au survol

- Ajoute le réglage du nombre de tentatives de sculpture native (0–200 %, 100 % natif) dans « Blocs natifs Legacy », dans les moteurs Legacy et Upgraded.
- Les contrôles propres aux blocs natifs restent sans effet sur une source complète noisemap ; previews et cache suivent les valeurs actives.
- Corrige aussi le branchement des bandes de raffinement dans le moteur Upgraded.
- Rétablit le visuel d’icône « au survol » pour les tooltips de tous les paramètres de l’éditeur d’archétype.


## v2.0 DEV_8_R70 — 2026-09-27 — raffinement Legacy par bandes d’échelle

- Sépare le réglage du raffinement midpoint en grandes échelles (32, 16, 8) et détails fins (4, 2, 1), en conservant le réglage général.
- Les trois valeurs à 100 % reproduisent exactement le Legacy ; les nouveaux réglages s’affichent dans les previews et le cache.
- Les deux moteurs Legacy/Upgraded exposent les mêmes contrôles ; les sources complètes noisemaps restent indépendantes.


## v2.0 DEV_8_R69 — 2026-09-27 — paramètres des blocs natifs

- Regroupe les paramètres des blocs Legacy dans une section dédiée « Blocs natifs Legacy ».
- Ajoute la variation des points d’ancrage de la grille native de 64 cases, avant la subdivision.
- À 100 %, les points d’ancrage, le raffinement, les terrains et les appels PRNG restent identiques au Legacy.
- Les deux paramètres Legacy se reflètent dans les previews et leurs clés de cache.
- Les sources complètes noisemaps restent indépendantes de ces paramètres.


## v2.0 DEV_8_R68 — 2026-09-27 — preview du raffinement natif

- La preview bruit/macro reçoit maintenant le paramètre de subdivision midpoint Legacy.
- Ajoute ce paramètre à la clé de cache et évite le cache générique quand la variante native est active.
- Actualise également l’aperçu indicatif et la miniature de source Legacy.
- Vérifie le changement de preview entre 100 % et 50 %, puis la restauration exacte du résultat en cache à 100 %.


## v2.0 DEV_8_R67 — 2026-09-27 — premier bloc Legacy éditable

- Extrait la sculpture native et la relaxation en étapes dédiées sans changer l’ordre du PRNG.
- Ajoute au profil Custom le réglage de variation du bloc de subdivision midpoint ; 100 % conserve la sortie Legacy, les valeurs différentes modifient ce bloc.
- Rebase la marge calibrée : 0 % reprend l’enveloppe océanique effective testée à 1 % en R66.
- Conserve les noisemaps comme sources complètes expérimentales indépendantes du chemin Legacy.
- Ajoute des empreintes de référence Legacy aux tailles 256, 384 et 768.


## v2.0 DEV_8_R66 — 2026-09-26 — marge et hydrologie Custom

- Ajoute le preset Continental Custom R66 avec une marge de 1 % et un seuil d’eau inchangé.
- Restreint les départs de rivières Custom aux zones côtières ; les départs en pleine mer sont exclus.
- Supprime les composantes de rivières Custom qui ne touchent pas directement une case d’eau après transitions.
- Étend le validateur Upgraded pour vérifier le contact direct à l’eau. Legacy natif reste inchangé.
- Le balayage de fréquence et seuil confirme qu’une hausse de fréquence fragmente les petites masses terrestres et qu’un seuil d’eau de -1 supprime presque tous les lacs ; ces réglages sont donc conservés.


## v2.0 DEV_8_R65 — 2026-09-26 — continuité du Continental Custom

- R65 remplace la candidate R64, dont certaines seeds détachaient trop d’îles.
- Reprend la composition bruit R53, marge 0 %, falloff 8 % ; ajuste le biais
  principal à −40 et les seuils eau/montagne/neige à 0/130/180.
- Sur trois seeds à 384 et 768, la plus grande masse de terre représente au
  moins 99,6 % de la terre de chaque carte testée. Validation visuelle à faire.
- Aucune modification de Legacy, Upgraded ou des rivières.


## v2.0 DEV_8_R64 — 2026-09-26 — candidate Continental Custom à tester

- Ajoute un second preset Continental Custom de test, fBm + warp additif léger
  + couche ridged très légère ; R53 reste disponible pour comparaison.
- Valeurs explicites dans l’onglet Archétype : marge 0 %, falloff 6 %, seuils
  eau/montagne/neige 10/145/205. Legacy et ses moteurs ne changent pas.
- Balayage exploratoire : 168 compositions, puis validation comparative sur
  trois tailles et trois seeds. R64 approche les taux terre/relief du natif ;
  la validation visuelle utilisateur reste nécessaire.
- Aucune modification des rivières.


## v2.0 DEV_8_R63 — 2026-09-25 — marge de domaine par défaut à zéro

- Le défaut global de marge passe à 0 % pour que Legacy et Custom affichent le
  même réglage initial. La source native Legacy n’utilise pas ce cadre ; sa
  génération reste inchangée.
- Le preset R53 hérite de 0 % et couvre maintenant tout le carré de carte. La
  transition de bord demeure à 8 %. Le réglage explicite de 5 % conserve
  l’ancien cadre de 18 cellules sur la référence native.
- Le contrôle précise son unité et son aide distingue 0 % du réglage historique.
- Mesure preview à 256² / seed `20260920` : 0 % rapproche le premier terrain
  du bord (médiane 11 cases contre 30 à 5 %). L’eau passe de 45,6 % à 23,9 %.
- Qualification Custom : départs 6/6, déterminisme PASS, macro 4/6 ; les deux
  cas 768 dépassent la cible terre (86,2–86,8 %, limite 85 %). Recalibrer le
  profil si nécessaire, en conservant la marge demandée à 0 %.
- Les contrôles ciblés et `compileall` passent ; `pytest` est absent. Les
  rivières ne sont pas modifiées.


## v2.0 DEV_8_R62 — 2026-09-25 — correction du curseur natif des rivières

- Relecture du désassemblage brut de l’EXE joint : l’index de départ est le
  `0x600` laissé par la dernière passe de raffinement. Le scan avance de
  `0x97`, reboucle sur la surface, et exécute `4 × surface` tentatives.
- Le test de marge `<8` / `>taille−8` précède l’appel PRNG ; le seuil natif est
  `0x07D0`. R62 restaure cette phase de parcours dans Legacy et Upgraded.
- R61 employait `0xC000` à tort. Son test ciblé validait cette constante
  interne, pas sa parité avec le binaire ; il est remplacé par une régression
  qui attend le premier point valide `(92,8)` à 256².
- Le taux Custom `0,4`, son nettoyage des composantes orphelines et les entrées
  de relief personnalisées restent hors du contrat natif strict. La parité
  visuelle en jeu reste à vérifier.
- Les 16 fonctions ciblées, `compileall`, l’empaquetage et le self-test du ZIP
  extrait (7 contrôles) passent. Le ZIP source contient 258 fichiers. La suite
  complète n’a pas été lancée, car `pytest` est absent de l’interpréteur.

## v2.0 DEV_8_R61 — 2026-09-24 — balayage natif des rivières

- Candidate supersédée : son curseur `0xC000` ne correspond pas au `0x600` lu
  dans la passe native. Le test R61 avait encodé la mauvaise valeur ; ses tests
  verts ne démontraient pas la parité avec l’EXE. Le sélecteur de premier pas
  partagé par les rivières bonus est conservé en R62.

## v2.0 DEV_8_R60 — 2026-09-24 — rivières Custom dans les deux moteurs

- Étend au moteur Legacy le recalage R59 des rivières pour tout profil
  d’archétype qui utilise une source de relief non native ou une couche de
  noise active. Le taux effectif est `0,4 × taux demandé` dans Legacy et
  Upgraded ; le réglage affiché et sa valeur restent ceux choisis par
  l’utilisateur.
- Après les transitions et la copie miroir finale, les deux moteurs retirent
  les composantes HEX6 de rivière qui n’ont aucun voisin Eau 0–7 ou Rive. Le
  nettoyage est répété après la reprise des générations différées. Le gate dur
  `CUSTOM_RIVER_WATER_CONNECTION` s’applique à ces profils dans les deux
  pipelines.
- Le profil Legacy natif garde son comportement : génération explicite avec
  le profil continental natif bit à bit identique au chemin natif implicite
  pour le relief, le terrain, les variantes et les marqueurs.
- Sur R53 adaptatif, trois seeds par taille (256², 384², 512²), Legacy et
  Upgraded donnent les mêmes nombres de cases rivière : médianes `918`,
  `1325` et `2238`. Aucune sortie ne contient de composante orpheline. Une
  copie miroir Legacy (seed `20260921`, mode 1) produisait encore un fragment
  isolé de 15 cases ; le nettoyage final le retire en préservant la symétrie.
- Les 24 combinaisons des deux moteurs, trois seeds et quatre modes miroir
  passent les validations dures à 384² ; les deux chemins différés passent
  également. Les neuf tests ciblés du fichier rivière passent par exécution directe,
  `compileall` passe et le self-test de l’archive source extraite passe. La
  suite pytest est indisponible (`pytest` absent). R60 reste une candidate
  locale : test visuel Windows demandé, particulièrement sur les cartes 256².

## v2.0 DEV_8_R59 — 2026-09-24 — densité et connexions des rivières Custom

- Calibre à `0,4` le taux de base des rivières dans le chemin Upgraded utilisant
  un relief de bruit. Le taux demandé reste celui du réglage utilisateur ; le
  taux effectif est exposé séparément dans les métadonnées. Le chemin Legacy et
  les profils natifs sans relief bruité gardent leur comportement.
- Après les transitions de terrain, retire uniquement les composantes HEX6 de
  rivière du Custom bruité qui ne touchent ni Eau 0–7 ni Rive. Une validation
  stricte `CUSTOM_RIVER_WATER_CONNECTION` verrouille cette règle.
- Diagnostic de la cause : le balayage de compatibilité en place pouvait
  effacer un maillon aval après avoir déjà vérifié l’amont, laissant quelques
  cases de rivière orphelines. À 384², seed `20260920`, il effaçait 38 cases
  et laissait deux fragments de 1 et 3 cases.
- Sur R53 adaptatif et trois seeds, médianes de cases de rivière Legacy →
  Custom R59 : `737 → 918` à 256², `1461 → 1325` à 384² et `2201 → 2238` à
  512². À 768², seed `20260920`, `4234 → 4251`. Les sorties mesurées n’ont
  aucune composante orpheline ; la variabilité reste plus élevée à 256².
- Les tests ciblés directs, le pipeline MapGenerator, le packaging source et
  son auto-test GUI après extraction passent ; `compileall` passe. La suite
  pytest n’a pas pu être lancée (`pytest` absent). Validation visuelle sous
  Windows encore requise.

## v2.0 DEV_8_R58 — 2026-09-23 — atténuation progressive des octaves fines

- Complète l’option R57 d’adaptation à la taille réelle du domaine : les
  octaves fines des sources, fusions, déformations `domain_warp` et masques de
  bruit associés perdent progressivement leur contraste quand la carte est
  plus petite que 768 cellules. La transition entre une et deux fois la
  période minimale utilise un smoothstep ; l’amplitude totale n’est pas
  renormalisée.
- La résolution des previews n’influence pas le domaine cible. Option
  désactivée, les calculs R57 ne changent pas ; à 768, la génération est
  bit-à-bit identique.
- Mesures HEX6 sur 3 seeds : à 256, les petites composantes d’eau et de
  montagne baissent nettement, avec une hausse de montagne médiane de 1,18 % à
  3,98 %. À 384, l’effet est modéré (22→10 composantes d’eau, 18→15
  montagneuses ; couverture de montagne 6,79 %→8,39 %). L’équilibre visuel
  reste à valider sous Windows.
- Compilation, contrôles directs déterminisme/référence 768, self-test de
  l’archive source et hashes protégés vérifiés. La suite `pytest` n’a pas pu
  être lancée, car `pytest` n’est pas installé dans l’interpréteur disponible.

## v2.0 DEV_8_R57 — 2026-09-23 — fréquences adaptatives par taille de carte

- Ajoute dans l’onglet Archétype une option désactivée par défaut qui adapte
  progressivement les fréquences de bruit au domaine réel de la carte. Les
  réglages du profil restent la référence à 768 cases ; sur un petit domaine,
  les fréquences baissent de façon modérée et les octaves trop fines sont
  retirées pour éviter le repliement du signal.
- L’option s’applique aux providers utilisés comme source principale et aux
  sources de fusion. Elle est enregistrée avec le profil ; les anciens profils
  migrent avec l’option désactivée. Les aperçus de composants emploient la
  taille effective de la carte, pas leur taille réduite d’affichage.
- Mesures exploratoires : deux workers accélèrent certains empilements de six
  sources, mais le preset R53 à trois sources ne gagne pas régulièrement ; la
  parallélisation globale n’est donc pas ajoutée.
- Les moteurs natifs Legacy/Upgraded restent inchangés lorsque l’option est
  désactivée. La validation visuelle Windows des petites et grandes cartes
  reste à faire.

## v2.0 DEV_8_R56 — 2026-09-23 — mini-previews mises en cache

- Réduit les calculs redondants des miniatures de fusion et de masque : un
  profil est normalisé une fois par pile, l’enveloppe est résolue une fois, et
  chaque miniature inchangée est réutilisée entre deux demandes de preview.
- Le cache est limité à 48 miniatures et indexé par seed, source, paramètres,
  domaine effectif et signal de masque. Une modification de force/opération
  seule conserve la miniature brute, une modification de source/paramètres/
  taille l’invalide. Les tableaux retournés sont des copies indépendantes.
- Aucun changement aux algorithmes des providers, à la source R53, aux cartes
  générées ni aux moteurs Legacy et Upgraded.

## v2.0 DEV_8_R55 — 2026-09-22 — cadrage des previews et providers multifractals

- Corrige le cadrage des miniatures de fusion : les marges absolues du profil
  Continental natif-calibré sont maintenant résolues par rapport au côté réel
  de la carte, puis réduites avec la miniature 128². Les fusions ne paraissent
  plus dézoomées par rapport à la source principale.
- Applique la même enveloppe extérieure aux previews et à l’application des
  masques en mode `native_calibrated`, sans changer le comportement des profils
  historiques en mode pourcentage.
- Ajoute `heterogeneous_fbm`, qui module le détail par le relief large, et
  `ridged_multifractal`, qui pondère les crêtes octave par octave. Ils sont
  disponibles comme source, fusion ou source de masque avec labels et réglages
  applicables cohérents.
- Conserve exactement la composition et les valeurs du preset Continental
  Custom R53 ; R55 ne retient aucun nouveau réglage de fusion.

## v2.0 DEV_8_R54 — 2026-09-22 — première tranche de providers supplémentaires

- Ajoute les providers génériques `hybrid_fbm` et `turbulence` pour explorer
  respectivement un relief multifractal dépendant de la structure large et un
  détail multi-échelle plus irrégulier.
- Décompose le provider cellulaire en métriques autonomes `worley_f1`,
  `worley_f2` et `worley_f2_minus_f1`, sans modifier la sortie historique de
  `worley`.
- Rend ces providers disponibles dans la source principale, les fusions et les
  masques de l’onglet Archétype, avec labels FR/EN/DE/ES et applicabilité des
  réglages cohérente.
- Conserve exactement le preset nommé Continental Custom R53 : R54 ajoute des
  briques d’exploration, mais ne choisit aucune nouvelle composition à sa place.

## v2.0 DEV_8_R53 — 2026-09-22 — enveloppe océanique Continental native

- Conserve la composition R52 (`fbm`, `domain_warp blend 15 %`, `ridged add
  12 %`) et corrige uniquement son domaine extérieur.
- Calibre le cadre et la transition sur la bibliothèque native 768 : environ
  18 cellules de cadre et 31 cellules de transition, en valeurs absolues.
- La marge océanique du Custom ne croît donc plus avec le côté de la carte ;
  les moteurs Legacy/Upgraded et le Continental natif restent inchangés.
- Ajoute les assertions de profil et de résolution de domaine à la
  qualification R53.

## v2.0 DEV_8_R52 — 2026-09-22 — preset Continental par composition de noises

- Ajoute le preset nommé `Continental Custom R52 — fBm + domain warp + crêtes`.
  Il compose une source fBm autonome avec une fusion `domain_warp` en
  `blend 15 %`, puis une fusion `ridged` en `add 12 %`.
- Ajoute un sélecteur de profil dans l’onglet Archétype : la composition
  remplit les mêmes champs inspectables et éditables que l’utilisation
  manuelle de l’onglet ; aucun dessin ou gabarit de forme n’est injecté.
- Ajoute `tools/qualify_continental_custom.py`, qui rejoue la matrice macro et
  le gate dur des départs sur le chemin Custom basé sur Legacy.
- Conserve le Continental natif comme référence et laisse le diagnostic R51
  disponible sans l’installer comme preset actif.

## v2.0 DEV_8_R51 — 2026-09-22 — calibration Continental provisoire

- Ajoute le profil dérivé Continental Custom R51 — relief compact, sans
  remplacer le Continental natif ni modifier le chemin Legacy. La calibration
  agit seulement sur l’échelle de forme (96 %) et le contraste du relief
  (105 %) réellement consommés par la source native.
- Ajoute tools/qualify_continental.py, qui compare macro-forme et baseline
  native puis exécute un gate de départs sur le chemin Custom basé sur Legacy :
  validations dures, nombre exact, unicité et bornes des départs.
- Conserve startable_mass comme diagnostic souple et garde le mode Upgraded
  comme comparaison optionnelle ; aucun nouveau preset actif n’est installé.

## v2.0 DEV_8_R50 — 2026-09-22 — qualification des masques manuels

- Ajoute une qualification déterministe des masques dessinables/importés sur
  plusieurs tailles, seeds et miroirs (`tools/qualify_manual_masks.py`).
- Le rapport mesure le signal importé, l’effet sur la preview complète, la
  variation conservée hors masque, la stabilité de couverture et la bordure
  d’eau native, avec un fixture asymétrique reproductible et un chargement
  d’image grayscale identique à l’éditeur.
- Aucun changement de génération, de format, de Legacy, d’Upgraded ou de
  comportement des rivières.

## v2.0 DEV_8_R49 — 2026-09-22 — thème sombre de l’éditeur de masques

- Corrige le fond de la nouvelle fenêtre d’édition des masques afin qu’il
  reprenne réellement la palette active, notamment le thème sombre.
- Aligne aussi le fond et la bordure du canevas sur les couleurs sémantiques
  du thème, sans modifier le dessin, le stockage ou l’application du masque.
- Documente le comportement des rivières hors Legacy comme chantier séparé,
  explicitement reporté après DEV8.

## v2.0 DEV_8_R48 — 2026-09-22 — masques dessinables et importables

- Ajoute le provider générique « Dessin libre » dans la pile indépendante des
  masques. Chaque slot peut maintenant ouvrir un éditeur 64×64, peindre en
  niveaux de gris, effacer, importer une image et exporter la grille courante.
- La grille manuelle est resamplée dans le même cadre spatial que les autres
  masques ; taille, position, rotation et douceur restent les seuls paramètres
  communs visibles. L’opération conserve la variation hors masque au lieu de
  transformer l’extérieur en zone plate.
- Les previews de slot utilisent le signal réellement appliqué par le pipeline.
  Les profils paramétriques précédents restent compatibles et le schéma passe
  à la version 16.

## v2.0 DEV_8_R47 — 2026-09-22 — contrat de masques générique

- Retire des cartes de masque les réglages propres à une forme. Chaque masque
  expose désormais seulement la géométrie spatiale commune ; les paramètres
  internes d’un provider restent conservés séparément pour ne pas dégrader les
  profils R46 et préparer les providers dessinés ou importés.
- Passe le nombre de fusions du profil neuf à `0`. Les profils qui enregistrent
  explicitement un nombre de fusions conservent ce nombre ; aucune fusion ne
  participe donc par défaut à un nouvel archétype.
- Le schéma d’archétype passe à la version 15 et normalise les anciennes
  données de masque vers ce contrat sans modifier les formes paramétriques
  déjà enregistrées.

## v2.0 DEV_8_R46 — 2026-09-22 — pile de masques autonome

- Remplace le gabarit global R44 par une section indépendante de masques,
  séparée des lignes de fusion et manipulable comme une pile : nombre,
  activation, ordre, duplication, suppression, type, opération et influence.
- Les formes étoile, cœur, serpent et volcan modulent le champ complet après
  la source principale et les fusions. Leur bord est progressif et l’extérieur
  conserve la variation du bruit ; aucune découpe dure ni génération imbriquée
  dans une fusion n’est introduite.
- Les profils R44 migrent vers un premier masque doux ; les anciennes données de
  gabarit restent compatibles à la lecture mais ne sont plus un second étage
  caché. Le dessin manuel et l’import de masques restent la prochaine tranche.

## v2.0 DEV_8_R45 — 2026-09-22 — correctif de démarrage

- Corrige le crash de démarrage de R44 : le formateur local des valeurs était
  appelé par les contrôles de gabarit avant sa définition dans le rendu de
  l’onglet Archétype.
- Ajoute une régression ciblée sur l’ordre définition/utilisation ; aucun
  comportement de génération ni aucun paramètre de R44 ne change.

## v2.0 DEV_8_R44 — 2026-09-22 — première tranche des gabarits de formes

- Remplace l’expérience R43 de masques attachés aux sources par un gabarit
  spatial attaché à l’archétype.
- Ajoute les formes paramétriques étoile, cœur, serpent et volcan, avec taille,
  déplacement, rotation, douceur des bords et réglages propres à chaque forme.
- Ajoute un aperçu dédié du gabarit ; les sources de bruit restent autonomes et
  les fusions sont contraintes par la silhouette avant la normalisation native.
- Les profils R43 et antérieurs migrent avec un gabarit `none` et leurs anciens
  masques sont neutralisés à la frontière de schéma ; Legacy/Upgraded restent
  inchangés lorsque le gabarit est neutre.

## v2.0 DEV_8_R43 — 2026-09-21 — masques de sources autonomes

- Ajoute à la source principale et à chaque fusion un groupe « Masque /
  modulation », repliable et neutre par défaut.
- Les masques disponibles sont hauteur, bordure rectangulaire, bande X, bande
  Y, direction, pente, courbure et noise secondaire ; leur influence et leur
  inversion sont réglables.
- Les masques sont appliqués à l’intérieur du cadre fini déjà utilisé par la
  source. Ils ne créent ni génération infinie ni masque radial implicite, et
  les profils antérieurs migrent avec le type `none` identitaire.
- Le schéma d’archétype passe à la version 12 ; Legacy/Upgraded restent
  inchangés lorsque les masques sont neutres.

## v2.0 DEV_8_R42 — 2026-09-21 — correction de l’espace de travail

- Ancre réellement les contrôles de l’en-tête en haut de leur zone lorsque le
  séparateur horizontal est déplacé ; agrandir l’espace au-dessus des previews
  ne crée donc plus de vide entre le bord supérieur et les contrôles.
- Conserve le reflow historique de « Session / Comparaison » : bloc central en
  largeur confortable, puis bloc complet sous les contrôles lorsque la largeur
  disponible devient compacte.
- Réduit l’espace visuel entre le titre d’un groupe de réglages repliable et
  son contenu.
- Retire le redimensionnement adaptatif introduit par R41 pour les mini-previews
  de sources et de fusions ; elles reviennent à leur surface fixe de 128²,
  jusqu’à une future tranche dédiée.

## v2.0 DEV_8_R41 — 2026-09-21 — espace de travail redimensionnable

- Rend le groupe « Fondamentaux » repliable comme les trois groupes avancés,
  tout en le laissant ouvert par défaut pour conserver un point d’entrée
  immédiat sur chaque source.
- Les mini-previews source et fusion calculent toujours leurs tableaux en basse
  résolution, mais leur surface d’affichage suit la taille de la carte et se
  repeint depuis le dernier résultat validé ; redimensionner l’interface ne
  relance donc pas la génération du bruit.
- Ajoute un second séparateur vertical entre l’en-tête et la zone carte/onglets.
  Le séparateur horizontal carte/onglets reste indépendant, les deux hauteurs
  ont des limites adaptées aux petites fenêtres et la position verticale est
  mémorisée dans les préférences.

## v2.0 DEV_8_R40 — 2026-09-21 — groupes de réglages repliables

- Regroupe les réglages de chaque source de l’éditeur de noisemaps en quatre
  familles : fondamentaux, transformations de sortie, remappage et
  coordonnées.
- Les fondamentaux restent visibles ; les trois familles avancées sont
  repliables séparément pour chaque source. Aucun paramètre n’est supprimé,
  désactivé par ce regroupement ou déplacé vers un autre profil.
- Le compactage est purement ergonomique : les valeurs, les callbacks, les
  miniatures, les previews et la génération Legacy/Upgraded restent inchangés.
- Corrige la visibilité des groupes repliés : leur en-tête reste maintenant
  présent quand le contenu est masqué, afin que sortie, remappage et
  coordonnées puissent réellement être ouverts.

## v2.0 DEV_8_R39 — 2026-09-21 — resets locaux et grilles de fusions

- Ajoute deux resets locaux ciblés dans l’onglet Archétype : un pour le bloc
  morphologie + source du relief + seuils, et un pour l’éditeur de fusions.
  Ils restent désactivés lorsque leur bloc n’est pas modifié ; aucun bouton
  n’est ajouté à chaque fusion et le reset global est conservé.
- Ces resets synchronisent les contrôles et la pile existants en place, sans
  reconstruire l’onglet ni effacer les previews visibles.
- Sépare les grilles internes de chaque fusion : l’en-tête, les paramètres de
  bruit et les actions disposent désormais de leurs propres colonnes. Les
  champs longs ne décalent plus les réglages des lignes suivantes, sans retirer
  de paramètre ni modifier le pipeline de génération.

## v2.0 DEV_8_R38 — 2026-09-21 — remappage avancé des noises

- Ajoute à chaque source autonome des points noir/blanc, des seuils bas/haut
  durs ou adoucis, un plancher/plafond de sortie et une courbe asymétrique.
- Les réglages sont indépendants pour la source principale et chaque fusion,
  appliqués avant le cadre rectangulaire fini et neutres par défaut.
- Le schéma d’archétype passe en version 11 ; les profils R37 et antérieurs
  migrent avec des valeurs identitaires.

## v2.0 DEV_8_R37 — 2026-09-21 — transformations de coordonnées

- Ajoute à chaque source autonome un décalage X/Y, une échelle X/Y
  indépendante, une répétition X/Y et une symétrie X/Y réglables.
- Ces transformations sont appliquées avant les remappages de sortie et
  restent bornées par le domaine rectangulaire fini des sources.
- Le schéma d’archétype passe en version 10 ; les valeurs identitaires
  préservent les profils R36 et antérieurs.

## v2.0 DEV_8_R36 — 2026-09-21 — transformations communes des noises

- Ajoute à chaque source de bruit autonome des remappages indépendants du
  provider : inversion, valeur absolue, gamma et terrasses avec mélange
  réglable. Les transformations sont appliquées avant le cadre fini et avant
  le pipeline macro natif.
- Les valeurs identitaires sont ajoutées à la migration du schéma 9 ; les
  profils existants conservent donc exactement leur comportement par défaut.
- Déplace l’aide de l’éditeur de noisemaps dans le titre de sa section, au
  lieu de laisser le texte explicatif isolé sous les fusions.

## v2.0 DEV_8_R35 — 2026-09-21 — preview fidèle et agencement corrigé

- Supprime l’affichage de la passe indicative avant le résultat exact. La
  dernière preview valide reste visible pendant le calcul ; lors de la
  première génération ou après un reset, aucune carte intermédiaire étrangère
  au rendu Legacy n’est peinte.
- Rend la miniature « Source principale » à partir du même raster signé et des
  mêmes transformations que « Bruit / hauteur », avec la même projection. Elle
  ne peut donc plus montrer une géographie différente.
- Corrige le double positionnement de la section « Seuils du relief » et la
  place réellement en colonne 2, en haut du bloc « Morphologie du relief ».

## v2.0 DEV_8_R34 — 2026-09-20 — previews sans détour et fusion Solo cadrée

- Le mode « Solo » conserve désormais l’état « Activer » de la fusion
  sélectionnée : une fusion désactivée ou à force nulle ne peut plus être
  réactivée implicitement. Le bouton est grisé dans ce cas et son tooltip
  rappelle qu’il s’agit d’une isolation de preview, source principale incluse.
- Quand le lissage macro est désactivé, le worker ne lance plus la passe
  indicative 192² avant la preview exacte. Une seule génération autoritative
  est commitée, ce qui supprime l’étape visuelle et le coût redondant ; le
  raffinement natif reste bien distinct de `_relax_relief`.
- Corrige la miniature de la source principale Legacy : elle reconstruit le
  champ natif brut pré-sculpture au lieu de réutiliser une hauteur transformée
  par la morphologie ou une fusion. Les rapports exacts des sources actives
  remplacent aussi les miniatures rapides à la fin du calcul.
- Resserre visuellement « Seuils du relief » dans le bloc de morphologie sans
  confondre son rôle sémantique, et déplace les explications longues vers des
  tooltips compacts.

## v2.0 DEV_8_R33 — 2026-09-20 — pile de fusions manipulable

- Ajoute à chaque carte de fusion des actions de déplacement haut/bas,
  duplication et suppression ; l’ordre visible devient l’ordre d’exécution
  persistant des slots.
- Ajoute un mode « Solo » limité à l’aperçu : une seule fusion est activée
  dans la copie de preview, sans désactiver ni modifier les autres fusions du
  profil réellement utilisé par le générateur.
- Conserve les slots cachés, les miniatures brutes 96² et les previews en
  place pendant ces opérations ; le plafond reste fixé à six fusions.

## v2.0 DEV_8_R32 — 2026-09-20 — fusions dynamiques et previews accessibles

- Rend le nombre de fusions configurable de `0` à `6`. Les slots masqués
  conservent leurs réglages et ne participent pas à la composition tant qu’ils
  ne sont pas inclus dans le nombre demandé.
- Ajoute à droite de la source principale et de chaque fusion une miniature
  brute 96² calculée directement depuis le provider, y compris avant
  activation d’une fusion, sans lancer le pipeline macro natif.
- Remonte le triptyque bruit/macro/contribution en tête de l’onglet Archétype
  et l’affiche sur trois colonnes compactes afin qu’il reste visible en 1080p.
- Précise que l’interrupteur de lissage retire uniquement `_relax_relief` : le
  raffinement natif, la sculpture éventuelle et les interpolations propres aux
  providers restent distincts et actifs.
- Fait évoluer le schéma d’archétype en version 8 tout en migrant les profils
  R31 et en préservant les deux fusions par défaut.
- Place la section « Seuils du relief » en seconde colonne, à côté de la source
  du relief, pour réduire la hauteur de l’éditeur sans toucher au pipeline.

## v2.0 DEV_8_R31 — 2026-09-20 — preview exacte et applicabilité des réglages

- Remplace, à la fin du calcul exact, la noise map rapide plafonnée à 192² par
  le champ exact demandé ; les tailles 256² et supérieures ne réutilisent donc
  plus une carte d’une autre résolution.
- Commit également la contribution exacte du laboratoire quand une source ou
  une fusion est active, sans effacer l’ancienne image pendant le calcul.
- Désactive les contrôles non consommés par la famille sélectionnée et les
  réglages de cadre quand la source est Legacy native ; la fréquence du bruit
  blanc, les octaves de Perlin et les réglages de warp hors Domain Warp ne sont
  plus présentés comme s’ils avaient un effet.
- Renforce les tests du chemin de relaxation macro et du remplacement de la
  preview indicative par la preview exacte.

## v2.0 DEV_8_R30 — 2026-09-20 — lissage macro optionnel et ergonomie de source

- Ajoute à l’onglet Archétype un interrupteur de lissage de la carte macro.
  Désactivé, l’aperçu exact s’arrête après la sculpture native et avant
  `_relax_relief`, ce qui accélère la recherche de paramètres de bruit.
- Conserve la relaxation dans les générations Legacy/Upgraded réelles et garde
  le comportement lissé par défaut dans l’aperçu.
- Isole la première sélection de source du relief dans une ligne dédiée afin
  que son champ reste visuellement adjacent à son label.
- Ajoute au TODO la future remise à l’échelle des terrains et objets non liés à
  la macro-forme selon le terrain réellement disponible, au plus tard en v2.1.

## v2.0 DEV_8_R29 — 2026-09-20 — éditeur de noisemaps autonome

- Remplace les trois providers faiblement réglables par neuf familles de bruit
  autonomes : White, Value, Perlin, Simplex, fBm, Billow, Ridged, Worley et
  Domain Warp, en plus de la référence Legacy native.
- Expose par source fréquence, octaves, lacunarité, gain, rotation, étirement,
  bias, contraste, warp, fréquence du warp et décalage de seed.
- Transforme les deux anciennes couches terrestres en sources de fusion sur le
  champ complet avec `replace`, `blend`, `add`, `subtract`, `multiply`, `min`
  et `max` ; la soustraction peut désormais creuser de l’eau.
- Intègre une limite rectangulaire au domaine de chaque source, avec marge et
  transition vers l’eau réglables, sans masque radial imposant des îles rondes.
- Sépare l’état personnalisé de l’Archétype du mode Générateur : modifier une
  noisemap ne sélectionne plus le mode Générateur `Custom`.
- Rétablit des previews indépendantes sans flash : noisemap et contribution
  directes en 192², macro indicative immédiate, puis macro native exacte en
  arrière-plan. L’ancienne image reste visible jusqu’à son remplacement.
- Réduit l’affichage statistique de l’onglet à la répartition macro compacte et
  donne la priorité aux contrôles de création/fusion.

## v2.0 DEV_8_R27 — 2026-09-20 — matrice de cibles et qualification des providers

- Ajoute une matrice versionnée pour Continental, Grandes îles et Petites îles,
  couvrant les tailles natives `384–768`, les cas de joueurs représentatifs et
  les miroirs utilisés par la première qualification.
- Ajoute un rapport déterministe des providers de relief existants sur la
  macro-preview : part terre/eau, bordure d’eau, masse dominante, contact de
  côte et part montagne/neige, avec des gates explicites et lisibles.
- Ajoute `tools/qualify_archetypes.py` pour reproduire la comparaison avec une
  seed, une taille, un miroir ou un sous-ensemble de providers donné.
- La qualification actuelle est volontairement limitée à la macro-preview :
  starts, constructibilité, ressources, hydrologie détaillée et validation
  éditeur/jeu restent des gates ultérieurs. Aucun provider, profil cible non
  implémenté ou réglage de noise n’est ajouté dans R27.
- Le run par défaut (`miroir 0`) passe `12/12`. En `miroir 3`, un cas natif
  existant (`native_legacy`, `384²`, seed `20260920`) tombe à `0,23 %` de
  montagne/neige et donne `11/12` ; les providers indépendants passent `9/9`.
  R27 conserve ce diagnostic au lieu de modifier le moteur natif ou d’assouplir
  le gate sans qualification supplémentaire.

## v2.0 DEV_8_R26 — 2026-09-20 — cycle de preview atomique

- Conserve le dernier triptyque complet (bruit/hauteur, macro et contribution
  brute) visible pendant tout le recalcul d’une nouvelle preview.
- La phase indicative n’est plus peinte : elle ne peut plus remplacer la
  contribution précédente par une image neutre ni mélanger deux demandes.
- Prépare les trois nouvelles images avant de modifier les objets `Canvas`,
  puis mémorise le résultat seulement après leur commit complet ; une erreur
  ou une valeur invalide conserve donc l’ancienne vue intacte.
- Ne modifie ni les providers de bruit, ni les options d’archétype, ni la
  génération Legacy/Upgraded. Cette révision ferme d’abord le cycle de rendu
  avant la qualification comparative des providers prévue par la roadmap.

## v2.0 DEV_8_R25 — 2026-09-20 — previews stables et comparaison des providers

- Supprime le flash des previews d’archétype lors d’un re-preview : les images
  sont remplacées dans leurs objets `Canvas` existants au lieu d’effacer les
  panneaux avant chaque rendu.
- Affiche une contribution neutre pendant le calcul exact, sans laisser une
  ancienne contribution ou un panneau vide visibles.
- Ajoute au rapport du laboratoire la part de terre brute et les quantiles
  P10/P50/P90 de la source sélectionnée pour faciliter la comparaison des
  providers indépendants.

## v2.0 DEV_8_R24 — 2026-09-19 — contribution des couches isolée

- Corrige la régression de R23 : le troisième aperçu ne rend plus une copie du
  champ source lorsque seules les sources de relief sont modifiées.
- Sépare dans le laboratoire le delta de la source (`source_delta`) et celui
  des couches (`layer_delta`). L’image 3 reprend uniquement la contribution
  brute des couches, en rouge/bleu ; le champ composé reste réservé au rapport
  et au pipeline de génération.

## v2.0 DEV_8_R23 — 2026-09-19 — correction de la composition brute

- Corrige le troisième aperçu du laboratoire : il rend maintenant la
  composition brute réelle (`source_height` + couches), au lieu de visualiser
  le delta entre la source indépendante et le champ Legacy de référence.
- Conserve ce delta dans le rapport du laboratoire pour les diagnostics, sans
  le confondre avec la forme de la source active.

## v2.0 DEV_8_R22 — 2026-09-19 — domaine fini des providers de relief

- Rejette l’essai R21 d’enveloppe appliquée après la génération ; R22 repart
  de R20 sans empiler une correction sur le champ obtenu.
- Génère chaque provider indépendant dans un rectangle intérieur fini avec des
  conditions de bord faibles intégrées au bruit ; l’extérieur est directement
  de l’eau et les formes restent éloignées du cadre.
- Réduit le nombre de cellules calculées pour les previews dynamiques, tout en
  conservant l’indépendance du champ central et la parité native par défaut.

## v2.0 DEV_8_R20 — 2026-09-19 — providers de bruit indépendants

- Corrige le recadrage de R19 : un remplacement de bruit ne doit pas
  conserver la côte ou le masque terrestre Legacy.
- Ajoute trois sources complètes de relief (`fractal_fbm`, `warped_fbm`,
  `ridged_fbm`) qui génèrent une matrice brute entière, eau comprise, avant
  le pipeline natif de normalisation, sculpture, relaxation et classification.
- Garde `native_legacy` comme source par défaut avec parité binaire ; les
  couches optionnelles ciblent désormais `source_land`, c’est-à-dire le
  domaine de la source réellement sélectionnée.
- Étend le laboratoire et l’interface pour distinguer source de référence,
  source active, champ composé et contributions de couches.
- R20 ne crée pas encore de rôle lac/eau spécialisé : il valide d’abord la
  qualité et l’indépendance des providers de relief.

## v2.0 DEV_8_R18 — 2026-09-19 — laboratoire et contrat explicite des couches

- Fait passer le schéma des profils à la version 5 et migre les profils R17
  vers un contrat explicite par couche : `source`, `role`, `mask`, `operation`,
  `stage` et `order`. L’ancienne clé `family` reste acceptée comme alias.
- Ajoute un laboratoire déterministe du champ pré-normalisation : champ natif,
  champ composé, domaine terrestre, contribution de chaque couche, cellules
  touchées, bornes et moyenne du delta.
- Relie ce rapport à la preview complète et affiche une carte des contributions
  (rouge = rehausse, bleu = abaissement) ainsi que le détail sémantique de
  chaque couche dans les diagnostics.
- R18 ne remplace toujours pas le bruit Legacy, n’ajoute pas encore de rôle
  eau/lac et ne modifie pas la sortie native par défaut.
- Vérifications R18 : `499 passed`, compilation, self-test source, smoke-test
  (`34` validations Upgraded + `18` Legacy) et empreintes natives protégées —
  PASS ; la validation visuelle Windows reste nécessaire.

## v2.0 DEV_8_R17 — 2026-09-19 — couches de relief sémantiques et protégées

- Repositionne les couches de bruit optionnelles avant la normalisation, la
  sculpture et la relaxation natives. Elles modifient le relief terrestre
  existant au lieu d’ajouter un champ global après le relief final.
- Introduit le rôle `land_relief` et la fusion explicite `add`/`subtract`.
  Les cellules natives d’eau sont conservées, y compris sur la couronne
  extérieure ; R17 ne tente pas encore de créer des lacs ou des masques d’eau.
- Remplace le champ unique par un bruit déterministe multi-échelles, partagé
  par les previews, Legacy et Upgraded. Les couches actives ne réutilisent pas
  le cache du champ natif non modifié, afin d’éviter une preview incohérente.
- Rend la section UI lisible comme des composants de relief et refuse les rôles
  ou opérations non implémentés dans le profil normalisé.
- Vérifications R17 : `493 passed`, compilation, self-test source, smoke-test
  (`34` validations Upgraded + `18` Legacy), tests de packaging et empreintes
  natives protégées — PASS ; la validation visuelle Windows reste nécessaire.

## v2.0 DEV_8_R16 — 2026-09-19 — premières couches de bruit combinables

- Ajoute au profil Continental deux couches de bruit procédurales optionnelles,
  empilables et déterministes : une famille douce et une famille en crêtes,
  chacune avec son échelle (`25–200 %`) et son intensité (`0–100 %`).
- Les couches sont désactivées par défaut ; `100 % / 100 %` et le profil natif
  inchangé conservent donc exactement la sortie existante.
- Le même transformateur est consommé par la noise map, la carte macro et les
  générateurs Legacy/Upgraded, avec une bordure d’eau réappliquée après la
  morphologie. Le seed rend chaque couche reproductible.
- Vérifications R16 : `490 passed`, compilation, self-test source, smoke-test
  (`34` validations Upgraded + `18` Legacy) et mesure de preview à
  `704²/768²` — la validation visuelle Windows reste nécessaire.

## v2.0 DEV_8_R15 — 2026-09-19 — progression de preview stabilisée

- La barre de progression de l’onglet Archétype suit maintenant une seule
  échelle : aperçu indicatif à `15 %`, calcul exact de `15 %` à `95 %`, puis
  `100 %` uniquement lorsque le résultat final est peint.
- Les rendus de snapshots lors d’un redimensionnement ne peuvent plus
  annoncer à tort `100 %` pendant qu’une nouvelle demande calcule encore.
- Une valeur ne peut plus reculer pendant une même demande ; elle ne revient à
  zéro qu’au lancement d’une nouvelle preview, à la pause ou en cas d’erreur.
- Vérifications R15 : `486 passed`, compilation, self-test et smoke-test — la
  validation visuelle Windows reste nécessaire.

## v2.0 DEV_8_R14 — 2026-09-19 — relaxation exacte accélérée

- Accélère la passe exacte `_relax_relief` utilisée par la preview macro et les
  générations Legacy/Upgraded : l’ordre des corrections, les écritures `uint8`
  et le nombre de passes restent identiques ; seul le support interne de la
  boucle est optimisé pour éviter les accès NumPy cellule par cellule.
- La preview conserve donc la macro exacte native, après l’étape indicative de
  R13, sans réduction de résolution ni approximation supplémentaire.
- Vérifications R14 : `485 passed`, 16 états natifs comparés à l’ancienne boucle,
  compilation et smoke-test — la validation visuelle Windows reste nécessaire.

## v2.0 DEV_8_R13 — 2026-09-19 — macro indicative instantanée

- La preview rapide affiche désormais la noise map et une macro provisoire à
  cinq couleurs dès que le champ pré-relaxation est disponible.
- Cette macro est explicitement indicative : elle est calculée depuis le
  bruit rapide, sans sculpture ni `_relax_relief`, puis remplacée atomiquement
  par la macro exacte issue de la heightmap native finale.
- Le statut de l’onglet distingue clairement la macro indicative de la carte
  exacte encore en cours ; les anciennes statistiques exactes sont masquées
  pendant cette phase pour éviter toute confusion.
- Aucun changement n’est apporté à la génération réelle, à la macro finale ou
  au chemin natif Legacy/Upgraded.
- Vérifications R13 : `485 passed`, compilation et smoke-test — la
  validation visuelle Windows reste nécessaire.

## v2.0 DEV_8_R12 — 2026-09-19 — chemin rapide de la noise map

- La noise map de l’onglet Archétype est maintenant produite par un chemin
  preview dédié qui s’arrête après le champ natif signé, avant la sculpture et
  la relaxation finale ; elle peut donc être affichée complète pendant que la
  carte macro exacte poursuit son calcul.
- Le champ natif non finalisé est mis en cache séparément de la morphologie :
  les changements de seuil, d’échelle ou de contraste réutilisent le même
  relief brut sans régénérer la noise map.
- La morphologie est réappliquée avant les copies miroir et la bordure d’eau,
  dans le même ordre que le moteur natif ; la parité des previews reste donc
  vérifiée pour les deux modes miroir et les deux paramètres éditables.
- L’échelle des formes est désormais plafonnée à `100 %` afin de conserver
  une couronne d’eau autour de la carte ; le contraste reste libre dans ses
  bornes existantes.
- La génération réelle Legacy/Upgraded conserve `_relax_relief`. Cette passe
  ordonnée corrige les écarts de hauteur entre voisins, répète jusqu’à
  stabilisation et traite les marqueurs natifs de carrés spéciaux ; seul le
  chemin d’affichage de la noise map s’arrête volontairement avant cette passe.
- Vérifications R12 : `484 passed`, compilation et smoke-test — la validation
  visuelle Windows reste nécessaire.

## v2.0 DEV_8_R11 — 2026-09-19 — première passe de morphologie Custom

- Ajoute dans le profil d’archétype les premiers paramètres réellement
  morphologiques : échelle spatiale des formes et contraste du relief.
- Les paramètres sont appliqués au même champ de hauteur que celui utilisé par
  la preview et par les moteurs Legacy/Upgraded ; ils ne sont pas de simples
  transformations d’affichage.
- Les valeurs `100 %` conservent la sortie native, avec une parité vérifiée
  pour les profils Custom inchangés. Les seuils eau/montagne/neige restent
  disponibles séparément.
- Ajoute une section d’interface dédiée et un schéma de profil versionné pour
  accueillir les futures couches de bruit, combinaisons et masques procéduraux.
- Vérifications R11 : `479 passed`, compilation et smoke-test — la validation
  visuelle Windows reste nécessaire.

## v2.0 DEV_8_R10 — 2026-09-19 — fondation des masses jouables

- Ajoute un diagnostic déterministe des masses terrestres connectées dans les
  aperçus de l’onglet Archétype, sans présenter cette mesure comme une
  validation complète des départs.
- Enregistre dans chaque carte la masse d’herbe qui porte réellement les
  départs provisoires : nombre de masses, taille de la principale, part de la
  surface et appartenance des départs.
- Ajoute une validation informative, non bloquante, pour signaler si tous les
  départs restent dans la plus grande masse d’herbe.
- Aucun pixel, choix de départ, contenu Legacy/Upgraded ou pipeline validé ne
  change dans cette fondation ; le solveur de répartition reste la prochaine
  étape.
- Vérifications R10 : `475 passed`, compilation, self-test source, smoke-test
  et contrôle après extraction — la validation visuelle Windows reste
  nécessaire.

## v2.0 DEV_8_R9 — 2026-09-19 — fiabilisation des callbacks Tk

- Invalide les callbacks `after_idle` de mise en page du Générateur lorsqu’une
  reconstruction détruit leurs anciens widgets ; les mesures et placements ne
  peuvent plus viser un chemin Tcl obsolète.
- Protège la détection de la molette sur le `popdown` temporaire des
  `Combobox`, que Tk peut retourner sans l’enregistrer dans l’arbre
  `nametowidget` de la fenêtre.
- Ajoute une régression ciblée pour ce cas et conserve les callbacks comme des
  no-op sûrs lorsqu’un widget disparaît pendant une passe de layout.
- Vérifications R9 : `473 passed`, compilation, self-test source, smoke-test
  et contrôle après extraction — la validation visuelle Windows reste
  nécessaire.

## v2.0 DEV_8_R8 — 2026-09-19 — contrat macro et parité de l’archétype

- Rend explicite le contrat Continental complet dans l’onglet Archétype :
  moteur de relief, famille de bruit, construction des plages, modèle de masse
  terrestre et absence de micro-îles.
- Les champs qui ne sont pas encore pilotés par un moteur réel sont verrouillés
  au niveau du profil ; seuls les seuils du relief restent éditables, sans
  risque de modifier un paramètre ignoré silencieusement.
- Renforce la parité entre les valeurs implicites du moteur natif et le profil
  Continental explicite sur plusieurs tailles et miroirs, pour Legacy comme
  Upgraded.
- Vérifications R8 : `472 passed`, compilation, self-test source, smoke-test
  et contrôle après extraction — la validation visuelle Windows reste
  nécessaire.

## v2.0 DEV_8_R7 — 2026-09-19 — cycle de vie des aperçus et diagnostic macro

- Les previews de l’onglet Archétype ne sont plus calculées ni planifiées
  lorsque cet onglet n’est pas actif ; les changements sont différés sans
  ralentir les autres vues.
- Un travail devenu obsolète est invalidé proprement, la dernière image
  complète reste affichée et un seul recalcul correspondant aux derniers
  paramètres est relancé au retour dans l’onglet.
- Ajoute sous les previews une répartition des cinq classes macro, avec un
  avertissement explicite lorsqu’une classe est absente du résultat courant.
- Vérifications R7 : `457 passed`, compilation, self-test source, smoke-test
  et contrôle après extraction — la validation visuelle Windows reste à
  effectuer.

## v2.0 DEV_8_R6 — 2026-09-18 — fidélité native et seuils du relief

- Les snapshots intermédiaires ne sont plus peints dans les canvases : la
  dernière preview complète reste visible jusqu’à l’application atomique du
  résultat final.
- Les deux aperçus sont recalculés par une seule passe native complète, à la
  taille demandée, sans résolution de travail plafonnée ni agrandissement
  approximatif. La noise signée et la heightmap finale proviennent de cette
  même passe.
- Les seuils du relief peuvent descendre jusqu’à la borne native observée
  `-30`. Le seuil neige est désormais borné à au moins `2` unités au-dessus
  du seuil montagne, garde-fou correspondant à la transition minimale.
- Les bornes relationnelles des Spinbox se mettent à jour en place et une
  saisie invalide revient à la dernière valeur acceptée.
- Vérifications R6 : `453 passed` et compilation — PASS. La validation
  visuelle Windows reste à effectuer.

## v2.0 DEV_8_R5 — 2026-09-18 — bruit signé et aperçu macro progressif

- Le rendu progressif ne met à jour que la carte macro ; la noise map reste
  celle du dernier résultat terminé pendant le calcul.
- Les tailles élevées utilisent une résolution de travail `256×256`, agrandie
  ensuite de façon déterministe, pour accélérer fortement les previews sans
  toucher au moteur exact des cartes finales.
- La noise map expose le champ natif signé avant le plancher de la heightmap :
  plage `-30 … 225`. La heightmap du jeu conserve son plancher `0`.
- L’aperçu adaptatif réagit aux changements de largeur de l’onglet et de sa
  surface de défilement après stabilisation de la géométrie.
- Vérifications R5 : `451 passed`, compilation, self-test source et smoke-test
  (`33` validations Upgraded + `17` Legacy) — PASS.
- Candidate locale : validation visuelle Windows encore nécessaire ; aucun
  push de DEV8 n’est effectué dans cette passe.

## v2.0 DEV_8_R4 — 2026-09-18 — fiabilisation des aperçus

- Candidate corrective après les premiers essais de R3.
- Conserve les derniers snapshots de bruit et de carte macro pendant le calcul,
  afin que le premier rendu et la progression restent visibles sans bloquer
  l’interface.
- Les changements de projection et de taille rerendent immédiatement le
  dernier snapshot, même avant la fin du calcul.
- Remplace les tailles fixes par Petite (ancienne plus grande taille), Grande,
  Très grande et Adaptative ; cette dernière suit la largeur utile de l’onglet.
- Vérifications R4 : `450 passed`, compilation, self-test source, smoke-test
  (`33` validations Upgraded + `17` Legacy), hashes protégés, archive fraîche
  et contrôle après extraction — PASS ; la validation visuelle Windows reste à
  effectuer.

## v2.0 DEV_8_R3 — 2026-09-18 — projections, cache et progression des aperçus

- Candidate locale suivante après validation utilisateur de R1 et R2.
- Ajoute le choix de projection carrée ou parallélogramme pour les deux
  aperçus, ainsi que trois tailles d’affichage sans recalcul de la carte.
- Sépare le bruit de sa classification macro, réutilise le bruit en mémoire
  pour une même configuration et accélère le chemin d’aperçu sans modifier le
  moteur exact des cartes finales.
- Rend les étapes intermédiaires visibles dans les deux fenêtres avec une
  barre de progression discrète ; l’aperçu précédent reste affiché pendant
  les changements.
- Les vrais hexagones et la génération live détaillée du Générateur restent
  reportés à la consolidation v2.1.
- Vérifications R3 : `449 passed`, compilation, self-test source, smoke-test
  (`33` validations Upgraded + `17` Legacy), hashes protégés, archive fraîche
  et contrôle après extraction — PASS ; la validation visuelle Windows reste à
  effectuer.

## v2.0 DEV_8_R2 — 2026-09-18 — aperçus live de l’éditeur d’archétypes

- Candidate de travail suivante après validation utilisateur de R1.
- Ajoute un aperçu déterministe du bruit natif et un aperçu macro réduit aux
  cinq classes eau, plage, herbe, montagne et neige, rafraîchis lors des
  changements de paramètres, de seed, de taille ou de miroir.
- Le calcul des tailles élevées passe par un worker afin de garder l’interface
  réactive ; les résultats obsolètes sont ignorés.
- Aucun nouvel archétype ni changement de contenu du Générateur dans cette
  passe.
- Vérifications locales : `447 passed`, compilation, self-test source,
  smoke-test et lint ciblé ; candidate R2 en attente de validation visuelle.

## v2.0 DEV_8_R1 — 2026-09-18 — socle de l’éditeur d’archétypes Custom

- Ajoute un profil macro déclaratif séparé pour l’archétype Continental :
  construction native du relief, seuils eau/montagne/neige et côte dérivée.
- Rend l’onglet Archétype fonctionnel dans Custom : il charge le profil de
  base, expose les paramètres réellement éditables, indique les modifications
  et permet de restaurer le profil d’origine.
- Une copie Custom inchangée conserve les résultats Legacy et Upgraded ; les
  seuils modifiés sont appliqués au terrain Custom sans modifier les routes
  natives directes.
- Les archétypes supplémentaires et les deux aperçus temps réel (noise et
  carte macro à cinq classes) ne sont pas encore inclus dans cette R1.
- Vérifications locales : `442 passed`, compilation Python, diagnostics source,
  smoke-test et contrôle après extraction ; R1 validée par l’utilisateur,
  mais le périmètre DEV8 reste ouvert.

## v2.0 DEV_7 — 2026-09-18 — validation de la finition ergonomique du Générateur

- Publie la candidate R26 validée par l’utilisateur comme checkpoint `DEV_7`.
- Clôt la passe UI du Générateur : retrait de l’aide redondante de Terrains,
  ordre des blocs denses, reflow responsive anticipé et grille Bonus à trois
  colonnes avec repli cohérent.
- Conserve uniquement les changements d’interface, de tests et de
  documentation ; aucun moteur, format, donnée ou règle de génération n’est
  modifié.
- Validation finale locale : `437 passed`, compilation, self-test source,
  smoke-test (`33` validations Upgraded + `17` Legacy), hashes protégés,
  contrôle après extraction et archive fraîche PASS.
- Prochaine tranche : archétypes Custom.

## v2.0 DEV_7_R26 — 2026-09-18 — densité des rangées et grille Bonus à trois colonnes

- Supprime l’aide redondante sur les pourcentages de la section Terrains et
  retire sa traduction devenue inutilisée, afin de ne plus élargir ni décaler
  inutilement le panneau.
- Place les blocs les plus denses à gauche : Décorations précède désormais
  Terrains dans la rangée qui les associe.
- Étend la grille des bonus de terrains à trois colonnes lorsque possible :
  Lac, Zones minérales rocheuses, puis Mini marais. Si trois colonnes ne
  tiennent pas, Lac/Zones minérales restent ensemble et Mini marais passe seul
  en dessous ; à défaut, les trois repassent en colonne unique.
- Ajoute une marge de sécurité de 32 px au reflow des sections pour qu’un
  couple se sépare avant que son bord ne touche la limite disponible.
- Aucun moteur, format, donnée ou règle de génération n’est modifié.
- Vérifications locales R26 : `437 passed`, compilation, self-test source,
  smoke-test (`33` validations Upgraded + `17` Legacy), hashes protégés,
  archive fraîche validée et contrôle après extraction ; le paquet contient
  339 fichiers. Hashes protégés inchangés.

## v2.0 DEV_7_R25 — 2026-09-18 — reflow responsive et hiérarchie des sections

- Corrige le reflow du Générateur : l’onglet suit désormais la largeur réelle
  de la fenêtre, puis revient en colonne lorsque les panneaux ne tiennent plus.
  Les couples équilibrés sont Poissons/Rivières, Arbres/Pierres et surtout
  Terrains/Décorations ; Terrains n’est plus placé à côté de Rivières.
- Réordonne les bonus de terrains en taille décroissante : Lac, Zones
  minérales rocheuses, puis Marais.
- Ancre les sections et les panneaux internes en haut de leur ligne afin qu’un
  panneau plus court ne soit plus décalé verticalement lorsqu’un voisin est
  déplié.
- Donne au statut « modifié » une couleur dédiée, proche de l’accent des
  titres mais distincte, tout en conservant Réinitialiser à ses côtés.
- Aucun moteur, format, donnée ou règle de génération n’est modifié.
- Vérifications locales R25 : `437 passed`, compilation, self-test source,
  smoke-test (`33` validations Upgraded + `17` Legacy), hashes protégés,
  archive fraîche validée et contrôle après extraction ; le paquet contient
  339 fichiers. Hashes protégés inchangés.

## v2.0 DEV_7_R24 — 2026-09-18 — responsive interne du Bonus et en-têtes compacts

- Étend la grille responsive aux panneaux internes du Bonus de départ :
  Forêts/Pierres de départ et Marais/Zones rocheuses se placent côte à côte
  lorsque leur largeur naturelle le permet ; le Lac reste sur une ligne dédiée.
- Sépare le titre, le marqueur « modifié » et l’action « Réinitialiser » dans
  une ligne compacte ; le bouton reste directement adjacent au statut, sans
  espace dépendant de la largeur du contenu.
- Aucun moteur, format, donnée ou règle de génération n’est modifié.
- Vérifications locales R24 : `437 passed`, compilation, self-test source,
  smoke-test (`33` validations Upgraded + `17` Legacy), hashes protégés,
  archive fraîche validée et contrôle après extraction ; le paquet contient
  339 fichiers. Hashes protégés inchangés.

## v2.0 DEV_7_R23 — 2026-09-18 — grille responsive du Générateur

- Introduit une disposition adaptative des sections du Générateur : une colonne
  lorsque la largeur disponible est insuffisante, deux colonnes dès que les
  cadres naturels tiennent côte à côte, et trois uniquement pour les rangées
  compactes réellement compatibles.
- Conserve les sections denses Bonus de départ, Minerais et Décorations sur une
  rangée dédiée ; à deux colonnes, Terrains reste également seul pour éviter
  une rangée déséquilibrée. Les couples Poissons/Rivières et Arbres/Pierres de
  construction peuvent ainsi rester côte à côte.
- Les cadres conservent leur largeur naturelle et la grille repositionne les
  widgets existants lors d’un redimensionnement ou d’un repli, sans
  reconstruction lors d’une modification d’input. Aucun moteur, format,
  donnée ou règle de génération n’est modifié.
- Vérifications locales R23 : `437 passed`, compilation, self-test source,
  smoke-test (`33` validations Upgraded + `17` Legacy), hashes protégés,
  archive fraîche validée et contrôle après extraction ; le paquet contient
  339 fichiers. Hashes protégés inchangés.

## v2.0 DEV_7_R22 — 2026-09-18 — matrice rocheuse isolée et cadres compacts

- Isole la matrice dense `Minerai / Surface / Quantité` des zones minérales
  rocheuses dans son propre conteneur, afin que les quatre réglages précédents
  ne créent plus un grand espace entre les colonnes.
- Réduit les six panneaux internes du Bonus à leur largeur naturelle au lieu de
  les étirer jusqu’au bord droit ; les séparateurs suivent également cette
  géométrie compacte.
- Aucun moteur, format, donnée ou règle de génération n’est modifié.
- Vérifications locales R22 : `436 passed`, compilation, self-test source,
  smoke-test (`33` validations Upgraded + `17` Legacy), hashes protégés,
  archive fraîche validée et contrôle après extraction ; le paquet contient
  339 fichiers. Hashes protégés inchangés.

## v2.0 DEV_7_R21 — 2026-09-18 — resserrement des aperçus et des contrôles Bonus

- Supprime les aperçus estimés peu informatifs des Arbres et du Bonus de
  départ ; conserve uniquement celui des Pierres de construction, qui calcule
  réellement gisements, stock et groupes.
- Rend le cadre restant compact au lieu de l’étendre jusqu’au bord droit.
- Colle les aides au libellé pour « Étendre la recherche si nécessaire » et
  remet les quatre réglages d’en-tête des zones minérales sur le gabarit
  `libellé → ? → contrôle`, tout en conservant la matrice dense des familles.
- Nettoie les traductions devenues inutilisées. Aucun moteur, format, donnée ou
  règle de génération n’est modifié.
- Vérifications locales R21 : `436 passed`, compilation, self-test source,
  smoke-test (`33` validations Upgraded + `17` Legacy), checksum, archive
  fraîche validée et contrôle après extraction ; le paquet contient 339
  fichiers. Hashes protégés inchangés.

## v2.0 DEV_7_R20 — 2026-09-18 — refonte ergonomique du Bonus de départ

- Réorganise le panneau Bonus en une colonne pleine largeur : règles communes,
  bonus d’objets, puis bonus de terrains et de ressources.
- Regroupe les contrôles des cinq bonus dans des panneaux cohérents, conserve la
  matrice dense des minerais et clarifie le bloc lac, poissons et rivières.
- Harmonise les aperçus estimés, leurs états désactivés et leurs tooltips ;
  déplace les explications détaillées hors des lignes permanentes.
- Raccourcit les libellés, ajoute les sous-titres et complète les traductions
  FR/EN/DE/ES nécessaires à la nouvelle hiérarchie.
- Aucun moteur, format, donnée ou règle de génération n’est modifié. La
  validation visuelle Windows de la candidate reste à effectuer avant tout
  checkpoint DEV ou publication.
- Vérifications locales R20 : `436 passed`, compilation, self-test source,
  smoke-test (`33` validations Upgraded + `17` Legacy), checksum, archive
  fraîche validée et self-test/smoke-test après extraction ; le paquet contient
  338 fichiers. Hashes protégés inchangés.

## v2.0 DEV_7_R19 — 2026-09-18 — rollback du staging R18

- Retire l’essai de frame de staging introduit en R18 après validation
  visuelle : le gain sur le clignotement était trop faible et la fluidité
  pouvait être moins bonne.
- Restaure le comportement R17 pour l’onglet Générateur ; aucune logique de
  génération, donnée, export ou section validée n’est modifiée.
- Conserve au TODO, sans version cible, la solution robuste à widgets
  persistants et mises à jour en place, avec la consolidation/amélioration/
  débogage poussés de la v2.1 comme horizon possible.
- Vérifications R19 : 10 tests ciblés Custom/controller, compilation,
  self-test source, smoke-test (`33` validations Upgraded + `17` Legacy),
  checksum binaire, intégrité/extraction ZIP et ré-emballage PASS ; le paquet
  contient 338 fichiers. La suite complète R17 reste à `433 passed` ; le
  rerun complet R19 attend un interpréteur disposant de `pytest`.

## v2.0 DEV_7_R18 — essai staging abandonné

- Essai local de construction du nouveau contenu dans un frame temporaire lors
  des changements explicites de mode ou d’archétype.
- Le gain visuel étant jugé insuffisant, voire potentiellement négatif, la
  candidate suivante revient au comportement R17. La solution robuste reste
  une tâche future sans version cible.

## v2.0 DEV_7_R17 — 2026-09-17 — transition Custom sans reconstruction

- Corrige le clignotement de la première modification dans l’onglet Générateur :
  le passage automatique d’un preset Legacy/Upgraded vers Custom met à jour le
  mode, le statut et la provenance sans détruire ni recréer les contrôles.
- Le champ modifié conserve son focus et l’état de rendu reste synchronisé ;
  les reconstructions complètes restent réservées aux changements explicites
  de mode, d’archétype ou de langue.
- Ajoute au TODO un audit transversal des clignotements liés aux changements
  d’options et des artefacts de redimensionnement.
- Aucun moteur, export, format ou réglage de génération n’est modifié.
- Vérifications R17 : 10 tests ciblés Custom/controller, compilation,
  self-test source, smoke-test, checksum binaire, extraction et ré-emballage
  de l’archive PASS ; le paquet contient 338 fichiers. La suite complète R16
  reste à `433 passed` ; le rerun complet R17 attend un interpréteur
  disposant de `pytest`.

## v2.0 DEV_7_R16 — 2026-09-17 — finition de la section Poissons

- Clarifie le tooltip de « Près des côtes » : seules les ressources en
  poissons sont limitées à la zone proche des côtes.
- Réordonne les contrôles : « Quantité moyenne », « Près des côtes », puis
  « Épaisseur de la bande ».
- Supprime la ligne visible redondante expliquant la dépendance de l’épaisseur
  de bande ; l’information reste dans son tooltip.
- Tranche limitée à l’ergonomie et à la microcopy de Poissons.
- Vérifications R16 : 10 tests ciblés Custom/controller, compilation,
  self-test source, smoke-test et extraction ZIP PASS ; la suite complète R15
  reste à `433 passed`, le rerun complet R16 attend un interpréteur disposant
  de `pytest`.

## v2.0 DEV_7_R15 — 2026-09-17 — cohérence des aperçus Custom

- Déplace l’avertissement de placement inférieur dans le tooltip du titre
  « Aperçu estimé », avec une aide sur deux lignes.
- Normalise les états désactivés des sous-options Forêts et Groupes de
  pierres ; une option désactivée est explicitement indiquée au lieu d’être
  confondue avec un calcul à zéro.
- Renomme les lignes de pierres en « Gisements totaux » et « Gisements
  exploitables » pour distinguer les gisements du stock d’unités.
- Considère le point 2 de la mini-roadmap de finition de l’onglet Générateur
  terminé ; le Bonus de départ reste hors de cette tranche.
- Vérifications R15 : 9 tests ciblés Custom/controller, compilation,
  self-test source, smoke-test et extraction ZIP PASS ; la suite complète R14
  reste à `433 passed`, le rerun complet R15 attend un interpréteur disposant
  de `pytest`.

## v2.0 DEV_7_R14 — 2026-09-17 — correction des aperçus estimés

- Corrige la lecture des nombres bruts des profils Legacy/Upgraded par les
  aperçus Arbres/Pierres : ils n’étaient pas des variables Tk et retombaient
  donc tous à `0`.
- Conserve la réactivité à la taille de carte, les calculs dérivés et les
  changements ergonomiques R13.
- Candidate locale R14 : test de régression ajouté ; 8 tests ciblés
  Custom/controller, self-test source, smoke-test et archive validés. La suite
  complète R13 reste à `433 passed` ; le rerun complet R14 attend un
  interpréteur disposant de `pytest`.

## v2.0 DEV_7_R13 — 2026-09-17 — aperçus Custom et microcopy ergonomique

- Supprime les aides visibles redondantes du type « activez X pour régler X ».
- Harmonise les aperçus Arbres/Pierres dans deux panneaux à lignes courtes,
  avec mise à jour immédiate selon les réglages et la taille de carte.
- Raccourcit le label du placement sur les variantes d’herbe et déplace les
  détails utiles dans son tooltip ; l’audit des autres liaisons label/tooltip
  ne demande pas de changement.
- Candidate locale R13 : `433 passed` ; aucun moteur, export ou réglage de
  génération validé n’est modifié ; self-test, smoke-test et archive à valider
  avant remise Windows.

## v2.0 DEV_7_R12 — 2026-09-17 — découplage Bonus et microcopy Custom

- Découple les moyennes propres aux zones minérales du Bonus de départ de
  « Minerais → Quantité moyenne » ; seule « Répartition » reste consommée par
  les surfaces en mode « Prorata ».
- Corrige l’indicateur « modifié » : une moyenne globale ne marque plus Bonus
  comme modifié et une moyenne saisie dans Bonus reste indépendante.
- Effectue la passe microcopy de l’onglet Générateur : unités explicites,
  libellés raccourcis, bornes `0/100/500 %` ou `0/100/200 %`, aides courtes et
  clarification des réglages du Bonus rocheux.
- Candidate locale : `431 passed` ; self-test, smoke-test (`33` Upgraded + `17`
  Legacy), checksum binaire et archive ZIP PASS ; aucun push ni release.

## v2.0 DEV_7_R11 — 2026-09-17 — norme d’aide et finition ergonomique Custom

- Normalise tous les repères `?` selon la règle « libellé → `?` → contrôle » ;
  le tooltip de la méthode des minerais distingue Legacy, Upgraded et Pixels
  aléatoires sur des lignes séparées.
- Réutilise les aides utiles des traductions pour Rivières, côtes, Arbres et
  Pierres, et explique visiblement les dépendances des contrôles désactivés.
- Ajoute un indicateur « modifié » et une réinitialisation par section, sans
  réinitialiser les autres réglages.
- Ajoute des aperçus estimés non éditables pour les quotas Arbres et Pierres,
  dépendants de la taille de carte et signalant les shortfalls possibles.
- Ne supprime aucune chaîne d’aide ; la passe Bonus reste reportée et les
  sections Rivières/Terrains/Minerais validées sont préservées.
- Candidate locale : `430 passed`, self-test/smoke/checksum/hashes PASS, aucun
  push ni release.

## v2.0 DEV_7_R10 — 2026-09-17 — nettoyage visuel ciblé de l’éditeur Custom

- Rapproche les repères `?` de leur texte dans les lignes concernées et
  regroupe le repère Décorations avec son libellé.
- Remet Poissons, Arbres et Pierres de construction sur une colonne par défaut,
  avec « Répartition des pousses » sur une ligne label/sélecteur unique.
- Aligne le stock moyen des pierres et place le nombre moyen de pierres par
  groupe sur sa propre ligne avec la variation.
- Préserve la matrice dense des Minerais/Décorations, les sections Rivières et
  Terrains validées, le moteur, les données et la passe Bonus reportée.
- Candidate locale : `430 passed`, self-test/smoke/checksum PASS, aucun push ni
  release.

## v2.0 DEV_7_R9 — 2026-09-16 — restauration visuelle depuis R4

- R9 reprend la base visuelle cohérente de R4 après abandon des régressions R5.
- Les zones d’information, sections développables, marqueurs et sprites
  d’origine sont conservés.
- Le moteur, les bonus, les traductions, le thème, les préférences et les
  assets fonctionnels restent inchangés.
- Candidate locale : aucune modification du dépôt `dev`, aucun push ni release.

## v2.0 DEV_6_R61 — 2026-09-15 — alignement vertical du bonus lac/rivière

- Le libellé du rayon devient « Rayon de contrôle eau native », avec une aide
  qui précise la mesure depuis la bordure du territoire et le rôle de `0`.
- Tous les contrôles du panneau lac/rivière sont maintenant sur une seule
  colonne : forme, rayon min, rayon max, contrôle eau, rivières puis poissons.
- La génération, le placement, les rivières et les limites de R60 restent
  inchangés.

## v2.0 DEV_6_R60 — 2026-09-15 — compactage de l’interface des bonus

- Le panneau lac/rivière reprend la grille compacte du bonus minéral : quatre
  colonnes, deux commandes par ligne, unités et maxima conservés, aide réduite
  à une seule ligne logique.
- Le libellé « Seuil d’eau native depuis la bordure » devient « Eau native à
  éviter » (et ses traductions équivalentes), avec une aide courte rappelant
  que `0` désactive l’évitement.
- Les listes de forme du lac et du mini-marais sont explicitement regroupées
  avec leur libellé ; aucune logique de génération n’est modifiée.

## v2.0 DEV_6_R59 — 2026-09-14 — seuil et diagnostics du bonus lac/rivière

- Le seuil d’eau native depuis la bordure de territoire est désormais
  désactivé explicitement par `0` ; une valeur positive conserve le filtre de
  proximité. Aucun autre comportement de placement n’est modifié.
- Le bonus lac/rivière expose dans ses métadonnées des compteurs compacts par
  joueur et globaux : candidats essayés/acceptés et causes de refus (eau
  proche, centres, emprise, collisions, forme, embouchure, tracé ou
  transition). Cela permet d’expliquer un shortfall sans ajouter de bruit à
  l’interface.
- R59 ne modifie ni les formes validées, ni les profondeurs, ni le traceur
  natif local des rivières bonus.

## v2.0 DEV_6_R58 — 2026-09-14 — bornes du bonus lac/rivière

- Base exacte R57 ; les formes, profondeurs, deux anneaux de rive et le
  traceur natif local des rivières bonus restent inchangés.
- Le rayon maximal du lac bonus est maintenant `16 HEX6` (valeur par défaut
  conservée à `9`).
- La cible maximale de rivières par lac passe de `8` à `6`. Il s’agit toujours
  d’un plafond souple : les sorties légales disponibles peuvent produire moins.
- Les transitions d’épaisseur `River97–99` restent différées ; R58 ne modifie
  pas la morphologie validée de R57.

## v2.0 DEV_6_R57 — 2026-09-14 — construction native des rivières bonus

- Base exacte R56 ; les formes, profondeurs, poissons et contrôles du lac
  restent inchangés dans cette tranche.
- Suppression du routage vers un champ global `Water/River` : une rivière
  bonus démarre sur une embouchure locale et reprend le système natif
  (filtre 9×9, premier pas, fan HEX6, relief, marqueurs, backtracking et
  limite de longueur). Elle ne cherche plus la mer, un lac ou une rivière
  comme destination.
- Les contacts entre deux plans d’eau restent possibles lorsqu’ils résultent
  accidentellement de la géométrie, comme dans Legacy, mais aucune connexion
  n’est forcée.
- Les systèmes normaux écrivent désormais `River96` sur toute leur longueur ;
  l’alternance artificielle `96/97/98/99` case par case est supprimée.
- Ajout d’une régression ciblée sur la longueur, la connexion HEX6, l’absence
  de cible globale et l’ID natif unique. Validation Windows/éditeur/jeu reste
  à effectuer.

## v2.0 DEV_6_R56 — 2026-09-13 — rivières bonus natives et rives renforcées

- Base exacte R55 ; le code et l’archive R55 restent inchangés.
- Les lacs bonus conservent leurs formes et profondeurs actuelles, mais leur
  emprise de rive suit désormais le standard natif à deux anneaux HEX6.
- Les sorties de rivière sont entièrement retracées par une adaptation de la
  boucle native : éventail de directions, score de relief, virages contrôlés,
  retour arrière borné et arrêt au premier contact avec l’eau/une rivière
  existante. Les routes restent connectées au cœur du lac et ne remplacent
  jamais eau, rives, terrains incompatibles, objets ou ressources.
- La distance vers l’eau guide la recherche sans redevenir un chemin direct ;
  un repli local borné conserve un manque explicite si aucune route légale
  n’existe. Les poissons restent limités aux cellules d’eau du cœur.
- Ajout de régressions sur les deux anneaux de rive, la connexion HEX6, la
  courbure des routes et l’arrêt avant l’eau. Validation Windows/éditeur/jeu
  encore requise avant clôture de DEV6.

## v2.0 DEV_6_R55 — 2026-09-13 — bonus lac/rivière natifs

- Base exacte R54 ; les zones minérales, leur panneau persistant et les sprites
  restent inchangés.
- Le bonus lac propose désormais `Native` (forme arrondie et variable, bornée
  par le rayon) et `Hexagone` (compatibilité explicite). La rive est dérivée de
  l’emprise réelle et les niveaux Water0..Water7 progressent depuis son bord.
- Les rivières bonus recherchent toujours une sortie légale vers l’eau native,
  sans collision ni écrasement, avec une légère variation de direction inspirée
  de la boucle native. Les poissons restent limités au cœur en eau.
- La protection eau de la tour (`20 HEX6` par défaut) couvre désormais le lac,
  sa rive et ses rivières même quand le forçage de distance est désactivé.
- Ajout des tests de forme bornée/variable, de compatibilité hexagonale et de
  profondeur hydrologique. Validation utilisateur Windows/éditeur/jeu encore
  ouverte ; aucun push ni release.

## v2.0 DEV_6_R54 — 2026-09-13 — ordre du panneau et surfaces persistantes

- Base exacte R53 ; la compensation et la forme organique actuelles restent
  inchangées.
- Le panneau minéral suit maintenant l’ordre `Forme → Répartition → Rayon
  commun → Total`, sans créer une séparation supplémentaire avec la matrice.
- Un état partagé conserve les valeurs visibles lors d’un changement de
  répartition : le rayon égal recalcule les cœurs et le total, le total prorata
  recalcule les cœurs et affiche le rayon HEX6 équivalent le plus proche, et un
  passage en mode égal reprend ces valeurs plutôt qu’un ancien profil.
- Un total qui ne correspond pas exactement à trois disques HEX6 est conservé
  en prorata/personnalisé ; le mode égal le canonise ensuite sur le rayon
  équivalent le plus proche, de façon déterministe.

## v2.0 DEV_6_R53 — 2026-09-13 — variation organique et conservation UI

- La forme organique des zones minérales évalue désormais sa croissance dans
  l’espace de projection parallélogramme, afin d’éviter l’étirement visuel.
- Des variations douces supplémentaires différencient les contours sans bruit
  cellule par cellule, sans trou et sans modifier la surface demandée.
- Le contrôle « Répartition » passe sur la ligne suivante ; rayon, total et
  cœurs dérivés sont mémorisés par mode pour ne pas être perdus lors d’un
  changement de répartition.
- Base R52 exacte ; le bonus lac avec poissons/rivière reste inchangé.

## v2.0 DEV_6_R52 — 2026-09-13 — candidate de test

- Reprise fonctionnelle exacte de R51 avec l’identifiant de candidate et
  l’archive corrigés pour la validation Windows ; aucune règle de génération
  supplémentaire n’est introduite.

## v2.0 DEV_6_R51 — 2026-09-13 — géométrie organique et lisibilité

- Base exacte R50 ; le bonus lac/poissons/rivière reste inchangé.
- La forme `Organique` est maintenant construite par croissance HEX6 à priorité
  elliptique douce, comme les gisements Upgraded : contour arrondi, ondulations
  variables, surface exacte, connexion garantie et aucun trou.
- Les listes de sélection restent en lecture seule, les contrôles contextuels
  inutilisés restent désactivés et les unités `HEX6`/`cases` sont rapprochées
  des saisies du panneau minéral.
- Les sprites charbon/fer/or sont grisées dans les contrôles globaux ou bonus
  lorsque leur famille est inactive.
- Le rayon maximal des marais bonus passe à `16 HEX6`. Chaque cœur minéral est
  borné à `1–820` cases (`820` est le plafond arrondi couvrant le disque HEX6
  de rayon 16) ; le total prorata devient dynamique à `820/1 640/2 460` selon
  le nombre de familles actives.
- Validation utilisateur Windows/éditeur/jeu encore requise ; aucun push ni
  release.

## v2.0 DEV_6_R50 — 2026-09-12 — finitions des zones minérales

- Base exacte R49 ; le bonus lac/poissons/rivière n’est pas modifié dans cette
  tranche.
- Les trois lignes charbon, fer et or affichent les sprites 16×16 fournis dans
  `data/mineral_icons/`.
- La forme `Organique` perturbe maintenant réellement le contour par échanges
  de cellules de bord, tout en conservant une emprise connexe, sans trou et de
  surface exacte.
- Le mode égal expose un seul rayon commun (`1–16 HEX6`) ; les modes prorata et
  personnalisé gardent leurs surfaces dédiées. Les cœurs sont bornés à `1–1 000`
  cases par minerai et `1–3 000` au total.
- Validation technique et validation Windows/éditeur/jeu à produire ; aucun
  push ni release.

## v2.0 DEV_6_R49 — 2026-09-12 — panneau des zones minérales compacté

- Base exacte R48 ; aucune règle de génération ni valeur de sortie n’est
  modifiée.
- Le panneau des zones minérales regroupe forme et mode sur une ligne, puis
  présente les familles dans une grille compacte `Minerai / Cœur / Moyenne`.
- Les champs sont maintenant contextuels : rayons en mode égal, surface totale
  en mode prorata, surfaces par minerai en mode personnalisé ; les champs de
  quantité restent actifs uniquement pour les familles cochées.
- Un rappel indique que les parts du mode prorata viennent de la section
  globale des minerais. Validation Windows/éditeur/jeu encore à effectuer ;
  aucun push ni release.

## v2.0 DEV_6_R48 — 2026-09-12 — zones minérales configurables

- Base R47 conservée ; le mode Hexagone et les rayons historiques restent
  compatibles.
- Ajout d’une forme `Organique compacte`, de cœurs toujours 100 % minerai et
  de trois répartitions de surface : égale, prorata des parts globales actives
  et personnalisée par minerai.
- Chaque cœur peut hériter de la moyenne globale de son minerai ou recevoir une
  moyenne dédiée ; une emprise impossible est omise avec un shortfall explicite.
- TODO différé : nombre de zones indépendant et extension aux gemmes/soufre.
- Validation technique et validation utilisateur R48 à terminer ; aucun push ni
  release.

## v2.0 DEV_6_R47 — 2026-09-12 — forçage progressif des bonus

- Base exacte R46 ; validation utilisateur des forêts, pierres et marais enregistrée.
- Mode forcé : bande locale puis couronnes D+3 à D+34, première bande avec
  placement complet légal, hasard au sein d’une couronne uniquement.
- Forêts et pierres : plan avant écriture, espacements et empreintes respectés ;
  protection des tours sur toute l’emprise, y compris pour lac et rivière.
- Replis légaux avec manques explicites. Mode OFF inchangé.
- Validation : 414 tests vérifiés (411 suite complète + trois contrôles
  documentaires/version corrigés et repassés), 16 sorties OFF identiques à
  R46, self-test source/smoke PASS.
- Zones minérales et lac restent à valider ; DEV6 ouverte, aucun push/release.


## v2.0 DEV_6_R46 — 2026-09-11 — formes natives indépendantes des marais bonus

- Repart exclusivement de R45 et conserve le même plan natif
  brosse/extension/érosion pour la forme `Native`.
- Chaque start génère désormais sa propre empreinte native avec le PRNG de la
  génération ; les quatre marais bonus ne réutilisent donc plus la même forme.
  Les collisions, transitions, replis légaux et le rayon `1–20` restent
  inchangés ; la forme `Hexagone` n'est pas modifiée.
- Le chemin sans bonus reste inchangé. Validation R46 : `401 passed`, self-test
  source et smoke-test réussis ; les 16 comparaisons de sorties sans bonus
  R45/R46 sont identiques sur Legacy/Upgraded, deux tailles, deux seeds et
  deux miroirs. Les quatre configurations actives Legacy/Upgraded en
  `256×256` et `768×768` passent les validateurs durs. R46 reste une candidate
  locale ; aucun push, incrément DEV ou release n'est effectué.

## v2.0 DEV_6_R45 — 2026-09-11 — hitboxes globales et forme native des marais

- Repart exclusivement de R44. Le chemin sans bonus reste hors de la nouvelle
  collision active ; les routes natives Legacy/Upgraded sans bonus conservent
  donc leur sortie précédente.
- Quand un bonus est actif, le halo est maintenant alimenté par les objets
  effectivement écrits pour toutes les familles : arbres adultes, pousses,
  pierres et décorations, y compris la passe native globale Legacy. Les
  empreintes réelles des Building Stones restent protégées. Aucun emplacement
  vide n'est réservé et aucun objet n'est généré puis supprimé.
- La forme `Native` des marais bonus sélectionne désormais un composant issu
  du même plan natif brosse/extension/érosion que les marais globaux, en
  privilégiant un composant complet dans le rayon demandé ; le découpage par
  rayon ne devient qu'un repli légal. La forme `Hexagone` et la limite de test
  `1–20` sont conservées.
- Validation R45 : `400 passed`, compilation, self-test source et smoke-test
  réussis ; les 16 comparaisons de sorties sans bonus R44/R45 sont identiques
  sur Legacy/Upgraded, deux tailles, deux seeds et deux miroirs. Les cartes
  actives `256×256` et `768×768` passent les validateurs durs. R45 reste une
  candidate locale ; aucun push, incrément DEV ou release n’est effectué.

## v2.0 DEV_6_R44 — 2026-09-11 — placement des adultes et hitboxes des bonus

- Repart exclusivement de R43 et conserve le chemin sans bonus inchangé ; les
  marais bonus et leur algorithme ne sont pas modifiés dans cette tranche.
- Les forêts bonus calculent d’abord le noyau minimal des arbres adultes, posent
  les adultes en premier, puis limitent les pousses à la couronne extérieure.
  Les deux populations gardent le même espacement `3 HEX6` et les zones de
  recherche vides ne sont jamais réservées ni nettoyées après coup.
- Le halo de collision est maintenant dérivé des écritures réelles des bonus :
  ancres d’arbres, empreinte complète des Building Stones et objets déjà écrits.
  Les passes globales Legacy et Upgraded (arbres, pierres, décorations et
  familles natives) ne peuvent donc plus entrer dans les hitboxes bonus.
- Validation R44 : `400 passed`, compilations, self-test et smoke-test réussis ;
  16 sorties sans bonus R43/R44 restent identiques sur Legacy/Upgraded, deux
  tailles, deux seeds et deux miroirs. Les cartes actives `256×256` et `768×768`
  passent les validateurs durs.
- R44 reste une candidate locale ; aucun push, incrément DEV ou release n’est
  effectué.

## v2.0 DEV_6_R43 — 2026-09-10 — ordre prioritaire des bonus actifs

- Repart exclusivement de R42. Le chemin public Legacy/Upgraded sans bonus
  conserve le passage natif existant ; il ne demande aucune phase différée et
  ses couches de carte restent byte-identiques aux références R42.
- Lorsqu’au moins un bonus de départ est actif, le pipeline est découpé autour
  des écritures réelles : terrain de l’archétype → départs → bonus de terrain →
  terrains globaux non liés à l’archétype → objets bonus → objets globaux.
  Aucun objet bonus n’est posé puis supprimé ; les masques transmis aux passes
  globales ne couvrent que les cellules déjà écrites ou les emprises réelles.
- Le même ordre est raccordé aux routes Custom dérivées de Legacy et
  d’Upgraded. Les ressources bonus restent hors des cibles globales et les
  supports `18/19/24` restent compatibles lorsque le switch herbe est actif.
- R43 reste une candidate locale ; aucun push, incrément DEV ou release n’est
  effectué.
- Validation R43 : `399 passed`, self-test source et smoke-test réussis ; les
  sorties sans bonus restent byte-identiques à R42 sur les contrôles Legacy /
  Upgraded.

## v2.0 DEV_6_R42 — 2026-09-10 — correction des formes du bonus mini-marais

- Repart exclusivement de R41. Le rayon du mini-marais est maintenant borné à
  `1–20` pour les tests ; la forme `Hexagone` utilise réellement ce rayon.
- La forme `Native` réutilise le plan natif global des marais
  (brossage/expansion/érosion/transitions) dans une empreinte locale, au lieu
  d’ajouter un anneau géométrique artificiel.
- R42 reste une candidate locale ; aucun push, incrément DEV ou release n’est
  effectué.

## v2.0 DEV_6_R41 — 2026-09-10 — forme et rayon du bonus mini-marais

- Repart exclusivement de R40. Le bonus mini-marais remplace le nombre libre
  de cases par un rayon borné et dérive automatiquement son étendue.
- Ajoute une liste de formes extensible avec `Native` et `Hexagone`, sans
  modifier les bonus forêts, pierres, minerais ou lac.
- Conserve les profils Legacy/Upgraded comme presets Custom, les bonus par
  joueur hors quotas globaux et le repli légal en cas de terrain indisponible.
- R41 reste une candidate locale ; aucun push, incrément DEV ou release n’est
  effectué.

## v2.0 DEV_6_R40 — 2026-09-10 — placement direct des bonus et quotas à zéro

- Repart exclusivement de R39. Les familles d’objets globaux réellement
  modifiées par Custom sont désactivées dans le passage natif avant tout
  placement ; elles ne sont plus posées puis supprimées après les bonus.
- Supprime le nettoyage postérieur des zones de bonus et le masque partagé qui
  protégeait des cases vides. Chaque bonus vérifie désormais la couche d’objets
  et les emprises déjà écrites au moment de choisir une case légale.
- Corrige le cas Legacy « arbres globaux à `0 %` + bonus pierres seul » : aucun
  arbre ne peut survivre dans la zone des pierres, tandis que les ancres de
  départ restent additionnelles et hors quota global. Les mini-marais refusent
  également toute case portant déjà un objet ou une ressource.
- R40 est une candidate locale construite depuis R39 ; aucun push, incrément
  DEV ou release n’est effectué.

## v2.0 DEV_6_R39 — 2026-09-10 — correction des pierres à zéro et du stock bonus

- Repart exclusivement de R38. Lorsque les bonus de départ sont désactivés et
  que le taux global des pierres vaut `0 %`, Legacy comme Upgraded ne produisent
  plus aucun objet pierre, y compris dans l’empreinte technique d’un départ.
- Le stock moyen des rochers bonus utilise maintenant exactement la même loi
  `full_range_mean_tilt` que le stock global (`1–12`, moyenne réglable), pour
  Legacy comme pour Upgraded. Le rayon étendu n’est pas modifié dans R39.
- Validation ciblée : `6 passed`. R39 reste une candidate locale ; aucun push,
  incrément DEV ou release n’est effectué.

## v2.0 DEV_6_R38 — 2026-09-10 — route Custom commune et bonus protégés

- Repart de la candidate canonique R37 et corrige le switch « objets
  compatibles avec l’herbe » : les bonus déjà réservés ne sont plus effacés
  par le remplacement des objets globaux, et les cinq bonus peuvent utiliser
  les terrains `16`, `18`, `19` et `24` lorsque le switch est actif.
- Fait passer les sélections publiques Legacy et Upgraded par le même contrat
  de configuration Custom, sous forme de presets spécifiques ; les moteurs
  internes protégés restent séparés. Les bonus sont désactivés par défaut sur
  ces presets et une configuration explicite peut les activer sans changer de
  moteur de base. Le même principe est documenté pour les futurs archétypes.
- Ajoute l’option globale « Forcer le placement à une distance étendue si
  nécessaire » pour les cinq bonus. Sans cette option, chaque bonus reste dans
  sa couronne locale ; avec elle, il essaie des couronnes plus éloignées et
  signale l’extension réellement utilisée dans ses métadonnées.
- Corrige le pont Legacy vers les routines de bonus et sécurise les transitions
  lorsque un marais bonus utilise une variante d’herbe ou lorsqu’une rive de lac
  serait voisine d’une transition rocheuse ; les repliements légaux sont alors
  conservés sans invalider la carte.
- Validation finale locale de la candidate : `393 passed`.
- R38 reste une candidate locale : aucun push, incrément DEV ou release n’est
  effectué.

## v2.0 DEV_6_R37 — 2026-09-10 — forêt et pierres de départ

- Repart exclusivement de la candidate canonique R36 et conserve toutes ses
  fonctions, dont l’autorisation optionnelle des objets compatibles avec
  l’herbe sur les terrains `18`, `19` et `24` uniquement.
- Borne à `100` le nombre d’arbres par forêt globale ainsi que les quantités
  d’arbres adultes et de pousses du bonus par joueur. Le défaut reste `30`
  adultes puis `20` pousses, tous espacés d’au moins `3 HEX6` ; les plantations
  utilisent désormais la même couleur claire sur la carte et les graphiques.
- Porte les pierres de départ à `15` ancres par joueur par défaut, maximum `50`,
  avec une moyenne de `10` unités par pierre (`1–12`, pas `0,5`). Le stock est
  dérivé des deux valeurs visibles et le rayon est calculé depuis le nombre
  d’ancres, l’espacement et l’emprise native de sept cases ; les anciens rayons
  sérialisés sont ignorés.
- Place la catégorie Bonus en premier et garde l’interrupteur de chaque bonus
  au début de son propre panneau. Les cinq interrupteurs sont raccordés dans
  les Custom basés sur Legacy comme sur Upgraded, sans changer le moteur choisi.
- Le forçage à une distance plus grande reste volontairement reporté. R37 est
  une candidate locale sans push, promotion DEV ni release.

## v2.0 DEV_6_R36 — 2026-09-09 — correction du bonus forêt de départ

- Rend le bonus forêt utilisable dans un Custom basé sur Legacy comme dans un
  Custom basé sur Upgraded. Les presets Legacy/Upgraded exposés par l’éditeur
  commencent désormais avec tous les bonus de départ désactivés ; chaque bonus
  possède son interrupteur au début de son panneau.
- Remplace le défaut de forêt par `30` arbres adultes et `20` pousses par joueur.
  Les adultes sont placés en premier, puis les pousses, et tous respectent la
  distance commune de `3 HEX6`. Le rayon minimal est dérivé de ces quantités et
  de cet espacement ; les anciens champs `radius_min`/`radius_max` de forêt sont
  ignorés et aucune limite maximale arbitraire n’est ajoutée.
- Ajoute le switch d’objets compatibles avec l’herbe pour les terrains `18`,
  `19` et `24` uniquement ; le terrain rocheux `34` reste exclu. Les objets de
  départ restent additionnels et hors quotas globaux.
- R36 est une candidate locale : aucun push, incrément DEV ou release n’est
  effectué à cette étape.

## v2.0 DEV_6_R35 — 2026-09-09 — intégration complète des bonus de départ

- Branche réellement les cinq bonus Upgraded dans la section Custom : forêt,
  pierres, mini-marais, zones rocheuses séparées charbon/fer/or et lac bonus
  avec poissons/rivières. Les contrôles ne sont plus de simples cases : les
  quantités, tailles, distance commune et paramètres hydrologiques sont
  normalisés puis consommés par le moteur.
- Expose les valeurs convenues : `41` arbres adultes et `21` pousses par joueur,
  `5` pierres pour environ `53` unités, `19` cases de mini-marais, rayon
  réglable des zones rocheuses/lacs, seuil d’eau native `150 HEX6`, taux de
  poissons du lac et cible de rivières. Les pierres gardent le pas `0,5` et la
  plage `1–12`; les zones rocheuses sont pleines sur leur cœur et reprennent
  la moyenne globale des minerais.
- Conserve la distance `0` au bord du territoire, les formes natives pour les
  bonus compatibles et l’hexagone dessiné pour les zones rocheuses/lacustres.
  Les réservations empêchent les chevauchements entre bonus et les quotas
  globaux, les rivières/eaux natives ne sont jamais écrasées, et un lac sans
  sortie légale est omis. Une cible de plusieurs rivières peut légalement
  produire moins si le tracé disponible ne permet pas de faire mieux.
- Remplace l’ancien contrôle de stock total implicite par un stock dérivé de
  `ancres × moyenne par pierre`, arrondi à l’unité ; les paramètres de moyenne
  des minerais et poissons restent ceux des sections globales.
- R35 reste une candidate locale suffixée : aucun push ni promotion DEV6 n’est
  effectué automatiquement.

## v2.0 DEV_6_R34 — 2026-09-09 — bonus de départ Upgraded et section Rivières Custom

- Supprime l'ancien `config/upgraded_768_v1.json`, qui appartenait à une
  version obsolète et non fonctionnelle du moteur ; le profil Upgraded actif
  est désormais défini par le code R34 et le fichier JSON n'est plus une
  dépendance d'exécution.
- Intègre les cinq bonus de départ Upgraded : forêt, pierres, mini-marais,
  zones rocheuses indépendantes pour charbon/fer/or, et mini-lac avec poissons
  et rivière. Les bonus utilisent une distance paramétrable depuis la bordure
  du territoire (`150 HEX6` par défaut), des réservations séparées, des
  replis légaux et des quotas distincts des quotas globaux.
- Les zones rocheuses peignent uniquement le terrain et réutilisent les
  transitions natives ; les lacs bonus évitent l'eau existante lorsque celle-ci
  est suffisamment proche, protègent les rivières natives et ne sont conservés
  que lorsqu'une rivière légale peut être tracée.
- Ajoute la section Custom **Rivières** avec un taux global borné à `0–500 %`.
- À `100 %`, la boucle native reste inchangée : `4 × taille²` tentatives,
  seuil PRNG, marche HEX6, connexions à l’eau, longueurs et nettoyage.
- Les autres valeurs modifient seulement le seuil d’acceptation des tentatives
  natives ; `0 %` ne produit aucune rivière et ne désactive aucun validateur.
- Validation : **374 tests réussis**, autotest source/extrait et smoke-test PASS ;
  archive extraite et ré-emballée à l’identique.

## v2.0 DEV_6_R33 — 2026-09-09 — mise à l’échelle native directe des terrains

- Corrige R32 : les taux autres que `100 %` passent maintenant directement par
  les mêmes brosses, expansions et érosions que la génération existante ; le
  générateur ne construit plus de liste séparée de zones candidates.
- `100 %` conserve exactement le chemin natif ; les autres valeurs modifient
  seulement le nombre de sondes de brossage et d’expansions, ce qui conserve
  les grandes formes natives, leur variation de taille et les fusions légales.
- Le contrôle de l’épaisseur côtière depuis un Custom dérivé de Legacy reste
  corrigé.
- Validation : **369 tests réussis**, autotest source et smoke-test PASS ; archive
  extraite, contrôlée et ré-emballée à l’identique.

## v2.0 DEV_6_R32 — 2026-09-09 — mise à l’échelle des terrains par recettes natives

- Remplace la création de formes ad hoc par la réutilisation des recettes natives
  de brossage, d’expansion, d’érosion et de transitions pour la Boue, le Désert,
  l’Herbe sèche, les Détails décoratifs et le Marais.
- À `100 %`, le résultat natif est conservé ; sous `100 %`, seules des zones
  natives complètes sont retenues ; au-dessus, des zones natives supplémentaires
  sont réservées avant peinture pour que `500 %` ne puisse pas retirer une zone
  obtenue à `200 %`. Les capacités légales insuffisantes sont signalées dans les
  diagnostics au lieu de produire une transition illégale.
- Corrige l’état de l’input d’épaisseur côtière après dérivation d’un Custom
  depuis Legacy : l’option redevient utilisable dès que « Près des côtes » est
  activé.
- Validation : **369 tests réussis**, autotest source et smoke-test PASS ; archive
  extraite, contrôlée et ré-emballée à l’identique.

## v2.0 DEV_6_R31 — 2026-09-09 — zones de terrains légales et extensibles

- Remplace l’agrandissement brut des familles de terrains par une génération
  en zones HEX6 cohérentes : un taux supérieur à `100 %` ajoute prioritairement
  des zones distinctes, puis agrandit modérément les zones existantes.
- Autorise la fusion de zones d’une même famille, mais interdit tout nouveau
  contact avec une autre famille, l’eau, une rivière, un relief ou un détail.
- Recalcule les identifiants de transition depuis la profondeur HEX6 de chaque
  masque et ajoute un contrôle strict des transitions illégales ; les halos de
  départ et les mini-marais de secours restent protégés.
- Validation : **366 tests réussis** ; l’EDM R30 équivalent passe de 6 074
  contacts illégaux à zéro avec la même règle de contrôle.

## v2.0 DEV_6_R30 — 2026-09-09 — correction du créneau Boue Custom

- Réserve `0 %` aux terrains désactivés ; une famille activée commence à `1 %`.
- Conserve le profil Upgraded natif sans boue avec son paramètre nul, tout en
  permettant à Custom Upgraded d’activer le même plan de génération que Legacy.
- Ajoute les validations de non-régression correspondantes sans modifier les
  profils protégés ni la future refonte générale des taux de terrains.

## v2.0 DEV_6_R29 — 2026-09-09 — section Terrains et sprites Minerais

- Ajoute la section Custom **Terrains** : activation et taux `0–500 %` pour la
  Boue, le Désert, l’Herbe sèche, les Détails décoratifs et le Marais.
- Applique ces taux avant les objets, avec `100 %` comme comportement natif et
  la neutralisation effective des décorations dépendantes lorsqu’un terrain est
  désactivé. Les lacs, rivières, neige et relief rocheux restent hors de cette
  section ; les formes de terrain restent natives.
- Intègre les cinq sprites de minerais fournis en `16×16` dans les tableaux
  Répartition et Ressource moyenne, sans changer la hauteur des lignes ; la
  colonne vide de la ressource moyenne est supprimée.
- Porte la calibration des récifs à `20` pour 768×768, y compris pour la
  référence utilisée par un Custom basé sur Legacy.

## v2.0 DEV_6_R28 — 2026-09-08 — récifs Custom Legacy

- Corrige le taux de récifs dans un Custom basé sur Legacy : la valeur native
  0 ne bloque plus les taux supérieurs à 0.
- Utilise la calibration Upgraded de 11 récifs à 768×768 comme référence,
  avec mise à l’échelle selon la taille de carte.
- Le validateur autorise uniquement les récifs sur l’eau ; les autres objets
  restent interdits sur l’eau.

## v2.0 DEV_6_R27 — 2026-09-08 — sous-familles et mise en page Décorations

- Réserve un emplacement d’icône pixel art de `16×16` dans chaque ligne de
  Décorations, sans modifier la hauteur des champs.
- Affiche les sous-familles dans le graphique **Familles d’objets**.
- Aligne les récifs sur la sémantique des profils : `0 %` en Legacy et `100 %`
  en Upgraded.

## v2.0 DEV_6_R26 — 2026-09-08 — section Custom Décorations

- Ajoute la section **Décorations** avec un taux d’apparition indépendant de
  `0–500 %` pour chaque famille statique déjà reconnue par le générateur.
- Conserve `100 %` comme comportement du profil sélectionné ; les familles,
  terrains compatibles, identifiants et règles de collision restent internes.
- Raccorde les taux aux passes Legacy et Upgraded, avec les récifs traités
  séparément comme famille spécifique au profil Upgraded.
- Ajoute les traductions et les tests de génération, sans modifier les profils
  protégés ni les bonus de départ.

## v2.0 DEV_6_R25 — 2026-09-08 — mise en page Custom et molette ciblée

- Les sections de l’onglet Générateur utilisent leur largeur naturelle sans
  colonnes artificiellement étirées.
- La méthode de gisement est placée immédiatement à côté de son libellé.
- Les tableaux `Répartition` et `Ressource moyenne` alignent leurs champs,
  unités, noms de ressources et maxima dans le même ordre.
- La molette continue de modifier les Spinbox/Combobox sous le curseur et ne
  fait défiler l’onglet que sur les autres zones.

## v2.0 DEV_6_R24 — 2026-09-08 — resserrement de la section Minerais

- Les colonnes `Répartition` et `Ressource moyenne` utilisent désormais leur
  largeur naturelle afin de supprimer l’espace central inutile.

## v2.0 DEV_6_R23 — 2026-09-08 — hauteur du bouton de seed

- Le sprite de dé raffiné remplace R22.
- Le remplissage interne du bouton est supprimé afin de conserver la même
  hauteur que les boutons voisins.

## v2.0 DEV_6_R22 — 2026-09-08 — correction de démarrage du sprite

- Le sprite de dé est chargé au début de la construction de l’interface,
  avant la création des boutons qui l’utilisent.

## v2.0 DEV_6_R21 — 2026-09-08 — sprite du dé de seed

- Le sprite PNG 24×24 fourni remplace le caractère Unicode sur tous les boutons
  de randomisation des seeds, y compris dans la fenêtre de génération par lot.

## v2.0 DEV_6_R20 — 2026-09-08 — comportement des pierres épuisées

- Le nombre de piles épuisées est maintenant tiré aléatoirement à `1,125 %`
  des piles globales, avec les pierres bonus de départ exclues.

## v2.0 DEV_6_R19 — 2026-09-07 — moyenne du stock des pierres

- Le champ **Stock moyen par pierre** accepte maintenant les pas de `0,5`.
- Les piles personnalisées utilisent toute la plage active `1–12` : `6,5` donne
  une répartition uniforme, puis les valeurs intermédiaires déplacent
  progressivement le poids vers les petites ou grandes piles. Chaque état garde
  une probabilité non nulle, sans imposer une occurrence minimale ; `1` et `12`
  restent les deux extrêmes déterministes.
- Les piles épuisées restent hors moyenne ; les bonus de départ restent hors du
  quota global et sont conservés comme population distincte dans les mesures.
- Les valeurs natives restent inchangées lorsque le réglage Custom n'est pas
  modifié ; validation complète à **353 tests**.

## v2.0 DEV_6_R18 — 2026-09-07 — pierres de construction Custom

- Remplace le « stock récoltable global » par un stock moyen par pierre,
  borné à `1–12` comme les quantités natives.
- Structure les groupes comme les forêts : activation, part du quota, nombre
  moyen de pierres par groupe et variation du nombre par groupe.
- Réduit l’aide de section à une ligne et conserve la migration des anciennes
  configurations R17 vers la nouvelle structure.

## v2.0 DEV_6_R17 — 2026-09-05 — pierres de construction Custom

- Quota global et stock récoltable explicités, groupes activables sans perdre
  leur pourcentage ; valeurs initiales dérivées du profil sélectionné.
- Distance arbre↔pierre minimale 3 HEX6 dans les deux placeurs, emprise active
  de sept cases ; les pierres épuisées ne laissent plus de blocage périphérique.
- Saturation du placement Legacy Custom rapportée sans pose illégale ni arrêt.
- Bonus de départ indépendants ; candidate locale à tester, aucun push.

## v2.0 DEV_6_R16 — 2026-09-05 — bandeau sombre au démarrage

- Réapplique la palette native du bandeau de titre lorsque la fenêtre
  principale est effectivement affichée, afin que le thème sombre chargé au
  démarrage ne laisse plus un bandeau blanc.
- Conserve le rafraîchissement événementiel des fenêtres secondaires et le
  comportement du changement de thème clair/sombre.
- Ne modifie aucune règle de génération, aucun quota ni aucune donnée native
  protégée.

## v2.0 DEV_6_R15 — 2026-09-05 — défilement et redimensionnement

- Corrige la voie de déplacement des barres de défilement des onglets : les
  positions intermédiaires sont regroupées à 16 ms et la dernière position est
  forcée à la libération, ce qui supprime les traînées dues aux reconstructions
  trop rapprochées des contrôles intégrés.
- Conserve le défilement à la molette immédiat et indépendant de cette cadence.
- Réduit à 24 ms l’attente de stabilisation des redimensionnements de la carte,
  des graphiques et de la mise en page des onglets.
- Ne modifie aucune règle de génération, aucun quota ni aucune donnée native
  protégée.

## v2.0 DEV_6_R14 — 2026-09-05 — fluidité de l’interface

- Diffère le redimensionnement coûteux de l’aperçu jusqu’à la stabilisation de
  la fenêtre et repositionne immédiatement l’image déjà affichée.
- Regroupe les recalculs des graphiques et des onglets défilants, en réutilisant
  les éléments de dessin existants.
- Évite de reconstruire l’éditeur Custom pour un changement de taille, de
  joueurs ou de graine sans modification de ses paramètres.
- Remplace `pool` par **quota** ou **réserve** dans les libellés français.

## v2.0 DEV_6_R13 — 2026-09-04 — sections Custom arbres et rochers

- Améliore l’ergonomie de l’éditeur Custom : la molette agit sur toute la
  surface des onglets, sans délai perceptible, et le scroll de Générateur est
  conservé lors d’un changement de mode. Les sections se répartissent mieux
  en colonnes ; unités et plafonds restent près des champs.
- Porte les quotas globaux des arbres de base et des palmiers à `500 %` dans
  l’éditeur, la normalisation et les deux moteurs Custom ; les autres plafonds
  restent inchangés.
- Ajoute la section sémantique **Arbres** dans l’éditeur Custom : quota global
  relatif des arbres de base, pousses acceptées avec réserve globale ou quota
  séparé et placement, forêts avec part/moyenne/variation, et quota maximal
  relatif des palmiers. Le preset Upgraded conserve exactement son défaut à
  `30 %` en forêts ; Legacy reste sans forêts ni pousses par défaut.
- Conserve la section **Pierres de construction** candidate déjà raccordée,
  sans modifier ses invariants d’emprise et de stock.
- Raccorde ces contrôles au contenu Upgraded sans modifier les profils protégés ;
  les quotas de départ restent séparés et les invariants d’IDs, d’espacement,
  d’emprise de sept cases et de quantités restent internes.
- Raccorde les mêmes réglages au Custom basé sur Legacy. Une famille Legacy
  inchangée conserve sa sortie native ; une famille modifiée est replacée par
  le même placeur légal avec diagnostics et états épuisés.
- Étend les tests, traductions, diagnostics et le contrôle d’intégrité de
  l’archive source.

## v2.0 DEV_6_R11 — 2026-09-04 — nettoyage des références et des tests

- Ajoute `references/REFERENCE_INDEX.md` et la matrice courante afin de
  distinguer sans ambiguïté l’état v2.0 actif des audits et essais historiques.
- Archive les anciens snapshots, la matrice Upgraded v1.2, la validation v1.7
  et les essais miniers remplacés ; les liens actifs pointent désormais vers
  les documents courants.
- Retire des tests actifs les trois sondes SAV dépendant de chemins locaux
  absents et supprime l’étape fantôme `hydrology.micro_water_cleanup`.
- Remplace les identifiants de cache par défaut hérités de v1.5 par des espaces
  de noms neutres ; les fichiers de compatibilité protégés restent inchangés.
- Ne modifie pas la génération Arbres/Rochers : les prochaines sections Custom
  restent prévues dans cet ordre.

## v2.0 DEV_6_R10 — 2026-09-04 — corrections Custom et liaison graphique

- Corrige **Pixels aléatoires** : la couche ressources de `MapState` est une
  vue entrelacée ; l’écriture passe désormais par son itérateur afin que les
  pixels choisis atteignent bien la carte et l’export.
- Empêche la reconstruction complète de l’onglet Custom à chaque changement
  de paramètre. La première modification entre toujours en Custom, puis les
  éditions suivantes conservent les contrôles et le focus.
- Active **Lier à la vue** par défaut dans les graphiques.

## v2.0 DEV_6_R9 — 2026-09-04 — pixels aléatoires et répartition Upgraded

- Ajoute la troisième méthode de gisement **Pixels aléatoires** dans Custom :
  les cases compatibles sont choisies uniformément en une seule passe, sans
  forme, rayon, regroupement ni recouvrement artificiel ; les quotas globaux et
  par minerai restent exacts.
- Met à jour la répartition minérale par défaut du générateur Upgraded en
  charbon 52,5 %, fer 22,5 %, or 15 %, gemmes 5 % et souffre 5 %. Le preset
  Custom Upgraded dérive ces mêmes valeurs afin de préserver la parité exacte.
- Sécurise l’allocation des pierres de construction : lorsque la distribution
  le permet, les états de quantité 1 à 12 restent tous représentés même après
  l’ajustement vers le stock total demandé.

## v2.0 DEV_6_R8 — 2026-09-04 — restauration exacte de R17 et quota final

- Confirme et récupère la dernière version procédurale Legacy avant le portage
  natif du jeu : `v2.0 DEV_1_R17`, commit `90175ee`.
- Remplace le placeur Custom Legacy intermédiaire par les zones HEX6 aléatoires
  de rayons 3/4/5, le remplissage uniforme propre à chaque zone, la
  compensation des recouvrements et l’ordre charbon → fer → or → gemmes →
  souffre de R17.
- Corrige le sens du taux d’occupation : le nombre final de cases minérales
  correspond désormais exactement à la cible calculée sur les terrains
  compatibles, y compris à 100 %, malgré les recouvrements historiques.
- Le moteur Legacy natif décompilé, le moteur Upgraded et les profils intégrés
  protégés restent inchangés.

## v2.0 DEV_6_R7 — 2026-09-04 — retour du placement Legacy historique

- Remplace l’approximation Custom Legacy par la mécanique historique
  pré-décompilation : zones HEX6 indépendantes de rayons 3/4/5, remplissage
  variable dépendant de la taille, sélection radiale bruitée et recouvrement
  séquentiel charbon → fer → or → gemmes → souffre.
- Réintroduit les multiplicateurs de peinture historiques pour compenser les
  recouvrements des familles précoces, tout en conservant le quota global et
  les quantités Legacy moyennes à 8.
- Le Legacy natif décompilé reste inchangé ; cette mécanique ne concerne que
  l’algorithme Legacy sélectionné dans Custom.

## v2.0 DEV_6_R6 — 2026-09-04 — parité minérale Legacy/Custom

- Préserve directement les octets minéraux produits par le cœur Legacy natif
  lorsque la section Minerais Custom correspond exactement au preset Legacy.
- Évite ainsi de rejouer une approximation postérieure avec un autre flux
  aléatoire ; les réglages minéraux réellement modifiés continuent d'utiliser
  le moteur Custom éditable.
- Ajoute une régression qui compare case par case présence, famille et quantité
  des minerais Legacy et Custom-Legacy à paramètres identiques.
- Validation locale : **329 tests** passés et self-test source conforme.

## v2.0 DEV_6_R5 — 2026-09-04 — parité exacte des ressources

- Supprime réellement l’ancien lissage Upgraded des poissons : la génération
  Upgraded et son équivalent Custom remplissent la même bande côtière uniforme
  avec le même pourcentage, la même épaisseur et la même moyenne.
- Préserve la précision interne des parts de minerais afin que les cibles par
  famille et les sorties complètes restent identiques entre Upgraded et Custom
  lorsque les paramètres sont identiques.
- Corrige le quota Legacy : le taux d’occupation est atteint sur les terrains
  compatibles, y compris aux bornes 0–100 %, et les replis sont répartis en
  patches connectés bornés plutôt qu’en un dépôt artificiellement gigantesque.
- Rend le validateur compatible avec le rayon côtier effectivement sélectionné
  ou avec le remplissage global Custom.
- Validation locale : **328 tests** passés ; égalité case par case vérifiée sur
  les couches terrain, hauteur, ressources, objets, accessibilité et les starts.

## v2.0 DEV_6_R4 — 2026-09-04 — calibration des ressources Custom

- Répare le placement Legacy Custom des minerais : les gisements restent
  irréguliers et connectés au lieu de produire une bouillie de pixels.
- Calibre les valeurs par défaut sur les comportements de référence : moyenne
  8 pour Legacy, moyenne 10 pour Upgraded, sans appliquer l'ancien
  multiplicateur `×1,3`.
- Remplace le modèle poissons près des côtes par un remplissage direct et
  uniforme d'une bande d'épaisseur réglable ; une bande impossible revient au
  remplissage global. Supprime l'ancienne extension progressive.
- Conserve les bornes de quantités du format du jeu (1–15), les profils
  intégrés protégés et la génération/export des tailles non testées.

## v2.0 DEV_6_R3 — 2026-09-04 — premières sections Custom raccordées

- Remplace l’exposition technique des paramètres Custom par deux sections
  courtes et sémantiques : **Minerais** et **Poissons**, avec traductions
  dynamiques et rechargement au changement de générateur.
- Raccorde les deux vrais algorithmes de gisements : motifs/placement Legacy
  et blobs connectés sans trous Upgraded ; ajoute occupation globale,
  répartition par minerai, variation de taille et ressource moyenne.
- Ajoute le remplissage global des poissons, la ressource moyenne, le mode près
  des côtes, le rayon minimal dynamique et l’extension côtière progressive,
  avec repli global lorsque la zone côtière ne peut pas contenir la demande.
- Borne les quantités de ressources à 1–15, versionne le payload Custom en
  schéma 2 et conserve les profils Legacy/Upgraded protégés inchangés.
- Validation de la tranche : **323 tests** ; self-test source, archive avec
  références et contrôle des hashes protégés à finaliser pour la candidate.

## v2.0 DEV_6_R2 — 2026-09-03 — nettoyage de l’éditeur Custom

- Recharge du catalogue et affichage automatique de l’onglet Générateur lors
  du changement de moteur sélectionné.
- Traductions dynamiques des groupes, paramètres, bonus de départ et contrats
  d’archétype.
- Suppression des interrupteurs Custom qui décrivent des invariants (`River
  stop at first water`, `River fish forbidden`, `Cleanup micro water`, `Border
  must have gradient`) ; les profils intégrés protégés restent inchangés.
- Les champs `name` des familles restent des métadonnées internes et ne sont
  plus proposés comme paramètres.

## v2.0 DEV_6_R1 — 2026-09-03 — socle du générateur Custom

- Ajoute une configuration Custom déclarative, sérialisable et immuable par
  valeur : dérivation depuis Legacy/Upgraded, modification par chemin, JSON
  complet et empreinte SHA-256 stable.
- Ajoute les onglets **Générateur** et **Archétype**, un catalogue automatique
  des paramètres scalaires, l’éditeur JSON complet et la sélection automatique
  de Custom dès qu’un preset est modifié.
- Ajoute le registre extensible des bonus de départ : forêt, pierres et
  mini-marais actifs ; zone rocheuse minérale et mini-lac/poissons/rivière
  réservés pour les futures implémentations.
- Rend les profils Custom Upgraded exécutables et inclut leur empreinte dans le
  cache et Batch. Le moteur Legacy Custom conserve sa sortie native validée et
  expose les sections encore non raccordées dans ses diagnostics.
- Les presets Legacy/Upgraded, les tailles, les miroirs et les exports ne sont
  pas verrouillés par cette passe.
- Candidate locale : validation complète et essai visuel Windows encore requis.

## v2.0 DEV_5 — 2026-09-03 — finitions Upgraded validées

- Clôt les finitions Upgraded : objets statiques calqués sur Legacy hors
  récifs, bonus de départ, mini-forêts d’arbres, pousses limitées aux forêts,
  pierres et clusters, sans compter les bonus dans les quotas globaux.
- Conserve l’espacement forestier minimal de 3 HEX, la teinte rocheuse des
  récifs carte/graphique et le pont provisoire de coordonnées des joueurs.
- Supprime la vue dédiée **Départs** au profit de marqueurs et cercles
  optionnels partagés entre toutes les vues, corrige le flash de **Générer un
  lot**, et route les graphes proches vers la vue globale.
- Titre le graphe **Familles d’objets** et fixe ses colonnes selon l’ordre exact
  des nombres rouges de la référence utilisateur : arbres adultes, pousses,
  plantes/champignons, fleurs/buissons, souches, roseaux, pierres de
  construction, pierres décoratives, récifs, décors désertiques, arbres morts,
  tombes, épaves.
- Validation : **309 tests** passés, tests de maintenance du paquet **9/9**,
  self-test runtime après extraction **PASS**, archive source finale de 298
  fichiers après retrait de la feuille candidate.
- Limite `.sav` connue conservée et documentée : des récifs peuvent apparaître
  sur terre à cause d’un décodage probablement incorrect.

## v2.0 DEV_5_R3 — 2026-09-03 — vues partagées des départs et familles d’objets

- Renomme le graphe des objets en **Familles d’objets** et fige l’ordre de ses
  colonnes sur la séquence native, avec les pierres de construction en dernier.
- Supprime la vue dédiée **Départs** : les marqueurs de départ peuvent être
  affichés dans toutes les vues, et l’option indépendante **Cercles de départ**
  affiche les contours dans le Viewer, les previews Batch et l’Historique.
- Décorrèle marqueurs et cercles de l’opacité de la couche sélectionnée.
- Route les graphes **distance au plus proche adversaire** et **X proche(s)**
  vers la vue globale, tout en conservant les flèches de bordure d’origine.
- Corrige le flash de la fenêtre **Générer un lot** en construisant sa fenêtre
  initiale hors écran avant de la rendre visible.
- Candidate locale : **309 tests automatisés passés** ; validation visuelle
  Windows encore requise avant publication de DEV_5.

## v2.0 DEV_5_R2 — 2026-09-03 — cohérence des forêts, récifs et graphes

- Confirme et teste la séparation des quotas globaux et des bonus de départ :
  les bonus arbres/pierres s’ajoutent aux quotas globaux sans les consommer.
- Aligne l’espacement minimal des arbres adultes en forêt sur 3 HEX, valeur
  observée dans les sorties Legacy, sans réduire les quotas ni les bonus ; les
  forêts sont agrandies localement seulement lorsque nécessaire pour conserver
  le nombre demandé.
- Remplace le bleu vif des récifs par une teinte rocheuse sombre commune au
  rendu de carte et au graphique, inspirée de la capture fournie.
- Rend explicite la cible `Départs` dans les payloads des graphes de distance
  au plus proche adversaire et de ressources « proches ».
- Candidate locale : 305 tests automatisés passés ; validation visuelle Windows
  encore requise avant publication de DEV_5.

## v2.0 DEV_5_R1 — 2026-09-03 — finitions du contenu Upgraded

- Rétablit un mini-marais cohérent par départ sans recalculer les coordonnées
  des joueurs ; les transitions marécageuses sont reconstruites avec la
  profondeur HEX6 légale.
- Aligne les objets statiques Upgraded sur les 16 familles natives Legacy et
  conserve les récifs Upgraded sur les eaux profondes.
- Aligne les quotas d’arbres adultes sur Legacy, place 30 % du quota global en
  mini-forêts et conserve les pousses ID84 dans les forêts, avec les bonus de
  départ séparés.
- Restaure les bonus de pierres, les états actifs `115–126`, l’état épuisé
  `127`, les empreintes complètes, 30 % de clusters et environ 50 % de pierres
  récoltables supplémentaires au niveau global.
- Candidat local : suite automatisée et matrice multi-tailles passées ;
  validation visuelle Windows encore requise avant publication de DEV_5.

## v2.0 DEV_4 — 2026-09-03 — miroir et tailles de marqueurs

- Retire le verrou du miroir pour Upgraded dans le générateur principal et
  dans Batch : Axe long, Axe court et Les deux sont désormais transmissibles
  aux chemins natifs exposés, sans refus d’interface.
- Ajoute le niveau **Petits** et renomme les tailles affichées en
  **Petits**, **Normaux** et **Grands** ; les préférences historiques
  `small` et `normal` conservent leurs pixels et changent seulement de libellé
  pour suivre ce décalage.
- Propage ces quatre états aux vues Départs, aux aperçus Batch et à
  l’historique, avec une échelle 0,5× / 1× / 2×.

Les contrôles de viabilité et la limite de décodage `.sav` restent informatifs
et documentés ; les ajouts statistiques sont reportés à Stats V2.

## v2.0 DEV_4_R3 — 2026-09-03 — export multi-taille et ancrage des vues

- Corrige le crash du centre d’export hors 768 : le message de taille
  expérimentale est désormais traduit dans les quatre langues, donc le bouton,
  les informations et les fichiers prévus restent affichés pour 256–1024.
- Supprime le refus CLI fondé uniquement sur une validation de viabilité : les
  générations et exports restent disponibles pour tester les tailles signalées.
- Ancre les flèches de proximité entre les bordures des territoires de départ
  d’origine, en conservant la couleur du joueur sélectionné.
- Renomme le réglage en **Marqueurs de départ** et l’applique aussi à la vue
  Départs ; les graphes **X proche(s)** ouvrent désormais cette vue.
- Ignore `references/` pour GitHub tout en le réintégrant explicitement dans
  les ZIP sources remis avec les candidates.
- Conserve la limite `.sav` connue : des récifs peuvent apparaître sur des
  cases terrestres à cause d’un décodage probablement incorrect ; correction
  reportée.

## v2.0 DEV_4_R2 — 2026-09-02 — corrections Graphiques → Vue, tailles et exports

- Retire la liaison graphique → vue du graphique de comparaison A/B ; ce
  graphique reste réservé à la comparaison et aux tooltips.
- Route les graphes de pierres de construction vers la vue Globale, avec cache
  des masques / composites de surbrillance déjà visités.
- Corrige le graphe des distances adversaires : retrait des deux rayons de base,
  échelle couleur ancrée à zéro et flèche colorée du joueur vers l’adversaire
  le plus proche dans la vue Départs. Les distances nulles restent survolables.
- Rend la génération Upgraded disponible sur toutes les tailles natives du
  contrat ; les quotas calibrés 768 restent inchangés à 768, avec scaling
  proportionnel hors 768 pour garder la génération fonctionnelle.
- Maintient le bouton Exporter et les messages d’information lorsque des
  contrôles de viabilité échouent ; l’export reste disponible pour test.
- Note la limite `.sav` connue : des IDs de récifs peuvent actuellement être
  affichés sur terre, probablement à cause du décodage ; correction reportée.
- Candidate locale : **293 tests automatisés passés**, matrice Upgraded des
  13 tailles et limites joueurs passée, self-test source **PASS** ; validation
  visuelle Windows encore requise.

## v2.0 DEV_4_R1 — 2026-09-02 — candidate Graphiques → Vue et cadrage

- Ajoute le bouton **Lier à la vue** : le survol d’une région de graphique
  conserve le tooltip et cible les cellules exactes correspondantes dans la
  vue principale, avec changement de couche temporaire si nécessaire.
- Ajoute les payloads sémantiques pour terrains, neige, minerais, objets,
  arbres, agriculture, départs, rayons locaux et composantes de montagnes,
  lacs et rivières.
- Conserve le point d’ancrage, le zoom et le cadrage lors d’un changement de
  carte, d’une importation, d’un switch d’historique, d’une langue, d’une vue,
  d’une opacité ou d’une projection.
- Candidate locale : tests automatisés et self-test passés ; validation
  visuelle Windows encore requise.

## v2.0 DEV_3 — 2026-09-02 — calibration des formes et analyse des terrains

- Conserve le no-gap et les quotas des minerais, mais évalue désormais la
  forme des blobs dans l’espace de la projection parallélogramme afin de
  réduire l’étirement visuel dans l’aperçu standard.
- Renomme l’ID terrain `34` en **Patch d’herbe rocheuse** et l’expose
  explicitement dans le segment Montagne du graphique des familles de terrain.
- Aligne la couleur de l’ID `34` dans la carte et dans le graphique sur une
  teinte jaune/olive discrète inspirée de la référence native fournie.
- Le positionnement des bonus de départ et des objets de départ reste reporté
  à la passe `.sav` dédiée.

## v2.0 DEV_2 — 2026-09-02 — checkpoint Legacy natif validé

- Retire le pipeline procédural Continental Legacy DEV_1, ses profils et ses
  bibliothèques de silhouettes dérivées : ils étaient calibrés sur des
  résultats, mais ne reproduisaient pas l’algorithme natif.
- Retire également l’ancien chemin Legacy v1.5 qui ne constituait pas un
  générateur natif exploitable.
- Isole le chemin de compatibilité Upgraded et conserve ses profils, sa
  bibliothèque native de morphologie et ses règles validées.
- Compare les minerais avant suppression : volumes et mix proches des SAV,
  géométrie des amas trop fragmentée. Le relevé est conservé dans
  `references/history/minerals/SETTLERS3_LEGACY_MINERAL_COMPARISON_DEV2.md`.
- Ajoute la première passe de l'audit non-terrain de `S3.EXE` : ordre de
  matérialisation, séparation des couches Area/runtime, starts, bâtiments,
  colons, ressources de départ, métadonnées et transcription comportementale.
- Relie dans le noyau aléatoire les producteurs initiaux des ressources de sol
  (`0x51AD40`, poissons `0x518A08`) et des familles d'objets statiques
  (`0x51B010`, `0x51B1A0`). Approfondit ensuite l'audit avec le layout exact du
  registre type 9, les essais distincts des deux helpers, le catalogue de leurs
  paramètres et le writer natif `GameDataSave::Save` (`0x509995`) pour les
  records SAV principaux. Confirme aussi l'ordre des paramètres du noyau,
  le re-seed PRNG entre terrain et couches de partie, la banque exacte
  d'offsets hexagonaux, la frontière nouvelle carte/carte chargée et les
  sous-records SAV type 2. Le stock initial est relié à
  `0x506CF0 -> 0x5046B0 -> 0x504420`; seuls les noms métier, la source externe
  type 9 et le writer EDM/MAP restent à décoder.
- Met à jour le contrat de conception pour séparer `Continental v1` (archétype
  macro) de `Legacy v1` (moteur natif) et fixe l'ordre terrain/objets/ressources,
  re-seed, départs, ville/stock puis finalisation.
- Implémente le premier portage Legacy v1 séparé : relief, rivières,
  transitions, pinceaux de surfaces, objets statiques, minerais, poissons,
  reseed, sélection des départs et métadonnées runtime de ville/stock.
- Expose Continental v1 comme contexte d'archétype et garde le chemin Upgraded
  protégé séparé. Les tables runtime type 9 encore opaques sont conservées
  explicitement dans les métadonnées, sans règle inventée.
- Publie le générateur natif Legacy validé : tailles `256, 320, 384, 448, 512,
  576, 640, 704, 768, 832, 896, 960, 1024`, sélection des miroirs Axe long,
  Axe court ou Les deux, et avertissements de viabilité dans le feedback.
- Corrige le blocage observé sur le seed `297650040` en 256×256 et normalise
  la bordure extérieure en Water7. Les couches globales minerais, poissons,
  objets et décorations sont portées ; objets/ressources de départ, colons et
  écriture SAV restent différés.
- Rend les exports EDM/MAP disponibles sur toutes les tailles du contrat via
  le scaffold 768, explicitement comme candidates à tester dans l'éditeur
  communautaire/jeu. Le checkpoint est validé et poussé sur `dev` sans suffixe.

## v2.0 DEV_1 — 2026-08-31 — checkpoint Legacy validé

- Consolide les travaux R10 à R17 dans le premier checkpoint publiable de la
  reconstruction procédurale Continental Legacy v2.
- La génération des minerais et des poissons est validée : occupation et
  composition des familles minérales proches des SAV, quantités natives
  uniformes `1..15`, aucune modification des transitions, de la géométrie ou
  de la branche Upgraded.
- Relie enfin la façade utilisée par le GUI et `run_cli.py` au pipeline Legacy
  v2 ; le chemin historique Upgraded reste isolé et calibré séparément.
- Corrige le gate de hash Windows : les cinq fichiers de la baseline v1.5
  restent vérifiés, tandis que `validated.py`, devenue la façade du Legacy v2,
  n'est plus comparée à son ancien hash v1.5.
- Le checkpoint est désormais versionné sans suffixe `R`, conformément à la
  convention du projet ; les validations Windows/éditeur/jeu restent la
  prochaine étape d’homologation externe.

## v2.0 DEV_1_R17 — 2026-08-30 — quantités Legacy natives

- Conserve intégralement la géométrie minérale R16 : zones HEX6, rayons 3/4/5,
  remplissages, occupation montagneuse, ordre charbon → fer → or → gemmes →
  souffre et écrasements séquentiels.
- Corrige uniquement le low nibble des minerais et des poissons Legacy
  procéduraux : tirage uniforme des quantités `1..15`, avec plafond `15`.
- Remplace le multiplicateur `1,3` du profil `continental_legacy_v2` par
  `1,0`, conformément aux 16 SAV natifs audités ; les profils historiques
  protégés et la branche Upgraded restent inchangés.
- Confirme que la composition spatiale R16/R17 reste proche du natif : environ
  50 % charbon, 22 % fer, 14–15 % or, 5 % gemmes et 8 % soufre.
- Ajoute la mesure comparative dans
  `references/history/minerals/SETTLERS3_LEGACY_R17_QUANTITY_AND_FAMILY_MIX_REFERENCE_v1.md`.

## v2.0 DEV_1_R16 — 2026-08-30 — zones minérales aléatoires séquentielles

- Remplace la mécanique R15 de poches groupées, d'ancrage, de cohérence locale
  et de biais de compacité par des zones HEX6 indépendantes peintes directement.
- Applique explicitement l'ordre Legacy charbon → fer → or → gemmes → souffre ;
  chaque famille suivante peut recouvrir la précédente.
- Tire les rayons uniquement dans la palette mesurée 3/4/5 (diamètres 7/9/11)
  et le remplissage uniformément entre un minimum provisoire par famille et
  100 %. Les pixels retenus dans une zone sont aléatoires.
- Recalibre le support sur la montagne intérieure `32/33/34/35/128/129` et
  vise environ 53 % d'occupation, conforme à l'audit natif ; aucun halo autour
  des départs n'est ajouté.
- Ajoute des compteurs de couverture, d'écrasement, de remplissage,
  d'occupation Rocky32 et des limites d'essais pour diagnostiquer chaque seed.
- Ne modifie ni Upgraded v1.5/v7, ni les poissons, ni les règles de transition
  des terrains.

## v2.0 DEV_1_R15 — 2026-08-30 — amas minéraux localement cohérents

- Remplace la sélection quasi indépendante de R14 par un bruit aléatoire
  faiblement corrélé aux voisins HEX6 : les trous restent irréguliers, mais les
  cellules voisines forment de nouveau des amas lisibles comme dans les SAV.
- Fixe l'ancrage de chaque poche logique pendant la pose de ses HEX élémentaires
  afin d'éviter la dérive en chaînes longues et en traînées.
- Paramètres de cette candidate : cohérence locale `0,50` et biais de
  compacité `0,38`, sans revenir au noyau radial dominant de R13.
- Conserve les rayons 3/4/5, les taux de remplissage, les tailles de poches,
  les quotas, l'ordre charbon → fer → or → gemmes → soufre et les écrasements
  inter-familles. Aucun changement dans Upgraded, les transitions ou les poissons.

## v2.0 DEV_1_R14 — 2026-08-30 — remplissage interne quasi aléatoire

- Réduit fortement le biais radial introduit en R13 : les cellules manquantes
  sont maintenant réparties presque uniformément à l’intérieur de l’enveloppe
  HEX, avec seulement une cohérence locale très légère.
- Conserve les tailles de poches, la compacité générale, les rayons 3/4/5,
  l’ordre charbon → fer → or → gemmes → soufre et les quotas Legacy.
- Upgraded v1.5/v7 no-gap, les transitions terrain et les règles de poissons
  restent inchangés.

## v2.0 DEV_1_R13 — 2026-08-30 — remplissage compact et variable des minerais Legacy

- Remplace le tirage uniforme des cellules dans les enveloppes minérales par
  une sélection radiale bruitée autour d'un noyau : les gisements forment des
  masses compactes et irrégulières au lieu d'îlots dispersés.
- Rétablit une variation plus large des tailles de poches groupées (`0.65`),
  réduit la fenêtre de chaînage à `6` et conserve le bruit de sélection à
  `0.60`, valeurs calibrées sur les composantes de soufre des 16 SAV.
- Conserve les totaux, les rayons élémentaires 3/4/5, l'ordre
  charbon → fer → or → gemmes → soufre et les écrasements entre familles.
- Aucun changement dans le chemin Upgraded v7 no-gap ; les transitions terrain,
  les starts et les règles Legacy poissons restent séparés.
- Ajoute la mesure de remplissage et de fragmentation dans
  `references/history/minerals/SETTLERS3_LEGACY_MINERAL_FILL_RECHECK_v1.md`.

## v2.0 DEV_1_R12 — 2026-08-30 — géométrie minérale Legacy discrète

- Remplace la conversion directe des tailles groupées en rayons par une
  palette d’hexagones élémentaires de rayons 3, 4 et 5 (diamètres 7, 9 et 11).
  Le rayon 6, non démontré dans les SAV, n’est pas utilisé.
- Construit les grosses poches comme des chaînes de petits hexagones proches,
  avec des enveloppes susceptibles de se recouvrir ; un garde-centre évite
  seulement les doublons exacts d’une même famille.
- Rend le remplissage local plus variable et indépendant du rayon, sans
  modifier l’ordre Legacy charbon → fer → or → gemmes → soufre ni les
  écrasements entre familles.
- Ajoute des métadonnées et tests de contrôle des rayons, des shortfalls et de
  la conversion poche groupée → hexagones élémentaires. Le chemin Upgraded
  v7 no-gap reste inchangé.

## v2.0 DEV_1_R11 — 2026-08-30 — candidate rayons minéraux resserrés

- Amortit fortement la dispersion des tailles de patchs avant conversion en
  enveloppes HEX : les écarts visuels doivent venir surtout du remplissage et
  des recouvrements séquentiels, pas de rayons individuels gigantesques.
- Conserve l’ordre charbon → fer → or → gemmes → soufre, les écrasements entre
  familles et les quantités Legacy ; première validation 768×768 2P PASS.
- Restaure les fallbacks d’affichage : contour calculé et mini-balises dans
  Départs sans masque SAV direct, territoire de base calculé dans Territoires
  pour les cartes générées/EDM/MAP, claims SAV réels prioritaires.

## v2.0 DEV_1_R10 — 2026-08-30 — hexagones minéraux séquentiels

- Rejette le modèle R9 de champs minéraux exclusifs, qui fusionnait des zones
  et ne reproduisait pas le motif observé.
- Peint désormais les familles dans l’ordre charbon → fer → or → gemmes →
  soufre. Chaque famille pose des patchs HEX indépendants sur le support
  montagneux ; une famille suivante peut écraser les cellules précédentes.
- Calibre séparément le nombre de patchs, la distribution de cellules peintes
  et le remplissage. Les petits patchs sont plus creux ; le remplissage monte
  progressivement pour les grands patchs, conformément aux mesures des SAV.
- Sépare les patchs d’une même famille pour conserver des hexagones lisibles,
  tout en laissant les recouvrements entre familles. Les quotas finaux restent
  proches des médianes natives et les quantités conservent le multiplicateur
  Legacy R8.
- Mesures et limites consignées dans
  `references/history/minerals/SETTLERS3_LEGACY_MINERAL_HEX_REFERENCE_v1.md`.
- Réorganise le code en séparant le catalogue `generation/archetypes/` des
  moteurs `generation/generators/`. Le moteur actif est sous
  `generation/generators/legacy/`, sans copie des archétypes ni changement de
  comportement du pipeline Legacy ou du chemin de compatibilité v1.5.

## v2.0 DEV_1_R9 — 2026-08-30 — candidate minéraux rejetée

- Essai intermédiaire de champs minéraux larges, irréguliers et partiellement
  vides. Rejeté après comparaison visuelle : les zones fusionnaient et ne
  reproduisaient pas les hexagones superposables observés dans les SAV.
- La forme des champs est une aire HEX compacte découpée par le relief réel,
  ce qui autorise un même gisement à recouvrir des lobes de montagne proches
  sans créer les lignes denses produites par un simple flood-fill.
- Le paramétrage initial vient des SAV 768 : à une jonction de quatre
  hexagones, les quatre premières cartes Legacy 2P mesurées ont une médiane
  de 14 champs minéraux significatifs et un remplissage médian de 38 %.
  Cette mesure reste à étendre aux autres tailles.
- Ne modifie ni poissons, ni rivières, ni terrains, ni règle de proximité des
  départs. Les validations terrain restent toutes dures et inchangées.

## v2.0 DEV_1_R8 — 2026-08-30 — candidate intermédiaire

- Écarte les deux règles R7 qui ne décrivaient pas le Legacy : aucun rayon
  d’exclusion de ressources autour des starts et aucun filtre de poisson par
  distance à la Shore. Les poissons Legacy sont sélectionnés dans toute eau
  Water0..7 valide, toujours hors rivières.
- Remplace la distribution minérale générique par des profils par famille et
  densité de joueurs, construits depuis les quantiles de tailles de composantes
  mesurés dans les 16 SAV 768.
- Réoriente les rivières 768 vers une bande côtière de sources plus dense,
  des chemins courts et une préférence de virage ; la séparation entre tracés
  est protégée. La calibration reste ouverte : le volume et la forme locale
  des rivières ne sont pas encore simultanément assez fidèles.
- Aperçu déterministe produit : Continental Legacy 768×768, 2P,
  seed `2026083108`, validations dures PASS. Cette candidate ne valide pas
  encore la répartition globale des terrains, qui reste le prochain chantier.

## v2.0 DEV_1_R7 — 2026-08-30

- Commence le point 5 d’amélioration Legacy par la couche la mieux mesurée :
  ressources, sans modifier les terrains, la bathymétrie, les côtes ni les
  réservations visuelles des starts.
- Calibre les cibles 768 depuis les médianes des 16 SAV Legacy : environ
  39,9k cellules de minerais, avec profils séparés 2P/20P par famille, et
  46 071 / 43 737 cellules de poissons. Les composants de minerais utilisent
  désormais une distribution petites poches + longue traîne plutôt qu’un quota
  uniforme de blobs.
- Autorise les sept supports minéraux observés (`17,32,33,34,35,128,129`),
  dont `17/33/34` étaient exclus à tort.
- Réserve `r≤25` **uniquement pour les ressources** autour des starts : aucun
  nouveau halo de terrain ou de décor n’est créé. Ajoute le validateur dur
  `START_RESOURCE_CLEARANCE`.
- Préserve la règle historique de stock +30 % par cellule et les quantités
  plafonnées à 15 ; cette candidate affine l’occupation Legacy native, pas
  l’équilibrage long-play.
- Les poissons sont tirés sans remise avec un poids décroissant selon la
  distance à la rive (1–3, 4–6, 7–9, 10–12), toujours hors rivières et après
  l’hydrologie finale.
- Sondes déterministes 768 : 2P `39 859 minerais / 46 071 poissons`, 20P
  `40 061 minerais / 43 737 poissons`, 20/20 validations dures PASS ;
  génération 12,8–16,2 s selon la densité de joueurs.

## v2.0 DEV_1_R6 — 2026-08-29

- Conserve cumulativement le générateur Continental Legacy procédural de R5,
  ses sept tailles natives, ses silhouettes côtières calibrées par densité de
  joueurs, ses starts protégés, ses transitions, ses lacs et ses rivières.
- Ajoute une passe bathymétrique dédiée après la reconstruction des lacs : les
  résidus d'IDs Water0..7 des 16 SAV (8 cartes 2 joueurs et 8 cartes 20
  joueurs) reproduisent les variations locales d'épaisseur des bandes d'eau.
  La rive Shore48 est conservée intégralement ; aucune interruption visuelle
  n'est fabriquée en supprimant des cellules de plage.
- Fige le contrat de transition : toute terre en contact avec l'eau doit être
  Shore48, sauf les IDs River96..99 aux embouchures. Les validations dures
  `WATER_SHORE_TRANSITIONS` et `NO_WATER_GRASS_DIRECT` refusent toute sortie
  Eau→Herbe avant export.
- Ajoute un tampon autour des footprints de départ afin que la reconstruction
  des lacs ne puisse pas créer Eau→Herbe contre une zone de départ protégée.
- Corrige le ralentissement de génération 768 : le contrôle des composants qui
  entourent un départ est vectorisé sans changer sa décision, ce qui ramène le
  benchmark local 768×768 / 4 joueurs de ~38–40 s à ~19 s. Les tentatives de
  placement restent bornées.
- Rend la génération simple non bloquante pour Tk : le moteur travaille dans
  un worker dédié, les étapes sont relayées à l'interface par file d'événements
  et les paramètres sont verrouillés pendant la requête. Cela évite l'état
  Windows « Ne répond pas » pendant les étapes coûteuses.
- Optimise ensuite les champs de bruit des formes internes avec une
  interpolation quadratique très proche du champ cubique, et évite les champs
  génériques inutilisés quand la banque de silhouettes 768 est disponible :
  le benchmark 768 descend encore vers 13–16 s, sans modifier la règle de
  transitions ni le masque océanique principal.
- Consigne l'audit du point 4 dans
  `references/history/SETTLERS3_LEGACY_PIPELINE_AUDIT_v1.md` : les garde-fous
  Eau→Shore→terrain et les chaînes HEX6 sont confirmés, tandis que Shore48,
  les quotas/supports Legacy, les rivières, les décorations et la proximité
  économique des starts restent les écarts prioritaires. L'ordre start-first
  du projet est conservé ; l'ordre interne exact du jeu reste inconnu.
- Prépare le futur mode Custom comme laboratoire de réglage séparé ; aucun
  paramètre utilisateur n'est exposé tant que sa liste et ses garde-fous ne
  sont pas définis dans une discussion dédiée.
- Validation candidate : 267 tests, matrice des sept tailles natives jusqu'aux
  limites joueurs, autodiagnostic runtime, ZIP source déterministe et aperçus
  768 4P/20P avec validations dures PASS ; validation Windows/éditeur/jeu
  encore requise avant clôture de DEV_1.

## v2.0 DEV_1_R5 — 2026-08-29

- Réduit la réservation visible des starts à leur footprint exact : les
  massifs et autres familles ne sont plus découpés par un halo hexagonal, et
  chaque composant qui entourerait un start est rejeté puis resynthétisé.
- Renforce les contours côtiers avec un signal de détail indépendant pour
  éviter les longues sections droites contre la limite de la carte.
- Rend les rivières moins rectilignes grâce à une dérive latérale multi-échelle
  et à une préférence contrôlée pour les changements de direction, tout en
  conservant la connexion obligatoire à l'eau.
- Protège explicitement le footprint des starts pendant la reconstruction des
  berges et ajoute la validation dure `START_FOOTPRINT_GRASS`.
- Validation locale : 265 tests, matrice multi-tailles/joueurs et
  autodiagnostic du paquet PASS.

## v2.0 DEV_1_R4 — 2026-08-29

- Réordonne le vrai pipeline Legacy : océan/continent, starts, montagnes et
  neige, lacs/rivières, marais, autres terrains, objets de ressources,
  décorations, puis poissons/minerais.
- Reconstruit la macro-forme autour d’un continent principal unique : bord
  océanique irrégulier, baies côtières, îlots limités et absence de ré-ajout
  de cellules qui transformait la côte en archipel.
- Corrige l’ordre des transitions des familles Montagne, Désert et Marais ;
  les anneaux sont maintenant peints du bord vers le cœur.
- Isole l’hydrologie des massifs, limite les sources aux contreforts, borne les
  systèmes de rivières et reconstruit les profondeurs des lacs.
- Ajoute des validateurs durs pour toutes les chaînes de terrain, les trous de
  famille et les plages isolées. Les quotas objets/poissons/minerais restent
  inchangés pendant cette passe morphologique.

## v2.0 DEV_1_R3 — 2026-08-29

- Introduit le premier générateur **Continental — Héritage (Legacy)** réellement
  procédural : aucune génération Legacy ne lit de SAV, de PNG, de NPZ de
  références, de cache ou de silhouette stockée à l’exécution.
- Sépare les étapes dans `generation/generators/continental/legacy/` :
  macroforme, starts, biomes, lacs, relief/neige, rivières, ressources,
  objets et validations. Cette structure est le socle des futurs dérivés,
  notamment Upgraded, sans créer de générateur monolithique.
- Rend Continental Legacy disponible dans l’application pour les sept tailles
  natives `384…768` et leurs limites de joueurs ; les appels simple et batch
  passent explicitement la taille au même chemin de génération.
- Corrige le contrat de progression : le callback reçoit toujours
  `(étape, détail, index)`, ce qui empêche le crash de Génération simple tout
  en conservant la progression Batch.
- Calibre les premières formes sur le corpus hors runtime : continent irrégulier
  et baies, massifs rugueux, lacs internes non microscopiques, rivières
  herbe-only reliées à une berge réelle, chaînes de transitions et relief.
  Les quotas poissons/minerais sont conservés dans leur couche dédiée.
- Validation locale : génération déterministe 384 et 768, 4 et maximum joueurs,
  contrôles d’eau/accessibilité/transitions/rivières/objets ; affinage visuel
  Legacy à poursuivre avant tout modificateur ou archétype additionnel.

## v1.9 DEV_3 — 2026-08-28

- Consolide la candidate cumulative `DEV_3_R7` après validation Windows ;
  aucune fonctionnalité validée de `DEV_3_R1` à `R7` n'est retirée.
- Ajoute aux statistiques, exports et analyses locales les plantations `84`,
  les pousses d'arbre de stade 1/2 (`216–220`, `222`, `224–228`, `230`) et les
  pousses de palmier `221`/`229`.
- Rétablit le graphique **Arbres et pousses** dans l'ordre adultes, stade 2,
  stade 1, plantations, palmiers adultes, avec couleurs graduées et tooltips
  listant les IDs de chaque groupe.
- Conserve les nids `247–253` dans Agriculture/Cultures, les terrains `18/19`
  dans la famille Herbe et les éléments de joueurs/masque déjà validés.
- Validation locale et depuis le ZIP extrait : **258 tests réussis**, autodiagnostic
  du runtime PASS ; les six hashes protégés restent inchangés.
- Validation Windows utilisateur confirmée ; `DEV_3` est promue sur la branche
  `dev`. Les objets crash-prone `215/223/231`, les IDs `82/83` et la génération
  réelle restent explicitement hors de ce checkpoint.

## v1.9 DEV_3_R6 — 2026-08-28

- Consigne dans les catalogues les objets confirmés par les calibrations
  `208–214`, `216–222`, `224–230` et `232–255`.
- Valide les terrains `18/19` comme détails d’herbe singleton entourés d’herbe
  ID16 et les intègre à la famille Herbe, aux statistiques, au graphique et à
  l’inspecteur, avec un segment graphique dédié.
- Conserve `215`, `223` et `231` hors nomenclature sémantique après les crashes
  observés ; ne leur attribue aucun nom de gameplay.
- Laisse uniquement `82/83` à identifier, reportés à Datamining v2 ; les
  terrains `18/19` sont désormais validés comme détails d’herbe.
- Intègre les nids `247–253` à Agriculture et à la vue Cultures, avec une
  teinte miel distincte du blé, sans les remettre dans le graphique forestier.
- Validation locale après intégration : **257 tests réussis**.
- Le chantier de diversité/générateur est reporté à une reconstruction majeure,
  potentiellement v2.0, au lieu d'un audit v1.10 superficiel.

## v1.9 DEV_3_R5 — 2026-08-28

## v1.9 DEV_3_R5 — 2026-08-28

- Corrects native SAV type-6 player parsing to the observed `84 + 20×328`
  layout while retaining the old synthetic fixture for regression coverage.
- Exposes confirmed player activity/start fields and the repeated race/faction
  value as a clearly labelled candidate in statistics, JSON and CSV exports.
- Shows the validated slot-palette colour separately from the still-undecoded
  SAV effective colour; current/max mana and nominal tribe remain explicitly
  unknown rather than guessed.
- Adds the native player-block reference notes and real-SAV smoke coverage.
- Confirms the native initial-territory raster in the supplied immediate 4P SAV:
  type-3 byte 8 contains the exact cells (`3500/3500/4000/4000`), while the
  generated EDM and editor MAP carry no claim cells (`255` everywhere).
- Re-enables a **Masque initial** viewer based only on those explicit SAV
  coordinates; no canonical/radius reconstruction is used. Later SAVs retain
  their current runtime claims without being mislabelled as an initial mask.
- Treats native type-6 flags `1` and `2` as active human/computer slots so all
  four starts in the supplied SAV are recovered.
- Adds white diagonal hatching inside the direct initial-mask cells so this
  view is visually distinct from the solid-color runtime Territories view.
- Local candidate only: tests pass; Windows validation remains required before
  consolidating `DEV_3`.
- Validation Windows utilisateur : le fonctionnement de R5 est confirmé ; la
  cartographie R6 ci-dessus reste à compléter avant la clôture de DEV_3.

## v1.9 DEV_2 — 2026-08-27

- Consolidates the Windows-validated R2–R8 restructuring under the final
  unsuffixed checkpoint.
- Audits the post-restructuring test suite and removes seven duplicated or
  obsolete tests while keeping every represented behavior covered.
- Renames historical test functions by subsystem behavior and adds a contract
  preventing revision-number test names from returning.
- Replaces hard-coded old archive/title assertions with current version or
  neutral package contracts.
- Stops `ShellWindow` from constructing a disposable legacy header and hidden
  progress bar before `MainWindow` builds the active controls.
- Removes the obsolete task-dialog compatibility state and gives the remaining
  overlay lifecycle its real name.
- Leaves 243 passing cases with no historical test names or exact duplicate
  bodies; the remaining source-shaped GUI characterization tests are tracked
  for gradual behavioral replacement.
- Confirms after a closing import/caller audit that the remaining short modules
  own real package APIs, paths, profile loading, catalogues or subsystem
  boundaries; no line-count-driven merge is performed.
- Adds compact root `AGENTS.md` guidance, requires it in source archives and
  reduces the recommended ChatGPT Project instruction to a repository pointer.
- Keeps runtime behavior identical to the validated R8 candidate and changes
  only version metadata, tests, documentation and packaging requirements.
- Records that v1.8 remains DEV-only; the next RC/STABLE waits for the v1.10
  generator morphology and diversity correction.

## v1.9 DEV_2_R7 — 2026-08-26

- Replaces the implicit `base_window → settings_window → export_window →
  main_window` inheritance chain with one named `ShellWindow` foundation and
  explicit feature controllers.
- Removes the three obsolete window-layer files and the temporary generator
  construction that occurred before the runtime injected the real engine.
- Extracts import, task progress, application-level generation workflow,
  settings, language switching and theme rendering into responsibility
  packages; the strict engine remains exclusively under `generation/`.
- Renames the composed GUI class to `MainWindow`; `application.runtime.App` is
  now the sole public application composition root.
- Reduces `application/main_window.py` from about 860 to about 400 lines while
  preserving the complete behavioral suite and protected engine outputs.
- Windows validation completed: the application and exercised functionality
  remain operational; the final test-suite relevance audit now closes DEV_2.

## v1.9 DEV_2_R6 — 2026-08-26

- Extracts viewer interaction, statistics/graphs, map/statistics exports and
  shortcuts/help from `application/main_window.py` into dedicated subsystem
  controllers without changing their method bodies.
- Moves shortcut normalization from the generic settings family into its own
  `application/shortcuts/` package.
- Reorganizes historical `test_v18_dev*` files by functional subsystem and
  removes tests that required `main_window.py` to act as a compatibility
  catalogue for unrelated modules.
- Removes 48 obsolete imports and extraction gaps from the main window; its
  size falls from about 1560 to about 860 lines while the complete behavioral
  suite remains green.
- Keeps the protected generation engine and binary-format code unchanged.
  Windows behavior was validated by the project owner; this suffixed slice
  remains local because DEV_2 continues.

## v1.9 DEV_2_R5 — 2026-08-26

- Classifies every runtime module under `application/`, `generation/` or the
  deliberately shared `map_data/` lower layer; only package/version metadata
  remains at the Python root.
- Groups rendering, analysis, exports, settings, platform integration,
  diagnostics and session state into named application families.
- Moves modes, archetypes, profiles, rules and morphology into the strict
  generation package without changing the validated pipeline.
- Adds dependency-direction contracts and removes the obsolete statistics
  compatibility facade.
- Preserves exact R4 Legacy/Upgraded output identity. The owner validated the
  application under Windows; the slice stays local because DEV_2 continues.

## v1.9 DEV_2_R4 — 2026-08-26

- Removes every active `gui_v*` and `generator_v*` filename in favor of stable
  `application/` and `generation/` package boundaries.
- Gives Batch and History/comparison their own subsystem packages and
  behavior-preserving controller mixins.
- Moves GUI/runtime, CLI, self-test, packaging and test imports to the new
  canonical paths without a numbered compatibility facade.
- Confirms identical generated map bytes, starts, validations and stage logs
  against R3 for fixed Legacy 4P and Upgraded 20P references.
- Windows behavior was validated by the project owner; further DEV_2 slices
  will split viewer, analysis, exports, shortcuts/help and the remaining shell.

## v1.9 DEV_2_R3 — 2026-08-26

- Moves the complete UI translation/catalogue block out of `gui_v16.py` into
  feature-scoped `ui/i18n` modules for shell, viewer, Batch, History, exports
  and shortcuts.
- Moves stable viewer option order and selector colors to
  `ui/viewer/options.py` while preserving the temporary legacy `VIEWS` bridge.
- Preserves all 22 compared catalogues exactly and adds module-ownership,
  language-key, placeholder and option-order contracts.
- Reduces `gui_v16.py` from 2982 to 2697 lines; Windows startup was validated
  and DEV_2 continued without publishing the suffixed candidate.

## v1.9 DEV_2_R2 — 2026-08-26

- Starts the behavior-preserving GUI restructuring with stable `ui/theme`,
  `ui/viewer` and `ui/widgets` package families.
- Moves theme palettes, inspector labels, deterministic icons and
  `ColorMenuSelect` out of `gui_v16.py` while keeping temporary compatibility
  imports.
- Adds mirrored UI tests and deterministic pixel-equivalence coverage; the
  local candidate awaits Windows validation and is not publishable on `dev`.
- Replaces rejected R1 after its Windows startup exposed a missing `ImageDraw`
  import in the remaining theme-toggle drawing.
- Restores the import, adds direct headless coverage of that path and introduces
  a reproducible Ruff `F821` undefined-name gate for structural moves.
- Uses a distinct `DEV_2_R2` version and archive root so cached R1 files cannot
  be mistaken for the corrected candidate.
- Windows functionality tested by the project owner is operational; the slice
  is accepted locally and DEV_2 continues without publishing this suffix.

## v1.9 DEV_1 — 2026-08-26

- Consolidates the Windows-validated EDM terminal-padding fix from R1 into the publishable DEV_1 checkpoint without a revision suffix.
- Confirms both supplied sources load in the Windows GUI: 256×256/20 starts and 768×768/10 starts.
- Requalifies v1.9 around behavior-preserving internal restructuring first, with Data Mapping moved toward the end of the version.
- Adds an explicit context/quota budget to the project workflow: targeted reads and tests, bounded tool output, one candidate archive per validation and fresh chats after validated DEV checkpoints.
- Records the initial structural hotspots without pre-approving deletions: the 3168-line GUI monolith, historical GUI inheritance chain and three-layer engine/generator lineage.
- Keeps the v1.5 engine and all protected assets unchanged.

## v1.9 DEV_1_R1 — 2026-08-26

- Fixes partial `.EDM` import failures tracked by Issue #4 without changing the protected generation engine v1.5.
- Recognizes the confirmed file-level DWORD alignment used by two real editor-written EDM files: one to three opaque bytes may follow the terminal `type 0 / total size 8` part.
- Keeps scaffold parsing strict so an export reconstruction can never silently discard an unknown source tail.
- Adds regressions for all three valid padding lengths and rejects tails without the confirmed terminal part.
- Records both source files, SHA-256 values, exact part boundaries, valid checksums and the original traceback in a dedicated diagnostic reference.
- Repairs the mandatory PREGEN index after an obsolete SAV v2 reference had survived the documentation consolidation.
- Candidate remains local pending Windows validation on the two supplied EDM files.

## v1.8 DEV_11 — 2026-08-26

- Adds a reviewed English project entry point linked bidirectionally with the historical French README.
- Documents the real runtime architecture, protected-engine boundary, data flows, cache/protection semantics and safe-change rules without adding runtime work.
- Adds a reproducible debugging guide covering source/package failures, layered validation and the first-priority partial `.EDM` import investigation for v1.9 DEV_1.
- Prepares an explicit GitHub About description, restrained topic list, real-screenshot requirements and release checklist without changing repository settings.
- Applies the approved About description and nine Topics to the public GitHub repository.
- Integrates four real Windows screenshots of Generation/Viewer, Statistics, Charts and Batch into both READMEs, with recorded provenance and an explicit cache-reuse caption.
- Documents the known three-base-morphology seed limit instead of presenting rotations or mirrors as independent generated forms.
- Makes the deterministic source-package contract require the English README and all three maintenance/publication guides.
- Clarifies that `V` protects its attached Viewer map against eviction; simple generation is the exception because it necessarily moves the Viewer and `V` to the new result.
- Surfaces that `V` exception in the localized Help window and protection tooltip, and makes the mandatory snapshot refresh/checkpoint boundary explicit in project/versioning workflow.
- Keeps the v1.5 engine, binary formats, rendering and user-facing behavior unchanged.
- The first R2 archive was withdrawn before validation because it covered only part of the agreed scope; the rebuilt R2 then passed its targeted Windows checks.
- Consolidates the validated R1/R2 work into the only publishable checkpoint, `DEV_11` without a revision suffix, and closes development before the v1.8 RC phase.

## v1.8 DEV_11_R1 — 2026-08-25

- Adds a deterministic source-ZIP builder with one-root, required-file, excluded-path, corruption, SHA-256 and extracted-runtime validation.
- Runs the packaged source self-test from the extracted candidate directory so incomplete archives fail before delivery.
- Extracts stable history ordering and identity-based protection selection into pure helpers covered by behavioral tests instead of source-text coupling.
- Rewrites the session cache core for readable control flow and explicit hard-cap/LRU contracts without changing its public behavior.
- Centralizes application and engine version metadata in the localized window titles to prevent release-label drift.
- Makes the explicit engine/checksum smoke script directly runnable from the project root without relying on pytest path setup.
- Keeps the validated v1.5 generation engine, binary formats, profiles, native library and rendering behavior unchanged.
- Windows maintenance validation passed for the main controls, History Center, hard capacity, simple/Batch generation, `.MAP`/`.SAV` loading, languages and themes; the revision remains local because the broader DEV_11 publication/maintainability scope is not complete.
- Records partial `.EDM` loading failures as a potentially older defect promoted to the first priority of v1.9 DEV_1, and clarifies that `V` protects against eviction except when simple generation necessarily moves the Viewer to its new result.

## v1.8 DEV_10 — 2026-08-25

- Makes cache capacity a strict invariant: a simple generation/import can no longer create a hidden overflow slot when every retained map is protected.
- Keeps a rejected new result displayed outside history and reports the situation through localized dynamic feedback.
- Adds regressions for normal eviction, all-protected rejection and repeated insertion attempts that previously allowed unbounded growth.
- Separates the history rank from the V/A/B/M protection strip so combined locks no longer collide with the row number.
- Moves the larger outside-history warning from cache controls to the Viewer toolbar, where its meaning is unambiguous.
- Aligns Batch capacity forecasting with the same hard-limit insertion rule.
- Centers the protection lock in its dedicated History Center heading and closes DEV_10 without a revision suffix.

## v1.8 DEV_10_R1 — 2026-08-25

- Added session-only manual `M` locks to protect selected history maps from real cache eviction.
- Added explicit Lock/Unlock and Move up/Move down controls to the History Center in FR/EN/DE/ES.
- Separated the user-visible history order from true LRU recency; Viewer/A/B actions and cache hits no longer reorder the visual list.
- New/imported maps enter at the top while preserving the relative manual order of surviving entries.
- Extended delete, clear, capacity reduction and Batch forecasting to the shared V/A/B/M protection model.
- Deferred the standalone Windows package and packaged updater to the v1.8 RC phase; ordinary DEV work returns to source ZIPs and `run_gui.bat` / `run_gui.py`.

## v1.8 DEV_9_R2 — 2026-08-25

- Fixes the R1 startup failure caused by manually excluding Python standard-library modules reached indirectly by the normal SciPy/NumPy/Tk GUI import chain; R2 no longer uses hand-maintained module exclusions.
- Extends the packaged `--self-test` to import the real GUI runtime before checking resources, so missing frozen dependencies now fail the Windows build instead of appearing only on the user's machine.
- Makes the PowerShell builder explicitly wait for the windowed executable to finish before reading its self-test report.
- Keeps the R1 `onedir` layout, protected-byte checks, APPDATA preferences and executable-adjacent output folder unchanged.
- Generation engine v1.5, binary formats and protected assets remain unchanged.

## v1.8 DEV_9_R1 — 2026-08-25

- Introduces the first autonomous Windows x64 package in PyInstaller `onedir` form: users no longer need Python, pip or a source checkout.
- Separates bundled read-only resources from the application directory, keeping default exports beside the executable and preferences under `%APPDATA%/Settlers3MapGen`.
- Bundles the required profiles, native library, EDM/MAP scaffolds, upgraded reference and J1–J20 marker sheet.
- Adds an executable `--self-test` that opens every required runtime resource and emits a machine-readable report before the candidate is archived.
- Adds a reproducible Windows build, SHA-256 output and GitHub Actions artifact while deliberately avoiding a GitHub Release before Windows validation.
- Prepares optional `.ico` adoption without generating or inventing a final visual asset; the handmade pixel-art icon remains deferred.
- Keeps generation engine v1.5, binary formats and protected assets unchanged.

## v1.8 DEV_8_R4 — 2026-08-25

- Removes the unreliable Windows global-key-state query introduced in R3 after real validation showed both phantom Alt and missed Shift results.
- Builds captured combinations exclusively from modifier key press/release events observed by the focused capture control.
- Ignores every Tk state mask when the GUI supplies that explicit modifier set, eliminating both extended-state false positives.
- Keeps all validated R3 badges, reminders, scrolling, persistence, migration and Help behavior unchanged.
- Windows validation passed for plain keys and genuine Ctrl, Shift and Alt combinations, with no phantom modifier remaining.

## v1.8 DEV_8_R3 — 2026-08-25

- Stops inferring Alt from platform-dependent extended Tk state bits during capture.
- Tracks real modifier key presses and queries the physical Ctrl/Shift/Alt state on Windows at the primary key event, eliminating the remaining phantom Alt path without disabling genuine Alt shortcuts.
- Replaces the small pixelated conflict triangle with a larger circular exclamation badge and gives pending changes a distinct clock badge.
- Makes the bottom pending/conflict reminder bold, color-coded and icon-assisted in both themes.
- Adds automatic vertical scrolling to Settings and Shortcuts while preserving the useful R2 horizontal scrolling; each bar appears only when needed.
- Keeps persistence and schema migration unchanged; candidate awaits Windows validation.

## v1.8 DEV_8_R2 — 2026-08-25

- Fixes phantom `Alt` capture on Windows by excluding the unrelated `0x0080` keyboard-state bit while retaining both validated Alt indicators.
- Replaces modal shortcut-conflict errors with per-row warning icons, localized tooltips and an Apply button disabled until conflicts are resolved.
- Marks every changed-but-unapplied shortcut with a distinct inline icon and a compact localized reminder below the list.
- Makes individual and global resets participate in the same explicit Apply workflow.
- Adds automatic horizontal scrolling to Settings and Shortcuts only when their content no longer fits the available compact width.
- Keeps the R1 migration, expanded commands and dynamic themed Help unchanged; candidate awaits Windows validation.

## v1.8 DEV_8_R1 — 2026-08-25

- Replaces free-text shortcut editing with direct key capture, per-action Disable and Reset controls, conflict detection and canonical Tk/Windows binding conversion.
- Expands configurable shortcuts to Batch generation, PNG preview, History Center and A+B clearing while keeping existing actions and allowing any shortcut to be disabled.
- Migrates the existing `%APPDATA%/Settlers3MapGen/settings.json` shortcut map entry by entry to schema 2; malformed entries fall back independently and user-disabled entries remain disabled.
- Replaces the native Help message box with a reusable themed FR/EN/DE/ES window listing the live configured shortcuts and navigation controls.
- Preserves the validated semantic native title bars and their event-driven behavior; generation engine, binary formats and protected assets remain unchanged.
- Candidate awaits Windows validation before synchronization on `dev`.

## v1.8 TITLEBAR_TEST_R4 — 2026-08-25

- Keeps the Windows-validated dark caption and separator unchanged.
- Gives the light theme its own light-gray native caption, dark text and visible separator instead of inheriting the dark caption.
- Preserves event-driven updates only: window mapping and explicit theme changes, with no polling or background work.
- Keeps the one-pixel separator static after placement and preserves the native Windows frame.
- Remains an isolated experiment based on the Windows-validated DEV_7_R10 state.

## v1.8 TITLEBAR_TEST_R3 — 2026-08-25

- Gives the native caption a darker color that remains distinct from the dark client area.
- Separates caption color, outer Windows border and the client-edge separator into independent semantic roles.
- Adds a one-pixel internal separator below the native caption because DWM border color alone does not guarantee that boundary.
- Preserves native Windows chrome, event-driven refresh and the documented Help-dialog exception.
- Remains an isolated experiment based on the Windows-validated DEV_7_R10 state.

## v1.8 TITLEBAR_TEST_R2 — 2026-08-25

- Keeps the native Windows caption dark in both built-in application themes.
- Adds dedicated semantic roles for native caption, caption text and border instead of coupling them to client-area colors.
- Requests a fixed medium-gray DWM border as the first non-invasive separator test while preserving the standard Windows frame.
- Records the native Help message box as an explicit theming exception for a later dialog-design pass.
- Remains an isolated experiment based on the Windows-validated DEV_7_R10 state.

## v1.8 TITLEBAR_TEST_R1 — 2026-08-25

- Adds best-effort native DWM theming for decorated Tk title bars.
- Reuses the active semantic theme palette for caption, text and border colors on supported Windows versions.
- Refreshes only on theme changes and top-level window mapping; no polling is introduced.
- Keeps native Windows chrome and ignores borderless preview overlays.
- Remains an isolated experiment based on the Windows-validated DEV_7_R10 state.

## v1.8 DEV_7_R10 — 2026-08-24
- Keeps the source thumbnail accessible whenever a large preview is opened by delayed hover.
- Selects the best available area around the source and temporarily reduces only the rendered preview when required.
- Preserves the stored zoom value and leaves pinned previews fully movable and unconstrained by thumbnail avoidance.
- Adds Escape as a fallback way to close a visible large preview.
- Applies the same behavior to Batch and History; DEV_7_R10 is validated under Windows.

## v1.8 DEV_7_R9 — 2026-08-24
- Fixes the reproducible Tk error triggered by generating after closing the History Center.
- Cancels pending History callbacks, clears destroyed widget references and guards late preview refreshes.
- Adds a fifth magnifier state for temporary hover-opened previews without showing a misleading close cross.
- Keeps the orange close cross exclusively for pinned previews that a click will actually close.
- Gives the Batch large preview the same screen-wide zoom geometry as History while preserving the 35–125% range.
- Preserves drag, remembered position and atomic replacement behavior; candidate awaits Windows validation.

## v1.8 DEV_7_R8 — 2026-08-24
1. Restores a neutral style for the history-capacity confirmation action.
2. Makes the idle magnifier more translucent and adds an explicit active-hover close state.
3. Separates the active preview source from the currently hovered thumbnail so both cues can coexist.
4. Binds hover lifetime to the full thumbnail container to prevent stuck visual states.
5. Adds mouse-wheel zoom to the Batch large preview with the same 35–125% range as History.
6. Preserves click, delayed hover, drag, position retention and atomic replacement behavior.
7. Candidate awaits Windows validation; generation engine and protected assets remain unchanged.

## v1.8 DEV_7_R7 — 2026-08-24
- Replaces the history-capacity reduction prompt with a fully modal, themed FR/EN/DE/ES dialog that prevents background wheel/click changes and duplicate confirmations.
- Restores large translucent magnifiers as deterministic RGBA thumbnail layers without opaque backing rectangles.
- Introduces exclusive inactive, awake and active magnifier states shared across Batch and History previews.
- Preserves delayed hover, click pinning, drag/zoom and atomic preview replacement behavior.
- Locks the Batch forecast to the shared protection list so future manual locks scale without capacity-specific rules.
- Candidate awaits Windows validation; generation engine and protected assets remain unchanged.

## v1.8 DEV_7_R6 — 2026-08-24
- Simulates the final Batch cache exactly for every supported capacity: 4, 8, 12 and 16 maps.
- Separates existing history entries that will be evicted from newly generated Batch results that will not remain cached.
- Replaces the native capacity prompt with a themed modal dialog localized in FR/EN/DE/ES.
- Marks successfully generated but non-retained Batch rows with a localized warning state and includes their count in the final summary.
- Preserves the validated R5 cancellation and viewer behavior; generation engine and protected assets remain unchanged.
- Candidate awaits Windows validation.

## v1.8 DEV_7_R5 — 2026-08-24
- Removes the white outer pixels from the validated checked-circle size.
- Removes the unstable R4 magnifier overlays while preserving direct thumbnail hover/click interactions and the validated History preview.
- Fixes Batch capacity forecasting by counting distinct cached Viewer/A/B/manual protections and testing the exact capacity-4/three-protection case.
- Keeps an existing viewer map after Batch completion; automatic display now only fills an empty viewer.
- Records the rare, non-reproducible long Statistics calculation for monitoring rather than applying a speculative fix.
- Generation engine, binary formats and protected assets remain unchanged; candidate awaits Windows validation.

## v1.8 DEV_7_R4 — 2026-08-24
- Keeps History order stable while maps are displayed or assigned; only real generation-cache hits promote LRU entries.
- Replaces the ambiguous protection glyph with compact combinable `V/A/B` padlocks and prepares the reserved `M` manual-lock role.
- Enlarges the checked state inside its existing button footprint and adds contextual Loaded/Shown/Assigned labels in FR/EN/DE/ES.
- Adds three-state magnifier overlays to History and Batch thumbnails.
- Aligns the History large preview with Batch: delayed hover, pinning, drag, wheel zoom, same-source close and position-preserving replacement.
- Atomically replaces preview surfaces during projection changes and updates marker/selection changes in place to avoid flicker.
- Adds a hover explanation to the outside-history warning and a preflight warning when protected entries leave insufficient room for a Batch.
- Records the post-DEV_7 GitHub Issues/Wiki design pass without creating repository Issues yet.
- Generation engine, binary formats and the five protected assets remain unchanged; candidate awaits Windows validation.

## v1.8 DEV_7_R3 — 2026-08-24
- Adds a compact MRU rank column and live used/capacity count to the History Center; protected entries carry a lock without consuming another data column.
- Replaces color-only dots with larger hollow/checked state icons on History, Batch and header Show/Load/A/B actions.
- Displays imported formats as lowercase parenthesized extensions in Details.
- Keeps the selected preview vertically stable and adds a deterministic frameless large preview with drag, wheel zoom, preserved position and live replacement.
- Renames Comparison to Comparison slot in the selected information panel and refreshes all current/A/B/protection information immediately.
- Extends manual-delete and Clear All warnings to the currently displayed map; a manually removed current map remains visible and is explicitly marked outside history until replaced.
- Keeps automatic LRU protection, exact source preservation, generation engine, binary formats and protected assets unchanged.
- Candidate awaits Windows validation.

## v1.8 DEV_7_R2 — 2026-08-24
- Introduces shared semantic light/dark palettes and explicit normal, hover, pressed, selected, focused and disabled state maps for recurring ttk widget families.
- Fixes History Treeview rows and headings in dark mode with dedicated styles and explicit alternating row colors.
- Adds a selected-map panel with deterministic preview, A/B presence, current-map state, MRU position and full imported source path without duplicating table columns.
- Protects the currently displayed output and A/B outputs from automatic LRU eviction; completed four-map batches remain complete at the minimum capacity of four.
- Warns before manually deleting an A/B map, then clears the affected slots only after confirmation; Clear All follows the same rule.
- Keeps selection at the same row after deletion, falling back to the previous row at the end.
- Renames the setting to “Capacité de l’historique” and warns before a reduction removes older unprotected entries.
- Keeps all History Center content live in FR/EN/DE/ES and both themes; generation engine and protected assets remain unchanged.
- Candidate awaits Windows validation.

## v1.8 DEV_7_R1 — 2026-08-23
- Unifies simple generations, Batch results and imported EDM/MAP/SAV maps in one session-only MRU history.
- Adds explicit origin and map metadata, content-based import deduplication and configurable 4/8/12/16 capacity (default 8).
- Keeps the compact header selector and adds a resizable History Center with Show, Assign A, Assign B, delete-one and clear-all actions.
- Restores the original import source when loading a history item, preserving exact unchanged SAV copy behavior after history and A/B navigation.
- Keeps history content in memory only; deleting or evicting an entry does not invalidate maps already held by the current viewer or A/B slots.
- Supports live FR/EN/DE/ES retranslation and light/dark theme changes in the open History Center.
- Generation engine, binary formats, map rendering and protected assets remain unchanged; candidate awaits Windows validation.

## v1.8 DEV_6_R1 — 2026-08-23
- Extends the persistent dynamic UI language selector from FR/EN to FR/EN/DE/ES with deterministic German and Spanish raster flags.
- Localizes the main window, Batch generation, both Export Centers, settings, feedback, help, disabled states and fully localized window titles.
- Localizes Statistics reports plus all chart titles, labels, legends, units and contextual tooltips in German and Spanish.
- Keeps English as the explicit missing-entry safety fallback while preserving the selected language across restarts.
- Documents French and English as reviewed reference languages; German and Spanish are automatic translations with only partial review and remain open to native-speaker corrections.
- Records a non-blocking limitation: the existing Statistics text report is translated after a map reload rather than immediately when switching language.
- Adds catalog parity, language persistence, report and complete chart-render regression coverage.
- Generation engine, binary formats, map rendering and protected assets remain unchanged.
- Windows validation completed; delayed Statistics text-report retranslation is accepted as a documented non-blocking limitation.

## v1.8 DEV_5_R3 — 2026-08-23
- Keeps both Export Centers modal and disables the Windows parent at the native window level while either center is open, blocking external clicks, wheel input, keyboard input and shortcuts.
- Restores and focuses the main window when the modal center closes.
- Gives unavailable export formats a dedicated muted, struck-through style in both themes while keeping the existing bilingual explanation below the choices.
- Keeps all R1/R2 export behavior, geometry and theme fixes unchanged; generation engine and protected assets remain untouched.
- Windows validation completed: strict modality, parent restoration, unavailable-state styling, explanations, bottom geometry and dark-theme hover behavior accepted.

## v1.8 DEV_5_R2 — 2026-08-23
- Disables the Current View PNG option when Global is selected because it would be pixel-identical to the dedicated Global PNG; Global PNG becomes the default preview export in that case.
- Adds a bilingual explanation beside the disabled option.
- Gives both export windows a small theme-independent bottom safety margin and lets their content frame fill the complete client area.
- Colors the native Toplevel surface with the active theme to prevent any exposed system-color strip.
- Explicitly themes normal, disabled, hovered and pressed Checkbutton states, preventing light system-color flashes in the dark theme.
- Keeps every R1 export rule and output unchanged; generation engine and protected assets remain untouched.

## v1.8 DEV_5_R1 — 2026-08-23
- Replaces the direct all-at-once map export with a bilingual Map Export Center using one folder and one Windows-safe shared basename.
- Offers independent EDM, MAP, unchanged source SAV, Global PNG and current-view PNG selections with an exact live filename summary.
- Enables EDM/MAP only for the validated 768 scaffold and SAV only when the current output retains a real imported SAV source; no SAV writer is introduced.
- Distinguishes a marker-free Global PNG in the active projection from the current rendered View PNG with its selected overlay and start layer.
- Detects every existing destination before writing and asks for one grouped overwrite confirmation.
- Replaces the three Chart export buttons with one bilingual multi-format Export Center for JSON, CSV and the currently displayed PNG chart.
- Persists imported SAV source identity in map metadata so an SAV kept in A/B still exports the correct unchanged source after later navigation.
- Adds pure export planning/sanitization helpers and an integration check that writes real EDM/MAP/PNG outputs.
- Generation engine, protected profiles and native library unchanged; candidate awaits Windows validation.

## v1.8 DEV_4 PERF+ R1 — 2026-08-23
- Builds a separate, reversible performance candidate from the Windows-validated DEV_4_R6 checkpoint.
- Splits deterministic map rendering into a reusable marker-free square raster followed by lightweight projection and start-marker composition.
- Reuses the same Global square raster when switching between Global and Starts; Starts opacity now invalidates only its sprite composite.
- Keeps at most the current main-view square layer and its projection composites, plus one square and one parallelogram base per completed Batch result.
- Stops invalidating deterministic map pixels for language, theme and projection changes; the visible result still refreshes immediately.
- Debounces rapid opacity and wheel-zoom preference writes by 200 ms and flushes the latest values on application close.
- Preserves exact rendering: split and direct render paths are pixel-identical for Global, Starts and Territories in Square and Parallelogram.
- Reference 768 benchmark: cached projection about 7.6× faster and cached Starts-opacity composition about 24× faster than full rerendering on this environment.
- No threads, engine changes, rendering approximation or interaction changes.
- Windows validation completed: no regression or performance loss observed, with a possible responsiveness improvement; PERF+ R1 is accepted and retained.

## v1.8 DEV_4_R6 — 2026-08-23
- Makes pinned Batch previews draggable directly from the rendered map while keeping temporary hover previews non-interactive.
- Removes click-to-close from the large preview itself; clicking the same source mini-map again remains the primary close action, with Escape as fallback.
- Replaces an already pinned preview with another mini-map at the exact same top-left position instead of re-anchoring it.
- Preserves the current tooltip position during live marker/projection refreshes and clamps all manual movement inside the visible screen.
- Double-buffers projection changes and pinned row replacements: the complete new transparent surface is shown above the old one before the old surface is destroyed.
- Keeps same-projection marker changes on the lighter in-place image swap path.
- Keeps the validated R5 marker-layer cache and atomic image replacement unchanged.
- Generation engine, protected profiles and native library unchanged.
- Windows validation completed: dragging, closing, same-position replacement, screen clamping and projection double-buffering accepted by the user.

## v1.8 DEV_4_R5 — 2026-08-23
- Adds a persistent `Hidden / Small / Normal` display setting for start markers in Batch thumbnails and their enlarged previews.
- Defaults to Small; Normal preserves the R4 compact-marker scale and Hidden removes only preview markers.
- Keeps one marker-free base raster per completed Batch result/projection and composes only the lightweight start layer when the setting changes.
- Refreshes every completed Batch thumbnail immediately and swaps the image of an already visible hover/click preview without destroying its tooltip.
- Confirms pixel-for-pixel equivalence between direct and layered marker rendering in Square and Parallelogram.
- Keeps the validated Starts view, its central marker, 210-marker boundary, opacity behavior and Territories rendering unchanged.
- Layer composition benchmark on the 768 reference: about 0.08–0.09 ms Square and 0.57–0.64 ms Parallelogram, excluding Tk display resizing; generation engine, protected profiles and native library unchanged.
- Windows validation completed: all three marker modes, immediate thumbnails and non-blinking pinned preview accepted by the user.

## v1.8 DEV_4_R4 — 2026-08-23
- Adds a dedicated localized Starts view and removes all start labels/initial-territory overlays from the Global view.
- Keeps the exact native 3500-cell initial-territory mask and 210-cell HEX6 boundary in the Starts view only.
- Extracts J1–J20 start sprites deterministically from the user-provided editor reference, removes only its flat grass background and preserves nearest-neighbour pixel rendering.
- Refines the exact 210-marker Starts outline to the smallest non-overlapping raster sizes: 1×1 in Square and 2×2 in Parallelogram; R3 remains the visual fallback.
- Anchors central, boundary and compact Batch markers on their geometric center instead of their lower edge.
- Enables the opacity slider in Starts and applies it only to its central/boundary sprite layer, from fully visible at 100% to absent at 0%; the terrain remains unchanged.
- Uses compact center sprites in Batch mini-maps and their enlarged previews without adding the initial-territory boundary there.
- Makes Territories claims use the centralized validated J1–J20 palette with strict claim IDs 0..19; unknown values no longer wrap to another player color.
- Moves Territories immediately after Starts in the localized View list.
- Keeps SAV Territories tied to real runtime claims, while EDM/MAP and claim-less generated states reconstruct display-only initial territories from the exact confirmed 3500-cell native mask around each real start.
- Resolves synthetic initial-territory overlaps by nearest HEX6 distance, then lower player slot on ties; source map data remains untouched.
- Records the later label-design pass and the broader composable Views / chart-driven View Control interaction as separate UX work.
- Records a later Batch setting study for smaller, adjustable or disabled compact start markers.
- Postpones any manual modernization of the marker sprites to the future hand-made Pixel Art redesign.
- Windows validation completed: non-overlapping Starts borders, View ordering, opacity and EDM/MAP/SAV Territories behavior accepted by the user.
- Generation engine, protected profiles and native library unchanged.

## v1.8 DEV_3_R7 — 2026-08-22
- Removes the redundant Batch map-count Apply button.
- Applies valid 1–4 map counts immediately from spin arrows or keyboard input; focus/Enter clamps invalid committed values back into range.
- Adds an 8-pixel gap between each progress-feedback bar and its mini-map region.
- Narrows the mini-map container from 224×122 to 182×122 and the render constraint from 222×120 to 180×120, matching the validated parallelogram aspect without reducing the displayed parallelogram.
- Square projection remains naturally centered and less width-constrained.
- Windows validation completed: DEV_3 Batch Generation and all R1–R7 polish accepted by the user, then promoted to `dev`.
- Archives a user-provided four-seed Batch screenshot as evidence for the v1.10 seed/RNG and morphological-diversity audit; no root-cause analysis or generator change is performed here.
- Generation engine, protected profiles and native library unchanged.

## v1.8 DEV_3_R6 — 2026-08-22
- Enlarges the real Batch mini-map from 202×108 to 222×120 and its frameless container from 204×110 to 224×122.
- Preserves the validated one-pixel internal gap between map and container.
- Reduces the Batch row frame padding to one pixel around the mini-map container, letting the preview use the space up to the outer row border.
- Keeps independent left padding on parameter controls and result actions so only the preview region reaches the edge.
- Generation engine, protected profiles and native library unchanged.

## v1.8 DEV_3_R5 — 2026-08-22
- Tightens Batch mini-map containers from 210×116 to 204×110 while preserving the 202×108 rendered map maximum.
- Reduces header, row, frame and footer spacing so the four result blocks remain compact without shrinking their readable controls.
- Measures the completed Batch window's requested width and height before final placement instead of relying only on the historical 1120×650 default.
- Opens at the full requested content size whenever the current screen permits, centers relative to the main application and clamps the window inside visible screen bounds.
- Generation engine, protected profiles and native library unchanged.

## v1.8 DEV_3_R4 — 2026-08-22
- Enlarges each Batch mini-map area from 152×88 to 210×116 pixels and its rendered map from 144×80 to 202×108.
- Removes the relief/highlight frame around mini-maps; transparent projected corners now reveal the current panel color directly.
- Makes existing Batch mini-maps react immediately to Square/Parallelogram projection changes in the main Settings tab.
- Rebuilds an already visible hover/click preview immediately when projection changes.
- Replaces cursor-relative preview placement with deterministic mini-map anchoring: preferred adjacent side with screen-aware fallback and vertical clamping.
- Records a future deterministic start-marker pass using validated native game sprites; no sprite is guessed or bundled in this candidate.
- Generation engine, protected profiles and native library unchanged.

## v1.8 DEV_3_R3 — 2026-08-22
- Fixes Batch thumbnails that collapsed to 12×4 pixels when Tk switched Label dimensions from text units to image pixels; each result now has a fixed 152×88 preview area with a map up to 144×80.
- Adds a dedicated common-seed dice button between the shared seed field and “Apply to all”; global and per-row dice actions remain unchanged.
- Replaces the decorated large-preview window with a borderless map-only tooltip.
- Click toggles a pinned tooltip; deliberate 700 ms hover shows a temporary tooltip.
- Parallelogram preview alpha is preserved through a Windows transparent-color surface so only the projected map remains visible around its transparent corners.
- Generation engine, protected profiles and native library unchanged.

## v1.8 DEV_3_R2 — 2026-08-22
- Polishes the Windows-validated Batch v1 workflow without changing the protected generation engine.
- Every row now opens with the same current/default seed; global and per-row dice actions are both preserved, with an additional common-seed “Apply to all” action.
- Adds deterministic mini previews rendered from each real generated map; click opens the large preview immediately and a 700 ms deliberate hover opens it without reacting to quick passes.
- Reorders each result line to Show / Assign A / Assign B / colored progress-feedback bar.
- Adds semantic Batch bar colors for running/success, cache, error and cancellation states.
- Shows A/B occupancy LEDs on result actions and centrally prevents the same output from occupying both slots; reassignment moves the map and reports it explicitly.
- The open Batch window is retranslated live when the main language changes, while keeping the entered configuration.
- Adds a future focused deterministic/manual iconography pass to the roadmap.

## v1.8 DEV_3_R1 — 2026-08-22
- Replaces the reserved Batch button with a dedicated bilingual Batch Generation window.
- Configures 1 to 4 maps independently: mode, archetype, modifiers placeholder, size, player count and seed.
- Runs the existing protected v1.5 pipeline sequentially and reuses matching session-cache results.
- Displays per-map waiting/running/success/error/cancelled states and progress without interrupting the active engine call.
- Adds every successful result to session history; after completion, each result can be displayed or assigned directly to comparison slot A or B.
- Pending maps can be cancelled after the current synchronous generation finishes; successful and failed maps remain available in the window.
- Adds `.pytest_cache/` to Git exclusions; generation engine, protected profiles and native library unchanged.

## v1.8 DEV_2_R7 — 2026-08-22
- Resets the inherited elastic header column left behind by the pre-R6 layout, allowing Language/Help/Theme to reach the actual right edge.
- Raises the wide-to-compact breakpoint from 1600 to 1750 px after GIF review showed the theme button clipping immediately before reflow.
- A/B identity buttons now use natural translated text width whenever Session has room and compact only near the real minimum.
- Active individual A/B delete actions use a deterministic red cross icon; empty slots keep a disabled muted cross.
- R6 three-region structure and minimum layout preserved; generation engine v1.5 unchanged.
- Windows resize validation completed from the user-provided R7 GIF, both with empty and populated A/B slots: wide/compact transition, right anchoring, adaptive A/B widths, active red crosses and minimum layout validated.

## v1.8 DEV_2_R6 — 2026-08-22
- Replaces the widget-by-widget header grid with three independent functional regions: Generation, Session/Comparison and global controls.
- Wide mode keeps Session/Comparison genuinely centered between Generation and Language/Help/Theme.
- Compact mode moves whole regions only; global controls no longer mix with generation parameters.
- Generation selectors and action rows use independent local layouts, so button spacing no longer depends on unrelated columns above.
- Import/Export/PNG Preview buttons use their natural translated text width and are no longer clipped.
- Viewer Zoom minimum behavior intentionally unchanged; generation engine v1.5 and protected assets unchanged.

## v1.8 DEV_2_R5_R5 — 2026-08-22
- Header/layout aligned to the Paint 3 reference; stable shared structure across widths.
- Reserved `Générer lot…` / `Generate batch…` action slot for v1.8 Batch.
- Session/Comparison compact A/B layout; compact mode fits the 900 px minimum runtime width.

## v1.8 DEV_2_R4 — 2026-08-22

- Reserved a future multi-select **Modifiers** control after Archetype; current value is None only.
- Wired modifiers into generation cache/history/status semantics without touching generator v1.5.
- Reduced Session history field width and reflowed Load/Clear cache actions on constrained widths.
- Stacked Help/Theme below Language in compact mode.
- Progress overlay unchanged and validated.

## v1.8 DEV_2_R3 — 2026-08-22

- Reorganizes the application header by function instead of historical grid position.
- On normal 1080p-width windows, Generation stays left, Session/Comparison uses the center, and Language/Help/Theme stay right.
- `Copier seed` / `Copy seed` stays next to the Seed controls.
- Inspector remains visible in the upper application area rather than being hidden under the map viewer.
- Feedback/status remains a prominent thin messenger strip immediately above the main map/data area.
- Compact mode is now reserved for genuinely narrow windows instead of being forced solely by 1080p screen height.
- Viewer toolbar/progress/feedback behavior from R2 is preserved.

## v1.8 DEV_2_R2 — 2026-08-22

- 1080p explicit compact target.
- Viewer-specific toolbar for View / Heatmap filter / Recenter / Zoom, with its own reflow.
- Removed the obsolete header Progressbar from layout to prevent the persistent pale strip after resize.
- Expanded Status/Feedback v1 for A/B toggle, empty cache, theme button, recenter, random seed, graph/stat exports, opacity lock and player-count changes.
- No generation-engine changes.

## v1.8 DEV_2
- Responsive header/layout v1 for 1080p and smaller windows.
- Formal Status/Feedback bar v1 with FR/EN user-facing messages.
- Fast generator stages remain in progress UI instead of replacing readable status text.

# v1.8 DEV_1 — 2026-08-21

- Start of the v1.8 Workflow / Accessibility / Production line.
- Full FR/EN window-title localization.
- A/B comparison reset controls (A, B, A+B) and removal of redundant summary text.
- Post-v1.7 recovery/archaeology references integrated.
- Release-note archive cleanup for v1.5/v1.6.
- No generator-engine changes.

## v1.7 STABLE — 2026-08-21
- Promoted RC_1 after user validation on Windows.
- User smoke validation: GUI operational, exports operational, exported EDM reloads correctly, and in-game View Map works without regression.
- No feature changes from RC_1; release promotion and documentation/archive hygiene only.
- Archived v1.7 DEV/RC notes under `references/release_notes/v1_7_history/`.

## v1.7 RC_1 — 2026-08-21
- Feature freeze after user validation of DEV_11_R2.
- Global release review completed; no functional blocker found.
- Fixed stale GUI window title (`DEV_9` → `v1.7 RC_1`).
- Refreshed README, release validation and current snapshot for the real v1.7 RC phase.
- No generation-engine change.

## v1.7 DEV_11 — 2026-08-21
- Final planned feature DEV before v1.7 RC.
- Corrected Terrain ID24 classification: Grass now includes and visually segments Green Grass ID16 + Dry Grass ID24.
- Added contextual terrain/object/resource IDs to graph tooltips; global mining tooltips identify both mineral ID and open-rock/Snow-family terrain IDs.
- Confirmed Statistics as a structured FR/EN user-facing surface; Stats schema v7.
- Updated forward TODOs without adding Graph↔Map coupling or extra proximity radii.
- Generation engine v1.5 unchanged.

## v1.7 DEV_10 — 2026-08-21

- Stats/debug: exhaustive Terrain/Object ID inventories.
- Stats schema v6 with normalized `/1000` densities using relevant support denominators.
- Generic interactive chart tooltips, including A/B.
- A/B slot buttons expose a visible set-state with green LED and short map identity.
- Documentation/TODO cleanup before RC preparation.

## v1.7 DEV_9 — 2026-08-21
- Mini-polish DEV_8 review: external chart values always use the left annotation lane.
- Nearby mining excludes Snow-family-covered ore; Stats schema v5.
- Nearest-opponent cue reordered to `→ [color] Pn`.
- Top-3 component labels replaced by compact `# + medal` badges.
- Generation engine v1.5 unchanged.

## v1.7 DEV_5 — 2026-08-20
- Stats chart redesign: vertical normal charts, semantic colors and segmented bars.
- Water split Ocean/Lakes; Mountain split non-snow/Snow; mining stock split outside/under Snow family.
- Building Stone states renamed by remaining stock; Forestry Resources category; Agriculture colors aligned with map view.
- Compact same-row A/B comparison.
- Land-height distribution used for height chart; global min removed from chart.
- Read-only selectable report panes and progress feedback for uncached Stats during history/comparison.
- Stats schema v3; 49 tests PASS.
- Cache LRU dédié aux statistiques dérivées pour accélérer historique et bascule A/B.
- Correction du comptage des arbres adultes : IDs 68–77 et 80–81 pris en compte ; 73–77/80–81 libellés comme arbres adultes sans inventer d’espèce.
- ID84 conservé comme « Pousse d’arbre » / « Tree sapling ».
- Graphes explicitement horizontaux (catégories Y, valeurs X) avec grille de lecture.
- Police système Unicode pour accents français (Segoe UI/Arial/DejaVu selon plateforme).
- Familles terrain ordonnées : Herbe, Montagne, Désert, Marais, Boue, Rivage, Rivière, Eau.
- Ajout de la famille Boue (23/144/145), visible même à 0 dans le graphe.
- Transitions agrégées dans leurs familles analytiques (Désert, Marais, Montagne).
- Palette graphique centralisée pour permettre une refonte couleur ultérieure sans toucher aux calculs.
- 42 tests automatisés PASS ; hashes du moteur v1.5 inchangés.

## v1.7 DEV_1 — 2026-08-20

- Première passe GIGA Stats sans modification du moteur de génération v1.5.
- Nouveau modèle d’analyse structuré : terrain, objets, minerais, poissons, végétation, Building Stones, agriculture, relief, hydrologie et starts.
- `Object ID 84` exposé comme **Pousse d’arbre / Tree sapling**, jamais comme identifiant technique utilisateur.
- Stock minier réel (quantité basse du byte ressource), distributions et occupation du support montagne.
- Building Stones 115..127 : anchors, états, stock exploitable exact et ID127 à stock nul.
- Premiers graphes intégrés : terrains, stock minier, états de pierres, végétation, hauteurs, agriculture et distances de starts.
- Exports Stats JSON, CSV et graphe PNG.
- 38 tests automatisés PASS ; hashes moteur/profils/librairie v1.5 inchangés.

## v1.6 STABLE — 2026-08-20

- RC_9 validée comme checkpoint final v1.6.
- UI/outillage post-v1.5 consolidé : Heatmap, vues Chemins/Cultures, FR/EN, inspecteur, cache/historique/A-B, raccourcis, thèmes, palettes, import SAV runtime et territoire initial exact.
- Overlay de chargement centré dans la zone carte validé en thèmes clair et sombre.
- Nettoyage des checklists, notes et manifests temporaires de RC avant packaging STABLE.
- Moteur de génération v1.5 et profils Legacy/Upgraded conservés inchangés.
- Prochaine étape : grosse passe Statistiques.

## v1.6 RC_9 — 2026-08-20

- Ajustement ultra ciblé de l’overlay de progression : en thème clair, suppression du halo/contour noir autour du texte dans la barre.
- Couleur du texte inchangée ; rendu thème sombre inchangé.
- Moteur v1.5, profils et données natives inchangés.

## v1.6 RC_8 — 2026-08-20

- remplace la popup de progression par un overlay responsive centré dans la vue carte ;
- conserve une seule barre de progression ;
- affiche le détail technique directement dans la barre ;
- adapte automatiquement la largeur et le centrage au viewport carte ;
- aucune modification du moteur de génération v1.5.

## v1.6 RC_7 — popup robuste / molette / hover menus raster

- Popup de chargement : abandon du placement absolu interne ; le contenu remplit maintenant réellement le `Toplevel` fixe 420×108, avec barre 384 px et marges symétriques de 18 px.
- Le changement de texte de progression ne modifie plus la géométrie du dialogue ni de la barre.
- Molette restaurée sur les sélecteurs raster Vue, Filtre carte thermique et Langue.
- Hover/pressed des sélecteurs raster explicitement thémé : sombre lisible en thème sombre, clair lisible en thème clair.
- Nommage de release normalisé : `DEV`, `RC`, `STABLE`; dossier de cette build `mapgen_v1_6_RC_7`.
- Moteur de génération v1.5 inchangé.

## v1.6 RC_6 — popup fixe / filtre thermique / drapeaux

- Fenêtre de chargement à géométrie fixe 420×108 : les changements de libellé ne redimensionnent plus la popup et la barre reste centrée avec marges symétriques.
- `Ressource carte thermique` renommé **Filtre carte thermique** / **Heatmap filter**, pour ne pas limiter le sélecteur aux seules ressources à terme.
- Sélecteur de langue remplacé par le même système raster coloré que Vue/Carte thermique, avec drapeaux France et Royaume-Uni dessinés par Pillow (aucun emoji dépendant du rendu Windows).
- Icônes Vue/Carte thermique, cadenas, palettes joueurs/minerais, traductions et thème clair conservés tels que validés en R5/R4.
- Moteur de génération v1.5 inchangé.

## v1.6 RC_5 — sélecteurs raster / verrouillage / finition popup

- Remplacement des emoji de couleur des listes Vue et Carte thermique par de vraies icônes raster dessinées par Pillow : rendu coloré indépendant du support emoji Windows/Tk.
- Vue : pictogrammes distincts (global, élévation, ressources, territoires, chemins, cultures, carte thermique) au lieu de simples pastilles.
- Carte thermique : pastilles raster par ressource, avec les couleurs métier centralisées.
- Verrou Carte thermique : icône raster rouge fermée / verte ouverte, sans disque Unicode gris.
- Listes Mode/Archétype élargies pour limiter les débordements des traductions.
- Fenêtre de chargement : marge horizontale symétrique autour de la barre Canvas.
- Palette joueurs, palette ressources minières, traductions, thème clair et moteur v1.5 conservés tels que validés en R4.
- Moteur de génération v1.5 inchangé.

## v1.6 RC_4 — corrections visuelles/localisation

- Palette joueurs : P9 quasi blanc/ivoire ; halo noir autour des contours initiaux colorés.
- Vue Ressources recalée sur la capture éditeur : charbon noir, fer orange, or jaune, gemmes rouge, soufre beige/ocre mieux séparé.
- Icônes colorées renforcées dans Vue et Carte thermique.
- Cadenas jaune fermé / vert ouvert pour le sélecteur de Carte thermique.
- Traductions FR/EN renforcées, y compris modes, archétypes, Élévation et Carte thermique.
- Correction robuste des listes déroulantes en thème clair.
- Fenêtre de chargement : barre Canvas unique pour supprimer le glitch de fragment ttk.
- TODO enrichi pour la future refonte UI, Outils Map et loupe flottante d’inspection.
- Moteur de génération v1.5 inchangé.

## v1.6 RC_1 — UI/outillage post-v1.5

- Moteur de génération v1.5 stable conservé sans changement de règle.
- Regroupement des ajouts post-v1.5 : Heatmap, Chemins/Terrain28, Cultures, FR/EN, inspecteur, cache LRU, historique, A/B léger, raccourcis configurables et aide F1.
- Palette joueurs P1..P20 remplacée par une candidate plus fidèle au jeu, centralisée pour validation/calibration.
- SAV v11 : extraction des coordonnées de départ d'origine depuis le bloc joueur type 6.
- Territoire initial : remplacement de l'ellipse approximative par le masque natif exact 3500 cellules / 71×71 / bord HEX6 210 cellules.
- Terrain22/28 runtime préservé à l'import SAV.
- Export nommé `MapGenV1_6`; SAV toujours copié inchangé uniquement.
- Tests modernisés sur le moteur final v1.5 et nouveaux tests SAV/territoire/cache/préférences/preview.

## v1.4 candidate — dark mode / visualization comfort
- Thème sombre/clair, préférences persistantes, overlays, drag/zoom et progression étendue.
- Projection parallélogramme à décalage de 0,5 cellule par ligne.
- P1..P20 bitmap nets, couleur joueur, non déformés.
- Contour territoire initial SAV : 3500 cellules, étendue ±35.
- Combobox corrigées en sombre et sliders click-to-position.
- Bug connu : fournitures `Défaut` à investiguer.


## v1.3.2 — editor-safe starts / snow blocking / swamp transitions
- Starts : ajout d'une marge de sécurité éditeur autour des 33 cellules natives, sans nettoyage artificiel du terrain.
- Starts : distance conservatrice accrue vis-à-vis de l'eau et exclusion stricte des objets statiques dans le halo éditeur.
- Building Stones : le footprint complet doit désormais rester hors du halo protégé du start, pas seulement l'ancre.
- Neige : `Snow129` et `Snow128` deviennent non marchables via l'accessibility statique, sur le même principe que le correctif Water.
- Marais : reconstruction systématique `Grass16 -> 21 -> 81 -> 80` depuis le masque complet ; les mini-marais de départ utilisent désormais une famille cohérente.
- Validators : ajout de contrôles d'accessibilité Snow et de chaînes de transitions Desert/Swamp/Snow.
- TODO Markdown enrichi avec les prochaines améliorations UI/statistiques demandées.
- Suppression de `docs/user_todo_20260818.txt`, désormais entièrement absorbé dans `TODO_MAPGEN.md`.
- Développé avec l'assistance de ChatGPT.

## v1.3.1 — preview crash fix / README presentation
- Correction du crash `NameError: Image is not defined` lors de la génération/rafraîchissement de l'aperçu.
- Import explicite de `PIL.Image` utilisé par le redimensionnement/zoom.
- Ajout d'un test de non-régression dédié au rendu GUI.
- README entièrement remis à jour avec une présentation du projet, les modes, archétypes, architecture des starts et état réel de la v1.3.1.
- Aucun changement dans les règles de génération Legacy/Upgraded.

## v1.3 — tooling / UX
- Ajout barre de progression par étapes de pipeline.
- Bouton seed aléatoire.
- Import EDM/MAP/SAV (SAV en lecture seule).
- Vues Global / Heightmap / Ressources / Territoires.
- Zoom par slider et molette.
- Sélecteur de toutes les tailles natives + max joueurs dynamique.
- Génération reste volontairement limitée à 768 tant que les autres tailles ne sont pas calibrées.
- Onglet Statistiques basique.
- Scrollbars sur les onglets texte.
- Export SAV non inventé : copie inchangée seulement si la source importée est déjà un SAV.
- TODO actualisé avec la généralisation future de la morphologie Upgraded.
