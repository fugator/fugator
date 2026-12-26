---
type: rule
id: ISLAND-44
title: "Was hinter `:nan-guard` steht"
status: decided
decisions:
  - "[[ADR-0162]]"
diagnostic: E-FORM-03
---
# ISLAND-44 Was hinter `:nan-guard` steht

> Hinter `:nan-guard` steht `true` oder `false`; `:nan-guard true` gilt wie keine Angabe.

Satz N44 zu P8 ([[ADR-0162]]), gebaut wie [[STORE-25]] zu `:resume`:

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :nan-guard :off 1)
```

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :nan-guard 0 1)
```

```fuga clean value=0.0,1.0,1.0,1.0
(defisland a :tick 60 :nan-guard true :out [(n Float :init 0.0)]
  (let [x (- (/ 1.0 0.0) (prev x 0.0))] (send (if (= x x) 1.0 2.0) -> n)))
(port a n)
```

`main` hat keinen Kopf, an dem die Angabe stehen könnte, und hat den Schutz immer.

## Modell

```python
def nan_guard_fault(head, heads):
    value = head.get(':nan-guard')
    return value is not None and text_of(value) not in ('true', 'false')


HEAD_FAULTS.append(nan_guard_fault)


@rule('ISLAND-44')
def nan_guard_word(facts):
    for node, head in facts.notes.get('faulty-heads', []):
        if nan_guard_fault(head, None):
            yield Finding('E-FORM-03', node.line, f":nan-guard {text_of(head.get(':nan-guard'))} an der Island {head.name.text}")
```
