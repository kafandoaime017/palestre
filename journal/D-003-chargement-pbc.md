# D-003 — Chargement borné et validation du format PBC

- Date : 2026-12-28
- Auteurs : assistant IA, à la demande d'Aimé ; relecture d'Aimé et Joel à effectuer
- Statut : proposée
- Branche : `feature/pbc-chargement`
- Commits concernés : aucun pour cette entrée ; aucun commit demandé

## 1. Contexte

Après les types de D-002, il faut construire Program à partir d'octets ou d'un
fichier. A.1 impose un format exact ; A.2 exige BadHeader pour toute violation,
sans panic ni allocation non bornée. A.3 et B.2 interdisent de confondre ce
chargement avec une validation anticipée des instructions exécutées.

## 2. Options envisagées

- Lire tout le fichier avec std::fs::read puis vérifier : simple, mais la lecture
  peut allouer une quantité non bornée avant d'avoir examiné les tailles.
- Lire le flux avec une limite de taille maximale plus un octet, puis valider
  l'en-tête et la taille exacte avant d'allouer les constantes et le code : un
  tampon supplémentaire, mais lecture bornée et un seul validateur réutilisable.
- Analyser directement chaque champ depuis le flux : moins de copie, mais la
  gestion des lectures partielles, de l'EOF et des erreurs se mêle au format.

Pour les erreurs, tout convertir en BadHeader masquerait les problèmes d'accès
au fichier. Un type LoadError distinct peut conserver l'erreur système, sans
ajouter une dix-septième variante à Fault.

## 3. Ce que l'assistant IA a proposé

L'assistant propose Program::from_bytes, Program::from_reader et
Program::from_file. from_reader limite les lectures à 98308 octets : maximum
PBC de 98307, plus un octet permettant de constater un dépassement. from_file
réutilise ce chemin, sans faire confiance à la taille annoncée par le système.

Le validateur décode les nombres en big-endian, vérifie les bornes et la longueur
exacte, puis construit Program. Il conserve le code brut, même s'il contient un
opcode inconnu ou un argument incomplet. Les erreurs d'E/S restent dans LoadError,
alors que from_bytes renvoie uniquement Fault::BadHeader en cas de format invalide.

## 4. Ce que nous avons décidé, et pourquoi

Aimé a autorisé l'implémentation et le journal sans commit. Le code matérialise
la deuxième option ; compréhension et adoption par l'équipe restent à confirmer.
Le statut est proposée pour ne pas attribuer une validation humaine non réalisée.

Les champs constants et code restent accessibles en lecture. Les anciens types
Instruction et Fault sont conservés sans changement. Les limites sont définies
dans le chargeur ; leur emplacement pourra être revu si un autre module en a besoin.

Vérifications exécutées par l'assistant le 2026-12-28 :

- `cargo fmt`, puis `cargo fmt --check` : formatage appliqué et vérifié.
- `cargo test` : 13 tests d'intégration réussis, dont 12 nouveaux pour le chargement.
- `cargo clippy --all-targets -- -D warnings` : réussi.

Les tests couvrent les entiers signés big-endian et leurs extrêmes, chaque préfixe
tronqué d'un exemple, les octets supplémentaires, les champs invalides et les
tailles maximales. Ils confirment l'acceptation d'un code incorrect au chargement,
les lectures partielles, la distinction des erreurs système et l'arrêt après
98308 octets même pour un flux infini. Les cas du corpus sont chargés ou refusés
selon leur marqueur load_error ; aucun test d'exécution n'est revendiqué.

Cargo a signalé un repli vers la copie des fichiers du cache de compilation,
sans bloquer les commandes. Aucun bug fonctionnel n'a été observé pendant ces
vérifications ; elles ne constituent pas une campagne de fuzzing ni une preuve
universelle d'absence de panic. La relecture humaine reste à effectuer.

## 5. Ce qui nous ferait changer d'avis

Revoir le tampon intermédiaire si une mesure démontre un coût gênant, sans perdre
la borne de lecture ni les vérifications. Revoir LoadError si l'interface CLI ou
le protocole impose un autre regroupement, en conservant la distinction entre
erreur système, faute PBC et erreur de protocole. Documenter les contre-exemples
ou bugs effectivement rencontrés plutôt que d'inventer une validation rétroactive.
