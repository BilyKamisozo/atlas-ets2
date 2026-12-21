# Micro-architecture — A.T.L.A.S. ETS2/ATS

> Conception cible, alignée sur `ARCHITECTURE.md`. Les crates ci-dessous sont des propositions de refactor, pas une description de composants déjà implémentés. Les fréquences et budgets sont des objectifs à mesurer, non des garanties.

## 1. Périmètre et état constaté

Le dépôt GitHub `BilyKamisozo/atlas-ets2`, branche/révision présentée lors de l’inspection (`646c3253eefeb3131670b49caa3f728cedc502e4`), contient une première DLL Rust d’intégration SCS. Les chemins confirmés dans l’arbre du dépôt sont :

```text
Cargo.toml
src/
├── lib.rs
├── main.rs
├── log.rs
├── plugin.rs
├── sdk/
│   ├── mod.rs
│   ├── base.rs
│   ├── telemetry.rs
│   └── value.rs
└── telemetry/
    ├── mod.rs
    ├── channels.rs
    ├── diagnostics.rs
    └── state.rs
```

`Cargo.toml` décrit un package Rust `atlas-ets2` edition 2024, produit en `cdylib`, et ne déclare aucune dépendance. Le contenu du dépôt observé est donc un prototype DLL de télémétrie, pas encore le système macro complet. Les crates EXT, mémoire partagée, vision, monde, planification, contrôle, recorder, viewer, missions et UI n’apparaissent pas dans cet arbre.

Les modules SDK exposent des types C/ABI et des callbacks de télémétrie; `value.rs` couvre notamment les types booléen, entiers, float/double, vecteurs, Euler, placements et chaîne. `channels.rs` est la couche d’inscription/callbacks; `state.rs` contient un état de camion global protégé par `Mutex`; `diagnostics.rs` fournit un diagnostic périodique; `log.rs` écrit des lignes horodatées. `plugin.rs` porte le point d’entrée / cycle de vie du plugin SCS. Le détail des canaux enregistrés et des champs effectivement conservés doit être pris dans la révision de code avant chaque migration, pas extrapolé depuis la cible ci-dessous.

### Écart avec l’architecture macro

- Cohérent : DLL Rust, adaptateur SCS, callbacks de télémétrie, valeurs typees et besoin d’un processus externe séparé.
- À construire : collecte complète T1, transport T2 par ring buffer partagé, tous les blocs P1–P6 et S1/S2, recorder, viewer et interfaces utilisateur.
- Le code observable utilise actuellement un `Mutex` de données globales et des écritures de log fichiers; ni l’un ni l’autre ne constitue le ring buffer ni le transport sans blocage prévus par le macro-document.
- Le `main.rs` présent n’implémente pas le processus EXT. `lib.rs`/`Cargo.toml` sont aujourd’hui organisés autour de la DLL.
- Les seuils macro (notamment P5 muet > 200 ms) sont des exigences-cibles; leur logique et leur validation ne sont pas présentes dans le code observé.

## 2. Principes micro-architecturaux

1. **Contrats partagés, processus séparés.** Les types d’échange sont dans `atlas-common`; la DLL ne dépend jamais du code EXT. Le protocole mémoire partagée est versionné et ne contient aucun pointeur Rust.
2. **T1/T2 minimaux.** Dans un callback SCS : valider le pointeur et le type, copier la valeur dans une structure bornée, publier un échantillon; pas de vision, planification, formatage, accès disque ni attente d’un consommateur.
3. **Temps monotone et provenance.** Tout échantillon porte un compteur séquentiel, un temps monotone local, l’état de session et un indicateur de validité. Les horodatages muraux ne pilotent pas le contrôle.
4. **Échanges bornés.** Le contrôle lit le dernier état utilisable, il ne rattrape pas une file ancienne. Les événements importants (pause, démarrage, arrêt) sont identifiables séparément des mesures répétitives.
5. **Panne = dégradation explicite.** Les erreurs deviennent des états typés, compteurs ou transitions sûres; jamais de boucle d’attente infinie sur disque, vision, GPS ou UI.
6. **Dépendances d’abord nulles.** Commencer avec `std` et implémentations maîtrisées. Évaluer chaque dépendance (IPC, capture, rendu, vision, contrôles matériels) sur un besoin mesuré; ne pas coder en dur une compatibilité ABI non vérifiée.

