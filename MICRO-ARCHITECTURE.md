# Micro-architecture cible — A.T.L.A.S.

Conception cible d’A.T.L.A.S., système autonome de conduite de camion pour Euro Truck Simulator 2 et American Truck Simulator, développé en Rust. Le document définit des frontières, contrats et jalons destinés à être vérifiés et affinés par des essais mesurés.

## 1. Périmètre et principes

- **DLL minimale.** `atlas-sdk-dll` collecte et publie les signaux du jeu. Aucun calcul lourd, aucune attente bloquante et aucune allocation non bornée ne sont admis dans les callbacks.
- **Publication à perte maîtrisée.** Le tampon circulaire ne bloque jamais le producteur. En cas de saturation, il écrase l’échantillon le plus ancien et incrémente un compteur de dépassements.
- **Temps explicite partout.** Toute donnée temporelle porte une séquence `seq: u64` et un temps monotone en nanosecondes. L’horloge murale n’est jamais utilisée pour la commande ni pour calculer `dt`.
- **Deux modèles d’exécution distincts.** Les tâches à cadence fixe (ingestion, perception, contrôle) sont séparées des tâches déclenchées par événement (changement de session, écart de route, mise à jour de carte).
- **Supervision par résultats observés.** Les watchdogs évaluent la fraîcheur, la validité et l’effet des commandes effectivement produites/appliquées, et non la simple présence de battements de cœur.
- **Dépendances minimales.** Le démarrage vise la bibliothèque standard Rust seule. Toute dépendance externe doit répondre à un besoin démontré par mesure, être bornée et être justifiée dans la décision technique correspondante.

## 2. Workspace cible

Le workspace se compose de neuf crates, aux responsabilités séparées :

| Crate | Type | Responsabilité cible |
|---|---|---|
| `atlas-common` | bibliothèque | Types compatibles C partagés, horloge monotone, protocole IPC et erreurs. |
| `atlas-sdk-dll` | `cdylib` | Collecte en jeu et publication des échantillons. |
| `atlas-core` | binaire | Orchestrateur EXT : ingestion, cadence et assemblage des blocs. |
| `atlas-vision` | bibliothèque | P2, capture et détection visuelles. |
| `atlas-world` | bibliothèque | P3, état du monde, fusion d’observations et carte. |
| `atlas-plan` | bibliothèque | P4, calcul de route et réévaluation événementielle. |
| `atlas-control` | bibliothèque | P5 et P6, commande, application et supervision de sûreté. |
| `atlas-recorder` | bibliothèque | Enregistrement non bloquant et relecture déterministe. |
| `atlas-viewer` | binaire | Outil de diagnostic avec vue 2D du dessus, direct ou rejoué, et moniteur temps réel simple ; un programme, deux modes. |

Arborescence indicative :

```text
atlas/
├── Cargo.toml
└── crates/
    ├── atlas-common/    ├── atlas-sdk-dll/ (cdylib)
    ├── atlas-core/      ├── atlas-vision/
    ├── atlas-world/     ├── atlas-plan/
    ├── atlas-control/   ├── atlas-recorder/
    └── atlas-viewer/ (bin)
```

Toute frontière d’échange de données entre processus ou blocs s’appuie exclusivement sur les contrats de `atlas-common` : aucun type privé d’un bloc ne traverse cette frontière. Le graphe logique du canal DLL/EXT et de l’inspection en lecture seule est :

```text
atlas-sdk-dll ───────→ atlas-common ←────── atlas-core ←────── atlas-viewer
                                                     (lecture seule)
```

`atlas-viewer` lit les flux exposés par l’EXT sans émettre de commandes ni modifier l’état. Les liens d’implémentation internes entre crates restent distincts des contrats de données partagés.

## 3. Contrats de données (`atlas-common`)

Les structures échangées ont une représentation stable `#[repr(C)]`, des capacités fixes et une version de protocole explicite. Aucun `String`, `Vec` ou pointeur vers mémoire privée ne traverse une frontière de processus. Les champs facultatifs utilisent des valeurs définies et des bits de validité plutôt que des dispositions mémoire dynamiques. Les erreurs de protocole, les identifiants de session et les unités sont définis dans `atlas-common`.

```rust
#[repr(C)]
pub struct TelemetrySample {
    pub seq: u64,
    pub monotonic_ns: u64,
    pub session: SessionState,
    pub valid: ValidityMask,
    pub truck: TruckTelemetry,
}
```

`ValidityMask` décrit explicitement les groupes de champs fiables ; un zéro numérique n’est pas confondu avec une donnée absente. `seq` permet de détecter les pertes, les doublons et les discontinuités. `monotonic_ns` permet de fusionner les observations dans leur ordre temporel et empêche un `dt` négatif dans le contrôleur, y compris après un changement d’horloge murale.

