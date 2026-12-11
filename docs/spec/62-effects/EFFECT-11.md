---
type: rule
id: EFFECT-11
title: "output im Körper eines every-when"
status: decided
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

```python
@rule('EFFECT-11')
def output_in_slower_body(facts):
    bodies = [e for node in facts.notes.get('every-whens', []) for e in node.items[2:]]
    bodies += [e for node in facts.notes.get('everys', []) for e in node.items[2:]]
    for node in facts.notes.get('outputs', []):
        if any(lies_in(node.path, e.path) for e in bodies):
            yield Finding('W-HINWEIS-10', node.line, 'output im Körper eines every-when')
    if bodies and any(in_operator(node, facts) for node in facts.notes.get('outputs', [])):
        open_question('NR-67', 'output in einem Operator, wo ein every-when ihn aufrufen kann')
```
