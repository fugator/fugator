---
type: rule
id: MATCH-03
title: "Geschachtelt, der erste passende Zweig gilt"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt `match` nicht (Kasten `patterns` in [[58-match]])"
---
# MATCH-03 Geschachtelt, der erste passende Zweig gilt

> Fälle dürfen geschachtelt sein, und der erste Zweig, der passt, gilt.

Aus F4, Antwort A ([[ADR-0036]]). `15-strich-leben` und `01-julia` schreiben `((FromCmd (Clear)) …)` neben `((FromCmd (Erase id)) …)`. Geschachtelt; der Wert ist 0:

```fuga clean open=library
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Leeren))
  ((Kommando (Leeren)) 0)
  ((Kommando (Weg id)) id)
  (_ 9))
```

Passen zwei Zweige, gilt der erste. Hier passt schon `_`, und der Wert ist 9; `16-abend` drückt mit der Reihenfolge der Zweige Vorrang aus:

```fuga clean open=library
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Leeren))
  (_ 9)
  ((Kommando (Leeren)) 0))
```
