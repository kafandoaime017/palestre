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

Il n'y a pas encore de test automatisé dans ce socle : aucune fonction métier
n'est implémentée. Une commande `cargo test` réussie avec zéro test vérifie
seulement que les cibles de test se compilent.
