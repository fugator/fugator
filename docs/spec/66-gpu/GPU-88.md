---
type: rule
id: GPU-88
title: "Nativer Code hinter :init"
status: proposed
decisions:
  - "[[ADR-0168]]"
diagnostic: E-GPU-07
---
# GPU-88 Nativer Code hinter :init

> Auch im Delegate hinter `:init` eines Pools auf der GPU ist ein nativer Operator ein Fehler, `E-GPU-07`.

Antwort 1 auf [[NR-180]] ([[ADR-0168]]). Der Delegate rechnet je Platz ([[COLL-14]]), also je Element ([[GPU-35]]). So darf `:init` auf der GPU rechnen, und ein Pool mit hunderttausend Teilchen ist schnell gefüllt.

```fuga finding=E-GPU-07@3 open=native-code
(defnative wuerfle [(i Int)] -> Float
  :crate "fugator-test" :symbol "wuerfle")
(pool Float :capacity 2 :init (fn [i] (wuerfle i)))
```

Auch durch einen Operator hindurch, in der Zeile des Aufrufs, der ihn erreicht, und wenn hinter `:init` nur sein Name steht:

```fuga finding=E-GPU-07@5 open=native-code
(defnative wuerfle [(i Int)] -> Float
  :crate "fugator-test" :symbol "wuerfle")
(defop start [(i Int)] -> Float (* 2.0 (wuerfle i)))
(pool Float :capacity 2
  :init (fn [i] (start i)))
```

```fuga finding=E-GPU-07@4 open=native-code
(defnative wuerfle [(i Int)] -> Float
  :crate "fugator-test" :symbol "wuerfle")
(pool Float :capacity 2
  :init wuerfle)
```

Ebenso, wo die Funktion als Argument kommt ([[GPU-35]]):

```fuga finding=E-GPU-07@6 open=native-code
(defnative wuerfle [(i Int)] -> Float
  :crate "fugator-test" :symbol "wuerfle")
(defop voll [(f (Fn [Int] Float))] -> Float
  (let [ps (pool Float :capacity 2 :init f)] 1.0))
(voll
  wuerfle)
```

Wer die Startwerte aus fremdem Code braucht, rechnet sie vorher als Liste und liest sie hinter `:init`:

```fuga clean open=native-code
(defnative wuerfle [(i Int)] -> Float
  :crate "fugator-test" :symbol "wuerfle")
(let [werte (for-each [i (range 2)] (wuerfle i))]
  (pool Float :capacity 2 :init (fn [i] (or-else (at werte i) 0.0))))
```

Oder er rechnet neben der Funktion, einmal für alle Plätze:

```fuga clean open=native-code
(defnative wuerfle [(i Int)] -> Float
  :crate "fugator-test" :symbol "wuerfle")
(pool Float :capacity 2 :init (let [k (wuerfle 3)] (fn [i] k)))
```

An einem Pool auf der CPU läuft fremder Code je Platz, wie in einem `for-each`:

```fuga clean open=native-code
(defnative wuerfle [(i Int)] -> Float
  :crate "fugator-test" :symbol "wuerfle")
(pool Float :capacity 2 :domain :cpu :init (fn [i] (wuerfle i)))
```

`delay` ist auch nativ ([[NATIVE-01]]). Hinter `:init` ist es schon ein Fehler, weil es Zustand hält ([[COLL-58]]), und der Prüfer sagt nur das:

```fuga finding=E-REIN-01@1,E-REIN-05@1
(pool Float :capacity 2 :init (fn [i] (delay 1.0 0.05)))
```

## Modell

```python
@rule('GPU-88')
def native_in_init(facts):
    inits = [i for i in facts.notes.get('inits', []) if shown(node_at(facts, i.path[:-1]), facts) == 'pool']
    bodies = [(place, line) for place, worth, line in computed_per_element(inits, facts)]
    for line in sorted({line for node in facts.notes.get('native-codes', []) for line in reported(node, bodies)}):
        yield Finding('E-GPU-07', line, 'ein nativer Operator je Platz eines Pools auf der GPU; rechne die Startwerte vorher als Liste')
```
