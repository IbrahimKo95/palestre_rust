# D-004 : la cible d'un saut vérifiée au moment du saut, pas préparée au chargement

- Date : 2026-12-30
- Auteurs : Danny Fu (personne 1)
- Statut : adoptée
- Commits : « vm : ajoute les sauts et les appels », « vm : branche les sauts et les appels dans la boucle »

## Contexte

Un saut relatif part de l'instruction suivante, et l'octet visé doit valoir `0x43`,
c'est-à-dire `JUMPDEST` ; sinon la spécification demande `BadJump`. La règle vaut pour
`JMP`, `JZ`, `JNZ`, `JMPX`, `CALL` et `CALLX`, mais pas pour `RETURN`, qui revient à
une adresse que nous avons nous-mêmes empilée.

La question est de savoir *quand* cette vérification a lieu : à chaque saut pendant
l'exécution, ou une seule fois au chargement du programme.

## Options envisagées

1. **Au moment du saut** : une fonction `check_target(code, target)` qui lit
   `code.get(address)` et le compare à `JUMPDEST`. Rien n'est préparé à l'avance.
2. **Au chargement** : `load` parcourt le code une fois et construit la liste des
   adresses de `JUMPDEST` valides (par exemple un `Vec<bool>` de la taille du code),
   rangée dans `Program`. Un saut n'est plus qu'une lecture dans cette liste.

## Ce que l'assistant IA a proposé

Au moment d'écrire cette fiche, l'assistant a comparé les deux options et a souligné
que l'option 2 ne gagne rien là où on l'attendrait. La vérification de l'option 1 est
déjà immédiate : un `code.get()` et une comparaison, sans boucle. Préparer une liste
au chargement ne rend donc pas le saut plus rapide ; cela ajoute une allocation par
programme et une structure à garder cohérente avec le code.

Il a aussi attiré l'attention sur un point de la spécification que nous avions sous
les yeux sans le voir : le test `case_006_decode_jump_into_operand` saute au milieu de
ce qui ressemble à l'opérande d'un `PUSHI16`, et c'est accepté. La règle de la
spécification porte sur l'octet, pas sur l'instruction : « l'octet visé vaut `0x43` ».
Un parcours au chargement qui voudrait distinguer un vrai `JUMPDEST` d'un octet `0x43`
situé dans une opérande serait donc *plus strict que la spécification*, et refuserait
un programme que le corpus du professeur attend valide.

## Ce que nous avons décidé, et pourquoi

La vérification au moment du saut, dans `check_target` de `src/vm/control.rs`.

- C'est la traduction littérale de la règle : on regarde l'octet visé, et rien
  d'autre. Pas d'interprétation à défendre devant le jury.
- Le coût est le même qu'une lecture dans une liste préparée, sans l'allocation.
- `load` appartient à la personne 3 et la structure `Program` fait partie du socle
  commun. L'option 2 obligerait à modifier les deux, donc à passer par le groupe,
  pour un gain nul.
- `usize::try_from(target)` protège le cas d'une cible négative ou énorme venant de
  `JMPX`/`CALLX`, et `code.get()` le cas d'une cible au-delà du code : les deux
  donnent `BadJump` sans jamais indexer directement. Le test
  `jmpx_bad_target_is_refused` couvre `-1`, `0`, une adresse hors code et `i64::MAX`.
- Vérifier au saut permet aussi de respecter un détail de la spécification que
  l'option 2 aurait brouillé : `JZ` et `JNZ` ne contrôlent la cible que lorsqu'ils
  sautent vraiment. C'est le test `target_is_not_checked_when_there_is_no_jump`,
  avec un déplacement absurde de 1000 qui ne provoque aucune erreur.

## Ce qui nous ferait changer d'avis

Si la spécification demandait de refuser un saut invalide dès le chargement — avec
`BadHeader` au lieu de `BadJump` à l'exécution — la vérification devrait migrer dans
`load`. De même si une version 2 introduisait des sauts calculés à partir d'une table
de cibles déclarée dans le fichier : la table ferait alors partie du programme, et il
serait logique de la valider une fois.
