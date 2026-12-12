# A.T.L.A.S.

**A**utonomous **T**ruck **L**ane-keeping & **A**utopilot **S**ystem for Euro Truck Simulator 2 / American Truck Simulator

> 🚛 Un système de maintien de ligne en Rust, avec une trajectoire d'évolution vers la conduite autonome (SAE niveau 4).

## 🎯 Objectif du projet

A.T.L.A.S. lit la télémétrie du jeu et la capture d'écran pour maintenir le camion dans sa voie, avec pour objectifs à long terme :

- **Niveau 1** : maintien de ligne (lane keeping) en boucle fermée
- **Niveau 2+** : régulation de vitesse adaptative, changements de voie
- **Niveau 4** : conduite autonome complète, incluant l'attelage et le stationnement de remorque

## ⚙️ Fonctionnement

Le système repose sur trois canaux d'information :

| Canal | Source | Usage |
|---|---|---|
| Télémétrie | SDK officiel ETS2/ATS (mémoire partagée) | Vitesse, position, rotation, direction |
| Vision | Capture d'écran | Détection des lignes de la route |
| Contrôle | Retour de force (FFB) | Application des corrections sur le volant |

## 🏗️ Architecture

Le projet est organisé en workspace Rust multi-crates :

- `telemetry` — lecture de la mémoire partagée du jeu
- `vision` — capture d'écran et détection des lignes
- `control` — algorithmes de maintien de ligne (PID, puis ML)
- `actuation` — envoi des inputs (FFB, touches virtuelles)
- `supervision` — auto-évaluation et correction des déviations
- `ui` — interface de diagnostic et visualisation
- `app` — binaire principal assemblant le tout

## 🛠️ Stack technique

- **Langage** : Rust (édition 2024, toolchain stable `x86_64-pc-windows-msvc`)
- **Plateforme** : Windows 10/11
- **Jeu** : Euro Truck Simulator 2 / American Truck Simulator

## 📦 Installation

> ⚠️ Projet en cours de développement — les instructions seront complétées à l'approche de la première version usable.

## 🗺️ Feuille de route

- [ ] **M1** — Lecture de la télémétrie (mémoire partagée)
- [ ] **M2** — Capture d'écran et détection des lignes
- [ ] **M3** — Contrôleur PID de maintien de ligne
- [ ] **M4** — Actuation via retour de force
- [ ] **M5** — Supervision et auto-évaluation
- [ ] **M6** — Interface de diagnostic
- [ ] **M7** — Contrôle StreamDeck
- [ ] **M8** — Fonctions autonomes avancées (remorque, manœuvres)

## 📄 Licence & mentions

Ce projet est un projet d'apprentissage personnel, distribué sous licence [MIT](LICENSE).

**Disclaimer** : ce projet n'est ni affilié à, ni approuvé par SCS Software. Euro Truck Simulator 2 et American Truck Simulator sont des marques de SCS Software. Toutes les marques citées appartiennent à leurs propriétaires respectifs.
