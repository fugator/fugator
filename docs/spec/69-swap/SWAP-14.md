---
type: rule
id: SWAP-14
title: "Ohne Bestätigung abgelehnt"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "`swap` ([[69-swap]]) gibt den alten Lauf zurück, wenn eine Zelle mit Zustand keinen Platz in der neuen Fassung findet, die ein Verlust ist (`is_loss` in [[SWAP-34]]), und die Trennzeile kein `confirm` trägt"
---
# SWAP-14 Ohne Bestätigung abgelehnt

> Ein Swap mit einem Verlust, der nicht bestätigt ist, wird abgelehnt.

Aus P13 ([[ADR-0074]], Satz N45). Z7, *Umbenannte Bindung* ohne `confirm`: Fassung A läuft weiter ([[SWAP-01]]):

```fuga clean value=1,2,3,4,5,6
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [zahl (+ (prev zahl 0) 1)]
  (* 10 zahl))
```
