---
type: rule
id: SWAP-30
title: "Exakter Zustand geht nur bestätigt verloren"
status: proposed
source: "nd-abschluss.md N15 Punkt 3"
---
# SWAP-30 Exakter Zustand geht nur bestätigt verloren

> Ist bei T eine Bedingung verletzt und ginge dadurch exakter Zustand verloren, wird der Swap abgesagt, außer ein Mensch hat diesen Verlust im Voraus bestätigt (B1).

Aus N15 Punkt 3, Satz 1. T ist der Tick, in dem der Swap gilt; „belegte Plätze jenseits einer kleineren Kapazität“ sind eine solche Bedingung (N15 Punkt 1). Exakt ist der Zustand einer Island mit `:replicate :exact` ([[ISLAND-13]]). Anders als sonst ([[SWAP-29]]) zählt also, was bei T im Pool steht. Hier sind nach drei Ticks drei Plätze belegt, die kleinere Kapazität ist 4, nichts ginge verloren, und der Swap gilt ohne Bestätigung; `main` liest jeden Wert einen Tick später:

```fuga clean value=0,1,2,3,40,40,40
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [ps (append (prev ps (pool Int :capacity 6 :domain :cpu)) [1])] (send (count ps) -> n)))
(port a n)
;; === swap 3
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [ps (append (prev ps (pool Int :capacity 4 :domain :cpu)) [1])] (send (* 10 (count ps)) -> n)))
(port a n)
```

Bei einer Kapazität von 2 ginge der dritte Platz verloren. Ohne Bestätigung wird der Swap abgesagt, und Fassung A rechnet weiter:

```fuga clean value=0,1,2,3,4,5,6
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [ps (append (prev ps (pool Int :capacity 6 :domain :cpu)) [1])] (send (count ps) -> n)))
(port a n)
;; === swap 3
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])] (send (* 10 (count ps)) -> n)))
(port a n)
```

Mit ihr gilt er:

```fuga clean value=0,1,2,3,20,20,20
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [ps (append (prev ps (pool Int :capacity 6 :domain :cpu)) [1])] (send (count ps) -> n)))
(port a n)
;; === swap 3 confirm
(defisland a :tick 60 :replicate :exact
  :out [(n Int :init 0)]
  (let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])] (send (* 10 (count ps)) -> n)))
(port a n)
```

Eine Absage und eine Ablehnung unterscheidet das Modell nicht: In beiden Fällen läuft das alte Programm weiter.

## Modell

```python
def loses(dropped, exact):
    """Does a swap need its confirmation because a pool gets fewer places: in an exact island where one of those it drops
    is filled, elsewhere where it drops any (SWAP-29)?"""
    return any(not isinstance(v, Empty) for v in dropped) if exact else bool(dropped)
```
