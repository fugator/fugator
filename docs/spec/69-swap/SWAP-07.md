---
type: rule
id: SWAP-07
title: "Elemente über ihren Schlüssel"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 3"
implementation: "`instances` ([[SWAP-04]]) ordnet ein `for-each` wie eine Instanz zu, und `frame` ([[69-swap]]) gibt jedem Element die Zellen des Elements mit demselben Schlüssel ([[EACH-29]])"
---
# SWAP-07 Elemente über ihren Schlüssel

> Elemente eines `for-each` über ihren Schlüssel.

Aus Schritt 3, letzter Satz ([[ADR-0074]], Satz N38). Z7, *Elemente über ihren Schlüssel*: Jedes Element zählt mit seinem Schlüssel weiter, jetzt in doppelten Schritten:

```fuga clean value=[1|2|3],[2|4|6],[4|8|12],[6|12|18]
(for-each [x [1 2 3] :key x]
  (let [c (+ (prev c 0) x)] c))
;; === swap 2
(for-each [x [1 2 3] :key x]
  (let [c (+ (prev c 0) (* 2 x))] c))
```

Ein Element mit einem neuen Schlüssel beginnt neu ([[SWAP-13]]); das Element mit dem Schlüssel 1 zählt weiter:

```fuga clean value=[1|2],[2|4],[3|3],[4|6]
(for-each [x [1 2] :key x]
  (let [c (+ (prev c 0) x)] c))
;; === swap 2
(for-each [x [1 3] :key x]
  (let [c (+ (prev c 0) x)] c))
```
