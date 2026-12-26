---
type: rule
id: STEP-29
title: "Kein Ablauf in einer Handlung"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-ABLAUF-01
---
# STEP-29 Kein Ablauf in einer Handlung

> Steht ein Ablauf in einer Handlung, auch durch einen Aufruf hindurch, meldet der Prüfer `E-ABLAUF-01`.

S29 des Pakets ([[ADR-0134]], Karte 7). Eine Handlung geschieht einmal; ein Ablauf darin täte seinen ersten Schritt und nie den zweiten:

```fuga finding=E-ABLAUF-01@1
(sequence (send (sequence (stay 1)) -> p))
```

```fuga finding=E-ABLAUF-01@4
(defop takt [] -> Int
  (sequence (repeat (stay 1 :for 0.05) (stay 0 :for 0.05))))
(sequence
  (send (takt) -> p)
  (wait 1.0))
```

Ein Ablauf mit Werten als Schritt ist ebenso einer: Er endet nie ([[STEP-20]]), also käme nichts mehr dahinter, und sein Wert bliebe übrig ([[STEP-40]]):

```fuga finding=E-ABLAUF-01@1,E-TYP-08@1
(sequence (sequence (stay 1)) (wait 1.0))
```

Hat der Name noch eine zweite Definition, zeigt erst die Reparatur, welche gemeint ist ([[FIND-12]]); vorher meldet der Prüfer hier keinen Ablauf:

```fuga finding=E-FORM-03@2,E-NAME-02@2
(defop takt [] -> Int (sequence (repeat (stay 1 :for 0.05) (stay 0 :for 0.05))))
(defop takt)
(sequence (send (takt) -> p) (wait 1.0))
```

In einem `stay` darf einer stehen, denn dessen Körper läuft in jedem Tick:

```fuga clean value=1,1,0,0,1,7
(sequence
  (stay (sequence (repeat (stay 1 :for 0.0333) (stay 0 :for 0.0333)))
    :for 0.0833)
  (stay 7))
```

## Modell

```python
def type_given(step, facts):
    """The type a step gives, once the uses have met."""
    return seen(typing(facts).types.get(step.path, ANY), typing(facts))


@rule('STEP-29')
def sequence_in_action(facts):
    for s, steps in sequences(facts):
        for what, node in steps:
            if (what is None or what == 'lasts' and type_given(node, facts) not in (UNIT_TYPE, ANY)) and holds_sequence(node, facts):
                yield Finding('E-ABLAUF-01', node.line, f'in der Handlung {text_of(node)} steht ein Ablauf; sie geschieht einmal, und er liefe nicht weiter')


def holds_sequence(node, facts):
    """Does a sequence stand in this expression, also through a call?"""
    return any(lies_in(s.path, part) for part in reached([node.path], facts) for s in facts.notes['sequences'])
```
