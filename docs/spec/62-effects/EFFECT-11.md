---
type: rule
id: EFFECT-11
title: "output im Körper eines every-when"
status: proposed
decisions:
  - "[[ADR-0041]]"
diagnostic: W-HINWEIS-10
---
# EFFECT-11 `output` im Körper eines `every-when`

> `output` im Körper eines `every-when` gibt einen Hinweis.

Bestätigt als Z4 ([[ADR-0041]]), aus E14 (`brainstorming/korpus/befunde.md`): "Effekte im Körper geschehen nur in Ticks, in denen er läuft; `output` dort gibt einen Hinweis." Ein Hinweis heißt: `check` meldet etwas und nimmt das Programm an. Der Code ist `W-HINWEIS-10`; ihn gab der Bau, wie [[ADR-0041]] unter „Offen“ sagt.

Dieses Programm gibt den Hinweis in Zeile 2. Was ein `output` ausgibt, kennt das Modell nicht, und dort hält es an (Kasten `outputs` in [[62-effects]]):

```fuga finding=W-HINWEIS-10@2 open=outputs
(every-when true
  (output main (fill (rel 1.0) (rgb 1.0 0.0 0.0))))
```

`send` im Körper eines `every-when` gibt keinen Hinweis. Ob `main` einen Port `p` hat, den niemand deklariert, ist offen, und dort hält das Modell an (Kasten `main-ports`):

```fuga clean open=main-ports
(every-when true
  (send 1 -> p))
```

`(every n k)` steht für `(every-when (pulse-every n) k)` (kern 1.2); auch dort gibt ein `output` den Hinweis. Die Umschreibung löst das Modell nicht auf (Kasten `rewrites` in [[40-state]]):

```fuga finding=W-HINWEIS-10@1 open=rewrites
(every 2 (output main 1))
```

Ein `output` in einem Operator, den der Körper aufruft, steht nicht im Text des Körpers. Ob es den Hinweis gibt und wo er dann steht, fragt [[NR-67]].

## Modell

Der Körper eines `every-when` sind die Ausdrücke nach der Bedingung, ebenso bei `every` (`everys` in [[44-every-when]]). Ein Operator, den ein Aufruf im Körper erreicht, auch über andere Operatoren, ist der Fall von [[NR-67]]; steht in ihm ein `output`, hält das Modell dort an.

```python
def reached_by_calls(places, facts):
    """The places of the defops that a call in one of these places reaches, also through other defops."""
    reached = []
    for _ in facts.top:                                  # each round goes one call deeper; there are no more defops than trees
        reached += [d.path for c, d in operator_calls(facts) if any(lies_in(c.path, p) for p in places + reached)]
    return reached


@rule('EFFECT-11')
def output_in_slower_body(facts):
    bodies = [e.path for node in facts.notes.get('every-whens', []) + facts.notes.get('everys', []) for e in node.items[2:]]
    for node in facts.notes.get('outputs', []):
        if any(lies_in(node.path, b) for b in bodies):
            yield Finding('W-HINWEIS-10', node.line, 'output im Körper eines every-when')
        if any(lies_in(node.path, d) for d in reached_by_calls(bodies, facts)):
            open_question('NR-67', f'output in Zeile {node.line} in einem Operator, den der Körper eines every-when aufruft')
```

Steht das `output` im Körper eines `every-when`, der selbst im Körper eines Operators steht, gibt es den Hinweis, und keine Frage ist offen:

```pycon
>>> [(f.code, f.line) for f in output_in_slower_body(gather(read('(defop f [] -> Unit\n  (every-when true (output main 1)))\n(f)')))]
[('W-HINWEIS-10', 2)]
```

Ruft der Körper den Operator mit dem `output` über einen anderen auf, ist es der Fall von [[NR-67]]; ruft nur die oberste Ebene ihn auf, nicht:

```fuga clean open=NR-67
(defop zeige [] -> Unit
  (output main 1))
(defop weiter [] -> Unit
  (zeige))
(every-when true
  (weiter))
```

```pycon
>>> list(output_in_slower_body(gather(read('(defop zeige [] -> Unit\n  (output main 1))\n(every-when true\n  (nothing))\n(zeige)'))))
[]
```
