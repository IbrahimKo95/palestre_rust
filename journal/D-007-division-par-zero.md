# D-007 : gérer les divisions qui posent problème

- Date : 2027-01-01
- Auteurs : Hugo (personne 3)
- Statut : proposée
- Commits : à venir, avec les instructions de calcul

## Contexte

Avec `DIV` et `MOD`, il y a deux cas où Rust plante si on écrit juste `a / b` :

- diviser par 0
- `i64::MIN / -1`, parce que le résultat est trop grand de 1 pour un `i64`

On n'a pas le droit de planter. La spec demande `DivByZero` pour le premier cas. Pour le
deuxième ce n'est pas une erreur : `DIV` doit donner `i64::MIN` et `MOD` doit donner 0.

## Options envisagées

1. Tester `b == 0` avec un `if`, puis utiliser `wrapping_div` et `wrapping_rem`.
   Ça fait trois lignes de plus par fonction, mais chaque cas se voit.
2. Utiliser `checked_div` et `checked_rem`, qui renvoient `None` quand ça ne va pas.
   Ça tient sur une ligne avec `ok_or(Fault::DivByZero)`.

## Ce que l'assistant IA a proposé

Claude a proposé l'option 1 et a écrit le code et les tests. Il a aussi expliqué le
problème de l'option 2 : `checked_div` renvoie `None` dans les deux cas, donc
`i64::MIN / -1` donnerait `DivByZero` alors que ce n'est pas une division par 0.

## Ce que nous avons décidé, et pourquoi

L'option 1, dans `src/vm/arithmetic.rs`. L'option 2 est plus courte mais elle donne une
mauvaise réponse sur `i64::MIN / -1`. Et le `if b == 0` est facile à expliquer.

Les tests qui vérifient ça :

- `dividing_by_zero_is_refused`
- `div_of_the_minimum_by_minus_one_wraps`
- `modulo_of_the_minimum_by_minus_one_is_zero`

## Ce qui nous ferait changer d'avis

Si la v2 disait que `i64::MIN / -1` est aussi une erreur, `checked_div` deviendrait
le plus simple.
