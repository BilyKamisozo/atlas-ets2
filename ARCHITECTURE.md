# Architecture macro — A.T.L.A.S. ETS2/ATS

A.T.L.A.S. est un système autonome de conduite pour *Euro Truck Simulator 2* (ETS2) et *American Truck Simulator* (ATS), écrit en Rust. Il s’appuie sur le plugin de télémétrie du SCS SDK et sur la capture d’écran. Son objectif de conception est la conduite autonome de niveau SAE 4 dans le périmètre simulé.

La fonction première d’ATLAS est **« conduire un camion d’un point A à un point B »**. La gestion de mission — accepter un travail, enchaîner plusieurs missions, atteler et livrer — est une fonction satellite, optionnelle, et non une propriété intrinsèque de la conduite.

## Principes de conception

- **Séparer strictement les processus.** La DLL chargée dans le jeu reste minimale. Le processus externe (EXT) porte l’intelligence, la perception et la commande.
- **Garder la DLL prévisible.** Elle collecte et transmet les données brutes, sans calcul lourd ni allocation non maîtrisée. Le SDK appelle les callbacks de façon synchrone dans le cycle du jeu ; un blocage ou un crash de la DLL peut bloquer ou faire tomber le jeu. Elle ne doit donc rien faire d’autre que le strict nécessaire.
- **Rendre le temps explicite.** Chaque bloc a une fréquence ou un déclencheur, une latence maximale visée et une criticité. Les chiffres ci-dessous sont des budgets/conventions d’architecture, pas des mesures garanties.
- **Découpler événementiel et temps réel.** Le calcul d’itinéraire GPS est événementiel : au départ, puis lors d’une déviation. Le contrôle de trajectoire est temporel et s’exécute en continu à sa fréquence cible.
- **Traiter les watchdogs comme des règles d’architecture.** Toute perte de producteur critique doit conduire à un état dégradé ou sûr, jamais à une attente sans fin.
- **Limiter les dépendances externes.** Privilégier des composants construits par le projet ; garder les interfaces simples afin de pouvoir remplacer les éléments indépendamment.

## Vue d’ensemble

```text
┌──────────────────────── PROCESSUS [DLL] — dans le jeu ──────────────────────┐
│                                                                             │
│  T1 COLLECTE TÉLÉMÉTRIE                                                     │
│  SDK : callbacks synchrones au rythme des frames du jeu (~60 Hz)            │
│  Criticité : MOYENNE                                                        │
│  Émet un échantillon horodaté                                               │
│            │                                                                │
│            ▼                                                                │
│  T2 TRANSMISSION — écriture brute, sans interprétation                     │
│  Criticité : FAIBLE                                                        │
│  Si EXT s'arrête, la DLL continue de collecter et écrase les plus anciens  │
└────────────┬────────────────────────────────────────────────────────────────┘
             │ mémoire partagée : tampon circulaire (ring buffer)
             ▼
┌─────────────────────────── PROCESSUS [EXT] ─────────────────────────────────┐
│                                                                             │
│  P1 INGESTION ──► P2 VISION ──► P3 MONDE INTERNE ──► P4 DÉCISION           │
│  lit, horodate,     capture +      fusion, modèle       itinéraire/GPS      │
│  valide les         détection :     camion + remorque,   événementiel :     │
│  données partagées  voies, feux,    carte interne        départ/déviation  │
│  60 Hz              panneaux,       cadence de décision  Criticité FAIBLE  │
│  < 2 ms             trafic          │                                      │
│                     10–20 Hz        ▼                                      │
│                     < 150 ms       P5 CONTRÔLE DE TRAJECTOIRE               │
│                     Criticité      temporel, 10–20 Hz, consignes            │
│                     MOYENNE        │                                        │
│                     télémétrie     ▼                                        │
│                     seule doit    P6 ACTUATION ──► volant FFB + pédales    │
│                     suffire à      écrit les entrées, < 10 ms               │
│                     conduire       Criticité MAXIMALE                       │
│                                    Watchdog : P5 muet > 200 ms →             │
│                                    maintenir le volant, puis arrêt sûr      │
└─────────────────────────────────────────────────────────────────────────────┘

  Satellites optionnels [OCC]                 Fonctions transversales
  ┌───────────────────────────────┐           ┌───────────────────────────────┐
  │ S1 MISSIONS                   │           │ RECORDER                      │
  │ accepter, atteler, livrer     │           │ enregistre P1→P6 sur disque   │
  │ automatisation lente          │           │ écritures tamponnées, vidage  │
  │ événementielle, secondes      │           │ asynchrone ; ne bloque jamais │
  │ Criticité FAIBLE              │           │ P6                            │
  │ suggère le point B à P4 ;     │           ├───────────────────────────────┤
  │ ne commande jamais la direction│          │ atlas-viewer (binaire unique)│
  └───────────────────────────────┘           │ mode replay : trace, curseur, │
  ┌───────────────────────────────┐           │ avance/retour, vitesses       │
  │ S2 APPRENTISSAGE / REJEU /     │           │ mode live : mémoire partagée,│
  │ CHAOS                          │           │ fenêtre glissante, pause      │
  │ [OCC], hors conduite, sans    │           ├───────────────────────────────┤
  │ contrainte temps réel          │           │ UI / STREAMDECK                │
  └───────────────────────────────┘           │ commandes lentes, secondes    │
                                              └───────────────────────────────┘
```

