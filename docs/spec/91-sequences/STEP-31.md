---
type: rule
id: STEP-31
title: "Eine Handlung scheitert"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`act` in [[STEP-06]]"
---
# STEP-31 Eine Handlung scheitert

> Eine Handlung, die scheitert, bleibt aus, und der Ablauf geht weiter; fehlt ihr ein Wert wegen eines Lochs, bleibt er vor ihr, bis der Wert da ist.

S31 des Pakets ([[ADR-0134]], P11). Dass sie ausbleibt und es weitergeht, sagt `ne-abschluss.md` 5.2b; was an einem Loch geschieht, gab es an dieses Paket: warten. So kann man die nächsten Schritte schreiben, während er läuft. Dieser Ablauf sendet in Tick 3 erst 5, dann 6:

```fuga clean effects=-,-,-,5->p;6->p,- unfinished=2
(let [n (+ (prev n -1) 1)]
  (sequence (send (if (< n 3) _ 5) -> p) (send 6 -> p)))
```

Scheitert die Handlung, bleibt sie aus, und er sendet 6 sofort:

```fuga finding=W-HINWEIS-30@2 effects=6->p,-,-,-,-
(let [n (+ (prev n -1) 1)]
  (sequence (send (if (< n 3) (raise "leer") 5) -> p) (send 6 -> p)))
```

Ohne das Loch sendet er beides sofort:

```fuga clean effects=5->p;6->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (send (if (< n 3) 5 4) -> p) (send 6 -> p)))
```
