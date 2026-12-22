---
type: rule
id: GPU-78
title: "Was an einem gekippten Vergleich hängt"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, rechnet es nicht."
---
# GPU-78 Was an einem gekippten Vergleich hängt

> Was von einem solchen Vergleich oder Schritt abhängt, rechnet die GPU mit dem Ergebnis, das sie hat; dort darf auch ein `Int` oder ein `Bool` von seiner Bedeutung abweichen.

Satz N25 ([[ADR-0129]]), ohne Karte, zu [[NR-100]] und dem letzten Halbsatz von [[AN-03]]. Schritte mit `Int` und `Bool` rechnen genau, aber aus dem, was sie bekommen. Bei 2 × 1 ist `p.uv.x` 0.25 und 0.75. Im ersten Texel ist 0.1 mal 5.0 wie in [[GPU-74]] 0.5 und der Vergleich falsch, der Texel 0.0; kippt er auf einer GPU, ist der Texel dort 1.0, denn dann läuft der andere Zweig. Der zweite Texel liegt weit von der Schwelle und ist auf jeder GPU 1.0:

```fuga clean value=2x1[0.0;1.0] size=2x1
(generate (rel 1.0) (fn [p] (if (< 0.5 (* 0.1 (+ p.uv.x 4.75))) 1.0 0.0)))
```

In einem Pool mit Zustand bleibt der Unterschied in den Ticks danach, denn auch die Zelle rechnet mit dem, was die GPU hat. Der Satz ist keine weitere Ausnahme neben dem, was [[ZS-10]] schon ausnimmt: was an der Reihenfolge gleichzeitiger Schreiber hängt. Hängt ein `Int` oder `Bool` weder daran noch an einem solchen Vergleich oder Schritt, ist es überall gleich:

```fuga clean value=gpu[1]
(let [ps (pool Int :capacity 3 :init (fn [i] (* i 2)))]
  (count (filter ps (fn [n] (< 2 n)))))
```
