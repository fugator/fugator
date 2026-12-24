---
type: rule
id: LIB-04
title: "Von links"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-04 Von links

> Mit mehr als zwei Argumenten rechnen `+`, `-`, `*`, `/`, `and` und `or` von links: `(op a b c …)` ist `(op (op a b) c …)`.

Satz N4 zu W3 ([[ADR-0088]]). Jeder Schritt rechnet wie der Operator mit zwei Argumenten und rundet für sich ([[NUM-11]]): Von links ist 1.0 + 100000000.0 schon 100000000.0 in binary32.

```fuga clean value=7
(- 10 1 2)
```

```fuga clean value=10
(/ 100 2 5)
```

```fuga clean value=0.0
(+ 1.0 100000000.0 -100000000.0)
```

Beide Schritte verlassen hier den Bereich und laufen um ([[NUM-03]]); jeder warnt ([[NUM-04]]), was das Modell nicht zeigt:

```fuga clean value=2147483647
(+ 2147483647 1 -1)
```

## Modell

```python
def from_left(head):
    """(op a b c …) is (op (op a b) c …)."""
    def apply(*args):
        value = args[0]
        for x in args[1:]:
            value = PAIRED[head](value, x)
        return value
    return apply


def typed_from_left(head, node, args, t):
    """The type of (op (op a b) c …), each pair as the call it is, whose arguments a finding names."""
    value, left = args[0], node.items[1]
    for x, item in zip(args[1:], node.items[2:]):
        left = Seq('(', (node.items[0], left, item), node.line, node.path)
        value = PAIR_TYPES[head](head, value, x, left, t)
    return value


def up_to(step):
    """The call as it is written up to this step: (+ (+ a b) c) is the last step of (+ a b c)."""
    left = step.items[1]
    return Seq(step.open, up_to(left).items + step.items[2:], step.line, step.path) if left.path == step.path else step


PAIRED = {head: lambda a, b, head=head: paired(head, a, b) for head in BASE}
PAIRED.update({'and': lambda a, b: LOGIC['and'](a, b), 'or': lambda a, b: LOGIC['or'](a, b)})
PAIR_TYPES = {head: pair_type for head in BASE}
for head in ('+', '*', '/'):
    OPERATORS[head] = lifted(head, MANY[head], from_left(head))
    OPERATOR_TYPES[head] = typed_from_left
library_calls('and', 'or')


@typer('and', 'or')
def type_logic(node, t):
    head = node.items[0].text
    return library_placed(head, node, t, *MANY[head], [BOOL] * len(node.items))


@form('and')
@form('or')
def eval_logic(node, env, run):
    head = node.items[0].text
    return from_left(head)(*[v for v in library_values(node, env, run)])


LOGIC = {}
```
