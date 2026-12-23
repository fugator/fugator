---
type: rule
id: BYPASS-02
title: "Der erste Eingang"
status: decided
decisions:
  - "[[ADR-0132]]"
---
# BYPASS-02 Der erste Eingang

> Der erste Eingang eines Aufrufs ist sein erstes positionelles Argument, der eines `for-each` die Sammlung seines ersten Binders, der eines `bypass` der erste Eingang dessen, was darin steht.

Satz S2 ([[ADR-0132]]). Bei einem Aufruf ist es das Argument, in das auch `|>` einsetzt ([[DEFOP-31]]):

```fuga clean value=10.0
(defop mische [(a Float) (b Float) :k (k Float :default 0.5)] -> Float
  (+ (* a (- 1.0 k)) (* b k)))
(bypass true (mische 10.0 20.0 :k 0.1))
```

Beim `for-each` ist es die ganze Sammlung und nicht ein Element:

```fuga clean value=[1|2]
(bypass true (for-each [x [1 2]] (* x 2)))
```

Laufen mehrere Binder nebeneinander, zählt der erste:

```fuga clean value=[1|2]
(bypass true (for-each [x [1 2] y [10 20]] (+ x y)))
```

Steht in einem `bypass` ein anderes, sind beide am selben Eingang; ist eines wahr, kommt er durch:

```fuga clean value=3.0
(bypass true (bypass false (* 3.0 2.0)))
```

```fuga clean value=3.0
(bypass false (bypass true (* 3.0 2.0)))
```

```fuga clean value=6.0
(bypass false (bypass false (* 3.0 2.0)))
```

Eine Kette ist der Aufruf ihres letzten Glieds, und ihr erster Eingang ist, was die Glieder davor geben. Überbrückt ist hier nur `(* 10.0)`, und der Wert ist 3.0:

```fuga clean value=3.0
(bypass true (|> 1.0 (+ 2.0) (* 10.0)))
```

Der Satz zählt Stellen und fragt nicht, was man für das Signal hält. In `(* 0.5 kick)` ist es die 0.5:

```fuga clean value=0.5
(let [kick 3.0] (bypass true (* 0.5 kick)))
```

## Modell

`first_input` gibt den Knoten selbst; wo er im Programm steht, sagt sein Ort. Was eine Form der Kernsprache oder der Kopf einer Umschreibung ist, sagt `forms_at` in [[DEFOP-31]], denn die Kette und das `bypass` fragen dasselbe. Die Köpfe in `NAMING` nehmen vorne einen Namen und keinen Eingang ([[BYPASS-03]]).

```python
NAMING = ('port', 'control', 'stored', 'Save', 'fired?', 'output')      # what stands first in them is a name, not an input


def first_input(node, is_form):
    """The first input of what stands in a bypass; None where it has none."""
    if not is_call(node) or len(node.items) < 2:
        return None
    if is_form(node):
        of = FIRST_OF.get(node.items[0].text)
        return of and of(node, is_form)
    return None if is_keyword(node.items[1]) else node.items[1]


def of_for_each(node, is_form):
    parts = each_parts(node)
    return parts and parts[0][0][1]


def of_inner(node, is_form):
    return first_input(node.items[2], is_form) if len(node.items) == 3 else None


def of_chain(node, is_form):
    whole = piped(node, is_form)
    return whole and first_input(whole, is_form)


FIRST_OF = {'for-each': of_for_each, 'bypass': of_inner, '|>': of_chain}


@scanner('bypass')
def scan_bypass(node, scope, owner, facts):
    first = first_input(node, forms_at(scope, owner, KERN_FORMS + NAMING))
    if first is None:
        facts.malformed.append((node.line, 'bypass ist nicht als (bypass bedingung aufruf) mit einem ersten Eingang geschrieben'))
        return
    facts.note('bypasses', (node, first.path))
    for item in node.items[1:]:
        scan(item, scope, owner, facts)
```
