---
type: rule
id: NATIVE-14
title: "Die Obergrenze im Text"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-14 Die Obergrenze im Text

> Hinter `:max` steht an `delay` eine Zahl über 0 im Text; anderes meldet der Prüfer mit `E-FORM-03`.

Satz N14, die Antwort A auf Karte 2 ([[ADR-0131]]), wie `:max` an `iterate` ([[GPU-46]]). Sie sagt, wie viel Speicher das `delay` belegt, auch wenn der Regler auf 0 steht.

```fuga clean value=1,1,1
(delay 1 0.02 :max 0.5)
```

```fuga finding=E-FORM-03@1
(delay 1 0.0 :max 0.0)
```

```fuga finding=E-FORM-03@1
(delay 1 0.1 :max -0.5)
```

```fuga finding=E-FORM-03@2
(let [z 0.5]
  (delay 1 0.1 :max z))
```

```fuga finding=E-AUFRUF-01@1
(delay 1 0.1 :max)
```

## Modell

```python
@rule('NATIVE-14')
def delay_most_in_text(facts):
    for node, t, most in delay_calls(facts):
        if most is not None and not (is_blank(most) or is_number(most) and side_of_zero(most) > 0):
            yield Finding('E-FORM-03', node.line, f'hinter :max steht an delay eine Zahl über 0 im Text, nicht {text_of(most)}')
```
