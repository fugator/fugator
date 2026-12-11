---
type: rule
id: ISLAND-26
title: "Die Verzögerung summiert sich"
status: decided
source: "korpus/befunde.md E15"
decisions:
  - "[[ADR-0056]]"
implementation: "kein eigener Code: Jede Island liest nach [[ISLAND-03]] und sendet weiter, was sie gelesen hat; `run_islands` in [[61-ports]] rechnet die Kette"
---
# ISLAND-26 Die Verzögerung summiert sich

> Verzögerung summiert sich pro Station

Wortgleich aus E15 (kern 7 Nr. 6), wie [[ADR-0056]] unter Z1 ihn zitiert; Z6 ist sein Beispiel. Jede Island, durch die eine Nachricht geht, liest sie frühestens einen eigenen Tick nach ihrer Sendezeit ([[ISLAND-03]], [[ZS-19]]) und sendet weiter, was sie gelesen hat.

`a`, `b` und `c` rechnen mit 120 Hz; `b` sendet weiter, was es von `a` liest, `c`, was es von `b` liest. Was `a` in Tick 0 sendet, liest `b` in Tick 1 und `c` in Tick 2. `main` liest von `c`:

```fuga clean value=-1,-1,1,3
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)]
    (send k -> n)))
(defisland b :tick 120 :in [(n Int :from a)] :out [(m Int :init -1)]
  (send n -> m))
(defisland c :tick 120 :in [(m Int :from b)] :out [(o Int :init -1)]
  (send m -> o))
(port c o)
```

`main` liest in Tick 2 (33,333 ms), was `c` in Tick 3 (25 ms) gesendet hat: was `b` in Tick 2 von `a` Tick 1 gelesen hat, also 1.
