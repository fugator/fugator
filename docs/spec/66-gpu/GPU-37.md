---
type: rule
id: GPU-37
title: "Rekursion im GPU-Körper"
status: decided
diagnostic: E-GPU-06
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-37 Rekursion im GPU-Körper

> Rekursion im GPU-Körper ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Rekursion im GPU-Körper“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 12 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-06`; der Ausweg ist `iterate` (F38). Ein `defop`, der sich selbst aufruft, im Delegate von `generate`; der Fehler steht am Aufruf ([[GPU-23]]):

```fuga finding=E-GPU-06@2 size=2x1
(defop potenz [(x Float) (n Int)] -> Float (if (< n 1) 1.0 (* x (potenz x (- n 1)))))
(generate (rel 1.0) (fn [p] (potenz p.uv.x 3)))
```

Ebenso, wo ein Aufruf über ein Raster den Operator liftet ([[RASTER-31]]):

```fuga finding=E-GPU-06@3 size=2x1
(defop potenz [(x Float) (n Int)] -> Float (if (< n 1) 1.0 (* x (potenz x (- n 1)))))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (potenz a 3))
```

Ebenso, wo der bloße Name des Operators im GPU-Körper steht; er steht für den `fn`, der ihn dort aufruft ([[FN-05]]). Der Fehler steht wie bei diesem `fn` an seinem Aufruf des Operators, also am Namen, und am Aufruf `(g …)`, der zu ihm führt:

```fuga finding=E-GPU-06@3,E-GPU-06@4 size=2x1
(defop halb [(x Float)] -> Float (if (< x 0.5) x (halb (* x 0.5))))
(generate (rel 1.0) (fn [p]
  (let [g halb]
    (g p.uv.x))))
```

Auf der CPU rechnet derselbe Operator ([[PURE-26]]), und `iterate` geht auch im GPU-Körper:

```fuga clean value=8.0
(defop potenz [(x Float) (n Int)] -> Float (if (< n 1) 1.0 (* x (potenz x (- n 1)))))
(potenz 2.0 3)
```

```fuga clean value=2x1[0.015625;0.421875] size=2x1
(generate (rel 1.0) (fn [p] (iterate 1.0 3 (fn [a i] (* a p.uv.x)))))
```

## Modell

Ob ein Operator sich selbst aufruft, auch über andere, sagt [[PURE-25]].

```python
@rule('GPU-37')
def recursion_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    defops = [node for node, b in facts.notes.get('defops', []) if recursive_calls(node, facts)]
    for line in sorted({line for node in defops for line in reported(node, bodies)}):
        yield Finding('E-GPU-06', line, 'Rekursion im GPU-Körper; der Ausweg ist iterate')
```
