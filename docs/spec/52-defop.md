---
type: chapter
title: "defop"
status: draft
date: 2026-12-09
needs:
  - "[[00-foundations]]"
  - "[[20-expressions]]"
---
# `defop`

"Es gibt eine Definitionsform für Operatoren, `defop`." (kern 3 Nr. 1) Geschrieben wird sie `(defop name [(p Typ) …] -> Typ körper)` (kern 2 Nr. 2). In der Tabelle der Kernformen steht `defop` bei den Definitionen, nicht bei den Ausdrücken (kern 1.1).

Das Kapitel ist noch eine Karte. Bevor das Modell einen `defop` aufrufen kann, muss feststehen, ob eine Definition auf oberster Ebene zur Island `main` gehört; das fragt [[NR-23]]. Bis zur Antwort liest das Modell nichts in einem `defop`, weder Parameter noch Körper, und sein Name bleibt für den Prüfer ein Operator, den er nicht kennt.

## Wo ein `defop` steht

Der Prüfer kennt `defop` als Form und hält an jedem an: auf oberster Ebene bei [[NR-23]], anderswo beim Kasten `definitions` unten.

```python
@scanner('defop')
def scan_defop(node, scope, owner, facts):
    """Where a defop stands decides where the model stops; what stands in it, the model does not read yet."""
    if len(node.path) == 1:
        leave_open(facts, 'NR-23', f'ob defop aus Zeile {node.line} zur Island main gehört')
    else:
        leave_open(facts, 'definitions', f'defop in Zeile {node.line} steht nicht auf oberster Ebene')
```

![[NR-23]]

## Was das Modell noch nicht enthält

> [!missing] definitions
> Eine Definition, die nicht auf oberster Ebene steht. Ob ein `defop` dort stehen darf und was er dann bedeutet, enthält das Modell nicht.

```fuga open=definitions
(if true
  (defop f [x] x)
  1)
```
