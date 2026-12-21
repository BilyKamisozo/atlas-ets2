# A.T.L.A.S.

**A**utonomous **T**ruck **L**ane-keeping & **A**utopilot **S**ystem for Euro Truck Simulator 2 / American Truck Simulator

[![Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

---

## 🇫🇷 Français

> 🚛 Système de conduite autonome en Rust pour ETS2/ATS, dont l’objectif de conception est le niveau SAE 4 dans le périmètre simulé.

### 🎯 Objectif du projet

La fonction première d’A.T.L.A.S. est **de conduire un camion d’un point A à un point B** :

- maintenir la trajectoire en boucle fermée ;
- réguler la vitesse et respecter le code de la route (feux, clignotants, limitations) ;
- gérer le trafic, la météo et les situations dégradées ;
- à terme, prendre en charge l’attelage, la livraison, les pleins, les douanes et les ferries.

La gestion de mission (accepter un travail, enchaîner plusieurs missions) reste un satellite optionnel, et non une propriété intrinsèque de la conduite.

### ⚙️ Fonctionnement

A.T.L.A.S. sépare strictement deux processus :

| Processus | Rôle | Contrainte |
|---|---|---|
| **DLL** (dans le jeu) | Collecte les données du SDK SCS et publie des échantillons bruts. | Chemin minimal et prévisible, sans attente bloquante ni allocation non bornée dans les callbacks. |
| **EXT** (processus externe) | Exécute l’ingestion, la perception, la fusion du monde, la décision, le contrôle et l’actionnement. | Porte l’intelligence ; les tâches critiques ne dépendent pas des fonctions optionnelles. |

Trois canaux alimentent et commandent le système :

| Canal | Source | Usage |
|---|---|---|
| Télémétrie | Callbacks du SDK SCS (environ 60 Hz) | Vitesse, position, orientation, braquage, rapport et état du jeu. |
| Vision | Capture d’écran (hypothèse initiale : 10–20 Hz) | Détection des voies, feux, panneaux et éléments de trafic. |
| Contrôle | Mécanisme d’injection à définir (volant/FFB et pédales) | Application et vérification des consignes. |

La DLL publie dans un **tampon circulaire SPSC en mémoire partagée** (un producteur, l’EXT consommateur). La publication ne bloque pas : en cas de saturation, les données les plus anciennes sont écrasées et les pertes sont comptabilisées. Des **watchdogs** surveillent la fraîcheur et la validité des commandes ; après plus de 200 ms sans commande P5 valide, P6 maintient brièvement la direction puis engage un arrêt sûr selon une stratégie restant à tester.

La chaîne principale comprend **T1–T2** (collecte et publication dans la DLL), puis **P1–P6** dans l’EXT :

- **P1 — Ingestion** : lecture, validation et distribution des données ;
- **P2 — Vision** : capture et détections visuelles, en enrichissement best-effort ;
- **P3 — Monde interne** : fusion des observations et publication d’instantanés ;
- **P4 — Plan** : calcul GPS événementiel au départ ou après une déviation ;
- **P5 — Contrôle** : production périodique de consignes de trajectoire ;
- **P6 — Actionnement** : application des consignes et surveillance de sûreté.

**S1 (missions)** et **S2 (apprentissage, rejeu déterministe et chaos)** sont des fonctions satellites optionnelles, hors de la chaîne temps réel. Le recorder écrit de façon asynchrone ; `atlas-viewer` est un outil en lecture seule avec modes live et replay.

### 🏗️ Architecture

- 📐 [`ARCHITECTURE.md`](ARCHITECTURE.md) — architecture macro : processus, flux, fréquences, latences visées, criticités et découplages.
- 🔬 [`MICRO-ARCHITECTURE.md`](MICRO-ARCHITECTURE.md) — architecture micro cible : contrats, crates, threads, carte, budgets, tests et jalons.

Le workspace Rust cible comprend exactement neuf crates :

| Crate | Responsabilité cible |
|---|---|
| `atlas-common` | Types partagés compatibles C, horloge monotone, protocole IPC et erreurs. |
| `atlas-sdk-dll` | `cdylib` SCS minimale : collecte T1 et publication T2. |
| `atlas-core` | Orchestrateur EXT, ingestion P1, cadence et assemblage des blocs. |
| `atlas-vision` | Capture et perception P2. |
| `atlas-world` | Monde interne P3, fusion des observations et carte incrémentale. |
| `atlas-plan` | Planification GPS événementielle P4. |
| `atlas-control` | Contrôle P5, actionnement et watchdog P6. |
| `atlas-recorder` | Enregistrement non bloquant et relecture déterministe. |
| `atlas-viewer` | Binaire de diagnostic en lecture seule : vue 2D, moniteur live et replay. |

La DLL assemble chaque trame dans un `SampleBuilder` à capacité fixe : les callbacks de canal sont séquentiels et ne prennent pas de verrou. T2 publie l’échantillon dans le ring buffer SPSC avec séquences et temps monotone ; P1 valide le protocole et compte les séquences manquantes. P3 est conçu comme un acteur propriétaire de l’état mutable, qui publie des `WorldSnapshot` immuables.

Dans `atlas-world::map`, le `MapStore` évolue progressivement à partir des observations télémétriques et visuelles : rapprochement avec les nœuds et arêtes existants, insertion d’éléments nouveaux en cas d’absence de correspondance, puis raffinement statistique des correspondances. La carte versionnée sert directement de graphe à P4.

### 🛠️ Stack technique

- **Langage** : Rust, édition 2024 ; toolchain stable `x86_64-pc-windows-msvc`.
- **Plateforme cible** : Windows 10/11.
- **Jeux** : Euro Truck Simulator 2 / American Truck Simulator, SDK SCS 1.17.
- **Dépendances** : bibliothèque standard Rust visée au départ ; toute dépendance externe doit être justifiée et bornée.
- **Validation** : tests automatisés des contrats, du ring buffer, de la concurrence, des pertes, des erreurs et des watchdogs ; les jalons doivent être démontrables sans algorithme d’intelligence non mesuré.

### 📦 Installation

> ⚠️ Projet en développement. Les instructions d’installation et d’exécution seront complétées lorsque les composants du workspace cible seront disponibles.

### 🗺️ Feuille de route

Ordre de construction cible, aligné sur les dix jalons de la micro-architecture. Les cases restent décochées : elles décrivent la séquence prévue, sans déclarer un jalon cible terminé.

- [ ] **M1** — `atlas-common` : types partagés, horloge monotone et tests de contrat/sérialisation.
- [ ] **M2** — DLL T1 : callbacks courts, agrégation par trame via `SampleBuilder` et diagnostics.
- [ ] **M3** — DLL T2 : mémoire partagée, ring buffer SPSC, ordre mémoire et tests d’écrasement.
- [ ] **M4** — `atlas-core` P1 : lecture, validation défensive, cadence et détection des pertes.
- [ ] **M5** — P3 + P5 + P6 avec stubs : acteur, instantanés immuables, boucle bornée et watchdogs testés par fautes.
- [ ] **M6** — `atlas-recorder` et `atlas-viewer` : traces, observabilité et relecture avant l’ajout d’intelligence.
- [ ] **M7** — P2 : pipeline de vision asynchrone, horodatage et dégradation best-effort.
- [ ] **M8** — P4 : planification événementielle sur graphe et notification de déviation.
- [ ] **M9** — Carte incrémentale : association, insertion, raffinement statistique et persistance versionnée de `MapStore`.
- [ ] **M10** — Satellites S1/S2 : intégration des missions, puis relecture et reproduction déterministes des scénarios.

Les budgets et seuils sont des objectifs initiaux de conception, pas des garanties de performance ou de sûreté ; ils devront être mesurés et validés sur les configurations prises en charge.

### 📄 Licence & mentions

Projet d’apprentissage personnel distribué sous licence [MIT](LICENSE).

**Avertissement** : ce projet n’est ni affilié à SCS Software ni approuvé par cette société. *Euro Truck Simulator 2* et *American Truck Simulator* sont des marques de SCS Software. Toutes les marques citées appartiennent à leurs propriétaires respectifs.

---

## 🇬🇧 English

> 🚛 A Rust autonomous-driving system for ETS2/ATS, designed with a SAE Level 4 objective within the simulated operating domain.

### 🎯 Project objective

A.T.L.A.S.’s primary function is **to drive a truck from point A to point B**:

- keep the truck on a closed-loop trajectory;
- regulate speed and obey road rules (lights, indicators, speed limits);
- handle traffic, weather, and degraded situations;
- eventually support coupling, delivery, refuelling, customs, and ferries.

Mission management (accepting a job and chaining jobs) remains an optional satellite function, not an intrinsic property of driving.

### ⚙️ How it works

A.T.L.A.S. strictly separates two processes:

| Process | Role | Constraint |
|---|---|---|
| **DLL** (in-game) | Collects SCS SDK data and publishes raw samples. | Minimal and predictable path, with no blocking waits or unbounded allocation in callbacks. |
| **EXT** (external process) | Runs ingestion, perception, world fusion, decision-making, control, and actuation. | Hosts the intelligence; critical tasks do not depend on optional functions. |

Three channels feed and control the system:

| Channel | Source | Use |
|---|---|---|
| Telemetry | SCS SDK callbacks (about 60 Hz) | Speed, position, orientation, steering, gear, and game state. |
| Vision | Screen capture (initial assumption: 10–20 Hz) | Detection of lanes, lights, signs, and traffic elements. |
| Control | Input-injection mechanism to be selected (wheel/FFB and pedals) | Application and verification of commands. |

The DLL publishes to a **shared-memory SPSC ring buffer** (one producer, the EXT consumer). Publication never blocks: when full, the oldest data is overwritten and overruns are counted. **Watchdogs** monitor command freshness and validity; after more than 200 ms without a valid P5 command, P6 briefly holds steering and then initiates a safe stop under a strategy that remains to be tested.

The main chain consists of **T1–T2** (collection and publication in the DLL), followed by **P1–P6** in the EXT:

- **P1 — Ingestion**: reads, validates, and distributes data;
- **P2 — Vision**: screen capture and visual detections, as best-effort enrichment;
- **P3 — Internal world**: fuses observations and publishes snapshots;
- **P4 — Planning**: event-driven GPS planning at startup or after a deviation;
- **P5 — Control**: periodically produces trajectory commands;
- **P6 — Actuation**: applies commands and monitors safety.

**S1 (missions)** and **S2 (learning, deterministic replay, and chaos)** are optional satellite functions outside the real-time driving chain. The recorder writes asynchronously; `atlas-viewer` is a read-only tool with live and replay modes.

### 🏗️ Architecture

- 📐 [`ARCHITECTURE.md`](ARCHITECTURE.md) — macro architecture: processes, data flows, target rates, latency targets, criticality, and decoupling.
- 🔬 [`MICRO-ARCHITECTURE.md`](MICRO-ARCHITECTURE.md) — target micro architecture: contracts, crates, threads, map, budgets, tests, and milestones.

The target Rust workspace contains exactly nine crates:

| Crate | Target responsibility |
|---|---|
| `atlas-common` | Shared C-compatible types, monotonic clock, IPC protocol, and errors. |
| `atlas-sdk-dll` | Minimal SCS `cdylib`: T1 collection and T2 publication. |
| `atlas-core` | EXT orchestrator, P1 ingestion, scheduling, and block assembly. |
| `atlas-vision` | P2 capture and perception. |
| `atlas-world` | P3 internal world, observation fusion, and incremental map. |
| `atlas-plan` | Event-driven P4 GPS planning. |
| `atlas-control` | P5 control, actuation, and P6 watchdog. |
| `atlas-recorder` | Non-blocking recording and deterministic replay. |
| `atlas-viewer` | Read-only diagnostic binary: 2D view, live monitor, and replay. |

The DLL assembles each frame in a fixed-capacity `SampleBuilder`: channel callbacks are sequential and take no locks. T2 publishes the sample to the SPSC ring buffer with sequence numbers and monotonic timestamps; P1 validates the protocol and counts missing sequences. P3 is designed as an actor owning mutable state and publishing immutable `WorldSnapshot`s.

In `atlas-world::map`, `MapStore` grows incrementally from telemetry and visual observations: it matches existing nodes and edges, inserts new elements when there is no match, and statistically refines matched elements. The versioned map is the graph consumed directly by P4.

### 🛠️ Technology stack

- **Language**: Rust, edition 2024; stable `x86_64-pc-windows-msvc` toolchain.
- **Target platform**: Windows 10/11.
- **Games**: Euro Truck Simulator 2 / American Truck Simulator, SCS SDK 1.17.
- **Dependencies**: initially targets the Rust standard library alone; any external dependency must be justified and bounded.
- **Validation**: automated tests for contracts, the ring buffer, concurrency, overruns, errors, and watchdogs; milestones must be demonstrable without relying on unmeasured intelligence algorithms.

### 📦 Installation

> ⚠️ The project is under development. Installation and run instructions will be completed when the target workspace components are available.

### 🗺️ Roadmap

Target build order, aligned with the ten milestones in the micro architecture. All boxes remain unchecked: they describe the planned sequence and do not claim that a target milestone is complete.

- [ ] **M1** — `atlas-common`: shared types, monotonic clock, and contract/serialization tests.
- [ ] **M2** — DLL T1: short callbacks, per-frame aggregation through `SampleBuilder`, and diagnostics.
- [ ] **M3** — DLL T2: shared memory, SPSC ring buffer, memory ordering, and overwrite tests.
- [ ] **M4** — `atlas-core` P1: reading, defensive validation, scheduling, and loss detection.
- [ ] **M5** — P3 + P5 + P6 with stubs: actor, immutable snapshots, bounded loop, and fault-tested watchdogs.
- [ ] **M6** — `atlas-recorder` and `atlas-viewer`: traces, observability, and replay before adding intelligence.
- [ ] **M7** — P2: asynchronous vision pipeline, timestamps, and best-effort degradation.
- [ ] **M8** — P4: event-driven graph planning and deviation notification.
- [ ] **M9** — Incremental map: matching, insertion, statistical refinement, and versioned `MapStore` persistence.
- [ ] **M10** — S1/S2 satellites: mission integration, followed by deterministic scenario replay and reproduction.

Budgets and thresholds are initial design targets, not performance or safety guarantees; they must be measured and validated on supported configurations.

### 📄 License & acknowledgements

Personal learning project distributed under the [MIT License](LICENSE).

**Disclaimer**: this project is not affiliated with or endorsed by SCS Software. *Euro Truck Simulator 2* and *American Truck Simulator* are trademarks of SCS Software. All other trademarks mentioned belong to their respective owners.
