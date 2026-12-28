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
Le chargeur, le décodeur et la machine ne sont pas encore implémentés ; ce test
ne démontre donc pas la conformité de leur futur comportement.
