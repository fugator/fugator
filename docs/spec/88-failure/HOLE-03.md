---
type: rule
id: HOLE-03
title: "Wo ein Loch stehen darf"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`scan` in [[20-expressions]] und `typed` in [[54-types]] nehmen `_` am Kopf eines Aufrufs an, `value_at` rechnet die Argumente"
---
# HOLE-03 Wo ein Loch stehen darf

> Ein Loch steht überall, wo ein Ausdruck stehen darf, auch am Kopf eines Aufrufs und als Ziel eines `prev`; der Aufruf hat dann keinen Wert, und seine Argumente werden gerechnet.

Satz S4c zu P4 ([[ADR-0125]]); er folgt aus [[HOLE-01]] und [[INCR-03]]. Ein Loch am Kopf ist im Graph ein Node, dessen Operator noch nicht gewählt ist:

```fuga clean value=_,_,_ unfinished=1
(+ 1 (_ 2 3))
```

Seine Argumente laufen: An `p` geht in jedem Tick eine Eins.

```fuga clean value=_,_ effects=1->p,1->p unfinished=1
(_ (do (send 1 -> p) 2))
```

Auch ein Schritt einer Kette ist ein Aufruf ([[DEFOP-31]]). Dort steht das Loch allein oder mit den Argumenten, die schon da sind:

```fuga clean value=_,_ effects=1->p,1->p unfinished=1
(|> (do (send 1 -> p) 2) _ (* 3))
```

```fuga clean value=_ unfinished=1
(|> 2 (_ 3))
```

Wie viele Argumente ein solcher Aufruf hat und welche Typen sie haben, prüft niemand, denn der Operator fehlt noch. Was in ihnen steht, prüft `check` wie überall:

```fuga clean value=1 unfinished=1
(let [a (_ 1 true "x")] 1)
```

```fuga finding=E-TYP-09@1 unfinished=1
(_ (if 1 2 3))
```

```fuga finding=E-NAME-01@2,E-NAME-01@3 unfinished=1
(let [x (_
          y
          z)
      y 1
      z 2]
  1)
```

`pulse-every` nimmt vor seinen Angaben nur einen Ausdruck. Ein Loch dahinter ist einer zu viel, was auch immer dort stünde; als Wert einer Angabe passt es:

```fuga finding=E-AUFRUF-01@1 unfinished=1
(pulse-every 2 _ 0)
```

```fuga clean value=_ unfinished=1
(pulse-every 2 :phase _)
```