`[OCC]` désigne un composant optionnel, exécuté hors de la chaîne temps réel de conduite. La mémoire partagée fournit à l’EXT un tampon borné : si le consommateur est absent ou en retard, la collecte de la DLL continue et les données les plus anciennes peuvent être remplacées.

## Propriétés d’exécution

Les latences indiquées sont des maxima visés. « À définir » signale que le budget n’est pas encore arrêté. La criticité décrit l’importance pour une conduite sûre, pas un niveau de certification.

| Bloc | Processus | Fréquence / déclenchement | Latence max visée | Criticité |
|---|---|---|---:|---|
| T1 — Collecte télémétrie | DLL | Callbacks synchrones, environ 60 Hz / frames du jeu | À définir ; callback minimal | Moyenne |
| T2 — Transmission | DLL | À chaque échantillon ; écriture dans le ring buffer | Écriture brute, sans attente bloquante | Faible |
| P1 — Ingestion | EXT | 60 Hz | < 2 ms | Élevée (chaîne de conduite) |
| P2 — Vision | EXT | 10–20 Hz (hypothèse initiale) | < 150 ms de bout en bout | Moyenne ; enrichissement, non requis pour conduire |
| P3 — Monde interne | EXT | Cadence de décision | À définir | Élevée (chaîne de conduite) |
| P4 — Décision / itinéraire GPS | EXT | Au départ et sur déviation ; événementiel | Calcul événementiel, secondes acceptables | Faible |
| P5 — Contrôle de trajectoire | EXT | 10–20 Hz, temporel | À définir ; watchdog P6 à 200 ms | Élevée |
| P6 — Actuation | EXT | À la réception des consignes | < 10 ms | Maximale |
| S1 — Missions | OCC | Événementiel, lent | Secondes | Faible |
| S2 — Apprentissage / rejeu déterministe / chaos | OCC | Hors conduite, à la demande | Aucune contrainte temps réel | Hors chaîne de conduite |
| Recorder | EXT | En continu ; vidage disque asynchrone | Non bloquant pour P6 | Faible pour la conduite ; intégrité utile au diagnostic |
| `atlas-viewer` — live / replay | EXT / hors ligne | Live : fenêtre glissante ; replay : pilotage utilisateur | Non critique | Faible |
| UI / Stream Deck | EXT / interface | Commandes ponctuelles | Secondes | Faible |

## Découplages clés

### DLL et EXT : isolation des pannes

La DLL est un adaptateur mince au SDK SCS : collecte, horodatage et transmission. L’EXT traite les données et décide. Le ring buffer borne l’échange et évite de rendre la collecte dépendante du rythme de traitement externe. Si l’EXT meurt, la DLL continue à collecter et à écraser les échantillons les plus anciens. La DLL ne contient ni planification, ni vision, ni commande.

### Événementiel et temporel : itinéraire et trajectoire

P4 calcule le GPS au démarrage de la conduite, puis seulement en cas de déviation ou d’autre événement pertinent. P5 calcule et met à jour les consignes de trajectoire à cadence régulière. Le calcul d’un nouvel itinéraire ne doit pas interrompre la boucle temporelle de contrôle.

### Watchdogs et état sûr

- **P5 silencieux pendant plus de 200 ms :** P6 maintient le volant, puis déclenche un arrêt sûr. Le comportement exact de transition (durée de maintien et séquence d’arrêt) reste à spécifier et à tester.
- **EXT arrêté :** la DLL continue la collecte ; le ring buffer écrase les données anciennes. La reprise de conduite dépend du watchdog et des mécanismes d’état sûr dans l’EXT/P6.
- **Règle générale :** un bloc temps réel ne doit pas attendre indéfiniment un autre bloc, un fichier disque, l’interface ou une fonction satellite.

## Visualiseur

`atlas-viewer` est un programme unique, avec deux modes et un moteur de rendu 2D ainsi que des structures de données faits maison et partagés.

- **Mode replay :** charge une trace enregistrée, permet de parcourir la chronologie en avant ou en arrière et de régler la vitesse.
- **Mode live :** lit la mémoire partagée et affiche une fenêtre temporelle glissante. C’est une chronologie attachée au présent ; la pause gèle les données disponibles et transforme l’expérience en lecture de type replay.

Garder un seul binaire évite de dupliquer le rendu et le modèle des données. Si le mode live s’avère trop coûteux, le séparer en deux programmes restera trivial grâce aux crates partagées. Il faut mesurer les performances avant de scinder : ne pas préjuger du besoin.

## Décisions ouvertes

- **Fréquence de vision :** 10–20 Hz est une hypothèse de départ. La fréquence réelle dépendra de la méthode de détection retenue et reste à confirmer par mesure.
- **Pipeline télémétrie → monde interne :** la micro-architecture de P1 à P3 (normalisation, fusion, représentation d’état et responsabilités précises) n’est pas encore définie.
- **Budgets restants :** définir et valider les budgets de latence de T1/T2, P3 et P5, ainsi que les comportements sûrs et délais exacts au-delà des seuils de watchdog.

## Feuille de route

> Sections à compléter ultérieurement : contrats de données et formats, architecture détaillée des crates, stratégie de tests et validation, déploiement/configuration, et séquence de démarrage/arrêt.
