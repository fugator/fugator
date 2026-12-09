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

"Es gibt eine Definitionsform für Operatoren, `defop`." (kern 3 Nr. 1) kern 2 Nr. 2 gibt ihre Schreibweise: `(defop name [(p Typ) …] -> Typ körper)`. In der Tabelle der Kernformen steht `defop` bei den Definitionen (kern 1.1).

Das Kapitel ist noch eine Karte. Bevor das Modell einen `defop` aufrufen kann, muss feststehen, ob eine Definition auf oberster Ebene zur Island `main` gehört; das fragt [[NR-23]]. Bis zur Antwort liest das Modell nichts in einem `defop`. Seine Schreibweise nennt das Kapitel noch in keiner Regel, und der Prüfer prüft sie nicht ([[FORM-01]]); sein Name bleibt für den Prüfer ein Operator, den er nicht kennt.

## Wo ein `defop` steht

Der Prüfer kennt `defop` als Form und hält an jedem an: auf oberster Ebene bei [[NR-23]], anderswo bei [[NR-27]].

```python
@scanner('defop')
def scan_defop(node, scope, owner, facts):
    """Where a defop stands decides where the model stops; what stands in it, the model does not read yet."""
    if len(node.path) == 1:
        leave_open(facts, 'NR-23', f'ob defop aus Zeile {node.line} zur Island main gehört')
    else:
        leave_open(facts, 'NR-27', f'ob defop in Zeile {node.line} außerhalb der obersten Ebene stehen darf')
```

![[NR-23]]

![[NR-27]]

## Was das Modell noch nicht enthält

> [!missing] definitions
> Was ein `defop` definiert: Parameter und Körper, seinen Aufruf mit einer Instanz je Aufrufstelle (kern 4.1 Nr. 2), was der Compiler an ihm ableitet (kern 3 Nr. 1), die Zusagen `:pure` und `:gpu` (kern 3 Nr. 2), Typen und `:where`. Ebenso `defop-` aus der offenen Gruppe NH (kern 10.3); an ihm hält der Prüfer wie an jedem Operator an, den er nicht kennt (`library`). Das Modell kommt bis hierher nicht: Es hält vorher bei [[NR-23]] oder [[NR-27]] an.

## Kleine Programme

```small
(defop f [(x Int)] -> Int {})
```
