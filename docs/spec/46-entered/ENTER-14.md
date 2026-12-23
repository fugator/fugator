---
type: rule
id: ENTER-14
title: "Neuer Kontext: Eintritt"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "E16 Regel 6"
implementation: "kein eigener Code: ein Kontext, den der Swap nicht zuordnet, hat in der neuen Fassung kein Bit, und sein erster Tick ist ein Eintritt wie beim ersten Start ([[ENTER-04]])"
---
# ENTER-14 Neuer Kontext: Eintritt

> Neuer Kontext: Eintritt.

Aus E16 Regel 6, Satz 3 ([[ADR-0074]], Satz N51). Eine Ausnahme macht [[BYPASS-06]]: Der Zweig eines `bypass`, das ein Swap um einen laufenden Ausdruck legt, übernimmt das Bit des Kontexts darum. F4, der neue Zweig `(if (< 3 t) (if (entered?) 100 t) t)`: Er läuft zum ersten Mal in Tick 4 und tritt ein:

```fuga clean value=1,2,3,100,5,6
(let [t (+ (prev t 0) 1)]
  t)
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< 3 t) (if (entered?) 100 t) t))
```
