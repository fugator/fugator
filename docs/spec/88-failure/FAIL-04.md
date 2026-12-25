---
type: rule
id: FAIL-04
title: "Scheitert etwas im Körper"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`evaluate_body` in [[20-expressions]]"
---
# FAIL-04 Scheitert etwas im Körper

> Scheitert etwas im Körper eines Operators, gilt [[FAIL-02]] dort für jeden Ausdruck einzeln; der Aufruf hat einen Wert, wenn sein Ergebnis einen hat.

Satz S5d, aus Regel 2 in `ne-abschluss.md` 5.2b; dort steht „Regel 1“ statt der Notiz. Anders als in [[FAIL-03]] läuft der Operator. Scheitert erst sein Ergebnis, hat der Zähler darin schon weitergezählt:

```fuga clean value=1,2,_,4,5
(defop z [(x Int)] -> Int (let [n (+ (prev n 0) 1)] (if (= x 3) (raise "x") n)))
(let [t (+ (prev t 0) 1)]
  (z t))
```

Dasselbe gilt in jedem Körper, auch in dem eines `let`. Neben einem `send`, dem sein Wert fehlt, geschieht das andere, und das Ergebnis ist da:

```fuga finding=W-HINWEIS-30@2 value=1,2,3 effects=1->p;1->q,2->p;2->q,3->q
(let [t (+ (prev t 0) 1)]
  (send (at! [1 2] (- t 1)) -> p)
  (send t -> q)
  t)
```
