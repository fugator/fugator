---
type: rule
id: EFFECT-11
title: "output im Körper eines every-when"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt `output` nicht und hält dort an wie an jedem Operator, den es nicht kennt (Kasten `library` in [[20-expressions]])"
---
# EFFECT-11 `output` im Körper eines `every-when`

> `output` im Körper eines `every-when` gibt einen Hinweis.

Bestätigt als Z4 ([[ADR-0041]]), aus E14 (`brainstorming/korpus/befunde.md`): "Effekte im Körper geschehen nur in Ticks, in denen er läuft; `output` dort gibt einen Hinweis." Ein Hinweis heißt: `check` meldet etwas und nimmt das Programm an. Den Code des Hinweises vergibt der Bau.

Nach dem Satz gibt dieses Programm einen Hinweis. Das Modell hält heute an `output` an:

```fuga clean open=library
(every-when true
  (output main (fill (rel 1.0) (rgb 1.0 0.0 0.0))))
```

`send` im Körper eines `every-when` gibt keinen Hinweis:

```fuga clean open=library
(every-when true
  (send 1 -> p))
```
