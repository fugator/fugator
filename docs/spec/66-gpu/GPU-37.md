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

Ebenso, wo der Weg zurück nur über einen bloßen Namen führt; hier ruft `dunkel` über `fold` wieder `hell` auf:

```fuga finding=E-GPU-06@3 size=2x1
(defop hell [(a Float) (n Int)] -> Float (if (= n 0) a (dunkel a (- n 1))))
(defop dunkel [(a Float) (n Int)] -> Float (fold a (range 3) hell))
(generate (rel 1.0) (fn [p] (hell p.uv.x 3)))
```

Ebenso eine Methode, die sich selbst aufruft, auch über einen Operator:

```fuga finding=E-GPU-06@3 size=2x1
(definterface Potenz [t] (potenz [(x t) (n Int)] -> t))
(instance Potenz Float (potenz [x n] (if (< n 1) 1.0 (* x (potenz x (- n 1))))))
(generate (rel 1.0) (fn [p] (potenz p.uv.x 3)))
```

```fuga finding=E-GPU-06@4 size=2x1
(definterface Halb [t] (halb [(x t)] -> t))
(instance Halb Float (halb [x] (if (< x 0.5) x (weiter x))))
(defop weiter [(x Float)] -> Float (halb (* x 0.5)))
(generate (rel 1.0) (fn [p] (weiter p.uv.x)))
```

Ruft sie nur die einer anderen Instanz auf, ist es keine:

```fuga clean value=2x1[1.0;2.0] size=2x1
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Int (hell [n] (float n)))
(instance Hell Float (hell [x] (hell (+ (floor-int (* x 2.0)) 1))))
(generate (rel 1.0) (fn [p] (hell p.uv.x)))
```

Ebenso eine Instanz von `Lerp`, die sich selbst aufruft, wenn `mix` sie dort nimmt ([[IFACE-28]]):

```fuga finding=E-GPU-06@3 size=2x1
(defenum Weg (A) (B (n Int)))
(instance Lerp Weg (lerp [a b w] (lerp a b w)))
(generate (rel 1.0) (fn [p] (match (mix (A) (B 1) 0.5) ((A) 0.0) ((B n) 1.0))))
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

Ein Operator oder eine Methode ruft sich selbst auf, auch über andere, wenn von ihrem Körper ein Weg der Aufrufe, denen der Prüfer aus einem GPU-Körper folgt ([[66-gpu]]), zu ihm zurückführt.

```python
def returns(body, facts):
    """Does a call in this body lead back to what it is the body of, also through others?"""
    reached, todo = [], [body]
    while todo:
        new = [callee for callee, line in called_from(todo.pop(), facts) if callee not in reached]
        reached += new
        todo += new
    return any(lies_in(body, callee) for callee in reached)


@rule('GPU-37')
def recursion_on_the_gpu(facts):
    for line in sorted({line for body, line in gpu_bodies(facts) if line is not None and node_at(facts, body[:-1]).items[0].text != 'fn' and returns(body, facts)}):
        yield Finding('E-GPU-06', line, 'Rekursion im GPU-Körper; der Ausweg ist iterate')
```