## 3. Workspace cible

La migration peut conserver le dépôt et en faire un workspace Cargo. Crates et responsabilités proposées :

```text
crates/
├── atlas-common/      types métier, horloges, versions, erreurs, protocole IPC
├── atlas-sdk-dll/     cdylib SCS minimale : T1 + T2
├── atlas-core/        orchestration EXT, P1, supervision et configuration
├── atlas-vision/      capture et perception P2 (adaptateur remplaçable)
├── atlas-world/       modèle d’état fusionné P3
├── atlas-plan/        P4 GPS événementiel, plus S1 en module optionnel
├── atlas-control/     P5 calcul temporel + P6 adaptateur actionneurs
├── atlas-recorder/    enregistrement et rejeu des événements / snapshots
└── atlas-viewer/      binaire unique live/replay, rendu 2D
```

`atlas-common` est une bibliothèque sans dépendance platforme lorsque possible. `atlas-core` assemble les interfaces et démarre les tâches. `atlas-viewer` réutilise `atlas-common` et le lecteur de trace, mais reste hors de la boucle de commande. S2 apprentissage/chaos peut démarrer comme outils/binaire hors ligne dans le workspace; ne pas le mettre dans le graphe temps réel. UI/StreamDeck est un client lent qui émet des commandes de haut niveau; il ne peut écrire directement dans l’actionneur.

Dépendances Cargo conceptuelles :

```text
atlas-sdk-dll ───────┐
                     ├── atlas-common
atlas-core ──────────┤
 ├── atlas-vision     ├── atlas-world
 ├── atlas-plan       ├── atlas-control
 └── atlas-recorder   └── atlas-viewer
```

La DLL et EXT partagent un contrat sérialisé, pas de mémoire Rust partagée via `static`, `Mutex` ou pointeur. Réserver un en-tête ABI stable, explicite (magic, version, taille, séquence), et traiter tout mismatch comme erreur de protocole.

## 4. Chaîne de données et contrats

```text
Callbacks SCS ──T1──► SampleBuilder ──T2──► ring partagé (DLL → EXT)
                                                   │
                                                   ▼
      capture écran ──► P2 Vision ──┐        P1 Reader/validate
                                    ├───────────────┐
                                    ▼               ▼
                                  P3 WorldState ◄──┘
                                    │        ├──► recorder (copie non bloquante)
                         événement │        └──► viewer live (lecture seule)
                                    ▼
                      P4 RoutePlan (event-driven)
                                    │ route/suggestion
                                    ▼
                         P5 ControlLoop ──► P6 Actuator
                                  ▲              │
                                  └── ack/status┘
```

### Types partagés proposés (`atlas-common`)

Types d’exemple; les unités, champs disponibles et correspondances SCS sont à confirmer avec les canaux activés dans le jeu :

```rust
struct TelemetrySample {
    seq: u64,
    monotonic_ns: u64,
    session: SessionState,
    valid: ValidityMask,
    truck: TruckTelemetry,
}
struct TruckTelemetry {
    speed_mps: f32,
    world_pose: Option<Pose3>,
    local_velocity_mps: Option<Vec3>,
    angular_rate_or_accel: Option<Vec3>, // nom/unité à confirmer selon canal
    steering_input: Option<f32>,
    steering_effective: Option<f32>,
    gear: Option<i32>,
}
struct Pose3 { position_m: Vec3, orientation_rad: Euler3 }
struct VisionObservation { seq: u64, monotonic_ns: u64, objects: BoundedVec<Detection> }
struct WorldSnapshot { seq: u64, monotonic_ns: u64, truck: TruckTelemetry,
                       route: Option<RouteSnapshot>, vision: Option<VisionObservation> }
struct ControlCommand { seq: u64, generated_ns: u64, valid_until_ns: u64,
                        steering: f32, throttle: f32, brake: f32, mode: ControlMode }
```

Structures wire-format : champs scalaires explicites, représentation endian définie, version et taille fixes; pas de `String`, `Vec`, enum Rust non représenté ni `Option` à discriminant implicite dans la zone partagée. Les valeurs optionnelles sur le fil sont un masque de présence + champs connus. Les tableaux sont bornés. Documenter unités, signe, repère, plage, origine des timestamps et validité de chaque canal.