Les structures de trame comprennent au minimum un identifiant magique, une version, une longueur connue et les marqueurs de séquence nécessaires à la validation du lecteur. Les changements de schéma font l’objet d’une nouvelle version compatible ou d’un rejet explicite, jamais d’une interprétation implicite.

## 4. DLL — T1 collecte et T2 publication (`atlas-sdk-dll`)

Organisation interne prévue :

```text
atlas-sdk-dll/src/
├── abi/          traduction des en-têtes SCS, repr(C), unions et placements
├── plugin.rs     initialisation et arrêt
├── channels.rs   enregistrement des canaux et callbacks courts
├── sample.rs     SampleBuilder et cohérence par trame
├── ipc_writer.rs écriture dans le tampon partagé
└── diagnostics.rs compteurs uniquement, sans E/S bloquante
```

Les en-têtes SCS SDK 1.17 documentent une séquence stricte par trame : `FRAME_START`, puis éventuellement les événements `CONFIGURATION`, `PAUSED` ou `STARTED`, ensuite les événements `GAMEPLAY` éventuels, les callbacks de canal, puis `FRAME_END`. Les callbacks de canal s’exécutent donc séquentiellement dans la distribution de trame du jeu. En conséquence, les callbacks de canal sont conçus sans verrou : écritures simples dans `SampleBuilder`, sans état partagé concurrent entre ces callbacks.

`scs_telemetry_init` et `scs_telemetry_shutdown` sont appelés par le moteur hors de cette séquence de trame ; ils ne font que l’enregistrement et le désenregistrement nécessaires, sans lecture ou mutation concurrente du builder. L’initialisation prépare les structures à capacité fixe avant l’arrivée des événements.

Chaque callback suit le chemin court : **valider le pointeur → copier la valeur brute dans le champ correspondant du builder (écriture de taille atomique) → retour**. À `SCS_TELEMETRY_EVENT_frame_end`, `SampleBuilder` agrège les canaux en un unique `TelemetrySample` cohérent pour la trame, attribue `seq` et `monotonic_ns`, puis demande sa publication via `ipc_writer`. Les compteurs de diagnostic sont atomiques ou mis à jour selon les garanties d’ordonnancement ; aucun journal disque n’est écrit depuis un callback.

## 5. Tampon circulaire DLL → EXT

Le transport interprocessus est un tampon circulaire SPSC (un producteur DLL, un consommateur EXT), de capacité puissance de deux et d’emplacements de taille fixe. L’index physique est calculé par masquage de `seq` : `index = seq & (capacity - 1)`.

Le producteur écrit entièrement l’emplacement puis publie son état/séquence avec un ordre mémoire `Release`. Le consommateur observe la publication avec `Acquire`, vérifie la séquence attendue et copie l’échantillon avant de réutiliser l’emplacement. Si le producteur rejoint le plus ancien élément non consommé, il écrase celui-ci sans attendre et incrémente `overrun_count`. Le consommateur compare les `seq` successives : tout écart est un trou mesurable et déclenche le traitement de perte prévu, non une lecture de données supposées présentes.

L’implémentation doit préserver l’absence de course lors de l’avancement de la frontière de lecture sous écrasement : champs de contrôle atomiques, protocole d’emplacement explicite et essais de concurrence dédiés. Aucune opération du producteur ne dépend d’une disponibilité de place ni d’une réponse du consommateur.

## 6. Responsabilités par bloc

### P1 — Ingestion (`atlas-core`)

À 60 Hz, lit le tampon, valide magique, version, taille, `seq`, temps et bits de validité, compte les pertes, normalise l’échantillon puis distribue les données aux consommateurs. Les files aval sont bornées et ne peuvent suspendre la lecture du ring.

### P2 — Vision (`atlas-vision`)

À 10–20 Hz selon le budget disponible, capture les images et produit des détections horodatées (voies, panneaux, feux, éléments de scène). Cette tâche d’enrichissement ne bloque jamais P3 ni P5 ; une surcharge entraîne l’abandon d’images et un compteur, pas une attente.

### P3 — Monde interne (`atlas-world`)

Un acteur `WorldModel` possède seul l’état mutable. Il reçoit des messages bornés `apply_telemetry(sample)` et `apply_vision(obs)`, fusionne les observations par temps monotone et provenance, puis expose des `WorldSnapshot` immuables aux lecteurs. La mise à jour de l’état et de la carte suit l’ordre de cet acteur.

### P4 — Plan (`atlas-plan`)

