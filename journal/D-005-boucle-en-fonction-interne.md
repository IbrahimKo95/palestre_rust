# D-005 : la boucle dans une fonction interne qui renvoie `Result`

- Date : 2026-12-31
- Auteurs : Danny Fu (personne 1)
- Statut : adoptée
- Commits : « vm : ajoute la boucle d'exécution et les coûts en gaz »

## Contexte

`run_turn` renvoie toujours un `TurnResult`, jamais un `Result`. Même quand le
programme s'arrête sur un défaut, l'appelant doit récupérer le gaz consommé,
l'éventuelle action, et la trace produite *avant* le défaut. Mais à l'intérieur,
chaque instruction renvoie un `Result<(), Fault>`, et il y a 43 instructions.

S'ajoute une contrainte du projet : aucune allocation dans la boucle d'exécution,
la trace étant réservée une seule fois avant d'entrer dedans.

## Options envisagées

1. **Une seule fonction** : `run_turn` tient le `TurnResult` et, à chaque instruction,
   examine le résultat de l'appel pour y ranger le défaut et sortir de la boucle.
2. **Deux fonctions** : `run_turn` construit le `TurnResult`, réserve la trace, puis
   appelle `run_until_halt(...) -> Result<(), Fault>`, qui peut utiliser `?` partout.
   `.err()` transforme ensuite la sortie en champ `fault`.

## Ce que l'assistant IA a proposé

Au moment d'écrire cette fiche, l'assistant a comparé les deux options et a chiffré
ce que coûte l'option 1 : les trois mêmes lignes de traitement d'erreur recopiées dans
chacun des 43 bras du `match`, soit une boucle où le vrai travail disparaît sous la
plomberie. Il a aussi fait remarquer que la taille à réserver pour la trace n'est pas
à deviner, parce que `TRACE` coûte 1 gaz : un tour ne peut pas exécuter plus de
`budget` fois `TRACE`, donc `Vec::with_capacity(usize::from(budget))` suffit à garantir
que le vecteur ne se réagrandira jamais pendant la boucle.

## Ce que nous avons décidé, et pourquoi

Les deux fonctions (option 2), dans `src/vm/mod.rs`.

- Chaque bras du `match` tient sur une ligne : `ADD => arithmetic::add(&mut stack)?`.
  Le `?` dit « en cas de défaut, on sort » une seule fois par instruction, et la
  conversion en `TurnResult` se fait à un seul endroit,
  `result.fault = run_until_halt(...).err()`. C'est la partie du code que nous aurons
  à lire et à modifier à l'oral : elle doit rester lisible.
- L'état déjà acquis n'est pas perdu quand on sort par `?`, parce que `gas_used`,
  `trace` et `act` vivent dans le `result` passé en `&mut` à la fonction interne. Trois
  tests vérifient exactement ce point : `case_004_decode_unknown_opcode`,
  `case_007_decode_pc_past_end` et `case_024_call_return_without_a_frame` attendent tous
  un défaut *et* une trace ou un gaz non nuls.
- L'ordre dans la boucle suit la spécification : on lit l'opcode, on cherche son coût,
  on lit l'opérande, *puis* on prélève le gaz. C'est ce qui fait que
  `truncated_is_detected_before_the_gas` passe, et que `case_026_fault_gas_before_execution`
  rend `OutOfGas` et non `StackOverflow` sur une pile pleine sans gaz.
- `pc` avance de `1 + size` avant le `match`, si bien qu'un saut n'a plus qu'à écrire
  `pc = control::jmp(code, pc, ...)` : la fonction de saut reçoit déjà l'adresse de
  l'instruction suivante, qui est le point de départ imposé par la spécification.

## Ce qui nous ferait changer d'avis

Si une version 2 permettait à la trace de dépasser le budget — par exemple une
instruction qui trace plusieurs valeurs pour 1 gaz — la réservation unique ne tiendrait
plus, et il faudrait soit un plafond explicite, soit un tampon de taille fixe. De même,
si `run_turn` devait un jour reprendre l'exécution là où un défaut l'a arrêtée, l'état
de la boucle (`pc`, pile, pile d'appels) devrait sortir de la fonction interne.
