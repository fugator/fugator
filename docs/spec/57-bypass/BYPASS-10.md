---
type: rule
id: BYPASS-10
title: "Ein entferntes `bypass`"
status: decided
decisions:
  - "[[ADR-0132]]"
implementation: "`in_hull` in [[69-swap]]"
---
# BYPASS-10 Ein entferntes `bypass`

> Entfernt ein Swap ein `bypass`, ist das Bit seines Zweigs kein Verlust.

Satz S10 ([[ADR-0132]]), bis zum Nachtrag vom 23.12.2026, 03:45 UTC, der zweite Teil von S6; eine Ausnahme von [[ENTER-12]] und [[SWAP-12]]. Danach liest `(entered?)` wieder den Kontext darum. Das Bit des Zweigs verschwindet, und der Swap braucht dafür keine Bestätigung ([[SWAP-14]]):

```fuga clean value=true,false,false,false
(bypass false (= true (entered?)))
;; === swap 2
(= true (entered?))
```

Hier fehlt der Zweig des `if` in Tick 2 und tritt in Tick 3 wieder ein. Den Eintritt sieht der Körper in Tick 4, noch im `bypass`. Der Swap danach entfernt es, und in Tick 6 sieht der Körper ihn nicht noch einmal:

```fuga clean value=100,0,100,100,100,6
(let [t (+ (prev t 0) 1)]
  (if (= t 2) 0 (bypass false (+ 0 (every-when (= (mod t 2) 0) (if (entered?) 100 t))))))
;; === swap 4
(let [t (+ (prev t 0) 1)]
  (if (= t 2) 0 (+ 0 (every-when (= (mod t 2) 0) (if (entered?) 100 t)))))
```
