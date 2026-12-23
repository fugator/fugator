---
type: rule
id: GPU-35
title: "Nativer Operator pro Element"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
diagnostic: E-GPU-07
---
# GPU-35 Nativer Operator pro Element

> Ein nativer Operator pro Element einer GPU-Sammlung ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „nativer Operator pro Element“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 10 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-07`; der Ausweg ist ein Operator über die ganze Sammlung (F39). `(Teilchen :pos (schubse t.pos))` im Körper eines `for-each` über einen GPU-Pool. Kennt das Modell `schubse` nicht, hält es an:

```fuga clean open=library
(let [ps (pool Float :capacity 2)]
  (for-each [t ps] (schubse t)))
```

Erklärt ihn ein `defnative` ([[NATIVE-22]]), ist es der Fehler, in der Zeile des Aufrufs:

```fuga finding=E-GPU-07@4 open=native-code
(defnative schubse [(x Float)] -> Float
  :crate "fugator-test" :symbol "schubse" :pure :deterministic)
(let [ps (pool Float :capacity 2)]
  (for-each [t ps] (schubse t)))
```

Ebenso je Texel, auch durch einen Operator hindurch, und wenn der Aufruf über ein Raster gehoben ist ([[RASTER-30]]); dass er auf der GPU rechnet, ändert nichts:

```fuga finding=E-GPU-07@4,E-GPU-07@5 open=native-code size=2x1
(defnative schubse [(x Float)] -> Float
  :crate "fugator-test" :symbol "schubse" :domain :gpu)
(defop weiter [(x Float)] -> Float (schubse x))
(let [a (generate (rel 1.0) (fn [p] (weiter 1.0)))
      b (schubse a)]
  b)
```

Über die ganze Sammlung und über ein ganzes Raster darf er rechnen, und in einem `for-each` über eine Liste läuft er auf der CPU:

```fuga clean open=native-code size=2x1
(defnative glaette [(t (Texture Float))] -> (Texture Float)
  :crate "fugator-test" :symbol "glaette" :domain :gpu)
(glaette (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga clean open=native-code
(defnative schubse [(x Float)] -> Float
  :crate "fugator-test" :symbol "schubse")
(for-each [t [1.0 2.0]] (schubse t))
```

`delay` ist auch nativ ([[NATIVE-01]]); je Element ist es derselbe Fehler, um die ganze Sammlung darf es stehen:

```fuga finding=E-GPU-07@2
(let [ps (pool Float :capacity 2)]
  (for-each [t ps] (delay t 0.05)))
```

```fuga clean value=gpu<1.0|1.0>,gpu<1.0|1.0>
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (delay ps 0.05))
```

## Modell

```python
NATIVE = []           # functions(facts) -> the places where native code computes; chapter 89 adds its own


@rule('GPU-35')
def native_per_element(facts):
    bodies = gpu_bodies(facts)
    for line in sorted({line for places in NATIVE for node in places(facts) for line in reported(node, bodies)}):
        yield Finding('E-GPU-07', line, 'ein nativer Operator je Element auf der GPU; nimm einen über die ganze Sammlung')
```
