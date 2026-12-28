# D-008 — CLI utilisable sans masquer l'absence de VM

- Date : 2026-12-28
- Auteurs : assistant IA, à la demande d'Aimé ; relecture humaine à effectuer
- Statut : proposée
- Branche : feature/cli-exec
- Commits concernés : `git log -- src/cli.rs src/main.rs`

## 1. Contexte

Aimé veut remettre un socle utilisable à Joel. La commande exec et le serveur
peuvent être raccordés, mais aucune VM réelle n'existe dans le dépôt.

## 2. Options envisagées

- Fournir un exécuteur fictif au binaire : afficherait des résultats sans exécuter
  le bytecode et donnerait une fausse impression de conformité.
- Refuser exec tant qu'aucun Executor n'est fourni, tout en proposant une commande
  inspect fonctionnelle : limite visible et raccordement explicite pour Joel.
- Reporter toute la CLI : évite le point de raccordement mais prive l'équipe
  d'un outil de chargement déjà possible.

## 3. Ce que l'assistant IA a proposé

La deuxième option : aide, version, inspect et exec --listen. Un petit parseur
manuel suffit pour ces commandes et conserve les chemins non Unicode via OsString.
Le serveur s'exécute quand la fonction CLI reçoit Some(executor), sinon exec
échoue avant d'ouvrir un port, avec une explication claire.

## 4. Ce que nous avons décidé, et pourquoi

Aimé a autorisé l'implémentation et l'intégration. L'assistant prépare l'interface
et laisse main sans VM. Joel remplacera None par son véritable exécuteur.
La validation humaine reste à effectuer ; le statut reste proposée. Le CLI
ne revendique pas encore une exécution de l'annexe K depuis le binaire livré.

Vérifications locales : 4 tests du véritable binaire réussis (aide/version,
inspect valide et invalide, arguments incorrects, refus explicite sans VM),
ainsi que `cargo clippy --locked --all-targets -- -D warnings`.

## 5. Ce qui nous ferait changer d'avis

Utiliser clap si les options se multiplient. Activer exec seulement quand les
tests d'intégration de la VM et le corpus confirment l'exécution réelle.
