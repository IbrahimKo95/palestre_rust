# D-003 : les coûts en gaz dans un `match` plutôt que dans un tableau

- Date : 2026-12-29
- Auteurs : Danny Fu (personne 1)
- Statut : adoptée
- Commits : « vm : ajoute la boucle d'exécution et les coûts en gaz »

## Contexte

La section B.3 donne un coût en gaz pour chacune des 43 instructions. Le groupe a
décidé que ces coûts seraient écrits à un seul endroit, pour être prêts à la
version 2 de la spécification, révélée seulement à la soutenance.

La boucle a besoin du coût *avant* d'exécuter l'instruction, parce que le gaz est
prélevé d'abord : une instruction refusée faute de gaz n'est pas comptée dans
`gas_used`. La même recherche doit aussi répondre « cet opcode n'existe pas »,
puisqu'un octet inconnu donne `BadOpcode`.

## Options envisagées

1. **Une fonction avec un `match`** : `gas_cost(opcode: u8) -> Option<u32>`, un bras
   par opcode nommé, et `_ => return None` pour tout le reste.
2. **Un tableau de 256 cases** : `static COUTS: [u32; 256]`, lu par
   `COUTS[opcode as usize]`, avec une valeur convenue (0, ou `u32::MAX`) pour dire
   « opcode inconnu ».

## Ce que l'assistant IA a proposé

Au moment d'écrire cette fiche, l'assistant a comparé les deux options et a relevé
que l'option 2 oblige à choisir une valeur sentinelle, et qu'aucune n'est confortable :
0 est déjà le vrai coût de `HALT`, donc 0 ne peut pas vouloir dire « inconnu » ;
`u32::MAX` oblige à se souvenir de tester cette valeur à chaque lecture. Il a aussi
fait remarquer qu'un tableau de 256 cases serait surtout composé de remplissage,
les 43 vrais coûts étant dispersés à des positions dictées par les opcodes
(`SAR` vaut `0x2D`, `TRACE` vaut `0xF0`), ce qui rend la relecture pénible.

## Ce que nous avons décidé, et pourquoi

Le `match` dans `gas_cost`, dans `src/vm/mod.rs`.

- Le type `Option<u32>` dit la vérité sans valeur conventionnelle : `None` veut dire
  « opcode inconnu », et la boucle l'écrit en une ligne,
  `gas_cost(opcode).ok_or(Fault::BadOpcode)?`. Il n'y a rien à se rappeler.
- Le `match` des coûts et le `match` qui exécute les instructions utilisent les mêmes
  constantes nommées et sont rangés dans le même ordre. On peut lire les deux côte à
  côte et vérifier un coût ligne par ligne, ce qui est exactement ce qu'il faudra
  faire si la version 2 change les chiffres.
- Le test `exactly_43_opcodes_are_known` parcourt les 256 valeurs possibles et compte
  celles qui ont un coût. Si un opcode perd son coût, ou si un octet qui n'est pas
  une instruction en reçoit un, le compte n'est plus 43 et le test échoue.
- Il n'y a pas de différence de vitesse à craindre : dans les deux cas la boucle fait
  une recherche par instruction, et le compilateur sait traduire un `match` dense sur
  un `u8` en saut direct.

## Ce qui nous ferait changer d'avis

Si la version 2 faisait des coûts une donnée plutôt qu'une règle — par exemple des
coûts lus dans le fichier `.pbc` ou passés en paramètre — il faudrait un vrai tableau
rempli à l'exécution, et `gas_cost` deviendrait une lecture dans ce tableau. Tant que
les coûts sont fixés par la spécification, ils restent du code.
