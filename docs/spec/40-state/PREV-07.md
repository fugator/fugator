---
type: rule
id: PREV-07
title: "Der Startwert allein"
status: decided
decisions:
  - "[[ADR-0036]]"
implementation: "`type_prev` im Prüfer der Typen ([[54-types]]): Der Startwert gibt der Zelle ihren Typ; kennt der Prüfer ihn erst am Ende, bestimmt er die Typen mit ihm noch einmal (`typing`)"
---
# PREV-07 Der Startwert allein

> Der Startwert allein bestimmt den Typ der Zelle; was mit der Zelle geschieht, wirkt nicht in ihn hinein.

Aus F2, Antwort A ([[ADR-0036]]). kern 3 Nr. 7 sagt: "Der Startwert eines `prev` bestimmt den Typ der Zelle (E1)." Der Satz hier sagt, dass nichts anderes es tut: Der Startwert ist die eine Stelle, an die ein Gebrauch nach [[TYPE-02]] nicht zurückwirkt. Hier ist der Startwert `0` und die Zelle ein `Int`; dass mit ihr in `(+ … 0.5)` gerechnet wird, macht sie nicht zum `Float`, und das ist ein Fehler ([[PREV-08]]):

```fuga finding=E-TYP-09@1
(let [x (+ (prev x 0) 0.5)]
  x)
```

Mit dem Startwert `0.0` ist die Zelle ein `Float`:

```fuga clean value=0.5,1.0,1.5,2.0
(let [x (+ (prev x 0.0) 0.5)]
  x)
```

Mit `0` und ganzen Zahlen bleibt sie ein `Int`:

```fuga clean value=1,2,3,4
(let [n (+ (prev n 0) 1)]
  n)
```

Auch der Aufruf eines Namens, an den ein `fn` gebunden ist, gibt der Zelle ihren Typ: `f` gibt für `3` ein `Int`, wie [[TYPE-02]] es aus dem `fn` und seinen Gebräuchen bestimmt. Die Zelle beginnt mit 3:

```fuga clean value=4,5,6,7
(let [f (fn [x] x)
      n (+ (prev n (f 3)) 1)]
  n)
```

Ebenso ein Parameter mit dem Typ einer Funktion:

```fuga clean value=4,5,6,7
(defop zaehle [(f (Fn [Int] Int))] -> Int
  (let [n (+ (prev n (f 3)) 1)] n))
(zaehle (fn [x] x))
```

Was mit der Zelle geschieht, wirkt auch auf einen Namen und auf einen Aufruf im Startwert nicht zurück. `k` hat keinen anderen Gebrauch und ist ein `Int` ([[NUM-08]]), die Zelle also auch, und die Summe mit `0.5` ist derselbe Fehler wie am Anfang; ebenso bei `(f)`:

```fuga finding=E-TYP-09@2
(let [k 3
      n (+ (prev n k) 0.5)]
  n)
```

```fuga finding=E-TYP-09@2
(let [f (fn [] 3)
      n (+ (prev n (f)) 0.5)]
  n)
```

Ein anderer Gebrauch von `k` wirkt auf `k` zurück ([[TYPE-02]]) und damit auf die Zelle. Hier macht `(* k 0.5)` beide zu `Float`; das ergibt 3.5, 4.0, 4.5, 5.0:

```fuga clean value=3.5,4.0,4.5,5.0
(let [k 3
      h (* k 0.5)
      n (+ (prev n k) 0.5)]
  n)
```

Ist die Zelle ein `Int`, macht `float` daraus einen `Float`, und die `1` daneben ist auch einer ([[NUM-08]]). `n` ist 4, 5, 6, 7:

```fuga clean value=5.0,6.0,7.0,8.0
(let [k 3
      n (+ (prev n k) 1)]
  (+ (float n) 1))
```

Braucht eine Stelle die Zelle mit einem anderen Typ, steht der Befund an dieser Stelle, wie bei einem Literal als Startwert; hier am Gebrauch von `n` in Zeile 3:

```fuga finding=E-TYP-09@3
(let [k 1
      n (prev n k)]
  (= n 1.0))
```

Ein anderer Gebrauch, der passt, bekommt keinen:

```fuga finding=E-TYP-09@3
(let [f (fn [x] x)
      n (prev n (f 1))
      a (if n 1 2)
      b (= n 1)]
  b)
```

Hier steht er am `prev` in Zeile 3, denn das `not` braucht dort ein `Bool` ([[TYPE-26]]). In die Zelle käme dazu ein `Bool` ([[PREV-12]]), und das ist der zweite Befund, am `n` in derselben Zeile:

```fuga finding=E-TYP-09@3,E-TYP-05@3
(let [f (fn [x] x)
      n (not
          (prev n (f 1)))]
  n)
```

Gibt der `fn` etwas, dessen Typ nichts festlegt, steht der Befund dort ([[TYPE-13]]), hier an der leeren Liste in Zeile 1:

```fuga finding=E-TYP-01@1
(let [f (fn [x] [])
      n (prev n (f 3))]
  1)
```

Auch was ein `prev` in die Zelle schreibt, bestimmt ihren Typ nicht. Der Startwert `(f 1)` ist ein `Int`, und `f` passt nicht in die Zelle ([[PREV-12]]). Was `every-when` gibt, ist ein `Int` und keine Funktion ([[FN-29]]):

```fuga finding=E-TYP-05@3
(let [f (fn [x] x)]
  (every-when true
    (prev f (f 1))))
```
