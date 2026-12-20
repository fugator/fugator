---
type: rule
id: RAND-04
title: "random aus hash-float"
status: decided
decisions:
  - "[[ADR-0092]]"
implementation: "`drawn` in [[RAND-01]]."
---
# RAND-04 `random` aus `hash-float`

> `random` ist `hash-float` über den Seed, den `hash` des Wegs der Aufrufstelle als Text, die unteren und oberen 32 Bit der Nummer des Ticks und das Salz, in dieser Folge.

Satz N47a ([[ADR-0092]]), aus P13. Der Weg als Text steht in [[RAND-02]]; hier ist er `/main#0`, im ersten Tick ohne Salz:

```fuga clean value=true
(= (random) (hash-float 0 (hash "/main#0") 0 0))
```

Mit dem Salz 7 unter dem Namen `r`, in jedem Tick mit seiner Nummer `t`:

```fuga clean value=true,true,true
(let [t (+ (prev t -1) 1)
      r (random 7)]
  (= r (hash-float 0 (hash "/main/r#0") t 0 7)))
```

Das Salz kommt nach dem Tick, in seiner Folge; mehrere Salze sind keins aus einem Stück:

```fuga clean value=false
(let [r (random 1 2)]
  (= r (hash-float 0 (hash "/main/r#0") 0 0 2 1)))
```
