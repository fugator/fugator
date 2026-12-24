---
type: rule
id: EVERY-22
title: "Schreibweise von `every`"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0109]]"
implementation: "`scan_every` in [[44-every-when]], gemeldet in [[FORM-01]]"
---
# EVERY-22 Schreibweise von `every`

> Ein `every` hat genau die Schreibweise, die sein Kapitel nennt; alles andere ist `E-FORM-03`.

Satz S5e zu P5 ([[ADR-0109]]). [[FORM-01]] spricht von einer Kernform, und `every` ist keine ([[LET-11]]). Geschrieben wird es `(every n k)`, und `k` darf ein Körper aus mehreren Ausdrücken sein ([[LET-14]]). Ohne Körper ist es falsch:

```fuga finding=E-FORM-03@1
(every 2)
```

```fuga finding=E-FORM-03@1
(every)
```

```fuga clean value=1,1,3
(let [t (+ (prev t 0) 1)]
  (every 2 t))
```

Was `n` sein muss, sagt [[EVERY-21]].
