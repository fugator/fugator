---
type: rule
id: LETTER-22
title: "Ein Keyword, das erst der Lauf zeigt"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-22 Ein Keyword, das erst der Lauf zeigt

> Ist das Keyword dort erst im Lauf ein anderes, scheitert der Aufruf in diesem Tick.

Satz N22 zu P7 ([[ADR-0161]]), wie an `:blend` ([[DRAW-96]]). Was mit einem Aufruf geschieht, der scheitert, rechnet das Modell nicht (Kasten `failure`):

```fuga clean open=failure size=4x2
(let [art (fn [k] k)]
  (text "a" :align (art :links)))
```

```fuga clean value=Satz[1.0|a@0.0/-0.5]
(let [art (fn [k] k)]
  (layout "a" :size 1.0 :align (art :left)))
```

## Modell

```python
def chosen(options, word, node):
    """The keyword behind this option, or the one that holds without it. Another, which the checker did not see, fails the
    call in this tick (box failure)."""
    given = options[word].text if word in options else CHOICE[word][0]
    if given not in CHOICE[word]:
        not_modelled('failure', f'{node.items[0].text} in Zeile {node.line} mit {word} {given}')
    return given
```
