---
type: rule
id: TYPE-30
title: "Der Typ nach einem Befund"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`each_of`, `called`, `no_function` und `give_up` in [[54-types]], `same_collection` in [[64-collections]]"
---
# TYPE-30 Der Typ nach einem Befund

> Hat ein Ausdruck einen Befund der Typen, hat er trotzdem den Typ, den die Regel seiner Form auch ohne die falschen Teile nennt; nennt sie ihm keinen, gilt er wie ein Loch.

Satz S3c aus dem Nachtrag des Pakets ([[ADR-0109]]). Ein Vergleich ist ein `Bool`, was auch immer seine Seiten sind, und darum passt `b` nicht zu `+`:

```fuga finding=E-TYP-09@1,E-TYP-09@2
(let [b (= 1 true)]
  (+ 1 b))
```

`mod` gibt ein `Int` ([[NUM-09]]), und ein eigener Operator, was hinter `->` steht:

```fuga finding=E-TYP-09@1,E-TYP-09@2
(let [b (mod 1.5 2)]
  (+ 1.5 b))
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(defop f [(x Int)] -> Int x)
(let [b (f true)]
  (+ 1.5 b))
```

`filter` gibt eine Sammlung wie seine erste. Ist die keine, nennt nichts den Typ, und `b` passt an jede Stelle:

```fuga finding=E-TYP-07@1
(let [b (filter 1 (fn [x] true))]
  (+ 1.5 b))
```

Ebenso ein `if`, dessen Zweige nicht zueinander passen ([[TYPE-25]]):

```fuga finding=E-TYP-09@1
(let [b (if true 1 false)]
  (vec2 b b))
```

Bei der Bibliothek ebenso. `floor-int` gibt ein `Int` ([[LIB-24]]), `float` ein `Float` ([[LIB-28]]):

```fuga finding=E-TYP-09@1,E-TYP-09@2
(let [b (floor-int true)]
  (+ 1.5 b))
```

```fuga finding=E-TYP-09@1,E-TYP-09@2
(let [b (float true)]
  (not b))
```

`max` gibt einen seiner Werte ([[LIB-14]]). Zwei Funktionen vergleicht es nicht ([[FN-27]]), also nennt nichts den Typ, und dass der Wert von `main` eine Funktion wäre, kommt nicht dazu:

```fuga finding=E-FUNKTION-04@1
(max (fn [x] (not x))
  (fn [x] false))
```

```fuga finding=E-FUNKTION-04@1
(let [groesser (fn [a b] (max a b))]
  (groesser (fn [x] (not x))
    (fn [x] false)))
```

`seconds` macht aus einer Zahl eine Dauer und aus einer Dauer eine Zahl ([[TIME-09]]), `dot` gibt, was die Vektoren tragen ([[LIB-36]]). Ohne das Argument nennt nichts den Typ:

```fuga finding=E-TYP-09@1
(let [b (seconds true)]
  (not b))
```

```fuga finding=E-TYP-09@1
(let [b (dot true true)]
  (not b))
```

Auch wo die Zahl der Argumente nicht stimmt, bleibt der Typ, den der Name immer gibt:

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (mod 1 2 3)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (not 1 2)]
  (+ 1 b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (= 1 2 3)]
  (+ 1 b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (rgba 1.0)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (float 1 2)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (count [1] :k)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (cycle (seconds 1.0))]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (hash)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (id-of)]
  (+ 1 b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (over)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (vec2)]
  (not b))
```

Ebenso bei den Namen mit Angaben und bei denen aus [[78-math]] und [[79-poses]]:

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (camera)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (pose 1.0)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (project)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (place)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (cross)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (sin)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (noise2)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (fbm)]
  (not b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (not= 1)]
  (+ 1 b))
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(let [b (gradient-map)]
  (not b))
```

Steht am Kopf eines Pools kein Typ, ist trotzdem bekannt, dass ein Pool herauskommt und was seine Angaben sind; nur der Typ seiner Elemente gilt wie ein Loch. `i` ist darum ein `Int`, ein falsches `:capacity` ist ein zweiter Fehler, und ein Pool in einer Rechnung auch:

```fuga finding=E-TYP-03@1
(count (pool 1 :capacity 4 :domain :cpu :init (fn [i] i)))
```

```fuga finding=E-TYP-03@2,E-TYP-09@3
(count (pool
  1
  :capacity 1.5 :domain :cpu))
```

```fuga finding=E-TYP-03@1,E-TYP-06@1
(+ (pool 1 :capacity 4 :domain :cpu) 1)
```

Ob über etwas, das keine Sammlung ist, eine Liste oder ein Pool herauskommt, sagt die Regel von `for-each` nicht. Der Ausdruck gilt wie ein Loch, und zwei Gebräuche, die nicht zueinander passen, sind kein zweiter Fehler:

```fuga finding=E-TYP-07@1
(let [r (for-each [x 1] x)]
  (if (not r) (+ r 1) 2))
```

Ebenso die Elemente einer Zelle, deren Startwert keinen ganzen Typ hat ([[PREV-08]]). `b` legt einen `Bool` hinein, und `(+ x 1)` rechnet damit; beides ist kein zweiter Fehler, denn was die Zelle hält, sagt erst ein Startwert mit Typ:

```fuga finding=E-TYP-01@1
(let [a (prev b []) b [true]]
  (for-each [x a] (+ x 1)))
```

Ist ein Argument ein Loch, nennt auch die Regel von `floor-int` keinen Typ, denn sie spricht von einer `Float`, und was dort stehen wird, zeigt erst die Reparatur:

```fuga finding=E-FORM-02@1,E-AUFRUF-01@1
(let [b (floor-int (if true) 1)]
  (not b))
```