`SessionState` doit distinguer au minimum inconnu, initialisation, actif, pause, fin et invalide. Les événements SDK sont transportés comme `TelemetryEvent { seq, monotonic_ns, kind }`; événements de pause/démarrage/fin ont priorité sur la coalescence des mesures.

## 5. Ring buffer DLL → EXT

`atlas-common::ipc` définit l’en-tête et les règles; l’implémentation OS appartient au transport DLL/EXT. À ce stade, l’IPC Windows exact (création/mapping/droits/nom/version) est **à définir**. Le macro fixe une mémoire partagée circulaire, mais ni capacité ni taille des enregistrements ne sont décidées.

Proposition de départ : ring SPSC à capacité puissance de deux, un producteur (callbacks DLL sérialisés à confirmer), un consommateur EXT, compteur `write_seq`/`read_seq` atomique et slots bornés. Le producteur publie le slot après écriture complète (ordre Release); le lecteur acquiert avant lecture (Acquire). Il ne faut pas supposer les garanties atomiques ou d’alignement sur une zone mmap avant validation multi-processus et cible Windows.

Politique de surcharge : la DLL ne bloque jamais. Écraser les plus vieux échantillons de valeurs courantes et incrémenter `overrun_count`; le consommateur détecte un saut de séquence. Garder les événements d’état indispensables dans une voie réservée ou priorité équivalente à concevoir — ne pas les perdre silencieusement sous pression. EXT consomme le plus récent état cohérent et signale données périmées; la conduite se met en état dégradé au-delà d’un seuil **à définir**. Dimensionner après mesure débit x taille x interruption maximale tolérée, avec marge; capacité **à définir**.

Les canaux répétitifs sont agrégés dans un snapshot par tick quand cela ne perd pas une transition importante. Éviter un verrou global dans les callbacks. Si le SDK peut appeler simultanément plusieurs callbacks, utiliser une agrégation à slots atomiques ou synchronisation bornée, ou un petit MPSC préalloué; la sérialité des callbacks est **à vérifier** avant de choisir le SPSC simple.

## 6. Responsabilités par bloc

### DLL — T1 collecte et T2 transmission (`atlas-sdk-dll`)

- Sous-modules cibles : `abi` (types `repr(C)`), `plugin` (init/shutdown), `channels` (inscriptions, conversions), `sample` (agrégation), `ipc_writer` (publication), `diagnostics` (compteurs sans écriture bloquante).
- T1 extrait uniquement les types SDK vérifiés, ajoute séquence/temps monotone et renseigne la validité. Les callbacks `unsafe` restent petits et isolent le code non sûr.
- T2 copie le snapshot vers la mémoire partagée; aucun traitement vision ou interprétation de conduite.
- Thread : callbacks sur les threads du SDK et publication bornée. Si log vers disque est utile, le confier à une file bornée et un worker hors callbacks; abandonner/résumer sous saturation. Ne pas démarrer un thread éternel sans mécanisme shutdown.
- Défaillances : canal absent/type incorrect/pointeur nul -> invalide + compteur; échec d’IPC -> compteur et poursuite de la collecte, pas de panic. Échec init du plugin renvoie un code SDK approprié. Journalisation non bloquante ou supprimée en situation critique.

### P1 — ingestion (`atlas-core::ingest`)

- `RingReader::try_read_latest() -> Result<Option<WireSample>, IngestError>`; vérification magic, version, taille, séquence et validité avant conversion vers `TelemetrySample`.
- Une tâche EXT dédiée lit à cadence cible 60 Hz ou à notification avec timeout; aucune attente indéfinie. Rejette valeurs non finies/hors plage et signale trou de séquence / donnée périmée.
- Produit le flux récent vers monde, recorder et observabilité via fan-out borné. En cas de surcharge, abandonner les snapshots intermédiaires, jamais bloquer P5.

### P2 — vision (`atlas-vision`)

- Contrats abstraits : `FrameSource::capture()`, `VisionProcessor::process(&Frame) -> VisionObservation`; module `FrameSource` gère capture, timestamp et échec caméra/fenêtre.
- Exécution asynchrone séparée; la fusion marque l’observation périmée plutôt que de bloquer l’état monde. Reprise possible en absence de frame.
- Détection (voies, feux, panneaux, trafic) et méthode d’inférence : **à définir**. 10–20 Hz, latence <150 ms et rôle d’enrichissement restent les hypothèses macro, à valider sur machine cible et jeux ETS2/ATS.

