---
type: rule
id: READ-09
title: "Name und Feldpfad"
status: decided
decisions:
  - "[[ADR-0030]]"
---
# READ-09 Name und Feldpfad

> Jedes andere Blatt ist ein Name, wenn es keinen Punkt enthält, und sonst ein Feldpfad.

"Jedes andere Blatt" heißt: keines, das [[READ-03]], [[READ-05]], [[READ-06]], [[READ-07]], [[READ-08]], [[READ-13]] oder [[READ-22]] einordnen. Danach ist auch `.5` ein Feldpfad. Ein Punkt ist nur `.` ([[READ-18]]); `p٫x` ist ein Name.

```pycon
>>> [is_name(Atom(t, 1)) for t in ('x1', '-', '-x', 'entered?', '|>', 'p.px', '.5')]
[True, True, True, True, True, False, False]
>>> [is_name(Atom(t, 1)) for t in ('2/60', '-3', ':tick', ':a', ':', 'true', '"a"')]
[False, False, False, False, False, False, False]
>>> [is_field_path(Atom(t, 1)) for t in ('p.px', 'r.value.id', '.5', '-.5', 'a.')]
[True, True, True, True, True]
>>> [is_field_path(Atom(t, 1)) for t in ('p', '0.5', ':a.b', '"a.b"', '_', '1.2.3')]
[False, False, False, False, False, False]
>>> is_name(read('(a)')[0]), is_field_path(read('(a.b)')[0])
(False, False)
```

Ein `let` bindet nur Namen ([[LET-01]]), einen Feldpfad nicht:

```fuga finding=E-FORM-03@1
(let [p.px 1]
  p.px)
```

Worauf ein Feldpfad verweist, sagt [[LET-07]]; wie der Prüfer ihn liest, zeigen [[LET-03]] und die Kästen `library` und `values` in [[20-expressions]].

## Modell

```python
def is_other_leaf(node):
    """A leaf that READ-03, READ-05 to READ-08, READ-13 and READ-22 leave over."""
    return isinstance(node, Atom) and not (is_keyword(node) or is_string(node) or is_bool(node) or is_blank(node)
                                           or begins_with_digit(node) or begins_with_other_digit(node)
                                           or begins_with_other_minus(node))


def is_name(node):
    return is_other_leaf(node) and '.' not in node.text


def is_field_path(node):
    return is_other_leaf(node) and '.' in node.text
```
