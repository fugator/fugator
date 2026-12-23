---
type: rule
id: TEXT-05
title: "Was in einem GPU-Körper geht"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "Was keine Regel in einem GPU-Körper verbietet, darf dort stehen ([[GPU-17]]); was eine Liste anlegt, nennt `MADE` ([[GPU-29]]) in [[85-data]], einen String und eine Map meldet [[GPU-41]]."
---
# TEXT-05 Was in einem GPU-Körper geht

> `pair`, `is-none`, `at`, `contains?` und die Instanzen, die `derive` schreibt, gehen auch in einem GPU-Körper.

Satz N5 in seinem neuen Wortlaut aus Nachtrag 1, zu P1 ([[ADR-0112]]). Sie legen nichts an und lesen keine Geometrie:

```fuga clean value=2x1[0.25;0.75] size=2x1
(generate (rel 1.0) (fn [p] (let [q (pair p.uv.x 1.0)] q.first)))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(generate (rel 1.0) (fn [p] (if (is-none (Some p.uv.x)) 0.0 1.0)))
```

```fuga clean value=2x1[0.25;0.75] size=2x1
(defrecord L (x Float))
(derive Lerp L)
(generate (rel 1.0) (fn [p] (let [m (lerp (L :x 0.0) (L :x 1.0) p.uv.x)] m.x)))
```

`at` und `contains?` lesen eine Liste, im GPU-Körper eine, deren Länge der Text zeigt ([[COLL-66]]); jede andere nur über `bounded` ([[GPU-42]]):

```fuga clean value=2x1[0.25;0.25] size=2x1
(let [xs [0.5 0.25]]
  (generate (rel 1.0) (fn [p] (or-else (at xs 1) 0.0))))
```

Alle übrigen geben einen String, eine Map oder eine Liste oder nehmen sie: dort `E-GPU-04` ([[GPU-41]], [[GPU-29]]). `points` und `length-of` sind `E-GPU-03` ([[GPU-39]]), `at!` ist `E-GPU-05` ([[DATA-30]]).

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (if (= (str p.uv.x) "a") 1.0 0.0)))
```

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (sum (reverse [p.uv.x 1.0]))))
```

Auch wo die Liste von außen kommt, legt `reverse` darin eine neue an:

```pycon
>>> facts = gather(read('(let [xs [0.5 0.25]] (generate (rel 1.0) (fn [p] (sum (reverse xs)))))'))
>>> [f.code for f in made_on_the_gpu(facts)]
['E-GPU-04']
```
