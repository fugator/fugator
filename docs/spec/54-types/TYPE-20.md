---
type: rule
id: TYPE-20
title: "Nach einem Versuch, der nicht passt"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`unify` und `give_up` in [[54-types]]"
---
# TYPE-20 Nach einem Versuch, der nicht passt

> Passen zwei Typen nicht zueinander, bleibt vom Versuch nichts, und was in beiden offen ist, legt danach nichts anderes mehr fest.

Satz S2a zu P2 ([[ADR-0109]]); so stand es als Lesart in [[ADR-0063]]. Aus einem Fehler folgt damit kein zweiter. Der `fn` passt nicht zu `(Fn [Float] Float)`, denn er gibt einen `Bool`. Dass `v` dabei schon `Float` geworden war, gilt nicht mehr, und `(= v true)` in Zeile 3 bekommt keinen Befund; auch kein `E-TYP-01` kommt für `v` dazu:

```fuga finding=E-TYP-09@2
(defop zweimal [(f (Fn [Float] Float)) (x Float)] -> Float (f (f x)))
(zweimal (fn [v] (if true false
                   (= v true))) 1.0)
```

Ebenso, wo die Stelle keinen einzelnen Typ nennt, sondern mehrere nimmt oder jeden Record. Welchen Typ die Elemente der leeren Liste haben, ist dann keine Frage mehr:

```fuga finding=E-TYP-09@1
(hash (list))
```

```fuga finding=E-TYP-06@1
(normalize [])
```

```fuga finding=E-TYP-09@1
(with (list) :x 1)
```

```fuga finding=E-TYP-09@1
(xfade (list) (_ 1.0))
```

Was offen war, kann auch erst danach feststehen. `not` will einen `Bool`, und solange der Prüfer nur das weiß, wäre `a` einer. Dass `(* x 0.5)` eine Zahl braucht, zeigt den Fehler am `iterate`; für `a` gilt der `Bool` dann nicht mehr, und die `1.0` in Zeile 5 ist richtig:

```fuga finding=E-TYP-09@2
(let [f (fn [a]
          (not (iterate a 3 (fn [x i]
                              (* x 0.5)))))]
  (f
    1.0))
```

Umgekehrt braucht `iterate` hier eine Liste, denn `[1]` ist eine, und der `fn` gibt eine Zahl. Dass `s` eine Liste wäre, gilt danach nicht mehr, und `(* s 2)` bekommt keinen Befund:

```fuga finding=E-TYP-07@2
(iterate [1] 3 (fn [s i]
                 (* s 2)))
```

Vom Gebrauch in Zeile 2 bleibt auch nicht, dass `y` eine Liste wäre; der Aufruf in Zeile 3 ist richtig:

```fuga finding=E-TYP-09@2
(let [f (fn [x y] (+ x 1))
      a (not (f 1 [true]))
      b (f 1 2)]
  1)
```

Welche Elemente die leere Liste in einem solchen Gebrauch hat, ist keine Frage mehr, auch wo ein späterer Gebrauch einen eigenen Fehler hat:

```fuga finding=E-TYP-09@2,E-TYP-10@4
(let [f (fn [x y] (+ x 1))
      a (not (f 1 []))
      b (f 1 2)
      c (f 1 true)]
  1)
```

Ebenso wenig, was `y` ist, wenn nur solche Gebräuche es sagen könnten:

```fuga finding=E-TYP-09@2,E-TYP-09@3
(let [f (fn [x y] (+ x 1))
      a (not (f 1 []))
      b (not (f 1 true))]
  1)
```

Zwei Fehler, die nichts miteinander zu tun haben, sind zwei Befunde. Die `0` müsste `0.0` heißen; die Zelle ist wegen ihr ein `Int`, und das passt weder zu `0.9` noch zum Ergebnis von `f`:

```fuga finding=E-TYP-09@2,W-HINWEIS-39@2,E-TYP-09@3
(defop f [(x Float)] -> Float
  (let [y (+ (* (prev y 0) 0.9) x)]
    y))
(f 1.0)
```

Auch hier haben zwei Fehler nichts miteinander zu tun: `Int` hat kein `Lerp`, was auch immer `h` ist, und `(h 1)` passt nicht zu `(h true)` ([[TYPE-22]]):

```fuga finding=E-TYP-12@3,E-TYP-10@4
(let [c (prev c (let [h (fn [y] y)]
          (if (h true)
            (iterate 1 2 (fn [a i] (mix a a 0.5)))
            (count [(h 1)]))))]
  c)
```

Steht eine Typvariable eines `defop` für einen Typ, zu dem ein anderes Argument nicht passt, ist auch das ein Versuch. Ob dieser Typ die Instanz hat, die `:where` verlangt, fragt der Prüfer dann nicht. Das `true` ist hier der Fehler, und dass `Bool` kein `Lerp` hat, folgt nur aus ihm:

```fuga finding=E-TYP-09@1
(mix true 1.0 2.0)
```

```fuga finding=E-TYP-07@3
(mix
  [1.0]
  1.0 0.5)
```

Passen die Argumente zueinander, fragt er:

```fuga finding=E-TYP-12@1
(mix true false 0.5)
```

Auch wenn erst der Aufruf den Typ sagt, fragt er nach einem Fehler nicht mehr. `r` ist hier eine Liste seiner selbst oder mit `true` ein `Bool`:

```fuga finding=E-TYP-07@2
(let [f (fn [r] (mix (for-each [x [1.0 2.0]] r) r 1.0))]
  (f true))
```

Über einem Raster fragt er nach dem Typ des Texels ([[LIB-59]]); passt schon das nicht, ist es `E-TYP-09`:

```fuga finding=E-TYP-09@3 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      g (fn [v] (- v a))]
  (max-of (g a) :else (g a)))
```

Ebenso ein Gebrauch eines Namens, der an seiner Stelle einen Fehler zeigt: Was er sonst festlegte, gilt danach nicht. Hier gibt `f` eine Zahl, und `not` will einen `Bool`; der innere Aufruf in Zeile 3 ist richtig und bekommt keinen Befund:

```fuga finding=E-TYP-09@2
(let [f (fn [x] (+ x 1))]
  (not (f
    (f 1))))
```

Zwei Funktionen vergleicht `=` nicht ([[FN-27]]). Dass `k` in Zeile 3 deshalb auch eine Funktion sein müsste, folgt nur aus diesem Fehler, und die `1` in Zeile 4 ist richtig:

```fuga finding=E-FUNKTION-04@3
(let [f (fn [k j]
          (pair (j 1)
                (= j k)))]
  (f 1 (fn [x] x)))
```

Auch ein Gebrauch, der im Ausdruck des Namens einen Fehler zeigt, legt danach nichts fest. `(f true)` macht aus `a` einen `Bool`, und der hat kein `Lerp`; `(f 1.5)` ist richtig:

```fuga finding=E-TYP-12@2
(let [n 1
      f (fn [a] (mix a a 0.5))
      x (f true)
      y (f 1.5)]
  y)
```

Ein `Bool` neben einer Zahl ist ein Fehler an ihm, und dass `f` hier zweimal steht, macht keinen zweiten daraus:

```fuga finding=E-TYP-09@3
(let [f (fn [x] (+ x x))]
  (= (f 1)
     (< (f 2) 1)))
```
