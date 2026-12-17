---
type: rule
id: STORE-04
title: "Was eine andere Island sieht"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "kein eigener Code: `content` ([[STORE-03]]) zählt ein `Save` einer anderen Island ab dem Tick, dem `arrival` ([[61-ports]]) seine Nachricht zustellt; `saved` ([[STORE-01]]) legt es wie eine Nachricht ab"
---
# STORE-04 Was eine andere Island sieht

> Eine andere Island sieht ein `Save` ab ihrem ersten Tick, dem eine Nachricht aus dem speichernden Tick zugestellt wäre, und davor den Inhalt beim Start.

Aus F1, Antwort A ([[ADR-0074]], Satz N4). Ein `Save` erreicht eine andere Island wie eine Nachricht aus dem speichernden Tick ([[ISLAND-03]], [[ISLAND-07]]). Das zweite Beispiel aus F1, mit `:tick 60` statt `:tick 1` und mit den Ausgängen beider Islands in `main`: `lies` sendet zuerst 0, dann jeweils, was `schreib` einen Tick vorher gespeichert hat. `main` liest die Ports, was einen Tick später ankommt ([[PORT-03]]):

```fuga clean value=[0|0],[1|0],[2|1],[3|2]
(Stored n :type Int :else 0)
(defisland schreib :tick 60
  :out [(o Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (Save n k)
    (send k -> o)))
(defisland lies :tick 60
  :out [(o Int :init 0)]
  (send (stored n) -> o))
[(port schreib o) (port lies o)]
```
