---
type: rule
id: PREV-07
title: "Der Startwert allein"
status: decided
decisions:
  - "[[ADR-0036]]"
implementation: "`type_prev` im Prüfer der Typen ([[54-types]]): Der Startwert gibt der Zelle ihren Typ, bevor ein Gebrauch ihn trifft"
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

Auch was ein `prev` in die Zelle schreibt, bestimmt ihren Typ nicht. Der Startwert `(f 1)` ist ein `Int`, und `f` passt nicht in die Zelle ([[PREV-12]]). Was `every-when` gibt, ist ein `Int` und keine Funktion ([[FN-29]]):

```fuga finding=E-TYP-05@3
(let [f (fn [x] x)]
  (every-when true
    (prev f (f 1))))
```
