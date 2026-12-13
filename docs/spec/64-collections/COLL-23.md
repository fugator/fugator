---
type: rule
id: COLL-23
title: "append füllt den niedrigsten freien Platz zuerst"
status: decided
source: "befunde E11"
decisions:
  - "[[ADR-0052]]"
implementation: "`filled` in [[COLL-24]]"
---
# COLL-23 `append` füllt den niedrigsten freien Platz zuerst

> `append` (Liste, `Seq` oder Pool) füllt den niedrigsten freien Platz zuerst und erhöht die Generation; voll: neue verfallen (Zahl verspätet im Fehlerstatus) oder `:overflow :ring`.

Der Satz aus E11, den Z15 an die Stelle des zweiten Satzes von kern 5.3 Nr. 4 setzt ([[ADR-0052]]), gelesen nach der Karte zu F4: Die Klammer nennt, was angehängt wird, eine Sammlung ([[COLL-22]]). Hier hängt `append` in jedem Tick ein Element an; im dritten Tick ist der Pool voll, und das neue verfällt:

```fuga clean value=<1|_>,<1|2>,<1|2>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t])]
  ps)
```

Mit `:overflow :ring` ersetzt es das Element, dessen Platz am längsten belegt ist ([[COLL-26]]):

```fuga clean value=<1|_>,<1|2>,<3|2>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [t])]
  ps)
```

Die Zahl der verfallenen Elemente steht einen Tick später im Fehlerstatus. Meldungen zur Laufzeit und den Status zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]).
