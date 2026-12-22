---
type: rule
id: DEFOP-39
title: "Ein Vorgabewert sieht keinen Parameter"
status: decided
diagnostic: E-NAME-01
decisions:
  - "[[ADR-0100]]"
---
# DEFOP-39 Ein Vorgabewert sieht keinen Parameter

> Ein Name in einem Vorgabewert, der wie ein Parameter seines Operators heißt, und ein Feldpfad, der auf ihn verweist, sind `E-NAME-01`, außer der Vorgabewert bindet den Namen selbst.

Der Satz S1b aus [[ADR-0100]]; mit [[DEFOP-38]] beantwortet er [[NR-87]] ohne Karte. `E-NAME-01` ist der Code für einen Namen, dessen Bindung die Stelle zwar umfasst, dort aber nicht sichtbar ist, wie in [[LET-03]] und [[LET-08]]. Ein Parameter davor, ein Feldpfad auf einen Parameter ([[LET-07]]) und ein Funktionsparameter als Vorgabewert eines anderen:

```fuga finding=E-NAME-01@1
(defop g [(x Float) :k (k Float :default (* 2.0 x))] -> Float k)
(g 1.0)
```

```fuga finding=E-NAME-01@2
(defrecord Punkt (x Float) (y Float))
(defop g [(p Punkt) :k (k Float :default p.x)] -> Float k)
(g (Punkt :x 1.0 :y 2.0))
```

```fuga finding=E-NAME-01@1
(defop f [(x Float) (g (Fn [Float] Float)) :h (h (Fn [Float] Float) :default g)] -> Float (h x))
(f 1.0 (fn [v] (* v 2.0)))
```

Auch in einem `prev`, wo ein Name sonst auf eine spätere Bindung verweisen darf ([[LET-03]]); das `prev` ist dort zudem Zustand ([[DEFOP-38]]):

```fuga finding=E-FREI-01@1,E-NAME-01@1
(defop g [(x Float) :k (k Float :default (prev x 0.0))] -> Float k)
(g 1.0)
```

Bindet der Vorgabewert den Namen selbst, meint er diese Bindung. Hier bindet der `fn` sein `x`, dann ein `let`:

```fuga clean value=2.0
(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default (fn [x] (* x 2.0)))] -> Float (f x))
(anwenden 1.0)
```

```fuga clean value=7.0
(defop f [(x Float) :k (k Float :default (let [x 2.0] (* x 3.0)))] -> Float (+ x k))
(f 1.0)
```

## Modell

Der Prüfer liest einen Vorgabewert mit den Parametern seines Operators in Sicht, aber keinem davon bereit, und merkt jeden Namen, der einen von ihnen meint, als ungesehen (`scan_defop` in [[52-defop]]); bindet der Vorgabewert den Namen selbst, meint der Name diese Bindung.

```python
@rule('DEFOP-39')
def default_sees_no_parameter(facts):
    """A name in a default that means a parameter of its operator, also before a field path, is E-NAME-01."""
    for use in facts.uses:
        if use.how == 'unseen':
            yield Finding('E-NAME-01', use.line, f"der Vorgabewert sieht den Parameter '{use.name}' nicht")
```
