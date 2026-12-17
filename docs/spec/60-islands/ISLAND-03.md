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

## Modell

```python
def deliver(rate, sent, computed):
    k = computed
    while tick_time(rate, k) <= sent:
        k += 1
    return k
```
