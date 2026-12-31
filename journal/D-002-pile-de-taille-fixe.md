# D-002 : une pile de taille fixe plutôt qu'un `Vec`

- Date : 2026-12-27
- Auteurs : Danny Fu (personne 1)
- Statut : adoptée
- Commits : « socle : ajoute les modules arena et exec », « vm : ajoute les instructions de pile »

## Contexte

La pile de données contient au plus 64 valeurs `i64`. Au-delà, la spécification demande
le défaut `StackOverflow`, et sur une pile vide `pop` doit donner `StackUnderflow`.
Deux contraintes du projet pèsent sur ce choix : aucune allocation dans la boucle
d'exécution, et aucun `panic!` ni indexation directe quand l'indice vient du programme.

La pile est le seul endroit par lequel passent les 43 instructions : si elle est juste,
toutes les instructions héritent de ses garanties.

## Options envisagées

1. **Un tableau de taille fixe** : `data: [i64; 64]` plus un compteur `len: usize`.
   La limite est écrite dans le type lui-même. `push` compare `len` à `data.len()`.
2. **Un `Vec<i64>`** créé avec `Vec::with_capacity(64)`, avec un test manuel
   `if self.data.len() == 64` dans `push`.

## Ce que l'assistant IA a proposé

Au moment d'écrire cette fiche, l'assistant a comparé les deux options et a insisté
sur un piège de l'option 2 : `with_capacity(64)` ne limite rien du tout, c'est une
simple réservation. Un `Vec` accepterait une 65e valeur, s'agrandirait tout seul —
donc allouerait au milieu de la boucle, ce que le projet interdit — et le défaut
`StackOverflow` ne dépendrait plus que de notre test manuel. Si on oublie ce test,
le programme ne plante pas : il donne un résultat faux, ce qui est plus difficile
à repérer qu'une erreur franche.

## Ce que nous avons décidé, et pourquoi

Le tableau de taille fixe (option 1), dans `src/vm/stack.rs`.

- La limite de 64 vient de la spécification et ne change pas pendant une partie.
  Un tableau dit exactement cela, et il est réservé une fois pour toutes avec la
  `Stack`, donc la boucle d'exécution n'alloue jamais.
- `push` et `pop` sont les deux seules portes d'entrée, et chacune vérifie `len`
  avant de toucher `data`. Il n'y a donc aucune indexation risquée ailleurs :
  les instructions appellent `pop()?` et reçoivent déjà un `Result`.
- Le coût mémoire est négligeable : 64 × 8 octets = 512 octets.
- Deux tests encadrent les bornes : `stack_holds_64_values` et
  `pop_on_empty_stack_underflows`.

## Ce qui nous ferait changer d'avis

Si la version 2 de la spécification rendait la profondeur variable, par exemple
choisie par le fichier `.pbc`, un `Vec` réservé une seule fois au chargement
deviendrait plus simple qu'un tableau de taille fixe. Tant que la profondeur est
une constante de la spécification, le tableau reste le choix le plus direct.
