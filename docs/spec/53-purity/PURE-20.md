---
type: rule
id: PURE-20
title: "Der Fehler unter :pure steht im Körper"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an jedem `defop` mit einer Angabe an (Kasten `options` in [[52-defop]])"
---
# PURE-20 Der Fehler unter `:pure` steht im Körper

> Für `:pure` heißt „steht der Fehler an der Definition“ (kern 3 Nr. 2) damit: in ihrem Körper, nie bei einem Aufrufer.

Der dritte Satz der Empfehlung zu P2 ([[ADR-0042]]). „Damit“ zeigt auf den Satz davor ([[PURE-10]]): Der Befund steht in der Zeile der Zelle oder am Aufruf, der dorthin führt, hier also im Körper der Definition.

Der Satz verlangt E-REIN-06 in Zeile 4, am Aufruf `(zaehler)` im Körper von `p`; der Aufruf `(p)` in Zeile 5 bekommt keinen Befund. Das Modell hält an:

```fuga open=options
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop p [] -> Int
  :pure
  (zaehler))
(p)
```
