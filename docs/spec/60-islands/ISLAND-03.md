---
type: rule
id: ISLAND-03
title: "Die Zustellung"
status: decided
decisions:
  - "[[ADR-0080]]"
---
# ISLAND-03 Die Zustellung

> Eine Nachricht liest der erste Tick des Empfängers nach ihrer Sendezeit, der noch nicht gerechnet ist.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Zustellung: erster Tick des Empfängers nach der Sendezeit, der noch nicht gerechnet ist“, mit der Quelle kern 7 Nr. 6 (E13, E15). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Satz geht in kern 7 Nr. 6 weiter: "in `:exact`-Islands steht er im Journal". Das Journal fehlt dem Modell (Kasten `journal`). `deliver(f, s, c)` nennt den Tick eines Empfängers im Takt f, der eine Nachricht mit der Sendezeit s liest, wenn von seinen Ticks die ersten c gerechnet sind.

Nach der Sendezeit heißt: später als sie. Ein Tick, der genau bei der Sendezeit liegt, liest die Nachricht nicht, auch wenn er noch nicht gerechnet ist:

```pycon
>>> deliver(120, 0, 0), deliver(120, 2116799999, 0), deliver(120, 2116800000, 0), deliver(120, 2116800001, 0)
(1, 1, 2, 2)
>>> deliver(120, tick_time(165, 1), 0), deliver(120, tick_time(165, 2), 0), deliver(165, tick_time(120, 1), 0)
(1, 2, 2)
```

Noch nicht gerechnet: Sind die ersten Ticks des Empfängers schon gerechnet, liest der nächste, der es nicht ist:

```pycon
>>> deliver(120, 0, 1), deliver(120, 0, 2), deliver(120, 0, 3), deliver(120, 2116800000, 3)
(1, 2, 3, 3)
```

Eine Nachricht, die spät kommt, geht nicht verloren, auch wenn ihr Tick weit nach der Sendezeit liegt; hier eine Sekunde danach:

```pycon
>>> deliver(120, 0, 120)
120
```

Auch über einen Swap geht keine verloren, und keine liest der Empfänger zweimal, wenn der Swap ihm einen anderen Takt gibt. `hoert` zählt die 90 Events in der Sekunde. Sein letzter Tick vor dem Swap liegt bei 33,3 ms, der erste danach bei 50 ms; der liest die Events von 33,3 und 44,4 ms, die noch unterwegs sind:

```fuga clean value=0,0,2,3,6,8,9
(defisland logik :tick 90 :out [(e (Events Int))] (send 1 -> e))
(defisland hoert :tick 60 :in [(e (Events Int) :from logik)] :out [(m Int :init 0)]
  (let [s (+ (prev s 0) (count e))] (send s -> m)))
(port hoert m)
;; === swap 3
(defisland logik :tick 90 :out [(e (Events Int))] (send 1 -> e))
(defisland hoert :tick 1000 :in [(e (Events Int) :from logik)] :out [(m Int :init 0)]
  (let [s (+ (prev s 0) (count e))] (send s -> m)))
(port hoert m)
```

Hier hat der Tick bei 41,7 ms das Event von 33,3 ms schon gelesen, und der erste nach dem Swap liest nur das von 44,4 ms:

```fuga clean value=0,1,3,4,5,6,8
(defisland logik :tick 90 :out [(e (Events Int))] (send 1 -> e))
(defisland hoert :tick 120 :in [(e (Events Int) :from logik)] :out [(m Int :init 0)]
  (let [s (+ (prev s 0) (count e))] (send s -> m)))
(port hoert m)
;; === swap 3
(defisland logik :tick 90 :out [(e (Events Int))] (send 1 -> e))
(defisland hoert :tick 60 :in [(e (Events Int) :from logik)] :out [(m Int :init 0)]
  (let [s (+ (prev s 0) (count e))] (send s -> m)))
(port hoert m)
```

## Modell

```python
def deliver(rate, sent, computed):
    k = computed
    while tick_time(rate, k) <= sent:
        k += 1
    return k
```
