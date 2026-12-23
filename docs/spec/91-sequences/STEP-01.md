---
type: rule
id: STEP-01
title: "Eine Kernform"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-FORM-03
implementation: "`scan_sequence`; ihren Befund meldet [[FORM-01]]"
---
# STEP-01 Eine Kernform

> `sequence` ist eine Kernform, `(sequence s …)`, mit mindestens einem Schritt.

S1 des Pakets ([[ADR-0134]], R1). Zu den siebzehn Kernformen aus kern 1.1 kommt damit eine achtzehnte; die Liste führt das Modell in `CORE_FORMS` ([[20-expressions]]). Ein Ablauf mit einem Schritt, und einer ohne:

```fuga clean effects=1->p,-,-
(sequence (send 1 -> p))
```

```fuga finding=E-FORM-03@1
(sequence)
```

Den Namen kann ein Programm nicht binden ([[LET-10]]):

```fuga finding=E-NAME-04@1
(let [sequence 1] sequence)
```

```fuga finding=E-NAME-04@1
(defop sequence [(x Int)] -> Int x)
```

## Modell

```python
@scanner('sequence')
def scan_sequence(node, scope, owner, facts):
    if len(node.items) < 2:
        facts.malformed.append((node.line, 'sequence ist nicht als (sequence schritt …) geschrieben'))
        return apart(node, (), scope, owner, facts)
    facts.note('sequences', node)
    for s in node.items[1:]:
        scan(s, scope, owner, facts)
```
