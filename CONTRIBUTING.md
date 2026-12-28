# Travailler à deux sur Palestre

## Où commencer

Le binaire propose l'aide, la version et inspect. PBC, protocole TCP et terrain
local sont implémentés. Le serveur et le terrain utilisent le contrat Executor ;
la vraie machine de Joel reste à développer dans src/vm/. exec n'est pas activé
dans main tant que cette machine n'est pas fournie. Les dépendances ajoutées sont
serde, serde_json et sha2, toutes autorisées par le sujet.

Commencer par `docs/COMPRENDRE-AIME.md` pour les explications simples et
`docs/REPRISE-JOEL.md` pour le raccordement exact.
Le sujet du professeur reste dans `README.md` ; les règles techniques qui font
foi restent dans `SPEC-PBC-v1.md`.

| Emplacement | Rôle |
| --- | --- |
| `Cargo.toml` | Nom, version, édition Rust et dépendances du projet. |
| `Cargo.lock` | Versions résolues par Cargo ; à conserver dans Git pour cette application. |
| `src/main.rs` | Point d'entrée du binaire ; point de raccordement de la vraie VM. |
| `src/cli.rs` | Aide, version, inspect et préparation de exec. |
| `src/execution.rs` | Contrats Executor et Environment, résultats et actions. |
| `src/arena.rs` | Terrain, capteurs, actions et gestion atomique d'un tour. |
| `src/lib.rs` | Déclare les modules utilisables par le binaire et les tests. |
| `src/pbc/mod.rs` | Expose les types Program, Instruction et Fault aux autres modules. |
| `src/pbc/program.rs` | Constantes et code brut, accessibles en lecture. |
| `src/pbc/loader.rs` | Validation des octets et lecture bornée des fichiers ou flux. |
| `src/pbc/decoder.rs` | Reconnaissance d'une instruction à une position donnée du code. |
| `src/pbc/instruction.rs` | Instructions et types de leurs arguments immédiats. |
| `src/pbc/fault.rs` | Seize fautes normatives et leur affichage exact. |
| `src/vm/mod.rs` | Future exécution : pile, mémoire, instructions, gaz et fautes. |
| `src/protocol/` | Trames, JSON, sessions, rappels et serveur TCP séquentiel. |
| `tests/` | Futurs tests d'intégration de l'équipe. |
| `journal/` | Propositions, décisions, révisions et abandons documentés. |
| `corpus/` | Cas de conformité fournis par le professeur. |
| `scripts/demo-exec.py` | Client de test fourni, utilisable quand exec fonctionnera. |
| `target/` | Fichiers générés par Cargo ; ignorés par Git. |

## Répartition initiale proposée

- Aimé : démarrer le chargement, la validation et le décodage dans `src/pbc/`,
  avec leurs tests et décisions documentées.
- Joel : démarrer l'exécution dans `src/vm/` (pile, mémoire, instructions, gaz
  et fautes), avec ses tests et décisions documentées.
- Ensemble : définir les types partagés avant de coder, relire les changements,
  puis développer le protocole et la démonstration de match.

Cette répartition organise le démarrage ; les responsabilités peuvent tourner.
Chacun doit comprendre le code de l'autre pour la soutenance.
Le terrain est prêt ; la vraie VM, les agents et la boucle de match complète
restent à développer. Voir le guide de reprise de Joel.

Avant de travailler séparément, relisez ensemble le contrat proposé dans
`journal/D-002-types-pbc.md`. Joel peut importer les types avec
`use palestre::pbc::{Fault, Instruction, Program};` depuis un test d'intégration,
ou `use crate::pbc::{Fault, Instruction, Program};` depuis un module de la bibliothèque.
Program expose `constants()` et `code()` en lecture. Il se construit maintenant
avec `Program::from_bytes(&octets)`, `Program::from_file(chemin)` ou
`Program::from_reader(flux)`. Le premier renvoie `Result<Program, Fault>` ; les
deux autres renvoient `Result<Program, LoadError>` pour distinguer l'erreur d'E/S
de BadHeader. Voir `journal/D-003-chargement-pbc.md`.

`program.decode_at(pc)` renvoie `Result<Instruction, Fault>`. Les erreurs possibles
sont PcOutOfRange, BadOpcode et Truncated, dans cet ordre. Après décodage, la
machine devra prélever le gaz puis exécuter l'instruction. Si aucun saut réussi
ni arrêt ne change le déroulement, elle avancera pc de `instruction.byte_len()`.
Le décodeur n'avance pas pc et n'exécute rien. Il ne valide pas les constantes,
les capteurs, les actions ou les cibles de saut. Exemple de lecture :

```rust
// Dans une fonction qui dispose déjà d'un Program et renvoie un Result :
let instruction = program.decode_at(pc)?;
let taille = instruction.byte_len();
// Joel ajoutera le gaz, l'exécution et la mise à jour de pc dans la VM.
```

Voir `journal/D-004-decodage-local.md`. Confirmez ou révisez l'interface ensemble.

## Commandes de départ

Dans un terminal ouvert à la racine du dépôt :

```powershell
cargo run
cargo check
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

- `run` compile puis lance le programme.
- `check` vérifie le code sans produire le programme final.
- `test` lance les tests PBC, protocole, CLI et arène (avec un test TCP local).
- `fmt --check` vérifie la présentation du code ; `cargo fmt` la corrige.
- `clippy` recherche les avertissements de qualité ; ils doivent être corrigés.

## Git, simplement

Chacun travaille dans sa propre copie du même dépôt distant GitHub. La branche
commune est master.
Ne partagez pas un même dossier de travail synchronisé pour coder simultanément.

Ce dépôt sert de socle commun. La branche commune conserve la base validée ;
chacun crée ses branches de travail à partir de celle-ci. Les noms suggérés sont
`aime/chargement-pbc` et `joel/execution-vm` pour les premières tâches.
N'utilisez pas une branche personnelle unique pour tout le projet : une branche
par tâche rend les changements plus faciles à relire et à fusionner.

Une fois le socle partagé et une branche commune choisie :

1. Partir d'une branche commune à jour, avec un dossier de travail propre.
2. Créer une branche de travail : `git switch -c aime/chargement-pbc` pour Aimé
   ou `git switch -c joel/execution-vm` pour Joel, par exemple.
3. Faire un changement limité et les vérifications adaptées.
4. Ajouter les fichiers concernés avec `git add <chemin>`, puis créer un commit
   avec `git commit -m "Décrit le changement"`.
5. Envoyer la branche au dépôt distant et faire relire par l'autre avant fusion.

Utilisez chacun votre propre identité Git. Faites des commits qui reflètent le
travail réel. Évitez de modifier simultanément le même fichier ; prévenez l'autre
avant de changer les types ou fonctions qu'il utilise.

## Journal et contraintes

Copier `journal/MODELE.md` dans un fichier `journal/D-xxx-sujet.md` pour une vraie
décision. Écrire les échanges et vérifications réels, pas une histoire inventée.
Le modèle ne compte pas comme décision et la proposition D-001 reste à discuter.

Le sujet impose notamment : Rust 2021 ou 2024, pas de code unsafe, pas d'async,
pas de panic dans le moteur ni le décodeur, et des dépendances limitées à la liste
autorisée. Les détails et exceptions se lisent dans le sujet.

La CI GitHub lance fmt, Clippy et les tests sous Windows et Linux à chaque push
et pull request. Voir .github/workflows/ci.yml et journal/D-005-ci.md.
