---
type: rule
id: EACH-31
title: "Ein prev über Events ist E-ZUSTAND-01, auch in einem aufgerufenen Operator"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Events kommen aus Ports, und die kennt das Modell nicht (Kasten `ports` in [[60-islands]])"
---
# EACH-31 Ein `prev` über Events ist `E-ZUSTAND-01`, auch in einem aufgerufenen Operator

> Ein `prev` im Körper eines `for-each` über Events ist `E-ZUSTAND-01`, auch in einem Operator, den der Körper aufruft, wie `smooth` in F08, und auch mit `:key`.

Der erste Satz von Z5 ([[ADR-0052]]), zur Karte Z5, Antwort A: „jeder Zustand ist ein Fehler“. Ein `:key` ändert nichts daran, und ein Operator mit `prev` im Körper ebenso wenig. Das Modell hält am Port an:

```fuga clean open=library
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [pen (port stift pen)]
  (for-each [e pen] (zaehle)))
```

```fuga clean open=library
(let [pen (port stift pen)]
  (for-each [e pen :key (event-id e)] (prev e 0)))
```

F08 in `korpus/fehler` erwartet `E-ZUSTAND-01` an `(sum (for-each [n noten :key n.note] (smooth n.vel 0.1)))`.
