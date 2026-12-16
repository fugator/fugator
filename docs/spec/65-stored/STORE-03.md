---
type: rule
id: STORE-03
title: "Was die speichernde Island liest"
status: decided
decisions:
  - "[[ADR-0074]]"
---
# STORE-03 Was die speichernde Island liest

> In der Island, die in `x` speichert, gibt `(stored x)` den Inhalt, den ihr letztes `Save` vor diesem Tick hinterlassen hat, und davor den Inhalt beim Start.

Aus F1, Antwort A ([[ADR-0074]], Satz N3). Ein `Save` wirkt ab dem nächsten Tick der Island, die speichert: Im selben Tick liest `(stored n)` noch den Inhalt davor. `main` speichert hier und liest im ersten Tick den Inhalt beim Start, 0 ([[STORE-16]]):

```fuga clean value=0,1,2
(Stored n :type Int :else 0)
(let [v (+ (stored n) 1)]
  (Save n v)
  (stored n))
```

Das erste Beispiel aus F1: Nach dem Neustart liegt vor, was der erste Lauf gespeichert hat ([[STORE-16]], [[STORE-21]]):

```fuga clean value=0,1,2,3,4,5 effects=1->n,2->n,3->n,4->n,5->n,6->n
(Stored n :type Int :else 0)

(let [v (stored n)]
  (Save n (+ v 1))
  v)
;; === restart 3
```

## Modell

`content` gibt, was das letzte `Save` hinterlassen hat, das der lesende Tick sieht: in der eigenen Island jedes aus einem früheren Tick, in einer anderen jedes, dessen Nachricht schon zugestellt wäre ([[STORE-04]]); die Folge ist die der Nachrichten ([[ISLAND-07]], [[STORE-05]]). Sieht der Tick keines, gilt der Inhalt beim Start ([[STORE-16]]).

```python
def content(turn, name):
    """What (stored x) gives in this tick: what the last Save the tick sees left, else what the Stored held when the
    run began."""
    seen = [s for s in turn.islands.saves
            if s.port == name and (s.message.sender == turn.name or turn.islands.arrival(s, turn, 0) <= turn.k)]
    return in_order_letters(seen)[-1].value if seen else at_start(turn.islands, name)
```
