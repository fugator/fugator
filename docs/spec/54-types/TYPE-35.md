---
type: rule
id: TYPE-35
title: "Befunde neben einem Loch"
status: proposed
decisions:
  - "[[ADR-0150]]"
implementation: "`hole` in [[54-types]]: Ein Loch hat einen Typ, den noch nichts festlegt; was am Ende noch an ihm hängt, lässt `settle` offen. `in_sight` in [[20-expressions]] nennt die Namen, die ein Ausdruck dort gebrauchen kann"
---
# TYPE-35 Befunde neben einem Loch

> Neben einem Loch meldet der Prüfer einen Befund der Typen, wenn es bei jedem Ausdruck an dessen Stelle einen gäbe, auch bei einem von einem Typ, den das Programm noch nicht nennt, und sonst keinen.

Satz N10 ([[ADR-0150]]), Karte 2: „Die, die auf jeden Fall bleiben“. Er steht an der Stelle von [[TYPE-07]]. Das Programm der Karte: Neben der Zahl `n` kann in das Loch nur eine Zahl, also ist `a` eine, und `not` nimmt einen `Bool`:

```fuga finding=E-TYP-09@2 open=holes
(let [n 1  a (if true n _)]
  (not a))
```

Welcher Zweig zuerst steht, ist gleich:

```fuga finding=E-TYP-09@2 open=holes
(let [n 1  a (if true _ n)]
  (not a))
```

```fuga finding=E-FUNKTION-01@1,E-TYP-09@2 open=holes
(let [n (if true (fn [x] _) (fn [y] true))]
  (+ 1 (n 1)))
```

```fuga finding=E-FUNKTION-01@1,E-TYP-09@2 open=holes
(let [n (if true (fn [y] true) (fn [x] _))]
  (+ 1 (n 1)))
```

Auch an einem Rechenzeichen, das neben dem Loch keinen `Bool` nimmt, was auch immer dort steht:

```fuga finding=E-TYP-09@1 open=holes
(+ _ true)
```

Ein Loch ist ein Ausdruck und hat einen Typ. Zwei Gebräuche, die sich widersprechen, tun es bei jedem; der Befund steht, wo er bei einem Parameter stünde:

```fuga finding=E-TYP-09@2 open=holes
(let [x _
      a (+ x 1)]
  (not x))
```

```fuga finding=E-TYP-10@3 open=holes
(let [f (fn [x] x)
      a (f _)
      b (if (f true) 1 (f 1))]
  b)
```

Steht in einer Liste eine Funktion neben dem Loch, ist nur sie falsch ([[FN-27]]), denn in das Loch passt auch etwas anderes:

```fuga finding=E-FUNKTION-02@2 open=holes
[_
 (fn [x] x)]
```

Was ein Ausdruck dort heilt, meldet der Prüfer nicht. Hier fehlte `xs` ein Typ und `x` einer; `(append xs [1])` und `2.0` legten sie fest:

```fuga clean open=holes
(let [xs []] _)
```

```fuga clean open=holes
(let [f (fn [x] (+ x _))
      y (f _)]
  1)
```

Das geht nur, wo der Name im Loch zu sehen ist. In Zeile 2 meint `x` die Liste aus Zeile 1 ([[LET-06]]):

```fuga clean open=holes
(let [x []]
  (let [a _
        x 1]
    a))
```

An die leere Liste in Zeile 3 kommt dagegen kein Ausdruck in Zeile 2 heran, auch kein `prev` ([[LET-04]]):

```fuga finding=E-TYP-01@3 open=holes
(let [x 1]
  (let [a _
        x []]
    a))
```

Ebenso eine Zahl ohne Punkt, die mit einem `Float` im Loch einer wäre ([[NUM-08]]): Mit `1.0` gibt `mix` eine `Float`, und 3000000000 ist als `Float` erlaubt:

```fuga clean open=holes
(+ _ (mix 2 3 0.5))
```

```fuga clean open=holes
(let [n 3000000000
      a _]
  n)
```

```fuga clean open=holes
(let [p _]
  (+ p.farbe 3000000000))
```

Eine Zahl, an deren Typ das Loch nichts ändern kann, bleibt, was sie ohne es wäre. Hier macht der Aufruf mit 1 aus ihr einen `Int`, und dafür ist sie zu groß:

```fuga finding=E-TYP-09@1 open=holes
(pair _ (let [f (fn [x] (+ x 3000000000))]
  (f 1)))
```

Den Typ einer Zelle legt ihr Startwert allein fest ([[PREV-07]]), auch wenn das `prev` über einem Loch steht. Ist der Startwert selbst eines, sagt es der Ausdruck dort:

```fuga finding=E-TYP-09@3 open=holes
(let [g 1
      n (prev _ g)]
  (not n))
```

```fuga finding=E-TYP-09@3 open=holes
(let [x (prev x _)]
  (if (not x)
    (+ x 1)
    2))
```

```fuga clean open=holes
(let [x (+ (prev x _) 1)] x)
```

Ebenso, wenn der Typ des Startwerts erst aus dem Loch folgt: Mit `[1]` dort hat er einen, nur kein `Bool` wird aus einer Summe. Was ohne das Loch offen bleibt, wie die Elemente von `[]`, bleibt es ([[TYPE-29]]):

```fuga clean open=holes
(let [n (prev n (sum _))]
  (+ n 1))
```

```fuga finding=E-TYP-09@2 open=holes
(let [n (prev n (sum _))]
  (if n 1 2))
```

```fuga finding=E-TYP-01@1 open=holes
(let [p (prev p (pair [] (sum _)))]
  1)
```

Dasselbe gilt für den `:default` eines Controls ([[SRC-25]]):

```fuga clean open=holes
(Control c :default (sum _))
(+ (control c) 1)
```

Ein `prev` liest die Zelle seiner Bindung; ist sein Startwert ein Loch, ist es also immer noch, was `y` ist:

```fuga finding=E-TYP-09@3 open=holes
(let [y true
      x (prev y _)]
  (+ x 1))
```

Einen Typ mit einem Feld `farbe` nennt dieses Programm nicht; wer das Loch füllt, schreibt vielleicht erst den Record dazu:

```fuga clean open=holes
(let [p _]
  p.farbe)
```

Welchen Typ das Feld hat, ist dann offen, aber es ist einer:

```fuga finding=E-TYP-09@3 open=holes
(let [p _]
  (if (not p.farbe)
    (+ p.farbe 1)
    2))
```

```fuga clean open=holes
(let [p _]
  (if (not p.farbe)
    (+ p.breite 1)
    2))
```

```fuga finding=E-TYP-09@4 open=holes
(defrecord Punkt (x Float))
(let [p _
      ps [p (Punkt :x 1.0)]]
  (not p.x))
```

Was an einer Stelle herauskommt, die der Prüfer nicht kennt, gilt ihm wie ein Loch ([[FIND-03]], [[FIND-12]]):

```fuga finding=E-TYP-09@1 open=library
(+ (punkte 1) true)
```

```fuga finding=E-FORM-03@1,E-TYP-09@2
(defop f [x] -> Int 1)
(+ (f 1) true)
```

Was aber wie ein Loch gilt, weil sein Name oder sein Typ schon einen Befund hat, dazu sagt [[TYPE-36]] etwas anderes.

Von einem Typ, den nur die Bibliothek kennt, weiß das Modell nichts, und neben einem Wert davon meldet es auch nicht, was bei jedem Typ falsch wäre:

```fuga clean open=library
(OscIn tisch :port 9000 :out [(x Wolke :init 1)])
(+ (port tisch x) true)
```
