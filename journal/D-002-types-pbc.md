# D-002 — Types partagés du format PBC

- Date : 2026-12-28
- Auteurs : assistant IA, à la demande d'Aimé ; relecture d'Aimé et Joel à effectuer
- Statut : proposée
- Branche : `feature/pbc-types`
- Commits concernés : aucun pour cette entrée ; aucun commit ne sera créé par l'assistant

## 1. Contexte

Aimé prépare le format PBC et Joel prépare la machine. Ils ont besoin d'un
vocabulaire commun avant le chargement, le décodage et l'exécution. Les annexes
A.3 et B.4 permettent un saut vers un octet JUMPDEST situé dans un argument :
le programme doit donc conserver le code sous forme d'octets. L'annexe B.3
fixe les types des arguments ; B.5 fixe seize noms de fautes.

## 2. Options envisagées

- Champs publics et instructions représentées par des nombres : simples à
  construire, mais le reste du code pourrait modifier un programme chargé et
  confondre un opcode, un argument et une valeur de pile.
- Programme à champs privés, accès en lecture et enum d'instructions avec
  arguments typés : interface explicite et correspondances exhaustives en Rust,
  au prix de plusieurs types à apprendre. Le futur chargeur construit le programme.
- Liste d'instructions prédécodées comme représentation principale : pratique
  pour parcourir le code, mais ne suffit pas pour le décodage à une position
  arbitraire exigé par A.3. Les octets resteraient nécessaires.

Pour les fautes, dupliquer les noms dans pbc et vm introduirait deux listes à
maintenir. Une enum commune est plus simple ; elle crée cependant une dépendance
de la VM vers ce type exposé par pbc.

## 3. Ce que l'assistant IA a proposé

L'assistant propose Program contenant des constantes i64 et le code brut,
Instruction avec les arguments u8, u16 ou i16 de B.3, et Fault avec les seize
variantes de B.5. Fault implémente Display pour restituer les noms exacts et
std::error::Error sans dépendance supplémentaire.

L'assistant conserve les champs de Program accessibles seulement depuis le
module pbc et ses descendants. Il n'ajoute pas de constructeur public non validant,
de chargeur, de décodeur, de table de gaz ou de moteur sur cette branche.
Instruction est une représentation Rust, pas une sérialisation des octets PBC.

## 4. Ce que nous avons décidé, et pourquoi

Aimé a demandé l'implémentation des types et du journal sans commit. Le code
matérialise la deuxième option pour relecture ; l'équipe n'a pas encore confirmé
qu'elle comprend et adopte ce contrat. Le statut reste donc proposée.

Program ne stocke pas séparément code_len ou const_count : les longueurs des
collections suffisent et évitent des valeurs contradictoires. Les consommateurs
lisent les collections avec constants() et code(). Aucun constructeur public
n'est encore disponible ; il sera apporté par le chargeur validant de la branche
suivante. Joel peut déjà utiliser Instruction et Fault pour préparer la VM.

Vérifications exécutées par l'assistant le 2026-12-28 :

- `cargo fmt --check` : réussi.
- `cargo test` : réussi ; un test d'intégration vérifie les seize chaînes de B.5.
- `cargo clippy -- -D warnings` : réussi, sans diagnostic Clippy sur le code.

Cargo a émis des avertissements de cache : la création de liens physiques ayant
échoué, il a copié les fichiers à la place. Cela n'a pas bloqué les commandes.
Ces contrôles ne prouvent ni le chargement ni l'exécution, absents ici ; la
relecture et la compréhension par les deux membres restent à effectuer.

## 5. Ce qui nous ferait changer d'avis

Revoir l'emplacement de Fault si les dépendances entre modules deviennent
circulaires. Revoir la construction de Program si les tests de Joel nécessitent
des programmes synthétiques avant le chargeur : définir alors ensemble une
construction validante plutôt qu'exposer des champs modifiables. Réviser cette
entrée si les règles de la spécification évoluent.
