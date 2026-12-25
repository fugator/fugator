---
type: rule
id: ENTER-13
title: "Zugeordneter Kontext: kein Eintritt"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "E16 Regel 6"
implementation: "`swap` ([[69-swap]]) gibt dem Bit eines Kontexts, den es zuordnet, seinen Wert, und schreibt für die oberste Ebene jeder Island, die es behält, dass sie schon lief; das Modell schreibt dieses Bit sonst erst, wenn ein `(entered?)` es liest ([[ENTER-03]])"
---
# ENTER-13 Zugeordneter Kontext: kein Eintritt

> Zugeordneter Kontext: kein Eintritt.

Aus E16 Regel 6, Satz 2 ([[ADR-0074]], Satz N50). Z8: Der Zweig `(< 2 t)` tritt in Tick 3 ein und gibt 100. Fassung B ändert in ihm nur den Wert; der Kontext ist zugeordnet, und in Tick 5 tritt er nicht noch einmal ein:

```fuga clean value=0,0,100,4,5,6
(let [t (+ (prev t 0) 1)]
  (if (< 2 t) (if (entered?) 100 t) 0))
;; === swap 4
(let [t (+ (prev t 0) 1)]
  (if (< 2 t) (if (entered?) 200 t) 0))
```

Auch was ein `every-when` sich von den Eintritten seines Kontexts merkt ([[ENTER-08]]), folgt dem Kontext: Nach dem Swap sieht sein Körper keinen Eintritt:

```fuga clean value=1,0,0,0
(let [t (+ (prev t 0) 1)]
  (if (< t 100)
    (every-when true (if (entered?) 1 0))
    0))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (< t 100)
    (every-when true (if (entered?) 1 0))
    5))
```

Das gilt auch, wenn das `every-when` nicht mehr der ganze Zweig ist. Der Zweig ist derselbe, und in Tick 4 sieht der Körper keinen Eintritt:

```fuga clean value=1,0,0,100,100
(let [t (+ (prev t 0) 1)]
  (if (> t 0)
    (every-when (= (mod t 2) 0) (if (entered?) t 0))
    0))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (> t 0)
    (+ 100 (every-when (= (mod t 2) 0) (if (entered?) t 0)))
    0))
```