### P3 — monde interne (`atlas-world`)

- `WorldModel::apply_telemetry(sample)` et `apply_vision(obs)` fusionnent par temps monotone et provenance; `snapshot(now)` expose une copie cohérente et immutable au planificateur/contrôleur.
- Types : `TruckState`, `TrailerState` (données éventuellement absentes), `RoadContext`, `RouteState`, `Freshness`, `Confidence`, `WorldSnapshot`. Ne pas inférer des mesures remorque non disponibles.
- Thread : acteur unique propriétaire du modèle, alimenté par messages bornés ou boucle d’intégration contrôlée. Priorité à la dernière télémétrie; aucune attente pour vision/itinéraire.
- À définir : repères et transformation SCS→monde, fusion temporelle, limites de validité et fréquence exacte du snapshot. P3 reste élevée en criticité fonctionnelle car sa sortie nourrit la conduite.

### P4 — itinéraire/GPS événementiel (`atlas-plan`)

- `RoutePlanner::plan(origin, destination, map) -> Result<RoutePlan, PlanError>` et `RouteMonitor::on_world(snapshot)` émettent `RouteRequested`, `DeviationDetected`, `RouteUpdated`.
- Calcul au démarrage et sur déviation; worker distinct asynchrone. Le contrôleur poursuit avec l’ancienne route/état dégradé pendant un calcul borné, ou passe à un état sûr si la route devient invalide.
- GPS/carte, algorithme de routage, source des destinations et seuil de déviation : **à définir**. N’impose aucune charge périodique à P5. S1 missions peut proposer destination/mission via interface lente et n’envoie jamais de consignes de direction.

### P5 — contrôle de trajectoire (`atlas-control::controller`)

- `Controller::step(world: &WorldSnapshot, route: &RouteSnapshot, dt: Duration) -> ControlCommand`; boucle temporelle à 10–20 Hz selon macro, horloge monotone et `dt` borné. Algorithme de suivi de trajectoire, gains, saturation et modes : **à définir/tester**.
- Ne pas attendre la vision ou un nouveau calcul GPS. Valider la fraîcheur de l’état et route avant chaque commande; produire une commande avec `valid_until_ns`.
- Une tâche de supervision distincte surveille le heartbeat de P5 et l’accusé P6. Le contrôle ne peut ni arrêter ni bloquer l’ingestion/recorder.

### P6 — actuation et watchdog (`atlas-control::actuator`)

- `Actuator::apply(command) -> Result<Ack, ActuatorError>` est un adaptateur pour le mécanisme d’entrée simulée choisi (API matérielle/logicielle **à définir**). Mise à jour à réception/cadence compatible; valider plages et expiration; <10 ms cible macro.
- Watchdog local à P6, indépendant du producteur P5 : si aucune commande valide pendant >200 ms, transition vers maintien du dernier angle de volant puis arrêt sûr. Durée de maintien, profil de décélération, conditions de réarmement et disponibilité d’un frein sûr : **à définir et tester**. Ne pas réappliquer indéfiniment l’accélérateur précédent.
- Panne actionneur/commande invalide -> état `Fault` et état simulé aussi sûr que possible; remonter l’erreur sans attendre l’UI.

## 7. Satellites, transversal et viewer

- **S1 Missions (`atlas-plan::missions`, optionnel)** : machine d’état événementielle (offre, acceptation, attelage, livraison), secondes; communique au planificateur via `DestinationSuggestion` / événements. Jamais propriétaire du contrôleur.
- **S2 apprentissage/rejeu/chaos (OCC)** : outils hors conduite et hors contraintes temps réel; consommer des traces `atlas-recorder`. L’injection chaos est isolée du binaire de conduite par défaut.
- **Recorder (`atlas-recorder`)** : abonnements par files bornées, thread disque dédié, format versionné, chunks avec temps, séquence et checksum optionnel. P1→P6 et événements utiles; saturation annoncée et drops comptés. Aucune écriture sync dans P6/callback DLL.
- **`atlas-viewer`** : un binaire, moteur 2D et structures données partagées. Mode replay (parcours avant/arrière, vitesse) et mode live (lecture seule IPC, fenêtre glissante, pause des données disponibles). Déconnexion ou corruption de trace n’affecte pas le contrôle.
- **UI / StreamDeck** : interface de commandes lentes, authentifiées/validées par EXT; commandes admises par machine d’état explicite. Pas d’écriture IPC dans la zone de commande brute actionneur.

