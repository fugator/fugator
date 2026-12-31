---
type: rule
id: LAG-10
title: "Jede Island für sich"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`clock` der `Islands` in [[61-ports]] gibt jeder Island ihre eigene Uhr"
---
# LAG-10 Jede Island für sich

> Rückstand hat jede Island für sich.

Satz R10 ([[ADR-0181]]). 6.6 Punkt 10: „Eine Island hält keine andere auf.“ Steht `main` 0,1 Sekunden lang, sendet `welt` mit 120 Hz weiter pünktlich, und `main` findet danach vor, was sie inzwischen gerechnet hat:

```fuga finding=W-KOSTEN-02@3 value=[0|0],[7|14],[8|16]
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
[(round-int (* 60.0 (seconds now))) (port welt n)]
;; @ 2 main :stands 0.1
```

Steht `welt`, rechnet `main` weiter mit dem, was da ist, und liest die Nachrichten der nachgeholten Ticks in seinem nächsten Tick ([[ISLAND-03]]):

```fuga finding=W-KOSTEN-02@3 value=[0|0],[1|2],[2|4],[3|4],[4|4],[5|10],[6|12]
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
[(round-int (* 60.0 (seconds now))) (port welt n)]
;; @ 4 welt :stands 0.05
```

Für die Engine heißt das, dass Islands nebeneinander rechnen müssen.
