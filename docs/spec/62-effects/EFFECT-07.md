---
type: rule
id: EFFECT-07
title: "Wohin ein Operator sendet"
status: proposed
decisions:
  - "[[ADR-0041]]"
---
# EFFECT-07 Wohin ein Operator sendet

> Ein Operator sendet an Deklarationen, die Nachrichten annehmen, an `show` und an `system`, nicht an die Ports einer Island.

Aus F4, Antwort A ([[ADR-0041]]), als Satz N4. Dass ein Operator senden kann, setzt entschiedener Text voraus: "Rein ist er ohne Zustand und ohne `send` (E2)." (W3 Regel 2), und "sendet" ist eine abgeleitete Eigenschaft (kern 9.4). Namen aus dem Kopf einer Island sind in einem Operator nicht sichtbar (NF Abschnitt 4 Punkt 4). So sieht er auch die Ports der Island nicht, in der er läuft; dorthin sendet die Island selbst, mit dem Wert, den der Operator liefert. Ob `pult` ein Ziel ist wie `system`, sagt kein Text; das bleibt offen.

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

`melde` sendet an `level`, einen Port der Island `ohr`, in der er aufgerufen wird. Nach dem Satz ist das ein Fehler. Welchen Code er hat und was für ein Ziel gilt, das weder eine Deklaration ist noch `show` oder `system`, fragt [[NR-65]]; dort hält das Modell an, bevor es nach der Island fragt, die es nicht kennt:

```fuga clean open=NR-65
(defop melde [(x Float)] -> Unit
  (send x -> level))
(defisland ohr :tick 60 :out [(level Float)]
  (melde 0.5))
```

Die Island sendet selbst an ihren Port; das ist gültig. `defisland` kennt das Modell nicht (Kasten `library`):

```fuga clean open=library
(defisland ohr :tick 60 :out [(level Float)]
  (send 0.5 -> level))
```

## Modell

Der Prüfer kennt die Ziele eines `send` aus [[62-effects]]: `show` und `system` und die Deklarationen auf oberster Ebene. Sendet ein Operator an einen anderen Namen, hält das Modell an [[NR-65]] an.

```python
@rule('EFFECT-07')
def operator_targets(facts):
    for node, target in facts.notes.get('sends', []):
        if in_operator(node, facts) and target not in BUILTIN_TARGETS and not declared(target, facts):
            open_question('NR-65', f'ein Operator sendet in Zeile {node.line} an {target}')
    return []
```

Ein `send` auf oberster Ebene geht diese Regel nichts an, auch wenn sein Ziel nicht deklariert ist; dort hält das Modell an `main-ports` an. Der Operator `gehe` sendet an die Deklaration `pult`, und die Regel meldet nichts:

```pycon
>>> operator_targets(gather(read('(Osc pult)\n(defop gehe [(x Int)] -> Unit\n  (send x -> pult))\n(send 1 -> p)\n(gehe 1)')))
[]
```
