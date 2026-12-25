---
type: rule
id: GPU-29
title: "Etwas anlegen im GPU-Körper"
status: decided
diagnostic: E-GPU-04
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-29 Etwas anlegen im GPU-Körper

> Im GPU-Körper etwas anzulegen oder zu speichern, etwa eine `Seq` in ein Feld, ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „etwas anlegen oder speichern im GPU-Körper (`Seq` in ein Feld)“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 4 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-04`; der Ausweg ist `fold` oder ein Aggregat (F18, F81):

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (sum (list p.uv.x p.uv.y))))
```

```fuga clean value=2x1[0.75;1.25] size=2x1
(generate (rel 1.0) (fn [p] (+ p.uv.x p.uv.y)))
```

Ebenso eine Liste in Klammern, `append` und ein Pool:

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (sum [p.uv.x p.uv.y])))
```

```fuga finding=E-GPU-04@2
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (for-each [x ps] (count (append (pool Float :capacity 2 :domain :cpu) [x]))))
```

Ebenso eine Liste in einer Instanz von `Lerp`, mit der `mix` dort mischt ([[IFACE-28]]):

```fuga finding=E-GPU-04@3 size=2x1
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (Stufe :n (sum [a.n b.n]))))
(generate (rel 1.0) (fn [p] (let [s (mix (Stufe :n p.uv.x) (Stufe :n 1.0) 0.5)] s.n)))
```

Eine Methode am Wert eines Texels nimmt die Instanz für dessen Typ, hier `Float` ([[GPU-79]], [[IFACE-11]]). Dass die für `Int` eine Liste anlegt, ist dort kein Fehler:

```fuga clean value=2x1[0.25;0.75] size=2x1
(definterface Hell [t] (hell [(x t)] -> (Option Float)))
(instance Hell Int (hell [n] (first [0.5 0.25])))
(instance Hell Float (hell [x] (Some x)))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (or-else (hell (texel a p.px)) 0.0))))
```

## Modell

```python
MADE = ['list', 'append', 'pool', 'iterate-all']    # what makes a collection or a raster; 78-math and 85-data add theirs


@rule('GPU-29')
def made_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    made = calls_of(facts, lambda head: head in MADE) + facts.notes.get('vectors', [])
    for line in sorted({line for node in made for line in reported(node, bodies)}):
        yield Finding('E-GPU-04', line, 'in einem GPU-Körper wird nichts angelegt; fold oder ein Aggregat')
```
