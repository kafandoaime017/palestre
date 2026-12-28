# D-006 — Trames TCP et messages de l'annexe K

- Date : 2026-12-28
- Auteurs : assistant IA, à la demande d'Aimé ; relecture humaine à effectuer
- Statut : proposée
- Branche : feature/protocole-messages
- Commits concernés : `git log -- src/protocol`

## 1. Contexte

Le sujet permet TCP binaire ou fichiers texte. Windows natif est l'environnement
de développement. La VM de Joel n'existe pas encore ; les messages et transports
peuvent néanmoins être développés et testés indépendamment.

## 2. Options envisagées

- Fichiers/FIFO : conversations lisibles mais tubes POSIX moins adaptés à Windows.
- TCP séquentiel : une seule connexion à la fois, conforme et portable.
- Deux transports ou serveur concurrent : davantage de cas à maintenir avant le MVP.

## 3. Ce que l'assistant IA a proposé

TCP séquentiel, trames écrites à la main, limite de longueur contrôlée avant
allocation. serde/serde_json pour les charges JSON et sha2 pour l'empreinte
normative des octets soumis : ces dépendances sont autorisées par le sujet.
Une interface Environment/Executor séparera le protocole de la VM de Joel.

## 4. Ce que nous avons décidé, et pourquoi

Aimé a autorisé l'implémentation et l'intégration. L'assistant prépare TCP seul,
les types de messages et les contrôles de trames. La décision reste proposée
pour relecture ; aucun serveur concurrent ni transport FIFO n'est revendiqué.
Les tests distingueront EOF propre, trame tronquée et trame malformée.

Premier obstacle réellement observé : Rust a refusé `Self::Error` dans
TryFrom<u8> pour MessageType, car l'enum comporte aussi une variante Error.
Le retour a été explicité en `Result<Self, FrameError>` pour lever l'ambiguïté.

Vérifications locales : 7 tests de messages/cadrage réussis et
`cargo clippy --locked --all-targets -- -D warnings` réussi. Cargo a résolu les
dépendances depuis son cache ; aucune bibliothèque hors de la liste autorisée.

## 5. Ce qui nous ferait changer d'avis

Ajouter le transport texte si un besoin d'interopérabilité l'exige, en conservant
les mêmes règles de session et d'exécution. Ajouter la concurrence seulement
après le MVP et avec un ADR et des tests dédiés.
