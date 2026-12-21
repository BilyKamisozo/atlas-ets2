# A.T.L.A.S.

**A**utonomous **T**ruck **L**ane-keeping & **A**utopilot **S**ystem for Euro Truck Simulator 2 / American Truck Simulator

> 🚛 Un système de conduite autonome en Rust pour ETS2/ATS, avec pour objectif de conception le niveau SAE 4 dans le périmètre simulé.

## 🎯 Objectif du projet

La fonction première d'A.T.L.A.S. est **conduire un camion d'un point A à un point B** :

- maintien de ligne en boucle fermée
- régulation de vitesse et respect du code de la route (feux, clignoteurs, limitations)
- gestion du trafic, de la météo et des situations dégradées
- à terme : attelage, livraison, pleins, douanes, ferries

Les fonctions annexes (accepter une mission, enchaîner les jobs) sont des **satellites optionnels**, pas des propriétés intrinsèques du système.

## ⚙️ Fonctionnement

Deux processus strictement séparés :

| Processus | Rôle | Contrainte |
|---|---|---|
| **DLL** (dans le jeu) | Collecte télémétrie via le SDK SCS et transmission brute | Minimale, prévisible, jamais bloquante |
| **EXT** (processus externe) | Vision, monde interne, décision, contrôle, actuation | Porte toute l'intelligence |

Trois canaux d'information :

| Canal | Source | Usage |
|---|---|---|
| Télémétrie | SDK officiel SCS (callbacks ~60 Hz) | Vitesse, position, orientation, braquage, rapport |
| Vision | Capture d'écran (10–20 Hz, hypothèse) | Voies, feux, panneaux, trafic |
| Contrôle | Retour de force (FFB) + pédales | Application des consignes |

La DLL écrit dans un **ring buffer en mémoire partagée** : si l'EXT s'arrête, la collecte continue et écrase les échantillons les plus anciens. Des **watchdogs** garantissent un état dégradé ou sûr (P5 muet > 200 ms → P6 maintient le volant puis arrêt sûr).

## 🏗️ Architecture

- 📐 [`ARCHITECTURE.md`](ARCHITECTURE.md) — architecture macro : processus, fréquences, latences, criticités, découplages.
- 🔬 [`MICRO-ARCHITECTURE.md`](MICRO-ARCHITECTURE.md) — architecture micro : crates, contrats de données, threads, migration.

Workspace Rust cible (proposition détaillée dans `MICRO-ARCHITECTURE.md`) :

```text
crates/
├── atlas-common/      types partagés, horloges, protocole IPC
├── atlas-sdk-dll/     cdylib SCS minimale : T1 collecte + T2 transmission
├── atlas-core/        orchestration EXT, ingestion P1, supervision
├── atlas-vision/      capture et perception P2
├── atlas-world/       modèle d'état fusionné P3
├── atlas-plan/        P4 GPS événementiel (+ S1 missions, optionnel)
├── atlas-control/     P5 contrôle de trajectoire + P6 actuation/watchdog
├── atlas-recorder/    enregistrement et rejeu des traces
└── atlas-viewer/      visualiseur 2D unique : mode replay + mode live
```

Le dépôt contient actuellement un **prototype de DLL** (`src/sdk/*`, `src/telemetry/*`) : les crates ci-dessus sont la cible de migration, pas l'état existant.

## 🛠️ Stack technique

- **Langage** : Rust (édition 2024, toolchain stable `x86_64-pc-windows-msvc`)
- **Plateforme** : Windows 10/11
- **Jeu** : Euro Truck Simulator 2 / American Truck Simulator (SDK SCS 1.17)
- **Dépendances** : minimales par choix — réinventer les briques pour les comprendre et rester maître du code

## 📦 Installation

> ⚠️ Projet en cours de développement — les instructions seront complétées à l'approche de la première version utilisable.

## 🗺️ Feuille de route

- [x] **M1** — Plugin DLL : SDK SCS, canaux, événements, logs horodatés
- [ ] **M2** — Migration vers le workspace : `atlas-common` + `atlas-sdk-dll`
- [ ] **M3** — Mémoire partagée (ring buffer DLL → EXT) + processus `atlas-core` (P1)
- [ ] **M4** — Monde interne P3 + recorder (traces versionnées)
- [ ] **M5** — Capture d'écran et vision P2 (détection de lignes, feux, panneaux)
- [ ] **M6** — Itinéraire GPS événementiel P4
- [ ] **M7** — Contrôleur de trajectoire P5 + actuation FFB/pédales P6 avec watchdog
- [ ] **M8** — `atlas-viewer` : mode replay (timeline) + mode live (fenêtre glissante)
- [ ] **M9** — Supervision, auto-évaluation, rejeu déterministe, chaos (S2)
- [ ] **M10** — Satellites : missions, remorque, manœuvres avancées (S1)
- [ ] **M11** — UI / StreamDeck (commandes lentes, jamais dans la boucle de contrôle)

## 📄 Licence & mentions

Ce projet est un projet d'apprentissage personnel, distribué sous licence [MIT](LICENSE).

**Disclaimer** : ce projet n'est ni affilié à, ni approuvé par SCS Software. Euro Truck Simulator 2 et American Truck Simulator sont des marques de SCS Software. Toutes les marques citées appartiennent à leurs propriétaires respectifs.