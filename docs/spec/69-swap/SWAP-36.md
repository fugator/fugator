---
type: rule
id: SWAP-36
title: "Ein Zuordnungshinweis geht vor"
status: decided
decisions:
  - "[[ADR-0144]]"
implementation: "`frame` ([[69-swap]]) fragt zuerst `by_hint`; `Body` lässt weg, was ein Zuordnungshinweis nennt"
---
# SWAP-36 Ein Zuordnungshinweis geht vor

> Ein Zuordnungshinweis geht jedem anderen Schritt der Zuordnung vor: Was er nennt, findet der Swap nur durch ihn.

Satz 2 ([[ADR-0144]]), nach Schritt 1 der Zuordnung („Hinweise: `Moved`, `:was`, der Name aus `:keep`“). Hier tauschen zwei Zähler die Namen. Nach den Namen ginge `a` an `a` ([[SWAP-08]]); die beiden Zuordnungshinweise gehen vor:

```fuga clean value=101,202,304,406
(let [a (+ (prev a 0) 1)
      b (+ (prev b 0) 100)]
  (+ a b))
;; === swap 2
(Moved [main a] [main b])
(Moved [main b] [main a])
(let [a (+ (prev a 0) 100)
      b (+ (prev b 0) 2)]
  (+ a b))
```

Ohne sie zählt `a` von 2 an in Hundertern weiter und `b` von 200 an in Zweiern, nach zwei Ticks ebenso viel wie mit ihnen; an der Differenz sieht man, wer wer ist:

```fuga clean value=99,198,296,394
(let [a (+ (prev a 0) 1)
      b (+ (prev b 0) 100)]
  (- b a))
;; === swap 2
(Moved [main a] [main b])
(Moved [main b] [main a])
(let [a (+ (prev a 0) 100)
      b (+ (prev b 0) 2)]
  (- a b))
```

```fuga clean value=99,198,-100,-2
(let [a (+ (prev a 0) 1)
      b (+ (prev b 0) 100)]
  (- b a))
;; === swap 2
(let [a (+ (prev a 0) 100)
      b (+ (prev b 0) 2)]
  (- a b))
```

Was übrig bleibt, ordnet der Swap zu, als gäbe es das Genannte nicht. Hier heißen zwei Zellen `n`, die eine bekommt einen neuen Namen, und die Bindung der anderen heißt `c` statt `b`. Ohne den Zuordnungshinweis wäre `n` mehrdeutig und der Swap abgelehnt; mit ihm bleibt ein `n` übrig, und [[SWAP-10]] findet es:

```fuga clean value=11,22,123,224
(let [a (let [n (+ (prev n 0) 1)] n)
      b (let [n (+ (prev n 0) 10)] n)]
  (+ a b))
;; === swap 2
(Moved [main a n] [main a m])
(let [a (let [m (+ (prev m 0) 1)] m)
      c (let [n (+ (prev n 0) 100)] n)]
  (+ a c))
```

Dasselbe gilt, wo der Swap nach der Reihenfolge geht ([[SWAP-05]], [[SWAP-19]]): Das Genannte zählt darin nicht mit. Von drei gleichen `let` nennt der Zuordnungshinweis das mittlere; das erste geht an das erste und das dritte an das zweite, das übrig ist:

```fuga clean value=111,222,444,666
(+ (let [n (+ (prev n 0) 1)] n)
   (let [n (+ (prev n 0) 10)] n)
   (let [n (+ (prev n 0) 100)] n))
;; === swap 2
(Moved [main (n 2)] [main m])
(+ (let [n (+ 2 (prev n 0))] n)
   (let [m (+ (prev m 0) 20)] m)
   (let [n (+ 200 (prev n 0))] n))
```

Von zwei `prev` ohne Namen schaut eines auf das Genannte und geht mit ihm; das andere geht an das, das übrig ist:

```fuga finding=W-ZUSTAND-03@2,W-ZUSTAND-03@2,W-ZUSTAND-03@7 value=0,32,1064,1096
(let [t (+ (prev t 0) 1)]
  (+ (prev (* 2 t) 0) (prev (* 30 t) 0)))
;; === swap 2
(Moved [main (* 1)] [main d])
(let [t (+ (prev t 0) 1)
      d (* 2 t)]
  (+ 1000 (prev d 0) (prev (* t 30) 0)))
```

Nennt nur einer der beiden, was wohin geht, bleibt für das andere, was übrig ist. `b` geht hier nicht an `b`, denn das ist schon `a`; `a` in der neuen Fassung heißt anders und steht an keiner Stelle von `b`, und der Swap wird abgelehnt:

```fuga clean value=99,198,297,396
(let [a (+ (prev a 0) 1)
      b (+ (prev b 0) 100)]
  (- b a))
;; === swap 2
(Moved [main a] [main b])
(let [a (+ (prev a 0) 100)
      b (+ (prev b 0) 2)]
  (- a b))
```

