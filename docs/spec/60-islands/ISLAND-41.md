---
type: rule
id: ISLAND-41
title: "`:max-dt` anders geschrieben"
status: decided
decisions:
  - "[[ADR-0113]]"
diagnostic: E-FORM-03
implementation: "`limit_fault` über `head_fault` ([[ISLAND-14]]); den Befund meldet [[FORM-01]] (`malformed_form`)"
---
# ISLAND-41 `:max-dt` anders geschrieben

> Etwas anderes hinter `:max-dt` ist `E-FORM-03`.

Satz N43 zu P13 ([[ADR-0113]]). Anders heißt: anders als eine Zahl über 0 im Text ([[ISLAND-40]]).

```fuga clean
(defisland a :tick 60 :max-dt 0.25 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :max-dt 0 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :max-dt -1 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :max-dt (seconds 0.5) :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :max-dt :lang :out [(n Int :init 0)] (send 1 -> n))
```

Auch in einer `:exact`-Island, in der die Obergrenze nicht gilt:

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :replicate :exact :max-dt 0.0 :out [(n Int :init 0)] (send 1 -> n))
```

Ein Literal, das zu null gerundet wird ([[NUM-10]]), ist nicht über 0:

```fuga finding=E-FORM-03@1
(defisland a :tick 60 :max-dt 0.00000000000000000000000000000000000000000000000001 :out [(n Int :init 0)] (send 1 -> n))
```

## Modell

`head_fault` ([[ISLAND-14]]) fragt hier; der Kopf ist dann falsch geschrieben ([[FORM-01]]).

```python
def above_zero(n):
    """A number in the text above 0; one with a point after rounding (NUM-10)."""
    if not is_number(n) or n.text.startswith('-'):
        return False
    return (nearest(*exact(n.text)[:2]) if '.' in n.text else integer(n.text)) > 0


def limit_fault(head):
    """Is what stands behind :max-dt no number above 0?"""
    written = head.get(':max-dt')
    return f'hinter :max-dt steht {text_of(written)}, keine Zahl über 0' if written and not above_zero(written) else None
```
