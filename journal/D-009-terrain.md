# D-009 — Terrain local et capteurs d'arène

- Date : 2026-12-28
- Auteurs : assistant IA, à la demande d'Aimé ; relecture humaine à effectuer
- Statut : proposée
- Branche : feature/arene-minimale
- Commits concernés : `git log -- src/arena.rs`

## 1. Contexte

Aimé prépare le terrain de la démonstration ; Joel préparera les agents et la
machine. E.3 et E.4 fixent capteurs, actions et ordre des directions.

## 2. Options envisagées

- Grille et règles dans la VM : mélange les calculs PBC et le monde, incompatible
  avec le serveur sans monde de K.1.
- Monde séparé implémentant Environment : mêmes demandes côté VM, réponses locales
  ou distantes selon le contexte. Coût : définir et tester ce contrat.

## 3. Ce que l'assistant IA a proposé

Un monde à deux agents, grille de cellules (mur/ressource), capteurs 0 à 13 et
actions MOVE/TAKE/DROP/EAT. Le hasard est fourni comme suite de valeurs par
l'appelant, sans générateur caché. La grille est bornée à 65536 cellules, choix
de configuration locale et non limite du format PBC. Les agents sont triés par ID.

## 4. Ce que nous avons décidé, et pourquoi

Aimé a autorisé l'implémentation et l'intégration. L'assistant prépare le monde
séparé ; adoption humaine à confirmer. Le terrain n'est pas un interpréteur et
ne fournit pas encore une partie réelle sans la VM et les agents de Joel.
Le nombre maximal de tours et eat_rate sont configurables ; le défaut suggéré
par le sujet est respectivement 500 et 10.

Vérifications locales : 10 tests d'arène réussis et Clippy tous targets réussi.
Ils couvrent les capteurs, masques, murs, agents morts, ressources, coût de MOVE,
une seule action par tour, tirages fournis, mort, départage et bornes de configuration.

## 5. Ce qui nous ferait changer d'avis

Étendre la représentation si une démonstration exige davantage d'agents ou une
grille plus grande. Préserver la sémantique des capteurs et le budget mémoire borné.
