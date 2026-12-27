---
type: rule
id: GPU-36
title: "send pro Element im GPU-Körper"
status: decided
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-36 send pro Element im GPU-Körper

> Ein `send` pro Element im GPU-Körper ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`send` pro Element im GPU-Körper“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 11 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-12`; der Ausweg ist die Zahl über `readback` (F60). `treffer` ist ein Ausgang von `main` ([[PORT-32]]):

```pycon
>>> facts = gather(read('(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]\n  (for-each [p ps] (send p -> treffer)))'))
>>> [(f.code, f.line) for f in RULES['GPU-36'](facts)], facts.undetermined
([('E-GPU-12', 2)], [])
```

Über einen Pool mit `:domain :cpu` ist es kein Befund:

```fuga clean value=() effects=1.5->treffer;1.5->treffer
(let [ps (pool Float :capacity 2 :domain :cpu :init (fn [i] 1.5))]
  (for-each [p ps] (send p -> treffer)))
```

Der Pool muss nicht selbst an dieser Stelle stehen. Auch was ein `do`, ein `reset-when` oder ein Aufruf gibt, ist einer:

```fuga finding=E-GPU-12@1
(for-each [p (do (pool Int :capacity 2 :init (fn [i] i)))] (send p -> q))
```

```fuga finding=E-GPU-12@1
(for-each [p (reset-when false (pool Int :capacity 2 :init (fn [i] i)))] (send p -> q))
```

```fuga finding=E-GPU-12@3
(let [ps (pool Int :capacity 2)
      f (fn [xs] (append xs [1]))]
  (for-each [p (f ps)] (send p -> q)))
```

Hat das Programm auch einen Pool auf der anderen Seite, folgt der Prüfer dem Ausdruck, so weit der Text es zeigt:

```fuga finding=E-GPU-12@5
(let [t (+ (prev t 0) 1)
      c (pool Int :capacity 2 :domain :cpu)
      o (if (< t 2) (Some t) (None))
      ps (match o ((Some n) (do (pool Int :capacity 2))) (_ (pool Int :capacity 3)))]
  (for-each [p ps] (send p -> q)))
```

```fuga clean value=() effects=0->q;1->q
(let [g (pool Int :capacity 2)]
  (for-each [p (do (pool Int :capacity 2 :domain :cpu :init (fn [i] i)))] (send p -> q)))
```

Zeigt er es nicht, hält das Modell an (Kasten `pool-domains` in [[64-collections]]):

```fuga clean open=pool-domains
(let [g (pool Int :capacity 2)
      f (fn [xs] xs)]
  (for-each [p (f (pool Int :capacity 2 :domain :cpu))] (send p -> q)))
```

Ebenso, wo die Zweige eines `match` auf verschiedenen Seiten liegen:

```fuga clean open=pool-domains ticks=2
(let [t (+ (prev t 0) 1)
      o (if (< t 2) (Some t) (None))
      ps (match o ((Some n) (pool Int :capacity 2)) (_ (pool Int :capacity 3 :domain :cpu)))]
  (for-each [p ps] (send p -> q)))
```

Beim Senden ebenso. Hier kann das Loch ein Pool auf der CPU werden, und dann ist es kein Fehler ([[FIND-17]]):

```fuga clean unfinished=2 value=_
(let [g (pool Int :capacity 2)
      xs _
      ys (if true xs g)]
  (for-each [x xs] (send x -> q)))
```

## Modell

```python
@rule('GPU-36')
def send_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    for line in sorted({line for node in calls_of(facts, lambda head: head in ('send', 'emit')) for line in reported(node, bodies)}):
        yield Finding('E-GPU-12', line, 'send je Element auf der GPU; die Zahl über readback')
```
