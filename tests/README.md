# Tests de l'équipe

Ce dossier accueillera vos tests d'intégration : des tests qui vérifient que
plusieurs parties du programme fonctionnent ensemble. Ils seront écrits dans des
fichiers `.rs` et lancés avec `cargo test`.

Les tests unitaires, qui vérifient une petite partie isolée, pourront être écrits
directement dans le module Rust concerné, dans un bloc `#[cfg(test)] mod tests`.

Le dossier `corpus/` contient les cas fournis par le professeur : conservez-les
comme références et ne modifiez pas les résultats attendus pour faire passer votre code.
Le script `scripts/demo-exec.py` servira lorsque la commande `palestre exec`
sera implémentée. Il ne remplace pas vos tests Rust.

`pbc_fault_names.rs` vérifie les seize noms de faute exigés par B.5.
`pbc_loading.rs` vérifie le chargement : en-tête, bornes, entiers big-endian,
fichiers tronqués, tailles maximales, lectures partielles, erreurs d'E/S et
limitation des lectures à la taille maximale plus un octet.
Il teste aussi le chargement des fichiers du corpus selon leur indication
`load_error` dans `case.toml`, sans prétendre exécuter leurs instructions.

Pour lancer uniquement ces tests :

```powershell
cargo test --test pbc_loading
```

`pbc_decoding.rs` vérifie les 43 instructions et leurs tailles d'après B.3,
la classification des 256 octets possibles comme opcodes, les arguments big-endian,
les troncatures et les positions hors du code. Il vérifie aussi le décodage à une
position située au milieu d'un argument, sans examen du code qui précède.

```powershell
cargo test --test pbc_decoding
```

La machine n'est pas encore implémentée. Ces tests ne remplacent ni les tests
d'exécution à venir, ni une campagne de fuzzing sur des entrées arbitraires.

Autres suites :

- protocol_messages.rs : cadrage TCP, JSON, bornes et validation des champs.
- protocol_sessions.rs : sessions et rappels, avec un double de VM explicite ;
  inclut une vraie socket locale et la mémoire brute conservée sur faute.
- cli.rs : tests du véritable binaire (aide, inspect, erreurs et absence de VM).
- arena.rs : capteurs, actions, restauration du tour, énergie et départage.

Les doubles ne prouvent pas la conformité de la future VM. Le script du professeur
devra encore être exécuté contre exec après raccordement de celle-ci.