## 8. Files, threads et erreurs

Pas de dépendance `crossbeam` présumée : l’API peut imiter des canaux (`try_send`, `try_recv`) sans en adopter le crate. Commencer par `std::sync::mpsc::sync_channel` lorsque sa sémantique est suffisante, et un SPSC préalloué maison pour le ring seulement si les tests multi-processus l’établissent. Les opérations critiques utilisent des files bornées, consommation opportuniste et policy explicite par flux. Les MPSC maison ne sont pas à développer sans besoin démontré.

Threads EXT proposés :

| Thread / tâche | Travail | Règle de priorité et blocage |
|---|---|---|
| reader P1 | lecture/validation IPC | ne bloque pas l’écrivain; signale les séquences perdues |
| intégrateur P3 | applique messages et publie snapshots | pas d’attente vision/GPS |
| vision P2 | capture + traitement | indépendante; saute les frames périmées |
| planner P4 | planification événementielle | isolée de P5; résultat versionné |
| contrôleur P5 | tick périodique | temps borné, aucune IO disque/UI |
| actionneur P6 | applique commande et watchdog | prioritaire; watchdog local |
| recorder | sérialisation et disque | file bornée, drops visibles |
| viewer/UI | rendu et commandes lentes | non critique; hors boucle contrôle |

Erreurs métier proposées : `IpcError`, `ProtocolVersionMismatch`, `StaleTelemetry`, `InvalidChannelValue`, `VisionUnavailable`, `RouteUnavailable`, `CommandExpired`, `ActuatorFault`, `RecorderOverrun`. Les frontières convertissent les erreurs en diagnostic structuré (compteurs, dernier succès, séquence); ne jamais avaler une erreur critique sans dégrader l’état. La DLL évite `panic` traversant FFI; EXT capture les paniques au niveau des tâches pour déclencher la supervision, pas pour masquer une faute mémoire.

## 9. Budgets initiaux et criticité

Les budgets sont ceux du macro-document, reportés ici pour guider le découpage. Leur réalisation reste à mesurer. Criticité fonctionnelle, non certification de sécurité.

| Bloc | Processus | Cadence / déclencheur | Latence max visée | Criticité |
|---|---|---|---:|---|
| T1 Collecte | DLL | callbacks du jeu, ~60 Hz | à définir, callback minimal | Moyenne |
| T2 Transport | DLL → EXT | par snapshot | sans attente bloquante | Faible |
| P1 Ingestion | EXT | 60 Hz | <2 ms | Élevée |
| P2 Vision | EXT | 10–20 Hz, hypothèse | <150 ms bout en bout | Moyenne; non requise si télémétrie suffisante |
| P3 Monde | EXT | à chaque mise à jour / snapshot | à définir | Élevée |
| P4 GPS/itinéraire | EXT | départ, déviation; événementiel | secondes acceptables | Faible |
| P5 Contrôle | EXT | 10–20 Hz temporel | à définir; timeout P6 200 ms | Élevée |
| P6 Actionnement | EXT | à réception, surveillé localement | <10 ms | Maximale |
| S1 Missions | OCC | événements; secondes | secondes | Faible |
| S2 Apprentissage/rejeu/chaos | OCC | à la demande, hors conduite | aucune contrainte RT | Hors chaîne |
| Recorder | EXT | continu, asynchrone | ne bloque jamais P6 | Faible conduite |
| Viewer live/replay | EXT/hors ligne | fenêtre glissante / utilisateur | non critique | Faible |
| UI / StreamDeck | EXT/interface | ponctuel | secondes | Faible |

## 10. Migration du code existant

