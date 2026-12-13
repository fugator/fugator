---
type: rule
id: EACH-24
title: "Wann ein Enum ein Schlüssel ist"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Enums kennt das Modell nicht (Kasten `enums` in [[56-records]])"
---
# EACH-24 Wann ein Enum ein Schlüssel ist

> Ein Enum ist ein Schlüssel, wenn jeder Payload jedes seiner Fälle ein Schlüssel ist.

Satz N17 zu P5, Antwort A ([[ADR-0052]]): „Payloads müssen Schlüssel sein“. Ein Enum ohne Payload und eines, dessen Payloads `Int` sind, sind Schlüssel; ein Payload `Float` macht das Enum zu keinem, und `:key` darauf ist `E-TYP-02` ([[EACH-22]]). Unter `defenum` hält das Modell an:

```fuga clean open=library
(defenum Ziel (Wand (nr Int)) (Boden))
(for-each [x [1 2] :key (Wand x)]
  (let [n (+ (prev n 0) x)] n))
```

```fuga clean open=library
(defenum Ton (Hz (f Float)))
(for-each [x [1.5 2.5] :key (Hz x)]
  (prev x 0.0))
```
