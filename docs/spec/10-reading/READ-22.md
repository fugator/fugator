---
type: rule
id: READ-22
title: "Ein anderes Minuszeichen vor einer Ziffer"
status: decided
decisions:
  - "[[ADR-0098]]"
implementation: "`begins_with_other_minus` hier, gefragt von `is_other_leaf` ([[READ-09]]); `after_minus` hier, gefragt von `know_digits` ([[READ-13]])"
---
# READ-22 Ein anderes Minuszeichen vor einer Ziffer

> Ein Blatt, das mit U+2212 (`−`), U+FE63 (`﹣`) oder U+FF0D (`－`) und einem Zeichen beginnt, das Unicode als Ziffer führt, ist auch kein Name.

Der Satz aus [[ADR-0098]]. Die drei Zeichen sind die Minuszeichen, die [[READ-14]] nennt; keines von ihnen ist ein Minus, ein solches Blatt ist also keine Zahl ([[READ-06]]). Wie [[READ-13]] hält der Satz Blätter von den Namen fern, die wie eine Zahl aussehen: Wer eine Zahl aus einem gesetzten Text kopiert, schreibt leicht `−3`. Was Unicode als Ziffer führt, sagen [[READ-13]] und [[READ-15]]; dazu gehören `0` bis `9`. Mit einem Punkt ist ein solches Blatt auch kein Feldpfad ([[READ-09]]). Steht nach dem Zeichen keine Ziffer, oder steht es allein, bleibt das Blatt ein Name; ein Gedankenstrich wie U+2013 (`–`) ist keines der drei Zeichen.

```pycon
>>> [is_name(Atom(t, 1)) for t in ('−3', '﹣3', '－3', '−١', '−²', '−3x')]
[False, False, False, False, False, False]
>>> [is_name(Atom(t, 1)) for t in ('−x', '−', 'x−3', '–3', '−½')]
[True, True, True, True, True]
>>> [is_field_path(Atom(t, 1)) for t in ('−3.5', '−x.y')]
[False, True]
```

Ein `let` bindet nur Namen ([[LET-01]]):

```fuga finding=E-FORM-03@1
(let [−3 1] −3)
```

```fuga finding=E-FORM-03@1
(let [－١ 1] 2)
```

```fuga clean value=1
(let [−x 1] −x)
```

In einem Ausdruck meldet der Prüfer ein solches Blatt mit `E-BLATT-01` ([[READ-23]]).

Ob nach dem Zeichen eine Ziffer steht, weiß das Modell aus den Tabellen seines Python ([[READ-15]]). Kann dieses Python das Zeichen danach nicht drucken, hält das Modell beim Kasten `unicode` an, wie nach `-` ([[READ-13]]):

```pycon
>>> read('(f −\ue000)')
Traceback (most recent call last):
    ...
NotModelled: unicode: Zeichen U+E000 am Anfang eines Blattes in Zeile 1
>>> read('(f ﹣\ue000)')
Traceback (most recent call last):
    ...
NotModelled: unicode: Zeichen U+E000 am Anfang eines Blattes in Zeile 1
>>> [text_of(t) for t in read('(f −x\ue000)')]
['(f −x\ue000)']
```

## Modell

```python
OTHER_MINUS = ('\u2212', '\ufe63', '\uff0d')            # the minus signs READ-14 names; none of them is a minus


def begins_with_other_minus(node):
    """A leaf that begins with another minus sign and a character Unicode calls a digit."""
    return isinstance(node, Atom) and node.text[:1] in OTHER_MINUS and node.text[1:2].isdigit()


def after_minus(text):
    """The text after a minus or another minus sign at its start: where the model asks the tables of its Python."""
    return text[1:] if text[:1] in ('-',) + OTHER_MINUS else text
```
