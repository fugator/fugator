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

Verlegt ein Swap das `Save` in eine andere Island, sieht `main` bis zu deren erstem zugestellten `Save` das letzte der alten und danach die der neuen, gleich wie die beiden heißen. Hier speichert erst `b`, dann `a`:

```fuga clean value=0,1,1,2,2,3,3,101,101,102,102
(Stored z :type Int :else 0)
(defisland b :tick 30
  (let [c (+ (prev c 0) 1)] (Save z c)))
(stored z)
;; === swap 5 confirm
(Stored z :type Int :else 0)
(defisland a :tick 30
  (let [d (+ (prev d 100) 1)] (Save z d)))
(stored z)
```

Läuft die alte Island weiter, gilt für sie dasselbe: `b` sieht in seinem ersten Tick nach dem Swap noch sein eigenes letztes `Save`, die 3, danach die von `a`. `main` liest einen Tick später, was `b` sendet:

```fuga clean value=0,0,1,2,3,101,102,103
(Stored z :type Int :else 0)
(defisland a :tick 60 (nothing))
(defisland b :tick 60 :out [(o Int :init 0)]
  (let [c (+ (prev c 0) 1)] (Save z c) (send (stored z) -> o)))
(port b o)
;; === swap 3 confirm
(Stored z :type Int :else 0)
(defisland a :tick 60
  (let [d (+ (prev d 100) 1)] (Save z d)))
(defisland b :tick 60 :out [(o Int :init 0)]
  (send (stored z) -> o))
(port b o)
```