| Chemin actuel confirmé dans GitHub | Rôle constaté | Cible proposée / action |
|---|---|---|
| `Cargo.toml` | package `atlas-ets2`, cdylib, sans dépendance déclarée | workspace; package de DLL déplacé/renommé en `atlas-sdk-dll`; crates EXT nouvelles |
| `src/lib.rs` | modules exposés au niveau bibliothèque | point d’entrée de `atlas-sdk-dll`; modules internes rangés par responsabilité |
| `src/main.rs` | binaire séparé actuellement présent | ne pas le confondre avec EXT opérationnel; créer une entrée binaire `atlas-core` distincte |
| `src/plugin.rs` | intégration du cycle de vie / callbacks SCS | conserver dans `atlas-sdk-dll::plugin`; init/shutdown idempotents, arrêt propre des workers |
| `src/sdk/base.rs` | types ABI fondamentaux | conserver dans `atlas-sdk-dll::abi` ou `atlas-common::scs_abi` si nécessaire à tests; ne pas exposer les pointeurs ABI au wire |
| `src/sdk/telemetry.rs` | types/fonctions callback et inscription événement/canal | `atlas-sdk-dll::abi::telemetry`; vérifier signatures/version/alignement contre headers SCS |
| `src/sdk/value.rs` | union/valeurs et conversions SDK, dont vecteur/placement | `atlas-sdk-dll::abi::value`; conversions vérifiées vers types métier; validation avant lecture union |
| `src/sdk/mod.rs` | regroupement du module SDK | remplacer par exports explicites des sous-modules ABI |
| `src/telemetry/channels.rs` | callbacks et inscription des canaux | séparer `registration` et `callback`; callbacks mettent à jour l’agrégat courant puis publient sans log formaté |
| `src/telemetry/state.rs` | état télémétrique courant global protégé par `Mutex` | remplacer par `SampleBuilder` détenu par la DLL ou agrégat compatible avec concurrence SDK; retirer le global mutable partagé comme contrat EXT |
| `src/telemetry/diagnostics.rs` | tâche périodique diagnostic | métriques bornées vers worker log; ajouter signal d’arrêt et gérer échec thread |
| `src/telemetry/mod.rs` | module de télémétrie | conserver temporairement en façade durant migration; supprimer quand responsabilités réparties |
| `src/log.rs` | log horodaté avec écriture fichier | API de diagnostic structuré; toute I/O déplacée hors callback et P5/P6; chemin de sortie configurable |

La table cible ne présume pas que les fichiers cités implémentent déjà le transport ou les blocs EXT. Préserver d’abord les signatures FFI et les tests ABI; migrer ensuite le payload métier, valider sur jeu réel puis retirer progressivement les globals et logs synchrones.

## 11. Vérification, sûreté et jalons

1. **ABI DLL** : tests taille/alignement/offset, null pointers, chaque `ScsValueType`, valeurs non finies, cycle init/shutdown et version SCS. Vérifier manuellement les headers fournis par la version SCS ciblée.
2. **Ring/IPC** : tests wrap-around, écrasement, saut seq, producteur EXT absent/ralenti, en-tête inconnu, lecture concurrente; test d’intégration en processus séparés sur Windows. Aucune hypothèse Linux ne suffit pour valider le mapping cible.
3. **P1–P3** : fixtures de télémétrie versionnées, valeurs manquantes, timestamps désordonnés, observations vision périmées, unités et repères.
4. **P4/P5/P6** : tests déterministes de trajectoire/contrôleur et limites; simulation de blocage P5, processus EXT tué, actionneur déconnecté, watchdog >200 ms et profil d’arrêt. Tester d’abord dans simulateur/jeu à vitesse faible.
5. **Recorder/viewer** : replay déterministe, trace interrompue/corrompue, disque lent/plein et saturation; démontrer que les tâches de commande continuent.
6. **Mesure** : distributions de temps et pires cas sur matériel cible, instrumentation par compteur monotone. Réviser budgets/capacité ring après mesure, pas par intuition.

Le maintien du volant suivi d’un arrêt sûr est un objectif de comportement simulé, non une garantie de sécurité routière ou une certification SAE. Ne pas utiliser le système sur véhicule réel sans une démarche d’ingénierie de sécurité indépendante.

## 12. Décisions ouvertes

- Sérialité des callbacks SCS et ensemble/type/unités des canaux à collecter.
- Transport mémoire partagée Windows, protocole wire exact, gestion du démarrage/reconnexion et taille du ring.
- Capture image et méthode vision; budget réel entre frame et observation.
- Modèle monde, repères, fusion, confiance et validité temporelle.
- Données de carte/GPS, algorithme de routage et détection de déviation.
- Algorithme P5, cadence, limites, source P6 et profil précis d’arrêt sûr / réarmement.
- Format de trace et stratégie de compression; rendu 2D du viewer.
- Besoin éventuel d’une dépendance externe spécifique après comparaison avec une implémentation maison testable.
