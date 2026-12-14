# Configurations de génération — DEV11 R7

L’onglet **Configurations** s’applique à l’ensemble du paramétrage. Enregistrer
l’actuelle demande un nom et propose **Inclure le seed**, décoché par défaut.
Charger une configuration applique ses réglages, reste dans cet onglet et ne
génère aucune carte. Sans seed enregistré, le seed courant reste inchangé.
La carte déjà affichée reste disponible jusqu’à la prochaine génération.

Sont conservés : mode du générateur, profil et sections sémantiques complets,
packages de départ, archétype (sources, compositions/fusions, réglages et grilles
manuelles/importées), taille, nombre de joueurs, vingt sélections de civilisations
et équipes, nombre demandé d’équipes aléatoires, algorithme de départ et miroir.
Les choix aléatoires restent des choix : ils ne figent pas un tirage antérieur.
Les préférences d’interface (langue, thème, zoom, filtres, panneaux) sont exclues.
Une formule doit être appliquée dans son éditeur avant d’enregistrer le preset.

Après chargement/enregistrement, un changement de réglage affiche **modifié**
pour la configuration active lorsque l’onglet est visible. Modifier les réglages
ne remplace jamais un preset. **Remplacer** ouvre le dialogue d’enregistrement
avec le nom et l’option seed existants ; **Renommer** et **Supprimer** agissent
sur la collection sauvegardée. Aucun preset intégré imposé ni héritage.

## Collection et portabilité

L’application gère automatiquement un unique `configurations.json` dans
`%APPDATA%/Settlers3MapGen` sous Windows, à côté de `settings.json` ; sans APPDATA,
le dossier est placé sous le répertoire personnel. Aucune écriture dans les
ressources du programme. Les écritures passent par un temporaire dans le même
dossier puis un remplacement atomique. Un échec ne modifie pas la collection
précédente. Une collection locale illisible bloque ses mutations et affiche le
problème ; son contenu n’est pas remplacé silencieusement.

**Exporter la collection** produit un seul JSON contenant toutes les
configurations et leurs masques déjà embarqués en niveaux de gris. Le catalogue
PNG externe n’est pas une dépendance du preset. **Importer la collection** valide
tout le fichier, puis fusionne : chaque entrée est conservée, les noms en conflit
reçoivent `(2)`, `(3)`, etc., sans distinction majuscules/minuscules et sans
écrasement. Réimporter un même fichier ajoute donc de nouvelles copies.

## Contrat technique v1

Racine : `format = "settlers3-mapgen-configurations"`, `version = 1`,
`configurations = [...]`. Chaque entrée contient `id`, `name`, `configuration`.
Une configuration contient :

| Champ | Contenu |
|---|---|
| `mode`, `archetype` | Clés internes indépendantes de la langue |
| `size`, `players` | Taille native autorisée, joueurs dans sa limite |
| `mirror`, `starts` | Axe de miroir 0–3 et clé de placement |
| `nations` | 20 valeurs : 0–3 ou 255 (choix aléatoire) |
| `teams` | 20 valeurs : 0 (indépendant), −1 (aléatoire), 1–20 |
| `random_team_count` | Nombre demandé 2–20 |
| `custom` | Objet `CustomGenerationConfig.to_dict()` complet, schéma 2 |
| `seed` | Entier facultatif ; absence = conserver le seed courant |

Noms uniques dans chaque collection, 1–100 caractères ; identifiants stables
pour renommer/remplacer, renouvelés pour les entrées importées. Import/export
limités à 64 Mio par collection, versions inconnues refusées explicitement.
Implémentation : `application/configurations/`, sans changement du moteur.


## Portage Rust — 15 décembre 2026

L’onglet Rust reprend la collection, les actions et l’état actif/modifié.
Le chargement applique les paramètres effectifs de la génération standard,
y compris les vingt emplacements, sans toucher à la carte affichée.
Un seed libre conserve le seed courant. Les contrôles Custom et relief
actuellement affichés à titre d’essai ne paramètrent pas encore le moteur.

Stockage dans `rust-configurations.json` dans le dossier de préférences Rust.
Le fichier Python `configurations.json` reste indépendant et peut être
importé via le dialogue natif. Le nouveau format de collection est
`settlers3-mapgen-rust-configurations`, version 1 : mêmes champs généraux
que R4, avec archétypes Rust `classic`, `continental`, `large_islands`,
`team_islands` et `wavy_islands`. Une entrée portant `custom` contient le
snapshot R4 original, inchangé au niveau des données JSON, même si le
profil reste indisponible. La collection Rust peut inclure les deux types
d’entrées. La version Python ne lit pas ce nouveau format de collection.

Les préréglages R4 reconnus sont comparés à
`rust/viewer/data/r4_configurations.json` (généré par
`build_custom_config` R4 pour les modes Legacy/Upgraded et les quatre
archétypes portés, ainsi que les sections sémantiques matérialisées par
l’interface). Classique et Continental partagent la clé R4
`continental`, la composition distingue les deux. Toute modification
du contenu Custom ou toute combinaison non disponible est conservée
et signalée comme à porter. Pas d’application partielle ; les profils
complexes, masques, valeurs de seed hors u32 et options non portées
restent exportables. Le contrôle des profils R4 non portés est structurel ;
leur qualification sémantique complète interviendra lors du portage.
Les noms en conflit sont suffixés selon les règles de casse R4, avec
table des exceptions Unicode dérivée de `str.casefold()` de Python.

L’écriture de la collection passe par un fichier temporaire synchronisé
et un renommage. Une collection locale illisible bloque les mutations.
