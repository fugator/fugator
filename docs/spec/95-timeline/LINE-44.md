---
type: rule
id: LINE-44
title: "Der Wert an einer Stelle"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`laid_in_turn` in [[95-timeline]]"
---
# LINE-44 Der Wert an einer Stelle

> Über einer solchen Spur ist `(track t.s k :else x)` der Wert des `fn`, dessen `Clip` an `k` gilt, bei mehreren der des späteren im Text.

Aus dem Dokument des Pakets ([[ADR-0195]]). „Solche Spur“ ist die aus [[LINE-43]]. Wie lange ein `Clip` gilt, sagt weiter [[LINE-15]], und der spätere liegt oben wie bei Bildern ([[LINE-17]]). Der erste gilt von 1 s bis vor 4 s, der zweite von 3 s bis vor 6 s:

```fuga clean value=[1.0|1.0|2.0|2.0|2.0]
(Timeline stueck
  (Track licht (Clip (fn [t] 1.0) 0:01 :until 0:04) (Clip (fn [t] 2.0) 0:03 :until 0:06)))
(for-each [s [1.0 2.9 3.0 4.0 5.9]] (track stueck.licht (seconds s) :else 0.0))
```

So kommt eine Spur aus einem Automaten in die `Timeline`; die Szenen bleiben Zeilen auf dem Zettel:

```fuga clean value=[1.0|0.5|0.25]
(defenum Look (Ruhe) (Welle (tempo Float)))
(defop spiel [(l Look) (t Duration)] -> Float
  (match l ((Ruhe) 0.25) ((Welle tempo) (/ 1.0 (+ 1.0 (* tempo (seconds t)))))))
(Timeline stueck
  (Track licht
    (Clip (fn [t] (spiel (Welle 0.5) t)) 0:00)
    (Clip (fn [t] (spiel (Ruhe) t)) 0:28)))
(for-each [s [0.0 2.0 30.0]] (track stueck.licht (seconds s) :else 0.0))
```
