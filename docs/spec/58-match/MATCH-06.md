---
type: rule
id: MATCH-06
title: "Fehlende Fälle sind Löcher"
status: decided
decisions:
  - "[[ADR-0036]]"
implementation: "`covered`, `lacks_cases` und `eval_match` in [[58-match]]"
---
# MATCH-06 Fehlende Fälle sind Löcher

> Ein `match` ohne alle Fälle ist kein Fehler: Die fehlenden Zweige sind Löcher.

Bestätigt als Z12 ([[ADR-0036]]), nach `ne-abschluss.md` 6.1a F2: "Fehlende Zweige eines `match` zählen als Löcher in diesen Zweigen, damit die vorhandenen weiterlaufen". Hier fehlt `(Aus)`; das ist kein Fehler, und der Wert ist 0:

```fuga clean value=0 unfinished=2
(defenum Modus (Ruhe) (Wild) (Aus))
(match (Ruhe)
  ((Ruhe) 0)
  ((Wild) 1))
```

Fehlt ein Fall mit Payload ganz, ist das ein Loch, gleich wie viele Werte der Payload haben kann:

```fuga clean value=_ unfinished=2
(defenum Look (Hell) (Dunkel))
(match (first [(Hell)])
  ((None) 0))
```
