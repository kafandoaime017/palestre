# Comprendre le code d'Aimé

## L'idée générale

Un robot possède un fichier d'instructions. Ton code prépare ce fichier,
reconnaît les instructions et fournit le monde ou les échanges réseau. La VM de
Joel effectuera les opérations.

```text
Fichier .pbc → chargeur → Program → décodeur → Instruction → VM de Joel
                                                              ↕
                                                        Environment
                                                     /             \
                                            terrain local      client TCP
```

## Lire les fichiers dans cet ordre

| Fichier | Ce qu'il fait |
| --- | --- |
| src/pbc/program.rs | La boîte Program contient des constantes et du code brut. |
| src/pbc/instruction.rs | La liste des ordres reconnus et la taille de chacun. |
| src/pbc/fault.rs | Les seize fautes possibles, avec leur nom exact. |
| src/pbc/loader.rs | Vérifie le format du fichier avant de créer Program. |
| src/pbc/decoder.rs | Reconnaît un ordre à une position donnée. |
| src/pbc/mod.rs | Rend ces éléments accessibles depuis le module pbc. |
| src/execution.rs | Le contrat commun pour la VM et son environnement. |
| src/protocol/frame.rs | Lit et écrit les enveloppes des messages TCP. |
| src/protocol/messages.rs | Décrit les informations JSON et les vérifie. |
| src/protocol/server.rs | Organise la conversation et attend les réponses aux rappels. |
| src/cli.rs | Comprend les commandes tapées dans le terminal. |
| src/main.rs | Démarre le programme et affiche les erreurs éventuelles. |
| src/arena.rs | Terrain, agents, ressources, capteurs, actions et annulation d'un tour. |
| .github/workflows/ci.yml | Demande à GitHub de lancer les vérifications automatiquement. |

Les fichiers sous tests/ vérifient ces comportements avec des exemples et des
cas limites. Les décisions et leurs alternatives sont dans journal/.

## Le chargeur et le décodeur ne font pas le même travail

Le chargeur vérifie l'emballage : signature PBC1, version, tailles et contenu exact.
Il accepte un fichier bien formé même si son code contient des instructions qui
feront une erreur plus tard. Il ne peut pas lire un fichier énorme sans limite.

Le décodeur regarde un ordre à la fois. Par exemple 02 00 05 signifie PushI16(5).
Il répond que l'ordre occupe trois octets. Il ne met pas encore 5 sur une pile.

## Que veulent dire les mots Rust ?

- struct : une boîte avec plusieurs informations, comme Program.
- enum : une liste de possibilités, comme Add ou PushI16(5).
- Result : soit une réussite Ok, soit une erreur Err.
- Option : une valeur présente Some, ou absente None.
- trait : un contrat de fonctions à fournir. Executor sera implémenté par Joel.
- & : on prête une donnée en lecture ; &mut permet de la modifier pendant le prêt.
- ? : si l'appel échoue, transmettre l'erreur à la fonction appelante.

## La conversation réseau

Le client dit OPEN, le serveur répond READY. Le client envoie son fichier avec
SUBMIT ; le serveur le charge et répond SESSION. Le client demande EXEC avec sa
mémoire et son budget. La VM peut demander un capteur, une action ou un tirage ;
le serveur transmet cette demande au client et attend sa réponse. À la fin,
le serveur transmet le résultat fourni par la véritable VM.

L'empreinte SHA-256 sert seulement à confirmer quels octets ont été chargés.
Elle est calculée par la bibliothèque sha2 autorisée par le sujet.

## Le terrain local

Le terrain joue le rôle du client, mais dans le même programme. Un capteur lit
la position ou l'énergie ; une action tente de déplacer ou nourrir le robot.
Un mouvement bloqué renvoie false : ce n'est pas une faute et le tour continue.

Si une faute termine le tour, run_turn revient à l'instantané du début. Le compte-
rendu garde le gaz, la trace et l'action tentée. Puis le robot perd un point
d'énergie. Le serveur distant ne fait pas cette restauration : il n'a pas de monde.

## Essayer ce qui fonctionne déjà

```powershell
cargo run -- --help
cargo run -- inspect corpus/nominal/202-arith-the-four-operations/program.pbc
cargo test --locked
```

exec refuse encore de démarrer parce que main ne fournit pas de VM. Ce refus est
volontaire : aucun résultat d'exécution fictif n'est présenté comme réel.

## Avant la soutenance

Ouvre une fonction, explique son entrée, sa sortie et son erreur possible, puis
retrouve un test qui la vérifie. Fais de même avec Joel pour sa partie. Relisez
chaque décision avant de la déclarer adoptée : le code généré et les tests ne
remplacent pas votre compréhension individuelle.
