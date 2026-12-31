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

Was ein solcher Aufruf gibt, ist so offen wie ein Loch allein ([[TYPE-35]]): Was falsch ist, was auch immer dort herauskommt, meldet der Prüfer, und nichts sonst ([[FIND-17]]). `filter` gibt nie einen Bool, und ein Keyword mischt `lerp` mit nichts:

```fuga finding=E-TYP-06@1 unfinished=1
(not (filter (_ 2) (fn [x] true)))
```

```fuga finding=E-TYP-09@1,E-TYP-12@1 unfinished=1
(lerp :a :b (generate (_ 1) (fn [p] 1.0)))
```

Er kann eine `Seq` geben, und dann ist auch die Liste im GPU-Körper eine ([[GPU-41]]):

```fuga clean value=_ size=2x1 unfinished=1
(let [xs (for-each [x [1.0 2.0]  y (_ 1)] x)]
  (generate (rel 1.0) (fn [p] (or-else (first xs) 0.0))))
```

Und er kann ein Warteschritt werden, wie `(stay 1)` einer ist. Dann hat das `repeat` einen ([[STEP-25]]), und der Ablauf gibt seinen Wert ([[STEP-17]]):

```fuga clean value=_ unfinished=1
(sequence (repeat (_ 1)))
```

```fuga clean value=_ unfinished=1
(sequence (repeat (when (_ 1) (send 1 -> p))))
```

```fuga clean value=_ unfinished=1
(+ 1 (sequence (_ 1)))
```

```fuga clean value=_ unfinished=1
(sequence (_ 1)
  (stay (raise "x")))
```

Auf dem Weg durch den anderen Zweig steht auch dann keiner:

```fuga finding=E-ABLAUF-02@1 unfinished=1
(sequence (repeat (if (< 0 1) (_ 1) (send 1 -> p))))
```

`pulse-every` nimmt vor seinen Angaben nur einen Ausdruck. Ein Loch dahinter ist einer zu viel, was auch immer dort stünde; als Wert einer Angabe passt es:

```fuga finding=E-AUFRUF-01@1 unfinished=1
(pulse-every 2 _ 0)
```

```fuga clean value=_ unfinished=1
(pulse-every 2 :phase _)
```
