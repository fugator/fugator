---
type: rule
id: STATE-31
title: "Die Tiefe von `history`"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0113]]"
---
# STATE-31 Die Tiefe von `history`

> Die Zahl hinter `:depth` ist eine ganze Zahl im Text, mindestens 1; anderes meldet der Prüfer mit `E-FORM-03`.

Satz N31 zu W7 ([[ADR-0113]]), wie `n` an `every` ([[EVERY-21]]). Das ist enger als `kern.md` 3 Nr. 9: Ein Operator mit einem Parameter für die Tiefe geht damit nicht; man schreibt ihn mit fester Tiefe und wählt den Platz. Ein Loch dort ist kein Fehler, sondern macht den ganzen Aufruf unfertig ([[HOLE-05]]).

```fuga clean value=[7]
(history 7 :depth 1)
```

```fuga finding=E-FORM-03@1
(history 1 :depth 0)
```

```fuga finding=E-FORM-03@1
(history 1 :depth -2)
```

```fuga finding=E-FORM-03@2
(let [t (+ (prev t 0) 1)]
  (history t :depth t))
```

```fuga finding=E-FORM-03@2
(defop echo [(x Float) (n Int)] -> (List Float)
  (history x :depth n))
(echo 1.0 30)
```

Eine Zahl mit Punkt ist keine ganze Zahl; dazu passt ihr Typ nicht:

```fuga finding=E-FORM-03@1,E-TYP-09@1
(history 1 :depth 2.0)
```

## Modell

```python
IN_TEXT['history'] = {':depth': 'Int'}


@rule('STATE-31')
def depth_in_text(facts):
    for node, what in facts.notes.get('state-calls', []):
        for word, n in zip(node.items, node.items[1:]):
            if node.items[0].text == 'history' and is_keyword(word) and word.text == ':depth' and not (counted(n) or is_blank(n)):
                yield Finding('E-FORM-03', node.line, f'die Tiefe von history ist eine ganze Zahl im Text, mindestens 1, nicht {text_of(n)}')
```
