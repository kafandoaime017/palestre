# D-004 — Décoder une instruction à la position demandée

- Date : 2026-12-28
- Auteurs : assistant IA, à la demande d'Aimé ; relecture d'Aimé et Joel à effectuer
- Statut : proposée
- Branche : `feature/pbc-decodage`
- Commits concernés : aucun pour cette entrée ; aucun commit demandé

## 1. Contexte

Le chargeur de D-003 fournit constantes et code brut. Joel doit maintenant
reconnaître l'instruction au compteur ordinal pc avant de prélever son gaz.
B.2 impose l'ordre PcOutOfRange, BadOpcode, Truncated, puis seulement gaz et
exécution. A.3 permet de commencer à n'importe quel octet, y compris au milieu
d'un argument antérieur. B.3 fixe les 43 opcodes et les types des arguments.

## 2. Options envisagées

- Prédécoder tout le programme et stocker une liste d'instructions : accès facile
  à une liste, mais les positions arbitraires de A.3 nécessiteraient encore le
  code brut et une autre stratégie. Des erreurs pourraient être levées trop tôt.
- Décoder localement avec un match sur l'opcode et des lectures bornées : pas
  d'allocation, pas de contexte précédent, et correspondance lisible avec B.3.
  Les métadonnées de taille doivent être maintenues avec les variantes.
- Définir une table générique ou une macro décrivant les opcodes : limite les
  répétitions, mais ajoute une abstraction à expliquer et à modifier en soutenance.

Retourner instruction et taille dans une structure permettrait un seul résultat,
mais dupliquerait une information dérivable de l'instruction. Un enum seul avec
une méthode byte_len évite les couples instruction/taille incohérents.

## 3. Ce que l'assistant IA a proposé

L'assistant propose Program::decode_at(pc) -> Result<Instruction, Fault>,
implémenté par un match explicite, et Instruction::byte_len() pour la taille.
Les arguments u16 et i16 sont lus en big-endian ; les arguments de pile restent
à la charge de la VM. Les lectures utilisent des sous-tranches vérifiées et
ne font pas d'addition de pc susceptible de déborder.

Les constantes, capteurs, actions et destinations de saut ne sont pas validés
ici. Le gaz n'est pas consommé par le décodeur. L'assistant propose des tests
contre la table normative, les arguments limites, les troncatures, les positions
arbitraires et un JUMPDEST contenu dans l'argument d'une autre instruction.

## 4. Ce que nous avons décidé, et pourquoi

Aimé a autorisé cette implémentation sans commit. Le code matérialise la deuxième
option pour relecture ; l'équipe n'a pas encore confirmé sa compréhension et
son adoption. Le statut reste proposée.

byte_len utilise un match exhaustif : une future variante devra être prise en
compte explicitement. Les tailles ne sont pas des déplacements de saut : Joel
devra encore calculer et vérifier les sauts selon B.4. Les types et le chargeur
existants restent compatibles ; aucune instruction n'est exécutée ici.

Vérifications exécutées par l'assistant le 2026-12-28 :

- `cargo fmt`, puis `cargo fmt --check` : formatage appliqué et vérifié.
- `cargo test` : 22 tests d'intégration réussis, dont 9 nouveaux pour le décodage.
- `cargo clippy --all-targets -- -D warnings` : réussi.

Les nouveaux tests couvrent les 43 opcodes et tailles de B.3, la classification
des 256 octets possibles comme opcodes, toutes les valeurs d'argument u8, les
bornes et l'ordre big-endian des arguments u16 et i16, ainsi que chaque troncature
d'argument. Ils vérifient pc hors du code (y compris usize::MAX), le décodage
d'un JUMPDEST à l'intérieur d'un argument et l'absence de validation prématurée
des constantes, actions, capteurs et sauts. Le parcours d'une petite suite
d'instructions confirme l'utilisation de byte_len pour ignorer les arguments.

Cargo a signalé un repli vers la copie des fichiers du cache de compilation,
sans bloquer les commandes. Aucun bug fonctionnel n'a été observé pendant ces
vérifications ; elles ne constituent pas une campagne de fuzzing ni une preuve
de conformité de la future VM. La relecture humaine reste à effectuer.

## 5. Ce qui nous ferait changer d'avis

Revoir la représentation si les évolutions d'instructions rendent le match trop
difficile à maintenir, avec un cas concret avant d'ajouter une abstraction.
Déplacer les métadonnées dans une table commune si une divergence est observée
entre décodage, taille et futurs outils. Préserver dans tous les cas le décodage
local sans allocation et l'ordre observable des erreurs.
