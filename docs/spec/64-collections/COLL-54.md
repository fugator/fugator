---
type: rule
id: COLL-54
title: "Hinweis bei zwei bekannten, verschiedenen Längen"
status: decided
diagnostic: W-HINWEIS-05
decisions:
  - "[[ADR-0052]]"
---
# COLL-54 Hinweis bei zwei bekannten, verschiedenen Längen

> `check` gibt einen Hinweis, wenn zwei Längen beim Übersetzen bekannt und verschieden sind (`W-HINWEIS-05`).

Der erste Teil des dritten Satzes von Z7 ([[ADR-0052]]), aus W4 Regel 6. Z7 sagt beide Hinweise in einem Satz; die Regeln trennen ihn, weil jeder Hinweis für sich gegeben wird. Den zweiten Teil sagt [[EACH-11]]. Ohne `:wrap` läuft der `for-each` bis zur kürzesten Sammlung ([[EACH-10]]):

```fuga finding=W-HINWEIS-05@1 value=[11|22]
(for-each [x [1 2] y [10 20 30]] (+ x y))
```

```fuga clean value=[11|22]
(for-each [x [1 2] y [10 20]] (+ x y))
```

Mit `:wrap true` bestimmt die erste Sammlung die Länge, und es gibt keinen Hinweis ([[EACH-10]]):

```fuga clean value=[11|22|13]
(for-each [x [1 2 3] y [10 20] :wrap true] (+ x y))
```

Auch `(range 3)` schreibt seine Länge hin, und eine leere Liste mit ihrem Typ ([[COLL-05]]) hat die Länge 0:

```fuga finding=W-HINWEIS-05@1 value=[5|7]
(for-each [x [5 6] i (range 3)] (+ x i))
```

```fuga finding=W-HINWEIS-05@1 value=[]
(for-each [x (list Int) y (list 5)] (+ x y))
```

Bekannt ist eine Länge, die der Text hinschreibt ([[COLL-66]]), und die eines `for-each` darüber ([[COLL-67]]), jede andere nicht ([[COLL-68]]). Sind von drei Längen zwei bekannt und verschieden, kommt der Hinweis:

```fuga finding=W-HINWEIS-05@1 value=[111|222]
(for-each [x [1 2] y (append [10] [20]) z [100 200 300]] (+ x y z))
```

## Modell

Neben einem Pool steht keine zweite Sammlung ([[COLL-20]], [[COLL-21]]); dort gibt es keinen Hinweis.

```python
@rule('COLL-54')
def lengths_differ(facts):
    for node in facts.notes.get('for-eachs', []):
        pairs, options, body = each_parts(node)
        if len(pairs) < 2 or ':wrap' in options or POOLS & set(kinds_in(node, facts)):
            continue
        lengths = {fixed_length(c, facts) for name, c in pairs} - {None}
        may_be = [{fixed_length(c, facts, lone=k) for k in (0, 1)} - {None} for name, c in pairs]      # beside a hole (FIND-17)
        if not set.intersection(*[one for one in may_be if one] or [{None}]):
            yield Finding('W-HINWEIS-05', node.line, f'die Sammlungen haben die Längen {sorted(lengths)}; ohne :wrap läuft der for-each bis zur kürzesten')
```
