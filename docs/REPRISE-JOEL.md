# Reprendre le socle côté Joel

## Récupérer la base commune

Dans votre propre copie du dépôt, après avoir enregistré votre travail en cours :

```powershell
git fetch origin
git switch master
git pull --ff-only
git switch -c feature/vm-pile
cargo test --locked
```

Ne pas réinitialiser une branche contenant du travail non partagé. Si votre
branche VM existe déjà, fusionner master dedans après avoir enregistré ce travail.

## Ce qui est prêt

- PBC : types, chargement borné et décodage des 43 instructions.
- Protocole : trames binaires TCP, JSON, sessions, empreintes et rappels.
- Serveur séquentiel : disponible dans `protocol::server`, exige un Executor réel.
- CLI : aide, version, inspect fonctionnels ; exec raccordable mais désactivé
  tant que main fournit None comme exécuteur.
- Arène : terrain à deux agents, capteurs, actions et gestion d'un tour atomique.
- CI GitHub : tests, fmt et Clippy sur Linux et Windows.

Les tests du serveur et de l'arène utilisent des doubles explicites. Leur réussite
ne démontre pas encore l'exécution du corpus dans une vraie VM.

## VM : premières piles implémentées

`vm::DataStack` fournit une pile LIFO de 64 `i64` ; `vm::CallStack` fournit
une pile LIFO de 16 adresses de retour (`usize`, comme `pc`). Les deux renvoient
les fautes normatives de débordement à l'ajout et de retrait à vide.

## Ce qui reste à développer côté VM

`vm::Vm::run` applique déjà l'ordre B.2 pour `HALT`, `CONST`, `PUSHI16`,
les manipulations de pile, les calculs, comparaisons, opérations bit à bit et
accès mémoire, ainsi que `JMP`, `JZ`, `JNZ`, `JMPX`, `JUMPDEST`, `CALL`,
`CALLX`, `RETURN`, `GAS` et `TRACE`. Les destinations de saut suivent B.4,
les appels ont une pile bornée, et les boucles épuisent leur budget de gaz.
`CONSTX`, `SENSE`, `ACT` et `RAND` restent à implémenter. Les instructions non
prises en charge sont signalées par `VmError`; la VM ne satisfait pas encore le
contrat `Executor`.

1. Implémenter `CONSTX` et les capteurs/actions/hasard via `Environment`, sans monde ni réseau dans la VM.
2. Raccorder le contrat `Executor` avec la mémoire fournie par l'appelant et le résultat complet.
3. Tester la conformité et intégrer le corpus public, puis ajouter des cas supplémentaires.

La VM est en cours de développement ; le sous-ensemble d'instructions pris en charge est documenté ci-dessus.

## Contrat exact à implémenter

Importer depuis `crate::execution` : Executor, Environment, EnvironmentError,
ExecutionResult, ActionKind et ActionAttempt. Importer Program, Instruction et
Fault depuis `crate::pbc`.

La méthode Executor::execute reçoit :

- un `&Program` ;
- une mémoire initiale `[i64; 256]` ;
- un budget `u16` strictement positif ;
- un `&mut dyn Environment`.

Elle renvoie `Result<ExecutionResult, EnvironmentError>`.

Le début de chaque exécution réinitialise pc et les deux piles. Ne pas conserver
la mémoire d'une exécution précédente dans la VM : elle vient de l'appelant.

`program.decode_at(pc)` retourne l'instruction, sans avancer pc ni consommer de
gaz. `instruction.byte_len()` donne sa taille encodée. Le gaz doit être prélevé
après le décodage et avant l'effet de l'instruction. Un saut réussi remplace
l'avancement normal ; HALT arrête même si des octets restent après lui.

## Rappels et erreurs

- `environment.sense(k)` fournit la valeur ou une faute VM.
- Convertir l'identifiant d'action avec `ActionKind::try_from(k)` avant d'appeler
  `environment.act(kind, arg)`. La VM contrôle notamment la pile et AlreadyActed.
- `environment.rand()` fournit le tirage choisi par l'environnement.
- EnvironmentError::Fault(fault) doit terminer l'exécution et être inscrit dans
  ExecutionResult.fault avec l'état et le gaz déjà produits.
- EnvironmentError::Disconnected doit être propagé : aucun résultat n'est valide.

ExecutionResult contient la mémoire brute, gas_used, fault, act et trace. Sur une
faute normale, renvoyer Ok(resultat) avec fault renseigné, et non Err(Fault).
Le serveur vérifie quelques bornes de sortie, mais ne remplace pas les contrôles VM.

## Où raccorder la VM

Dans main.rs, créer la vraie VM puis remplacer None dans l'appel à cli::run par
Some(&mut cette_vm). Le nom concret de ce type est à choisir par Joel ; aucun
type Vm fictif n'a été ajouté au dépôt.

Le serveur peut aussi être appelé directement avec
`protocol::server::serve_tcp("127.0.0.1:9000", &mut cette_vm)`.

Après raccordement :

```powershell
cargo run -- exec --listen 127.0.0.1:9000
```

Puis, depuis un autre terminal (Python 3.11+) :

```powershell
python scripts/demo-exec.py --connect 127.0.0.1:9000 check corpus/
```

Cette dernière commande ne peut pas réussir tant que la VM manque.

## Brancher le match

World::new crée le terrain. Les agents exposés par agents() sont triés par ID.
Pour chaque tour t à partir de 1, appeler World::run_turn pour chaque agent vivant,
en ordre d'ID, avec son propre programme et la vraie VM.
Tester World::finished seulement après le passage de tous les agents du tour.
World::winner départage carried puis energy, et rend None en cas d'égalité.

World::run_turn conserve la mémoire entre les tours, restaure le monde et la
mémoire sur faute, retire ensuite l'énergie du tour et gère la mort. Son rapport
conserve gaz, trace et action tentée. Il exige une suite de tirages fournie par
l'appelant ; une suite épuisée interrompt le tour sans compte-rendu inventé.

Il reste à écrire les deux agents PBC, la boucle complète du match et la commande
ou le script de démonstration reproductible. Il n'y a pas d'interface graphique.

## Vérifications et décisions

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Le test de socket utilise seulement 127.0.0.1 sur un port éphémère. Un bac à sable
interdisant les sockets devra autoriser ce test plutôt que le masquer.

Relire les ADR D-002 à D-010 avec Aimé. Ils sont proposés et rapportent le travail
de l'IA honnêtement ; compléter votre compréhension et votre avis avant adoption.
