---
type: rule
id: GPU-56
title: ":delay braucht eine ganze Zahl im Text, mindestens 1"
status: decided
diagnostic: E-GPU-13
decisions:
  - "[[ADR-0058]]"
---
# GPU-56 :delay braucht eine ganze Zahl im Text, mindestens 1

> Die Zahl k hinter `:delay` ist eine ganze Zahl im Text, mindestens 1; sonst ist es `E-GPU-13`.

Satz N17 zu P6, Karte 9 ([[ADR-0058]]). Ein Loch dort ist kein Fehler, sondern macht den ganzen Aufruf unfertig ([[HOLE-05]]). `:delay 0` ist `E-GPU-13`, ebenso eine Zahl mit Punkt und ein Name:

```fuga finding=E-GPU-13@1 size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :delay 0)
```

```fuga finding=E-GPU-13@1 size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :delay 1.5)
```

```fuga finding=E-GPU-13@2 size=2x1
(let [k 2]
  (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :delay k))
```

```fuga clean value=0.0,1.0 size=2x1
(readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0 :delay 1)
```

## Modell

```python
IN_TEXT['readback'] = {':delay': 'Int'}


@rule('GPU-56')
def delay_in_the_text(facts):
    for node in facts.notes.get('readbacks', []):
        options = readback_parts(node)[2] or {}
        if ':delay' in options and not (counted(options[':delay']) or is_blank(options[':delay'])):
            yield Finding('E-GPU-13', node.line, ':delay braucht eine ganze Zahl im Text, mindestens 1')
```
