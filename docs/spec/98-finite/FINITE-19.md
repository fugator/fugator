---
type: rule
id: FINITE-19
title: "Ein unendliches Literal als Startwert"
status: decided
decisions:
  - "[[ADR-0162]]"
diagnostic: E-ZUSTAND-03
---
# FINITE-19 Ein unendliches Literal als Startwert

> Ist der Startwert einer Zelle ein Literal, das zu Unendlich gerundet wird, oder steht ein solches als Komponente, Feld oder Element darin, meldet der Prüfer dort `E-ZUSTAND-03`, außer unter `:nan-guard false`.

Satz N39 zu P6 ([[ADR-0162]]), aus der Präzisierung zu `ne-abschluss.md` 6.5: „Steht ein nicht endlicher Startwert als Literal im Text, meldet `check` das bei eingeschaltetem Schutz als Fehler.“ Ein Literal für NaN gibt es in Fuga nicht, also ist es eine Zahl ab etwa 3,4 · 10³⁸ ([[NUM-10]]):

```fuga finding=E-ZUSTAND-03@1
(let [x 1.0] (prev x 400000000000000000000000000000000000000.0))
```

```fuga finding=E-ZUSTAND-03@2
(let [v (vec2 1.0 1.0)]
  (prev v (vec2 0.0 -400000000000000000000000000000000000000)))
```

```fuga finding=E-ZUSTAND-03@3
(defrecord P (a Float) (b (List Float)))
(let [p (P :a 1.0 :b [1.0])]
  (prev p (P :a 0.0 :b [1.0 400000000000000000000000000000000000000.0])))
```

```fuga finding=E-ZUSTAND-03@2
(let [xs [1.0 2.0]]
  (prev xs [400000000000000000000000000000000000000.0 1.0]))
```

```fuga finding=E-ZUSTAND-03@1
(let [x (Some 1.0)] (prev x (Some 400000000000000000000000000000000000000.0)))
```

Auch ein Paar, eine `pose` und eine `camera` haben Felder ([[DATA-03]], [[POSE-06]], [[CAM-04]]):

```fuga finding=E-ZUSTAND-03@2
(let [p (pair 1.0 2.0)]
  (prev p (pair 400000000000000000000000000000000000000.0 1.0)))
```

```fuga finding=E-ZUSTAND-03@2
(let [p (pose)]
  (prev p (pose :scale 400000000000000000000000000000000000000.0)))
```

```fuga finding=E-ZUSTAND-03@4
(let [k (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)]
  (prev k
        (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0)
                :fov 400000000000000000000000000000000000000.0)))
```

Dasselbe an den Startwerten aus [[FINITE-18]]:

```fuga finding=E-ZUSTAND-03@1
(Control c :default 400000000000000000000000000000000000000.0)
(control c)
```

```fuga finding=E-ZUSTAND-03@1,E-ZUSTAND-03@2
(defisland a :tick 60 :out [(n Float :init 400000000000000000000000000000000000000.0)] (send 1.0 -> n))
(port a n :init 400000000000000000000000000000000000000.0)
```

```fuga finding=E-ZUSTAND-03@1
(Stored hoch :type Float :else 400000000000000000000000000000000000000.0)
(stored hoch)
```

Eine Rechnung, in der ein solches Literal steht, meldet der Prüfer nicht. Hier ist der Startwert 1.0:

```fuga clean value=1.0,1.0
(let [x 1.0] (prev x (min 400000000000000000000000000000000000000.0 1.0)))
```

Wo der Startwert gerechnet Unendlich ist, gilt [[FINITE-15]]. Unter `:nan-guard false` ist Unendlich ein Startwert wie jeder andere ([[ISLAND-43]]):

```fuga clean value=0.0,3.0,3.0
(defisland a :tick 60 :nan-guard false :out [(n Float :init 0.0)]
  (let [best (min (prev best 400000000000000000000000000000000000000.0) 3.0)]
    (send best -> n)))
(port a n)
```

Haben zwei Islands einen Namen ([[ISLAND-16]]), zählt jede für sich, die zweite wie die erste, mit ihrem Startwert und mit ihrem `:nan-guard`:

```fuga finding=E-NAME-02@2,E-ZUSTAND-03@2
(defisland a :tick 60 :out [(n Float :init 0.0)] (send 1.0 -> n))
(defisland a :tick 60 :out [(n Float :init 400000000000000000000000000000000000000.0)] (send 1.0 -> n))
1
```

```fuga finding=E-NAME-02@2
(defisland a :tick 60 :out [(n Float :init 0.0)] (send 1.0 -> n))
(defisland a :tick 60 :nan-guard false :out [(n Float :init 0.0)]
  (let [b (min (prev b 400000000000000000000000000000000000000.0) 3.0)] (send b -> n)))
1
```

```fuga finding=E-NAME-02@3,E-ZUSTAND-03@2
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [b (min (prev b 400000000000000000000000000000000000000.0) 3.0)] (send b -> n)))
(defisland a :tick 60 :nan-guard false :out [(n Float :init 0.0)]
  (let [b (min (prev b 400000000000000000000000000000000000000.0) 3.0)] (send b -> n)))
1
```

## Modell

```python
@rule('FINITE-19')
def endless_start(facts):
    for start in written_starts(facts):
        for literal in endless_in(start, facts):
            yield Finding('E-ZUSTAND-03', literal.line, f'{literal.text} ist als Float Unendlich, und ein Startwert ist endlich')
```
