---
type: rule
id: TEXT-21
title: "`upper`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-21 `upper`

> `(upper s)` ersetzt jeden Codepunkt von `s` durch seine volle Großschreibung nach Unicode, ohne Rücksicht auf eine Sprache.

Satz N16 zu P5 ([[ADR-0112]]). Aus einem ß werden zwei S; ein großes ẞ gibt die Großschreibung von Unicode nicht:

```fuga clean value="STRASSE"
(upper "straße")
```

```fuga clean value="ANNA-ÖZGÜR"
(upper "Anna-özgür")
```

Ohne Rücksicht auf eine Sprache: Auch in einem türkischen Namen wird aus i ein I ohne Punkt.

```fuga clean value="IPEK"
(upper "ipek")
```

Ein ü aus zwei Codepunkten bleibt zwei:

```pycon
>>> run_program(read('(upper "u\u0308ber")'), 1) == ['U\u0308BER']
True
```

```fuga finding=E-TYP-09@1
(upper 1)
```

## Modell

```python
list_signature('upper', [STRING], STRING)


@form('upper')
def eval_upper(node, env, run):
    (s,) = library_values('upper', node, env, run)
    return ''.join(c.upper() for c in known(s, node))
```
