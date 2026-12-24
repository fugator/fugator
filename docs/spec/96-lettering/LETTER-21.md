---
type: rule
id: LETTER-21
title: "Ein Keyword, das es nicht gibt"
status: decided
decisions:
  - "[[ADR-0161]]"
diagnostic: E-SCHRIFT-01
---
# LETTER-21 Ein Keyword, das es nicht gibt

> Zeigt der Text hinter `:align`, `:anchor` oder `:digits` ein anderes Keyword als die aus N17, N18 und N23, ist es `E-SCHRIFT-01`.

Satz N21 zu P7 ([[ADR-0161]]), wie hinter `:blend` ([[DRAW-95]]):

```fuga finding=E-SCHRIFT-01@1 size=4x2
(text "a" :align :links)
```

```fuga finding=E-SCHRIFT-01@1,E-SCHRIFT-01@2
(let [a (layout "a" :anchor :left)
      b (layout "a" :digits :tabular)]
  1)
```

Auch durch einen Namen und in einem Zweig ([[DRAW-95]]); was erst der Lauf zeigt, prüft er nicht ([[LETTER-22]]):

```fuga finding=E-SCHRIFT-01@2
(let [art (if (entered?) :right :rechts)]
  (layout "a" :align art))
```

Ein Wert, der kein Keyword ist, hat den falschen Typ:

```fuga finding=E-TYP-09@1
(layout "a" :align "left")
```

Diese gibt es:

```fuga clean value=1 size=4x2
(let [a (layout "a" :align :left :anchor :top :digits :fixed)
      b (text "a" :align :center :anchor :middle :digits :natural)
      c (layout "a" :align :right :anchor :bottom)]
  1)
```

## Modell

```python
CHOICE = {':align': (':center', ':left', ':right'), ':anchor': (':middle', ':top', ':bottom'), ':digits': (':fixed', ':natural')}      # the first holds where the option does not stand


@rule('LETTER-21')
def other_keyword(facts):
    for node in calls_of(facts, lambda head: head in ('layout', 'text')):
        for word, value in call_parts(node)[1].items() if call_parts(node) is not None else ():
            shown = values_shown(value, facts) if word in CHOICE else []
            other = [v.text for v in shown if v is not None and is_keyword(v) and v.text not in CHOICE[word]]
            if other:
                yield Finding('E-SCHRIFT-01', node.line, f'{word} kennt kein {other[0]}; es gibt {", ".join(CHOICE[word])}')
```
