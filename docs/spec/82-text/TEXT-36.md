---
type: rule
id: TEXT-36
title: "`lower`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-36 `lower`

> `(lower s)` ersetzt jeden Codepunkt von `s` durch seine volle Kleinschreibung nach Unicode, ohne Rücksicht auf eine Sprache und auf die Nachbarn.

Satz N92 aus Nachtrag 5, zu P21 ([[ADR-0112]]), das Gegenstück zu `upper` ([[TEXT-21]]).

```fuga clean value="straße"
(lower "Straße")
```

```fuga clean value="anna-özgür"
(lower "ANNA-ÖZGÜR")
```

Ohne Rücksicht auf die Nachbarn: Ein Σ wird auch am Ende eines Wortes σ und nicht ς. Aus einem İ werden nach Unicode zwei Codepunkte:

```pycon
>>> run_program(read('(lower "\u039f\u03a3")'), 1) == ['\u03bf\u03c3'], run_program(read('(lower "\u0130")'), 1) == ['i\u0307']
(True, True)
```

```fuga finding=E-TYP-09@1
(lower 1)
```

## Modell

```python
list_signature('lower', [STRING], STRING)


@form('lower')
def eval_lower(node, env, run):
    (s,) = library_values('lower', node, env, run)
    return ''.join(c.lower() for c in known(s, node))
```
