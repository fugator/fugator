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

Das Kapitel ist noch eine Karte. Eine Definition auf oberster Ebene gehört nicht zu den Ausdrücken der Island `main` ([[ADR-0023]]), und ein `defop` steht nur dort ([[ADR-0024]]). Was ein `defop` definiert, liest das Modell noch nicht. Seine Schreibweise nennt das Kapitel noch in keiner Regel, und der Prüfer prüft sie nicht ([[FORM-01]]); sein Name bleibt für den Prüfer ein Operator, den er nicht kennt.

## Wo ein `defop` steht

Der Prüfer kennt `defop` als Form und hält an jedem beim Kasten `definitions` an, wo er auch steht. Auf oberster Ebene fehlt dem Modell, was er definiert ([[NR-23]]); anderswo ist er ein Fehler, dessen Befund dem Modell noch fehlt ([[NR-28]]).

```python
@scanner('defop')
def scan_defop(node, scope, owner, facts):
    """What a defop defines, and the finding for one that is not on the top level, the model does not have yet."""
    leave_open(facts, 'definitions', f'was defop aus Zeile {node.line} definiert')
```

![[NR-23]]

![[NR-28]]

## Was das Modell noch nicht enthält

> [!missing] definitions
> Was ein `defop` definiert: Parameter und Körper, seinen Aufruf mit einer Instanz je Aufrufstelle (kern 4.1 Nr. 2), was der Compiler an ihm ableitet (kern 3 Nr. 1), die Zusagen `:pure` und `:gpu` (kern 3 Nr. 2), Typen und `:where`. Ebenso `defop-` aus der offenen Gruppe NH (kern 10.3); an ihm hält der Prüfer wie an jedem Operator an, den er nicht kennt (`library`). Dazu der Befund für einen `defop`, der nicht auf oberster Ebene steht ([[ADR-0024]]); einen Code dafür hat der Fehlerkorpus noch nicht. Und dass `tick` eine Definition überspringt ([[ADR-0023]], [[TICK-01]]): Solange der Prüfer an jedem `defop` anhält und jede andere Definition für ihn ein Operator ist, den er nicht kennt, erreicht keine Definition `tick`.

## Kleine Programme

```small
(defop f [(x Int)] -> Int {})
```
