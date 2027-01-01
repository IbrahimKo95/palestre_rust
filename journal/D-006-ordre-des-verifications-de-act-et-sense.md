# D-006 : l'ordre des vérifications dans `ACT` et `SENSE`

- Date : 2027-01-01
- Auteurs : Ibrahim KONATE (personne 2)
- Statut : adoptée
- Commits : à venir, avec la fin de la partie serveur

## Contexte

`ACT` et `SENSE` sont les instructions qui posent une question à l'extérieur, par
l'`Env`. Pour le serveur, chaque question devient un message `ACT` ou `SENSE` envoyé
au client, et la spécification dit que la suite de ces messages est normative (K.5) :
deux serveurs conformes doivent poser les mêmes questions dans le même ordre.

Deux cas ne sont pas tranchés par la spécification ni par le corpus public :

- un deuxième `ACT` dans le tour, avec un numéro d'action invalide (`k` hors de
  `0..=3`) : faut-il lever `BadAction` ou `AlreadyActed` ?
- un `SENSE` sur une pile déjà pleine : faut-il poser la question au client avant
  l'échec `StackOverflow`, ou refuser sans rien demander ?

Ce qui est fixé : un deuxième `ACT` lève `AlreadyActed` sans poser de question (E.4,
cas `032-act-already-acted`), `ACT` dépile son argument puis empile son issue (E.4),
et un `ACT` qui lève `BadAction` n'enregistre aucune action (K.3).

## Options envisagées

Pour `ACT` :

1. **`BadAction` d'abord** : dépiler l'argument, lire le numéro d'action, puis
   regarder si une action a déjà été faite.
2. **`AlreadyActed` d'abord** : regarder si une action a déjà été faite avant même de
   lire le numéro.

Dans les deux cas le tour s'arrête et l'action enregistrée reste la première ; seule
la chaîne de la faute change.

Pour `SENSE` :

1. **Demander puis empiler** : `env.sense(k)?` puis `stack.push(value)`. Le client
   reçoit la question, puis la machine lève `StackOverflow`.
2. **Vérifier avant de demander** : refuser avec `StackOverflow` sans rien envoyer au
   client. Il faut alors une méthode qui dit si la pile est pleine, donc modifier le
   socle.

## Ce que l'assistant IA a proposé

L'assistant (Claude) a signalé que ces deux points n'étaient pas tranchés, après
avoir relu B.3, E.3, E.4 et K.6 et les cas du corpus qui utilisent `ACT` et `SENSE`.
Il a recommandé l'option 1 dans les deux cas :

- pour `ACT`, parce que l'ordre se lit naturellement : d'abord « quelle action ? »,
  ensuite « a-t-on le droit ? » ;
- pour `SENSE`, parce que c'est le code le plus simple (deux lignes) et qu'il ne
  demande aucune modification du socle.

## Ce que nous avons décidé, et pourquoi

Nous avons retenu l'option 1 pour les deux instructions, pour les raisons données par
l'assistant. La spécification ne tranche pas, alors nous avons choisi le code le plus
simple à lire et à expliquer à l'oral, et celui qui ne touche pas au socle commun.

Dans `src/vm/host.rs`, `act` suit donc cet ordre : dépiler l'argument, transformer `k`
en action (`BadAction` sinon), refuser un deuxième `ACT` (`AlreadyActed`), demander à
l'`Env`, enregistrer l'action, empiler `1` ou `0`.

## Ce qui nous ferait changer d'avis

- Un cas caché du jour de la soutenance qui attend l'autre faute, ou l'autre suite de
  questions au client.
- Une divergence avec le serveur d'un autre groupe ou avec la référence lors de la
  séance d'interopérabilité (J4) : si la référence ne pose pas la question sur une
  pile pleine, nous passerons cette fiche en `révisée`.
