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

## Modell

```python
@rule('GPU-36')
def send_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    for line in sorted({line for node in calls_of(facts, lambda head: head in ('send', 'emit')) for line in reported(node, bodies)}):
        yield Finding('E-GPU-12', line, 'send je Element auf der GPU; die Zahl über readback')
```
