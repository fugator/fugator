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

Fehlt der Wert mitten in einer Handlung, wartet sie als Ganze; nichts von ihr geschieht vorher:

```fuga clean effects=-,-,1->p;2->q;3->p,- unfinished=2
(let [n (+ (prev n -1) 1)]
  (sequence (do (send (if (< n 2) _ 1) -> p) (send 2 -> q)) (send 3 -> p)))
```

```fuga clean effects=-,-,- unfinished=1
(sequence (do (send 2 -> q) (let [x _] (send 1 -> p))))
```

Solange er vor ihr steht, hält sie nichts. Ein Swap, der das Loch füllt, darf darin auch den Typ einer Zelle ändern:

```fuga finding=W-HINWEIS-26@1,W-HINWEIS-26@3 effects=-,-,1.5->p,- unfinished=1
(sequence (let [k (+ (prev k 0) 1)] (send (+ k _) -> p)))
;; === swap 2
(sequence (let [k (+ (prev k 0.5) 1.0)] (send k -> p)))
```
