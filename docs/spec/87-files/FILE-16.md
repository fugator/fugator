---
type: rule
id: FILE-16
title: "Länge und Ende ohne Datei"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`eval_ended` in [[FILE-14]], `eval_duration` in [[FILE-15]]"
---
# FILE-16 Länge und Ende ohne Datei

> Fehlt die Datei, ist `duration` null und `ended?` wahr.

Satz N16 zu F1 ([[ADR-0133]]). Fehlt in [[SZ-07]] die Musik, endet das Finale sofort und bleibt nicht für immer stehen. Das gilt auch, solange die Datei noch nicht geladen ist, und mit `:loop true`:

```fuga clean value=0.0
(Sound musik :file "musik.wav" :loop true)
(seconds (duration musik))
```

```fuga clean value=[true|true]
(Sound musik :file "musik.wav" :loop true)
[(ended? musik) (ended? musik (seconds -1.0))]
```

Wer auf das Laden warten will, fragt `ready?` ([[FILE-70]]).
