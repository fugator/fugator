---
type: rule
id: FAIL-02
title: "Wann ein Wert fehlt"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`value_at` und `all_of` in [[20-expressions]]"
---
# FAIL-02 Wann ein Wert fehlt

> Ein Ausdruck hat keinen Wert, wenn er scheitert oder wenn ihm ein Wert fehlt, den er braucht.

Satz S5b, aus Regel 1 in `ne-abschluss.md` 5.2b; „Er“ ist dort der Ausdruck aus [[FAIL-01]]. Ein Operator der Bibliothek braucht alle seine Argumente ([[INCR-03]]):

```fuga clean value=_
(+ 1 (at! [1 2] 5))
```

Regel 8 dort sagt: „Ein Name, dessen Wert fehlt und den in diesem Tick niemand braucht, stört nichts.“ Das folgt aus diesem Satz und [[INCR-04]] und ist keine eigene Regel. `z` scheitert ab dem zweiten Tick, und niemand merkt es:

```fuga clean value=1,2,3,4,5
(let [t (+ (prev t 0) 1)
      z (at! [1] t)]
  t)
```

`and` und `or` rechnen jedes Argument ([[LIB-05]], [[LIB-06]]) und schützen deshalb nichts. Der Weg ist ein `if`:

```fuga clean value=_
(let [xs [0 0 0] i 3]
  (and (< i 3) (= (at! xs i) 0)))
```

```fuga clean value=false
(let [xs [0 0 0] i 3]
  (if (< i 3) (= (at! xs i) 0) false))
```

Auch wer eine Funktion bekommt, braucht, was sie von außen benutzt ([[FN-03]], kern 3 Nr. 4), selbst über einer leeren Liste:

```fuga clean value=_ unfinished=1
(let [a _] (filter (list Int) (fn [x] (< x a))))
```

Ein Parameter `_` braucht sein Argument nicht, an einem `defop` ([[DEFOP-36]]), an seinem bloßen Namen und an einem `fn` ([[LET-09]]):

```fuga clean value=1
(defop eins [(_ Int)] -> Int 1)
(eins (at! [1 2] 5))
```

```fuga clean value=1
(defop eins [(_ Int)] -> Int 1)
(let [f eins] (f (at! [1 2] 5)))
```

```fuga clean value=3
(let [f (fn [_ x] x)] (f (at! [1 2] 5) 3))
```

Jedes andere braucht er:

```fuga clean value=_
(defop zwei [(_ Int) (x Int)] -> Int x)
(zwei 3 (at! [1 2] 5))
```

```fuga clean value=_
(let [f (fn [_ x] x)] (f 3 (at! [1 2] 5)))
```

Bekommt ein Texel-Operator an dieser Stelle ein Raster, braucht er es doch, denn aus ihm kommt die Größe des Ergebnisses ([[RASTER-30]]):

```fuga finding=W-HINWEIS-30@2 value=_
(defop weiss [(_ Float)] -> Float 1.0)
(let [a (generate (pixels 2 1) (fn [p] 0.5))] (weiss (if (at! [true] 1) a a)))
```

```fuga clean value=2x1[1.0;1.0]
(defop weiss [(_ Float)] -> Float 1.0)
(let [a (generate (pixels 2 1) (fn [p] 0.5))] (weiss a))
```
