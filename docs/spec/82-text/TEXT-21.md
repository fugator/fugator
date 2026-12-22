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
NEW_CAPITALS = '\u019b\u0264\u0277\u027c\ua7d3\ua7d5\uab4b\uab4c'     # their capitals came with the versions 16 to 18 (TEXT-31)


@form('upper')
def eval_upper(node, env, run):
    (s,) = library_values('upper', node, env, run)
    for c in s:
        if c in NEW_CAPITALS:
            not_modelled('unicode', f'die Großschreibung von U+{ord(c):04X} in Zeile {node.line}')
    return ''.join(c.upper() for c in known(s, node))
```
