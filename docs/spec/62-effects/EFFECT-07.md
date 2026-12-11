---
type: rule
id: EFFECT-07
title: "Wohin ein Operator sendet"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Ein `send` im Körper eines `defop` kennt das Modell nicht (Kasten `library` in [[20-expressions]]); im Körper einer Island prüft es das Ziel ([[PORT-15]])"
---
# EFFECT-07 Wohin ein Operator sendet

> Ein Operator sendet an Deklarationen, die Nachrichten annehmen, an `show` und an `system`, nicht an die Ports einer Island.

Aus F4, Antwort A ([[ADR-0041]]), als Satz N4. Dass ein Operator senden kann, setzt entschiedener Text voraus: "Rein ist er ohne Zustand und ohne `send` (E2)." (W3 Regel 2), und "sendet" ist eine abgeleitete Eigenschaft (kern 9.4). Namen aus dem Kopf einer Island sind in einem Operator nicht sichtbar (NF Abschnitt 4 Punkt 4). So sieht er auch die Ports der Island nicht, in der er läuft; dorthin sendet die Island selbst, mit dem Wert, den der Operator liefert. Ob `pult` ein Ziel ist wie `system`, sagt kein Text; das bleibt offen.

`warne` sendet an `system` und ist gültig, wie die Karte zu F4 sagt:

```fuga clean open=library
(defop warne [(text String)] -> Unit
  (emit (Warn text)))
(warne "x")
```

`gehe` sendet an eine Deklaration, die Nachrichten annimmt, das Gerät `qlab` aus 34-protokolle:

```fuga clean open=library
(OscOut qlab :address "10.0.0.5" :port 53000)
(defop gehe [(cue Float)] -> Unit
  (send (osc "/cue/go" cue) -> qlab))
(gehe 3.0)
```

`melde` sendet an `level`, einen Port der Island `ohr`, in der er aufgerufen wird. Nach dem Satz ist das ein Fehler:

```fuga clean open=library
(defop melde [(x Float)] -> Unit
  (send x -> level))
(defisland ohr :tick 60 :out [(level Float)]
  (melde 0.5))
```

Die Island sendet selbst an ihren Port; das ist gültig:

```fuga clean
(defisland ohr :tick 60 :out [(level Float)]
  (send 0.5 -> level))
```
