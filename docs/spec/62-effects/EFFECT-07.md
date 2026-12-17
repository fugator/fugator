---
type: rule
id: EFFECT-07
title: "Wohin ein Operator sendet"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "die Ziele kennt [[62-effects]] (`BUILTIN_TARGETS`, `declared`); ein anderes Ziel eines Operators meldet [[EFFECT-20]]"
---
# EFFECT-07 Wohin ein Operator sendet

> Ein Operator sendet an Deklarationen, die Nachrichten annehmen, an `show` und an `system`, nicht an die Ports einer Island.

Aus F4, Antwort A ([[ADR-0041]]), als Satz N4. Dass ein Operator senden kann, setzt entschiedener Text voraus: "Rein ist er ohne Zustand und ohne `send` (E2)." (W3 Regel 2), und "sendet" ist eine abgeleitete Eigenschaft (kern 9.4). Namen aus dem Kopf einer Island sind in einem Operator nicht sichtbar (NF Abschnitt 4 Punkt 4). So sieht er auch die Ports der Island nicht, in der er läuft; dorthin sendet die Island selbst, mit dem Wert, den der Operator liefert. Ob `pult` ein Ziel ist wie `system`, sagte kein Text; seit [[ADR-0071]] ist jedes andere Ziel eines Operators `E-PORT-04` ([[EFFECT-20]]).

`warne` sendet an `system` und ist gültig, wie die Karte zu F4 sagt. Was `system` annimmt, kennt das Modell nicht, und dort hält es an (Kasten `builtin-targets` in [[62-effects]]):

```fuga clean open=builtin-targets
(defop warne [(text String)] -> Unit
  (emit (Warn text)))
(warne "x")
```

`gehe` sendet an eine Deklaration, die Nachrichten annimmt, das Gerät `qlab` aus 34-protokolle. Deklarationen kennt das Modell nicht und hält an `OscOut` an wie an jedem Kopf, den es nicht kennt (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(OscOut qlab :address "10.0.0.5" :port 53000)
(defop gehe [(cue Float)] -> Unit
  (send (osc "/cue/go" cue) -> qlab))
(gehe 3.0)
```

`melde` sendet an `level`, einen Port der Island `ohr`, in der er aufgerufen wird. Nach dem Satz ist das ein Fehler, `E-PORT-04` ([[EFFECT-20]]):

```fuga finding=E-PORT-04@2
(defop melde [(x Float)] -> Unit
  (send x -> level))
(defisland ohr :tick 60 :out [(level Float)]
  (melde 0.5))
```

Die Island sendet selbst an ihren Port; das ist gültig, und der Prüfer meldet nichts ([[PORT-13]]):

```fuga clean
(defisland ohr :tick 60 :out [(level Float)]
  (send 0.5 -> level))
```
