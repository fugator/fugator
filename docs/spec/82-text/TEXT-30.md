---
type: rule
id: TEXT-30
title: "`drop-last-grapheme`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-30 `drop-last-grapheme`

> `(drop-last-grapheme s)` ist `s` ohne sein letztes erweitertes Graphem-Cluster und an einem leeren String der leere String.

Satz N20, Antwort A auf Karte 4 ([[ADR-0112]]): was die Löschtaste in Zeile 46 von `36-bedienung` tut.

```fuga clean value="Mülle"
(drop-last-grapheme "Müller")
```

```fuga clean value=""
(drop-last-grapheme "")
```

```pycon
>>> def ohne(s):
...     return run_program(read(f'(drop-last-grapheme "{s}")'), 1)[0]
>>> ohne('Zoe\u0308'), ohne('\U0001F469\U0001F3FD'), ohne('Ja\U0001F468\u200D\U0001F469\u200D\U0001F467')
('Zo', '', 'Ja')
```

```fuga finding=E-TYP-09@1
(drop-last-grapheme 12)
```

## Modell

```python
list_signature('drop-last-grapheme', [STRING], STRING)


@form('drop-last-grapheme')
def eval_drop_last_grapheme(node, env, run):
    (s,) = library_values('drop-last-grapheme', node, env, run)
    return ''.join(clusters(s, node)[:-1])
```
