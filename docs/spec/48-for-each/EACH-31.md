---
type: rule
id: EACH-31
title: "Ein prev über Events ist E-ZUSTAND-01, auch in einem aufgerufenen Operator"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Dass die Sammlung eines `for-each` Events sind, sieht der Prüfer nicht, und dort hält das Modell an (Kasten `signatures` in [[20-expressions]])"
---
# EACH-31 Ein `prev` über Events ist `E-ZUSTAND-01`, auch in einem aufgerufenen Operator

> Ein `prev` im Körper eines `for-each` über Events ist `E-ZUSTAND-01`, auch in einem Operator, den der Körper aufruft, wie `smooth` in F08, und auch mit `:key`.

Der erste Satz von Z5 ([[ADR-0052]]), zur Karte Z5, Antwort A: „jeder Zustand ist ein Fehler“. Ein `:key` ändert nichts daran, und ein Operator mit `prev` im Körper ebenso wenig. Dass die Sammlung Events sind, sieht der Prüfer am Körper noch nicht, und das Modell hält dort an, wo er Zustand hat ([[NR-54]]), oder an `event-id` (Kasten `event-ids` in [[64-collections]]):

```fuga clean open=NR-54
(Pen stift)
(defop zaehle [] -> Int (let [n (+ (prev n 0) 1)] n))
(let [pen (port stift pen)]
  (for-each [e pen] (zaehle)))
```

```fuga clean open=event-ids
(Pen stift)
(let [pen (port stift pen)]
  (for-each [e pen :key (event-id e)] (prev e 0)))
```

F08 in `korpus/fehler` erwartet `E-ZUSTAND-01` an `(sum (for-each [n noten :key n.note] (smooth n.vel 0.1)))`.

Das Beispiel kam mit [[ADR-0080]] von [[EACH-30]]. Ein `prev` im Körper eines `for-each` über Events; dass die Sammlung Events sind, sieht der Prüfer noch nicht, und das Modell hält an:

```fuga clean open=NR-54
(Pen stift)
(let [pen (port stift pen)]
  (for-each [e pen] (prev e 0)))
```
