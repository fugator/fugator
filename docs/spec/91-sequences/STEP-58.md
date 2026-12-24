---
type: rule
id: STEP-58
title: "Die Zahl hinter `:times` fehlt"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`go_repeat` in [[STEP-24]]"
---
# STEP-58 Die Zahl hinter `:times` fehlt

> Kommt ein Ablauf an einem `repeat` an und fehlt die Zahl hinter `:times`, gilt, was an einer Bedingung gilt.

Aus dem Bau des Pakets Löcher und Fehler ([[ADR-0125]]); an einer Bedingung bleibt der Ablauf stehen und fragt im nächsten Tick wieder ([[STEP-30]]). Hier fehlt die Zahl in den ersten zwei Ticks, danach geht er zwei Runden:

```fuga clean value=_,_,2,3,8,8 unfinished=2
(let [n (+ (prev n -1) 1)]
  (sequence (repeat :times (if (< n 2) _ 2) (stay n :for 0.02)) (stay 8)))
```

Der Wert zählt nur bei der Ankunft ([[STEP-24]]). Fehlt er später, ändert das nichts:

```fuga clean value=0,1,8,8 unfinished=2
(let [n (+ (prev n -1) 1)]
  (sequence (repeat :times (if (= n 0) 2 _) (stay n :for 0.02)) (stay 8)))
```

Legt ein Swap das `repeat` um den laufenden Schritt ([[STEP-44]]) und fehlt die Zahl, geht die laufende Runde weiter, und `n` wird in jedem Tick wieder gefragt. Kommt die Zahl, zählt die laufende Runde als erste; kommt sie bis zum Ende der Runde nicht, geht der Ablauf dahinter weiter, wie bei einer Zahl kleiner als 1:

```fuga clean value=5,5,5,5,5,5,0 unfinished=3
(sequence (stay 5 :for 0.05) (stay 0))
;; === swap 1
(sequence (repeat :times _ (stay 5 :for 0.05)) (stay 0))
;; === swap 2
(sequence (repeat :times 2 (stay 5 :for 0.05)) (stay 0))
```

```fuga clean value=5,5,5,0,0 unfinished=3
(sequence (stay 5 :for 0.05) (stay 0))
;; === swap 1
(sequence (repeat :times _ (stay 5 :for 0.05)) (stay 0))
```
