---
type: rule
id: STEP-47
title: "Ein stay mit Dauer und Option"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`answer_type` und `answer` in [[STEP-14]]"
---
# STEP-47 Ein stay mit Dauer und Option

> Ein `stay` mit `:for` hat als Ausdruck den Typ `Unit`, auch wenn sein `c` eine `Option` ist.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 2), zu S14. Endet es durch seine Zeit, gibt es kein x; wer es braucht, schreibt eine Frist ([[STEP-14]]).

```fuga clean value=1,1,2,2
(let [n (+ (prev n -1) 1)]
  (sequence (stay 1 :for 0.05 :until (if (= n 2) (Some 7) (None))) (stay 2)))
```

```fuga finding=E-TYP-09@3
(let [n (+ (prev n -1) 1)]
  (sequence
    (let [x (stay 1 :for 0.05 :until (if (= n 2) (Some 7) (None)))] (stay (+ x 1)))))
```