Calcul événementiel : planification au démarrage d’une destination, recalcul lors d’une déviation validée ou d’une modification pertinente du graphe routier. Le plan est versionné et transmis comme suggestion explicite au contrôle ; il n’effectue pas de traitement périodique inutile.

### P5 — Contrôle (`atlas-control`)

À 10–20 Hz, lit un `WorldSnapshot` et le plan courant, puis émet un `ControlCommand` daté et valide. Le calcul borne `dt` inférieur et supérieur, rejette les entrées périmées et limite la variation de commande. Le choix de l’algorithme reste à valider par essais.

### P6 — Actionnement et watchdog (`atlas-control`)

Applique les commandes par le mécanisme d’injection retenu et observe leur validité et leur fraîcheur effectives. Après 200 ms sans commande valide, maintient brièvement la direction (hold steering), puis engage un arrêt sûr selon la stratégie configurée. Le watchdog surveille des commandes réellement valides/appliquées, jamais des battements de cœur isolés.

| Tâche | Cadence | Autorisé | Interdit |
|---|---:|---|---|
| P1 ingestion | 60 Hz | Valider, compter, distribuer sans attente | Bloquer sur une file aval ou perdre silencieusement une séquence |
| P2 vision | 10–20 Hz | Capturer, détecter, abandonner une image sur surcharge | Bloquer P3/P5 ou retarder la commande |
| P3 monde | Événementielle | Fusionner, mettre à jour la carte, publier un instantané immuable | Exposer l’état mutable ou traiter deux écrivains concurrents |
| P4 plan | Événementielle | Recalculer au départ et sur déviation | Exécuter un recalcul fixe sans événement utile |
| P5 contrôle | 10–20 Hz | Lire un instantané, borner `dt`, produire une commande | Utiliser l’heure murale, accepter une donnée périmée |
| P6 actionnement | À chaque commande, supervision continue | Appliquer, vérifier, déclencher l’arrêt sûr | Considérer un heartbeat comme une preuve d’actionnement |

## 7. Carte interne et mise à jour incrémentale (`atlas-world::map`)

La carte interne n’est pas une entrée fixe : elle se construit et s’affine progressivement à partir des données collectées. `atlas-world::map` maintient un `MapStore` persistant dont le graphe contient :

- des nœuds correspondant aux intersections, ronds-points et waypoints ;
- des arêtes correspondant aux segments routiers, avec les informations de voie ;
- les limites de vitesse et les positions connues des feux de circulation, rattachées aux nœuds ou segments concernés.

Une source `Observation` assemble la pose et l’odométrie télémétriques avec les détections visuelles des voies, panneaux et feux. Dans la boucle de P3, l’observation est rapprochée des nœuds et arêtes existants à l’aide d’une tolérance de corridor. Si aucun élément ne correspond, le système insère de nouveaux nœuds/arêtes : c’est une cartographie incrémentale de type SLAM simplifié. Si une correspondance est trouvée, positions et statistiques sont affinées, notamment la confiance et le nombre d’observations. La provenance et le temps monotone restent attachés aux observations pour limiter les fusions incohérentes.

Le `MapStore` est versionné, sérialisable et chargeable au démarrage. Il constitue directement le graphe routier consommé par P4 : `RoutePlanner::plan(origin, destination, map)` planifie sur ce même `MapStore`, sans copie conceptuelle d’une carte concurrente.

**Décisions de conception à valider par mesure :** la tolérance de correspondance (et son adaptation aux incertitudes de pose) ainsi que le format de graphe persistant. Leur choix dépendra des taux de faux rapprochements, de la stabilité des mises à jour et des coûts de mémoire/chargement observés.

## 8. Transversal : recorder et viewer

`atlas-recorder` enregistre de façon append-only et non bloquante les flux de P1 à P6 : échantillons, observations, instantanés, plans, commandes, événements d’application, erreurs et compteurs utiles. Chaque trame est versionnée et datée en temps monotone. Les files d’enregistrement sont bornées ; en cas de surcharge, la politique de perte est explicite et comptée. Le format permet une relecture déterministe pour S2, avec les entrées et versions de composants nécessaires à la répétition.

`atlas-viewer` est strictement en lecture seule et propose deux modes au sein d’un même programme :

1. un moniteur temps réel simple présentant les indicateurs d’état et une vue 2D du dessus ;
2. une relecture chronologique permettant le déplacement avant/arrière dans la timeline (scrubbing), avec affichage synchronisé des données enregistrées.

Le viewer ne modifie ni la carte ni les commandes ; ses retards ne se propagent pas à l’EXT.

## 9. Threads, files et erreurs

