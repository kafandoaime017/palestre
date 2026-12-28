# D-010 — Restaurer le monde au niveau du tour, pas dans la VM

- Date : 2026-12-28
- Auteurs : assistant IA, à la demande d'Aimé ; relecture humaine à effectuer
- Statut : proposée
- Branche : feature/arene-minimale
- Commits concernés : `git log -- src/arena.rs tests/arena.rs`

## 1. Contexte

E.2 restaure agent, mémoire et monde après faute, mais conserve gaz, trace et
action tentée, puis retire un point d'énergie. K rend au contraire la mémoire
brute laissée par l'exécution. Une restauration dans la VM ferait diverger K.

## 2. Options envisagées

- Restaurer automatiquement dans l'exécuteur : pratique pour le match, incorrect
  pour le protocole qui doit conserver les écritures antérieures à la faute.
- Prendre un instantané du monde avant le tour et restaurer dans l'arène : simple,
  borné par la grille, mais copie plus de données qu'un journal de modifications.
- Journal transactionnel des écritures : moins de copies, mais chaque mutation
  doit être enregistrée et la mise au point est plus complexe.

## 3. Ce que l'assistant IA a proposé

World::run_turn prend un instantané, appelle le véritable Executor avec un
environnement local, restaure si le résultat contient une faute, puis applique
le coût d'énergie et la mort. Les métadonnées du résultat restent dans TurnReport.
Une coupure d'environnement annule le tour et retourne une erreur locale, sans
inventer de compte-rendu VM. Les tirages déjà consommés ne sont pas remis dans
la suite fournie par l'appelant.

## 4. Ce que nous avons décidé, et pourquoi

Aimé a autorisé l'implémentation et l'intégration. L'assistant matérialise
l'instantané au niveau de l'arène. Le statut reste proposée avant relecture.
Un double de test permettra de prouver restauration, conservation des
métadonnées et coût d'énergie même sur faute, sans prétendre tester une vraie VM.

Les tests locaux de l'arène ont confirmé restauration de la position et de la
mémoire, conservation du compte-rendu et coût d'énergie sur faute. Les erreurs
d'environnement et résultats VM hors contrat restaurent aussi l'instantané.
Un test complémentaire du serveur confirme que K conserve la mémoire brute sur
faute. Après cet ajout, `cargo test --locked` réussit avec 52 tests d'intégration,
et `cargo clippy --locked --all-targets -- -D warnings` réussit également.

## 5. Ce qui nous ferait changer d'avis

Remplacer l'instantané par un journal seulement si une mesure montre un coût
réellement gênant. Les tests de rollback devront passer sans changement observable.
