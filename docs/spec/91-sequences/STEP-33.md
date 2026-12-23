---
type: rule
id: STEP-33
title: "Ein Name für einen Schritt"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-NAME-02
---
# STEP-33 Ein Name für einen Schritt

> `:step name` an einem Warteschritt gibt ihm einen Namen, der in seinem Ablauf nur einmal vorkommt; sonst ist es `E-NAME-02`.

S33 des Pakets ([[ADR-0134]], R6). E16 Regel 8 sagt, dass ein Name die Stelle über einen Swap hält; die Schreibweise fehlte (N9 in `nd-abschluss.md`).

```fuga finding=E-NAME-02@2
(sequence (stay 1 :for 1.0 :step a)
          (stay 2 :for 1.0 :step a)
          (stay 3))
```

```fuga clean value=1,1,1,2,2,2,3
(sequence (stay 1 :for 0.05 :step a)
          (stay 2 :for 0.05 :step b)
          (stay 3))
```

Auch in verschiedenen Zweigen darf er nur einmal stehen, in einem anderen Ablauf wieder:

```fuga finding=E-NAME-02@2
(let [n (+ (prev n -1) 1)]
  (sequence (if (< n 1) (wait 1.0 :step a) (wait 2.0 :step a))))
```

```fuga clean value=(),()
(do (sequence (wait 1.0 :step a)) (sequence (wait-for true :step a)))
```

Auch in einem `if` oder `repeat`, dem ein Teil fehlt, zählt er einmal ([[STEP-03]]):

```fuga finding=E-FORM-02@1
(sequence (if (< 1 2) (wait 1.0 :step a)))
```

```fuga finding=E-FORM-03@1
(sequence (repeat :until 3 (wait 1.0 :step a)))
```

Der Befund steht in der Zeile des Namens ([[FIND-07]]):

```fuga finding=E-NAME-02@3
(sequence (wait 1.0 :step a)
          (wait 1.0
            :step a))
```

Der Name ist kein Ausdruck: Er verweist auf nichts und verdeckt nichts.

```fuga clean effects=5->p,-,5->p
(let [a 5] (sequence (send a -> p) (wait 0.03 :step a) (send a -> p)))
```

## Modell

```python
def step_name(node):
    """The name behind :step of a waiting step, or None."""
    name = waiting_parts(node)[1].get(':step')
    return name and name.text


@rule('STEP-33')
def step_named_twice(facts):
    for s, steps in sequences(facts):
        names = []
        for what, node in steps:
            if what == 'waits' and step_name(node):
                if step_name(node) in names:
                    yield Finding('E-NAME-02', waiting_parts(node)[1][':step'].line, f'zwei Schritte des Ablaufs heißen {step_name(node)}')
                names.append(step_name(node))
```
