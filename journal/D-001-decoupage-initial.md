# D-001 — Proposition de découpage initial

- Date : 2026-12-28
- Auteurs : proposition rédigée par l'assistant IA ; membres de l'équipe à renseigner après discussion
- Statut : proposée
- Commits concernés : aucun à ce stade ; fichiers du socle non commités

## 1. Contexte

L'équipe souhaite préparer un socle pour deux personnes, sans développer la
machine. Le sujet distingue le format PBC, l'exécution et le protocole.

## 2. Options envisagées

- Une seule application avec tous les modules dans le binaire : peu de fichiers
  de départ, mais les tests d'intégration externes ne peuvent pas importer
  directement ses modules comme une bibliothèque.
- Un seul paquet Cargo avec un binaire et une bibliothèque : le binaire reste
  le point d'entrée ; les modules sont importables par les tests d'intégration.
  Il faut expliquer le rôle supplémentaire de `lib.rs` aux deux membres.
- Plusieurs paquets dans un workspace : frontières plus fortes, mais davantage
  de configuration et d'interfaces à gérer pour ce démarrage à deux.

## 3. Ce que l'assistant IA a proposé

L'assistant a proposé un paquet unique avec `main.rs`, `lib.rs` et les modules
`pbc`, `vm` et `protocol`, accompagnés d'un guide de contribution et d'un modèle
de décision. La création du socle a été autorisée dans la conversation.
Les modules sont vides ; aucune API métier n'a été définie.

## 4. Ce que nous avons décidé, et pourquoi

La proposition n'a pas encore été discutée et adoptée par les deux membres.
Le socle matérialise la deuxième option pour permettre cette discussion sur des
fichiers concrets. L'équipe doit compléter ici son avis, les vérifications
qu'elle a effectuées et les auteurs réels avant de déclarer la décision adoptée.

## 5. Ce qui nous ferait changer d'avis

Revoir ce découpage si les premières interfaces obligent pbc et vm à dépendre
l'un de l'autre, ou si un besoin concret de compilation indépendante apparaît.
Noter le problème observé et la date avant de réviser la proposition.
