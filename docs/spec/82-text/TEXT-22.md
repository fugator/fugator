---
type: rule
id: TEXT-22
title: "`trim`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-22 `trim`

> `(trim s)` ist `s` ohne die Codepunkte an Anfang und Ende, die nach Unicode Leerraum sind (White_Space).

Satz N17 zu P5 ([[ADR-0112]]). Leerraum ist auch das geschützte Leerzeichen; beim Lesen eines Programms ist das anders ([[READ-16]]), aber hier kommt der Text von Menschen.

```fuga clean value="Anna"
(trim "  Anna \n")
```

```fuga clean value=""
(trim "   ")
```

```pycon
>>> run_program(read('(trim "\u00a0Anna\u3000Lena\u2003")'), 1) == ['Anna\u3000Lena']
True
```

Ein U+200B ist nach Unicode kein Leerraum, und das Modell kennt es nicht ([[TEXT-31]]):

```pycon
>>> run_program(read('(trim "\u200bAnna")'), 1)
Traceback (most recent call last):
NotModelled: unicode: Zeichen U+200B im Text in Zeile 1
```

Es sind 25 Codepunkte:

```pycon
>>> len(WHITE_SPACE), len(set(WHITE_SPACE))
(25, 25)
```

## Modell

```python
list_signature('trim', [STRING], STRING)


@form('trim')
def eval_trim(node, env, run):
    (s,) = library_values('trim', node, env, run)
    return trimmed(s, node)


def trimmed(s, node):
    return known(s, node).strip(WHITE_SPACE)
```
