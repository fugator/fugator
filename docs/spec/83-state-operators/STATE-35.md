---
type: rule
id: STATE-35
title: "Die Rate von `pulse-rate`"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0113]]"
---
# STATE-35 Die Rate von `pulse-rate`

> In `(pulse-rate hz)` ist `hz` eine Zahl über 0 im Text; anderes meldet der Prüfer mit `E-FORM-03`.

Satz N37 zu P7 ([[ADR-0113]]). Ein Loch dort ist kein Fehler, sondern macht den ganzen Aufruf unfertig ([[HOLE-05]]).

```fuga clean value=true,false,true,false,true
(pulse-rate 30)
```

```fuga finding=E-FORM-03@1
(pulse-rate 0)
```

```fuga finding=E-FORM-03@1
(pulse-rate -2.0)
```

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0.0) 1.0)]
  (pulse-rate t))
```

```fuga finding=E-FORM-03@1
(let [hz 25.0] (pulse-rate hz))
```

Ohne Rate ist es ein Argument zu wenig:

```fuga finding=E-AUFRUF-01@1
(pulse-rate)
```

## Modell

```python
@rule('STATE-35')
def rate_in_text(facts):
    for node, hz in over(facts, 'pulse-rate'):
        if not above_zero(hz) and not is_blank(hz):
            yield Finding('E-FORM-03', node.line, f'die Rate von pulse-rate ist eine Zahl über 0 im Text, nicht {text_of(hz)}')
```