Das gilt auch für das, was in dem Genannten steht. `x` wird hier zu `y`, und das `n` darin ist das von `x`; das `n` des alten `y` hat in der neuen Fassung keinen Platz, obwohl dort nur noch ein `n` steht, und der Swap wird abgelehnt:

```fuga clean value=101,202,303,404
(let [x (let [n (+ (prev n 0) 1)] n)
      y (let [n (+ (prev n 0) 100)] n)]
  (+ x y))
;; === swap 2
(Moved [main x] [main y])
(let [y (let [n (+ (prev n 0) 1)] n)]
  y)
```

Ebenso, wo die Stelle eine Form nennt und keine Bindung. Das `let` aus dem Zweig `(else)` ist jetzt das im Zweig `(then)`, und das `n`, das dort schon war, hat keinen Platz mehr. Ohne Bestätigung ist der Swap abgelehnt, mit ihr zählt `n` von 200 an weiter:

```fuga clean value=100,1,200,2,300,3
(let [t (+ (prev t 0) 1)]
  (if (= (mod t 2) 0)
    (let [n (+ (prev n 0) 1)] n)
    (let [n (+ (prev n 0) 100)] n)))
;; === swap 4
(Moved [main (else) let] [main (then) let])
(let [t (+ (prev t 0) 1)]
  (if (= (mod t 2) 0)
    (let [n (+ (prev n 0) 1)] n)
    7))
```

```fuga clean value=100,1,200,2,7,201
(let [t (+ (prev t 0) 1)]
  (if (= (mod t 2) 0)
    (let [n (+ (prev n 0) 1)] n)
    (let [n (+ (prev n 0) 100)] n)))
;; === swap 4 confirm
(Moved [main (else) let] [main (then) let])
(let [t (+ (prev t 0) 1)]
  (if (= (mod t 2) 0)
    (let [n (+ (prev n 0) 1)] n)
    7))
```

Die Variable eines `for-each` ist auch eine Zelle, wenn ein `prev` sie liest. `x` hieße nach ihrem Platz jetzt `y` ([[SWAP-07]]); aber `y` ist nach dem Zuordnungshinweis das alte `n`, und `x` hat keinen Platz mehr:

```fuga clean value=[1|1],[2|2],[3|3],[4|4]
(for-each [x [1 2]]
  (let [n (+ (prev n 0) 1)]
    (+ n (* 0 (prev x 0)))))
;; === swap 2
(Moved [main for-each n] [main for-each y])
(for-each [y [1 2]]
  (+ 1000 (prev y 0)))
```

Umgekehrt nimmt die Variable keine andere Zelle auf, auch wo ein zweiter Zuordnungshinweis das ganze `for-each` nennt. Hier hieß die Zelle in jedem Element schon `y`:

```fuga clean value=[100|100],[201|202],[301|302]
(for-each [x [1 2]]
  (let [y (+ (prev y 0) 100)] (+ y (prev x 0))))
;; === swap 2
(Moved [main for-each] [main alle for-each])
(Moved [main for-each x] [main alle for-each y])
(let [alle (for-each [y [1 2]] (+ 1000 (prev y 0)))] alle)
```

Auch der ganze Wert einer Bindung findet nur durch ihn, was er war. `a` holt sich hier das `every-when` von `b`, und das eigene hat keinen Platz mehr:

```fuga clean value=11,21,21,21
(let [t (+ (prev t 0) 1)
      a (every-when (= t 1) t)
      b (every-when (= t 2) (* 10 t))]
  (+ a b))
;; === swap 2
(Moved [main b every-when] [main a every-when])
(let [t (+ (prev t 0) 1)
      a (every-when (= t 2) (* 10 t))]
  a)
```

Und was er nennt, zählt für die übrigen Schritte nicht mehr mit. In `x` gibt es zwei `n`. Das im Zweig ist jetzt `m`; für das andere bleibt in beiden Fassungen genau ein `n`, und der Swap findet es an seinem Namen ([[SWAP-10]]), obwohl es jetzt in dem Zweig steht:

```fuga clean value=101,202,1212,2222
(let [x (+ (if true (let [n (+ (prev n 0) 1)] n) 0)
           (let [n (+ (prev n 0) 100)] n))]
  x)
;; === swap 2
(Moved [main x] [main y])
(Moved [main x (then) n] [main y m])
(let [y (+ (let [m (+ (prev m 0) 10)] m)
           (if true (let [n (+ (prev n 0) 1000)] n) 0))]
  y)
```

Nennt er in der neuen Fassung etwas, das keinen Zustand hält, ist die Zelle verloren, auch wenn ihr alter Name noch dasteht:

```fuga clean value=1,2,3,4
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main u])
(let [u 5
      t (+ (prev t 0) 10)]
  (+ t u))
```
