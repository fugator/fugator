---
type: rule
id: TYPE-02
title: "Ein Typ für alle Gebräuche"
status: decided
decisions:
  - "[[ADR-0036]]"
implementation: "`of_name`, `meet` und `settle` im Prüfer der Typen ([[54-types]]): Jeder Gebrauch eines Namens braucht einen Typ, und alle treffen sich am Ende am Typ des Namens"
---
# TYPE-02 Ein Typ für alle Gebräuche

> Ein Name hat einen Typ für alle seine Gebräuche, und sein Ausdruck und jeder Gebrauch legen ihn zusammen fest (Hindley-Milner, `let` monomorph).

Der Satz ist aus Antwort B zu F1 ([[ADR-0036]]). Die Empfehlung sagt dasselbe für das `let`: "Ein `let` wird als Ganzes geprüft. Jeder Name darin hat genau einen Typ, und den legen sein Ausdruck und jeder Gebrauch im selben `let` zusammen fest. Generisch ist nur `defop`." Monomorph heißt: ein Typ für den Namen, nicht einer je Gebrauch. Was gilt, wenn zwei Gebräuche verschiedene Typen brauchen, sagen [[TYPE-03]] und, für einen gebundenen `fn`, [[FN-10]]. Die eine Stelle, an die ein Gebrauch nicht zurückwirkt, ist der Startwert eines `prev` ([[PREV-07]]).

Einen Wert zu benennen ändert seinen Typ nicht: `(let [r 1] (rgb r 0 0))` ist dasselbe Programm wie `(rgb 1 0 0)`, und `r` wird 1.0 ([[LIB-41]]):

```fuga clean value=1.0
(let [r 1
      c (rgb r 0 0)]
  c.r)
```

Hier legt der Gebrauch in `(+ n 0.5)` fest, dass `n` ein `Float` ist; das Ergebnis ist 1.5:

```fuga clean value=1.5
(let [n 1]
  (+ n 0.5))
```

Das gilt auch über eine Kette von Namen, deren Anfang und Ende sich im Körper treffen:

```fuga clean value=true
(let [a 1 b a c b]
  (= a c))
```

Eine Schleife, die ihren Wert weitergibt, wie er ist, führt diese Kette im Kreis: `a` hat den Typ des Startwerts, und was der `fn` gibt, hat den von `a`. Auch `w` ist also ein `Vec2` und hat dessen Felder ([[LET-07]]):

```fuga clean value=1.0
(let [f (fn [q] (let [w (fold (vec2 q 1.0) (range 3) (fn [a i] a))]
          w.y))]
  (f 2.0))
```

```fuga clean value=1.0
(let [f (fn [q] (let [w (iterate q 2 (fn [a i] (let [l a] l)))]
          w.x))]
  (f (vec2 1.0 2.0)))
```

```fuga finding=E-TYP-11@2
(let [f (fn [q] (let [w (fold (vec2 q 1.0) (range 3) (fn [a i] a))]
          w.q))]
  (f 2.0))
```

Hat `p` einen Typ, hat auch das Feld `p.x` einen. Eine Zahl und ein `Bool` kann es nicht beides sein, auch in einem `fn`, den niemand ruft:

```fuga finding=E-TYP-09@3
(let [f (fn [p]
          (if (= p.x 1)
            (not p.x)
            false))]
  2)
```

Der Gebrauch wirkt auch an eine ferne Stelle zurück. Die Zeile `g` macht `n` zum `Float` und damit `(/ n 2)` zu einer Division mit `Float`; `h` ist 1.5:

```fuga clean value=1.5
(let [n 3
      h (/ n 2)
      g (+ n 0.5)]
  h)
```

Ohne die Zeile `g` ist `n` ein `Int`, und `h` ist 1:

```fuga clean value=1
(let [n 3
      h (/ n 2)]
  h)
```

Auch was ein `for-each` über eine leere Liste gibt, sagt erst der Gebrauch:

```fuga clean value=[true]
(let [ys (for-each [x []] x)]
  (append ys [true]))
```

```fuga clean value=[1]
(let [xs []
      ys (for-each [x xs] x)]
  (append ys [1]))
```

In welcher Reihenfolge die Namen stehen, ist dafür gleich. Was `d` ist, sagt hier der Aufruf, der erst hinter allen vier `fn` steht, und jedes von ihnen braucht dafür das nächste:

```fuga clean value=0.5
(defrecord Punkt (x Float))
(defrecord Rand (von Punkt))
(defrecord Bild (rand Rand))
(defrecord Szene (bild Bild))
(let [x (fn [d] d.x)
      von (fn [c] c.von)
      rand (fn [b] b.rand)
      bild (fn [a] a.bild)]
  (x (von (rand (bild (Szene :bild (Bild :rand (Rand :von (Punkt :x 0.5)))))))))
```

```fuga finding=E-TYP-11@5
(defrecord Punkt (x Float))
(defrecord Rand (von Punkt))
(defrecord Bild (rand Rand))
(defrecord Szene (bild Bild))
(let [y (fn [d] d.y)
      von (fn [c] c.von)
      rand (fn [b] b.rand)
      bild (fn [a] a.bild)]
  (y (von (rand (bild (Szene :bild (Bild :rand (Rand :von (Punkt :x 0.5)))))))))
```
