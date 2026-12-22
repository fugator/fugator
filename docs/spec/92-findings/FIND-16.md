---
type: rule
id: FIND-16
title: "Die Argumente eines falschen Aufrufs"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`call_with`, `called` und `miscalled` in [[54-types]], `take` in [[64-collections]], `library_types` in [[73-library]]"
---
# FIND-16 Die Argumente eines falschen Aufrufs

> Bekommt ein Aufruf `E-AUFRUF-01`, `E-AUFRUF-02` oder `E-SAMMLUNG-07`, prüft der Prüfer seine Argumente jedes für sich, nicht gegen die Parameter.

Satz S5i aus dem Nachtrag des Pakets ([[ADR-0109]]). Welches Argument zu viel ist oder welches fehlt, weiß der Prüfer nicht, und damit auch nicht, welches Argument zu welchem Parameter gehört. In `(f true 1)` kann das `true` das falsche Argument sein, aber auch das, das weg soll:

```fuga finding=E-AUFRUF-01@2
(defop f [(x Int)] -> Int x)
(f true 1)
```

Bei der Bibliothek und bei einem `fn` ebenso:

```fuga finding=E-AUFRUF-01@1
(range true 1)
```

```fuga finding=E-AUFRUF-01@1
(vec2 true 1.0 2.0)
```

```fuga finding=E-AUFRUF-01@1
(take 1)
```

```fuga finding=E-AUFRUF-01@1
(mod true 1 2)
```

```fuga finding=E-AUFRUF-01@2
(let [f (fn [x] (+ x 1))]
  (f true 1))
```

Was in einem Argument falsch ist, bleibt falsch:

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(range
  (+ 1 true)
  1)
```

```fuga finding=E-AUFRUF-01@1,E-TYP-09@2
(camera
  (+ 1 true))
```

Auch neben einem Delegate, den ein Aggregat nicht nimmt ([[COLL-46]]), und in ihm:

```fuga finding=E-SAMMLUNG-07@1,E-TYP-09@2
(sum
  [(+ 1 true)]
  (fn [x] (+ x 1)))
```

```fuga finding=E-SAMMLUNG-07@1,E-TYP-09@3
(sum
  [1]
  (fn [x] (not (+ 1 true))))
```

Weil der Prüfer so auch die Sammlung liest, kennt er ihren Typ, wo ihn erst ein Aufruf gibt, und hält hier nicht mehr an:

```fuga finding=E-SAMMLUNG-07@1
(let [f (fn [xs] (mean xs (fn [x] x) :else 0))]
  (f [1 2]))
```

Stimmt die Zahl, prüft er jedes Argument an seinem Parameter:

```fuga finding=E-TYP-09@2
(defop f [(x Int)] -> Int x)
(f true)
```
