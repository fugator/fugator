---
type: rule
id: STATE-19
title: "`first?`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-19 `first?`

> `(first?)` ist wahr bei der ersten Aktivierung des Kontexts, in dem es steht, und bei der ersten nach einem Reset, sonst falsch.

Satz N19 zu W4 ([[ADR-0113]]). `(entered?)` ist jedes Mal wahr, wenn ein Zweig nach einer Pause wieder drankommt ([[ENTER-01]]), `(first?)` nur einmal. Hier läuft der Zweig in den Ticks 2, 3, 5 und 6:

```fuga clean value=false,true,false,false,false,false
(let [t (+ (prev t 0) 1)]
  (if (or (= t 1) (= t 4)) false (first?)))
```

```fuga clean value=false,true,false,false,true,false
(let [t (+ (prev t 0) 1)]
  (if (or (= t 1) (= t 4)) false (entered?)))
```

```fuga clean value=true,false,false,true,false,false
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4) (first?)))
```

Auf oberster Ebene ist es der erste Tick:

```fuga clean value=true,false,false
(first?)
```

```fuga finding=E-AUFRUF-01@1
(first? 1)
```

## Modell

```python
@state_operator(Signature('first?', [], {}, BOOL, {}), 'hält, ob der Kontext schon lief')
def step_first(before, node, run):
    first = before is None
    return first, first
```
