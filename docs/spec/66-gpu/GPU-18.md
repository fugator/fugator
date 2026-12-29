---
type: rule
id: GPU-18
title: "Was scheitern kann, ist im GPU-Körper E-GPU-05"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# GPU-18 Was scheitern kann, ist im GPU-Körper E-GPU-05

> `!`, `raise`, `catch` und `try` in einem GPU-Körper sind `E-GPU-05`.

Satz N4 zu F2 ([[ADR-0058]]). Für `catch` sagt NE3 Nr. 3 nur „in einem GPU-Körper steht es nicht“; der Code für `catch` und `try` ist neu. Was scheitern kann, sind `raise` ([[FAIL-14]]) und die Formen mit `!` (kern 9.4); `catch` und `try` fangen es ([[88-failure]]):

```fuga finding=E-GPU-05@4 size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))
      fehler (Error :text "kaputt" :unfinished false)]
  (generate (rel 1.0) (fn [p]
    (+ p.uv.x (raise fehler)))))
```

Steht der Text gleich hinter `raise`, ist er dazu ein String im GPU-Körper ([[GPU-41]]):

```fuga finding=E-GPU-04@2,E-GPU-05@2 size=2x1
(generate (rel 1.0) (fn [p]
  (+ p.uv.x (raise "kaputt"))))
```

```fuga finding=E-GPU-05@2,W-HINWEIS-31@2 size=2x1
(generate (rel 1.0) (fn [p]
  (try 1.0 :else 0.0)))
```

```fuga finding=E-GPU-05@2,W-HINWEIS-31@2 size=2x1
(generate (rel 1.0) (fn [p]
  (match (catch 1.0) ((Ok x) x) ((Err e) 0.0))))
```

Auch in einer Funktion, die ein Aufruf hineingibt. Der Fehler steht dort, wo der GPU-Körper sie aufruft ([[GPU-23]]):

```fuga finding=E-GPU-05@4 size=2x1
(let [fehler (Error :text "kaputt" :unfinished false)
      hell (fn [f]
        (generate (rel 1.0) (fn [p]
          (f p.uv.x))))]
  (hell (fn [x] (if (< x 0.5) x (raise fehler)))))
```

Welche Formen mit `!` es gibt, sagt die Bibliothek; `div!` kennt das Modell nicht:

```fuga finding=E-GPU-05@2 open=library size=2x1
(generate (rel 1.0) (fn [p]
  (div! 1.0 p.uv.x)))
```

Außerhalb eines GPU-Körpers meldet der Prüfer nichts, auch in einer Funktion, die auf der CPU läuft:

```fuga clean value=1.0
(try (raise "kaputt") :else 1.0)
```

```fuga clean value=2
(fold 0 [1] (fn [a x] (try (raise "kaputt") :else 2)))
```

```fuga clean open=library
(div! 1.0 2.0)
```

## Modell

```python
def fails(head):
    """raise, catch, try and the forms with ! (kern 9.4: kann scheitern)."""
    return head in ('raise', 'catch', 'try') or head.endswith('!')


@rule('GPU-18')
def failing_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    for line in sorted({line for node in calls_of(facts, fails) for line in reported(node, bodies)}):
        yield Finding('E-GPU-05', line, 'in einem GPU-Körper scheitert nichts')
```
