---
type: rule
id: STATE-05
title: "`falling`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-05 `falling`

> `(falling c)` ist wahr, wenn `c` falsch ist und bei der vorigen Aktivierung wahr war.

Satz N5 ([[ADR-0113]]), aus kern 4.4 Nr. 6. Einen Austritt gibt es im Kern nicht; wer wissen will, wann ein Zweig endet, fragt neben ihm nach dessen Bedingung.

```fuga clean value=false,false,true,false
(let [t (+ (prev t 0) 1)]
  (falling (< t 3)))
```

```fuga clean value=false,false,false
(falling false)
```

```fuga clean value=false,true,false,true
(let [an (not (prev an false))]
  (falling an))
```

```fuga finding=E-TYP-09@1
(falling 0.0)
```

## Modell

```python
@state_operator(Signature('falling', [BOOL], {}, BOOL, {}), 'hält die vorige Bedingung', not_lifted)
def step_falling(before, node, run, c):
    return not c and before is True, c
```
