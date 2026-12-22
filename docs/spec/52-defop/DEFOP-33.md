---
type: rule
id: DEFOP-33
title: "Ohne Argument gilt die Vorgabe"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`arguments` in [[DEFOP-02]] und `call_with` in [[54-types]]"
---
# DEFOP-33 Ohne Argument gilt die Vorgabe

> Nennt ein Aufruf einen benannten Parameter nicht, gilt sein Vorgabewert.

N6 zu P2 ([[ADR-0063]]). Was ein Vorgabewert sein darf, sagen [[DEFOP-38]] und [[DEFOP-39]] ([[NR-87]]). Hier nennt der Aufruf `wobble` nicht, und es gilt 0.0; der Wert ist 1.0:

```fuga clean value=1.0
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float (+ x wobble))
(wackeln 1.0)
```

Nennt er ihn, gilt das Argument ([[DEFOP-23]]); der Wert ist 1.5:

```fuga clean value=1.5
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float (+ x wobble))
(wackeln 1.0 :wobble 0.5)
```