P3 adopte le modèle acteur : un seul thread propriétaire de `WorldModel`, des files de messages bornées et aucun état mutable partagé. Toute communication entre tâches passe par des messages ou instantanés immuables. Les autres files du système sont également bornées. Sur dépassement, la politique locale supprime ou remplace un élément selon la sémantique du flux, incrémente un compteur et ne bloque jamais le producteur. Pour les commandes de sûreté, une perte déclenche une invalidation explicite et le watchdog ; elle ne se transforme pas en maintien silencieux d’une commande périmée.

| Classe d’erreur | Réponse attendue |
|---|---|
| Récupérable | Rejeter l’élément fautif, incrémenter un compteur et poursuivre si le flux reste fiable. |
| Dégradée | Marquer les données ou fonctions indisponibles, réduire les capacités et appliquer une stratégie sûre. |
| Fatale | Invalider la session ou le protocole ; notifier le watchdog et déclencher l’arrêt sûr. |

Chaque erreur porte une catégorie, un composant, un temps monotone et, si pertinent, le `seq` associé. Les journaux et diagnostics sont transférés hors des callbacks et chemins critiques.

## 10. Budgets initiaux et criticité

Ces budgets sont des objectifs initiaux de conception, à confirmer sur les configurations de jeu prises en charge. La latence maximale désigne le budget de traitement par activation, hors attente volontaire ; elle ne permet pas de bloquer une autre tâche.

| Tâche | Fréquence cible | Latence maximale | Criticité |
|---|---:|---:|---|
| Callbacks DLL / T1 | Selon événements de trame | 100 µs par callback | Élevée — chemin de collecte |
| Publication DLL / T2 | Une fois par trame, env. 60 Hz | 500 µs | Élevée — intégrité des données |
| P1 ingestion | 60 Hz | 2 ms | Élevée |
| P2 vision | 10–20 Hz | 40 ms | Enrichissement best-effort |
| P3 monde | À chaque message | 5 ms | Élevée — cohérence de l’état |
| P4 plan | Sur événement | 100 ms | Enrichissement best-effort |
| P5 contrôle | 10–20 Hz | 5 ms | Critique pour la sûreté |
| P6 actionnement/watchdog | À chaque commande, timeout 200 ms | 2 ms hors timeout | Critique pour la sûreté |
| Recorder | Selon flux | 2 ms d’ajout en mémoire | Non critique, perte comptabilisée |
| Viewer | Rafraîchissement indicatif 10–30 Hz | 50 ms | Diagnostic, best-effort |

## 11. Ordre de construction et jalons

Chaque jalon dispose de tests automatisables et d’un critère de démonstration ; chaque étape introduit un concept distinct.

| Ordre | Construction | Concept enseigné et preuve attendue |
|---:|---|---|
| 1 | `atlas-common` : types, horloge monotone et tests | Contrat stable, unités, représentation et tests de sérialisation/validité. |
| 2 | DLL T1 : callbacks → `SampleBuilder` → journal de diagnostics | ABI, cycle de vie SCS, agrégation par trame et callbacks courts. |
| 3 | DLL T2 : tampon partagé | IPC, SPSC, ordre mémoire et traitement d’écrasement ; saut conceptuel principal. |
| 4 | `atlas-core` P1 : lecture et validation du ring | Validation défensive, détection de pertes et ingestion à cadence fixe. |
| 5 | P3 + P5 + P6 avec stubs | Acteur, instantanés immuables, boucle bornée et watchdog testé par fautes. |
| 6 | Recorder et viewer avant toute intelligence | Traces reproductibles, observabilité et relecture utile au débogage. |
| 7 | P2 vision | Pipeline asynchrone, horodatage et dégradation best-effort. |
| 8 | P4 plan | Planification événementielle sur graphe et notification de déviation. |
| 9 | Construction incrémentale de carte | Association, insertion, raffinement statistique et persistance versionnée. |
| 10 | Satellites S1/S2 | S1 pour l’intégration système ; S2 pour la relecture/reproduction déterministe des scénarios. |

Aucun jalon ne dépend d’un algorithme d’intelligence non mesuré pour valider son contrat fondamental : les stubs doivent suffire à prouver cadence, flux, erreurs et comportement sûr.

## 12. Décisions ouvertes

Les choix suivants restent explicitement indécidés jusqu’à des mesures comparatives, des prototypes ou des essais de sûreté :

- méthode de vision et compromis capture/détection ;
- algorithme de routage sur le graphe ;
- algorithme du contrôleur P5 ;
- capacité exacte du tampon circulaire ;
- mécanisme d’injection des entrées pour P6 ;
- tolérances de rapprochement cartographique ;
- format de persistance de la carte.

Chaque décision devra documenter les mesures, conditions de test, critères de sûreté et conséquences sur les contrats partagés. Aucun choix provisoire ne doit être présenté comme une garantie tant qu’il n’a pas été validé.
