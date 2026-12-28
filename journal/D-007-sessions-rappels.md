# D-007 — Sessions et rappels séparés de la VM

- Date : 2026-12-28
- Auteurs : assistant IA, à la demande d'Aimé ; relecture humaine à effectuer
- Statut : proposée
- Branche : feature/protocole-sessions
- Commits concernés : `git log -- src/protocol/server.rs`

## 1. Contexte

K.4 impose Greeting, Idle et Executing. K.6 interdit RESULT si un rappel n'a pas
abouti. Chaque EXEC fournit sa mémoire et son budget ; le serveur n'a pas de monde.

## 2. Options envisagées

- Écrire la VM dans le serveur : permettrait de tout lancer, mais mélange le
  travail de Joel et le protocole et rendrait les tests plus difficiles à isoler.
- Fournir un trait Executor et des rappels synchrones : serveur testable avec un
  double de test explicite, puis raccordement de la vraie VM sans changer K.

## 3. Ce que l'assistant IA a proposé

Une table bornée à 16 programmes par connexion, identifiants décimaux opaques,
SHA-256 des octets soumis via sha2 et serveur TCP séquentiel. Les rappels
attendent uniquement leur réplique et marquent la connexion inutilisable après
échec. Les erreurs récupérables de K.8 conservent les programmes chargés.

## 4. Ce que nous avons décidé, et pourquoi

Aimé a autorisé l'implémentation et l'intégration. L'assistant prépare la deuxième
option ; la validation humaine reste à effectuer. Le serveur requiert un vrai
Executor : aucun interpréteur de remplacement n'est livré ni revendiqué.
Le double des tests ne prétend pas interpréter le bytecode.

Vérifications locales : 8 tests réussis, dont sessions réutilisées, erreurs
récupérables, rappels ordonnés et absence de RESULT après coupure. Un test utilise
une vraie socket locale. Son premier essai était interdit par le bac à sable
(Windows 10013) ; la relance autorisée hors bac à sable a réussi. Clippy a
signalé un import de test inutilisé, retiré avant la relance réussie avec
`cargo clippy --locked --all-targets -- -D warnings`.

## 5. Ce qui nous ferait changer d'avis

Revoir le contrat Executor si l'intégration réelle révèle un besoin absent.
Conserver la distinction faute VM / coupure d'environnement : inventer un RESULT
après une coupure changerait le protocole observable.
