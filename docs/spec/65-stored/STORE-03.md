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

Die Island zählt ihre Ticks auch über einen Swap, der ihren Block kürzt. Der alte Block hat in Tick 0 von `main` 32 Samples gerechnet, so dass sein letztes `Save` 32 hinterließ; die neue Fassung zählt von da an weiter, 8 Samples in jedem Tick von `main`:

```fuga clean value=0,7,39,47,55
(Stored n :type Int :else 0)
(defisland a :tick 480 :block 32 :out [(o Int :init 0)]
  (let [v (stored n)] (Save n (+ v 1)) (send v -> o)))
(port a o)
;; === swap 1
(Stored n :type Int :else 0)
(defisland a :tick 480 :block 4 :out [(o Int :init 0)]
  (let [v (stored n)] (Save n (+ v 1)) (send v -> o)))
(port a o)
```

## Modell

`content` gibt, was das letzte `Save` hinterlassen hat, das der lesende Tick sieht: in der eigenen Island jedes aus einem früheren Tick, in einer anderen jedes, dessen Nachricht schon zugestellt wäre ([[STORE-04]]). In ein `Stored` speichert eine Island ([[STORE-06]]); hat ein Swap das `Save` in eine andere verlegt, zählen nur die der Island, die als letzte gespeichert hat. In der eigenen Island ist das letzte das zuletzt gerechnete, in einer anderen gilt die Folge der Nachrichten ([[ISLAND-07]], [[STORE-05]]); verschieden sind sie nur nach einem Swap, der einen gerechneten Block kürzt. Sieht der Tick keines, gilt der Inhalt beim Start des Laufs. Das gilt für den Namen selbst, und wo unter ihm nichts ist, für jeden früheren Namen aus `:was` in seiner Folge ([[STORE-18]]); nur wo unter keinem etwas ist, gilt `:else` ([[STORE-16]]). Einen Inhalt, der unter einem anderen Typ gespeichert ist, gibt es nicht heraus ([[STORE-14]]).

```python
def content(turn, name):
    """What (stored x) gives in this tick: what the last Save the tick sees left, else what the Stored held when the
    run began; under its name, else under the first name of :was under which something is; where nothing is, :else."""
    islands = turn.islands
    for n in sources(islands.trees, name):
        seen = [s for s in islands.saves
                if s.port == n and (s.message.sender == turn.name or islands.arrival(s, turn, None) <= turn.k)]
        last = [s for s in seen if s.message.sender == seen[-1].message.sender]      # one island saves (STORE-06), since a swap perhaps another
        own = last and last[-1].message.sender == turn.name
        held = (last if own else in_order_letters(last))[-1].value if last else islands.kept.get(n)
        if held is not None:
            return typed(islands.trees, name, held)
    return else_value(islands.trees, name)
```
