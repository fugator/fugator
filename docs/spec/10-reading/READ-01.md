---
type: rule
id: READ-01
title: "Klammern"
status: proposed
decisions:
  - "[[ADR-0030]]"
---
# READ-01 Klammern

> Ein Aufruf steht in `( … )`, ein Vektor in `[ … ]`, eine Map in `{ … }`.

Wie eine Klammer geschlossen wird, sagt [[READ-04]], was ein String ist, [[READ-05]]. Welcher Leerraum Blätter trennt, sagen [[READ-16]] und [[READ-17]]; was ein U+000D ist, dem kein U+000A folgt, fragt [[NR-63]], und dort hält das Lesen an.

```pycon
>>> [text_of(tree) for tree in read('(a [b  1])  {:k "v w"}')]
['(a [b 1])', '{:k "v w"}']
>>> tree = read('(a [b 1])')[0]
>>> tree.path, tree.items[1].path, tree.items[1].items[1].path
((0,), (0, 1), (0, 1, 1))
>>> [(text_of(t), t.line) for t in read('a\n(b\n c)\n"x\ny" d')]
[('a', 1), ('(b c)', 2), ('"x\ny"', 4), ('d', 5)]
```

`is_call` sagt, ob am Kopf einer runden Klammer ein Blatt steht. Nur dann sucht der Prüfer dort eine Form, einen Operator oder einen gebundenen Namen ([[ADR-0010]], Satz 2):

```pycon
>>> [is_call(t) for t in read('(f 1) [f 1] () ((f) 1) f')]
[True, False, False, False, False]
```

Was in einem Vektor oder einer Map steht, liest der Prüfer noch nicht ([[ADR-0010]], Kasten `values` in [[20-expressions]]):

```fuga clean open=values
(+ 1 2) [1 2] {:a 1}
```

## Modell

```python
def read(text):
    """Text to a tuple of trees."""
    stack, top, line, i = [], [], 1, 0
    while i < len(text):
        c = text[i]
        if c == '\n':
            line += 1
            i += 1
        elif c.isspace():
            ask_lone_cr(text, i, i + 1, line)              # NR-63
            if c not in ' \t\r':                         # READ-16, READ-17
                raise ReadError(line, f'Zeichen U+{ord(c):04X} ist Leerraum, der keine Blätter trennt')
            i += 1
        elif c == ';':
            j = comment_end(text, i)
            ask_lone_cr(text, i, j, line)                  # NR-63
            i = j
        elif c in CLOSING:
            stack.append((c, [], line))
            i += 1
        elif c in CLOSING.values():
            if not stack:
                raise ReadError(line, f'{c} schließt nichts')
            opened, items, at = stack.pop()
            if CLOSING[opened] != c:
                raise ReadError(line, f'{opened} aus Zeile {at} endet mit {c}')
            (stack[-1][1] if stack else top).append(Seq(opened, tuple(items), at))
            i += 1
        else:
            j = string_end(text, i, line) if c == '"' else atom_end(text, i)
            ask_lone_cr(text, i, j, line)                  # NR-63
            (stack[-1][1] if stack else top).append(Atom(text[i:j], line))
            line += text.count('\n', i, j)
            i = j
    if stack:
        raise ReadError(stack[-1][2], f'{stack[-1][0]} wird nicht geschlossen')
    trees = tuple(placed(tree, (k,)) for k, tree in enumerate(top))
    know_digits(text, trees)                             # box unicode (READ-13), once the whole text is read
    return trees


def ask_lone_cr(text, i, j, line):
    """NR-63: what a U+000D is that no U+000A follows; asked where reading meets one between i and j."""
    for k in range(i, j):
        if text[k] == '\r' and text[k + 1:k + 2] != '\n':
            at = line + text.count('\n', i, k)
            open_question('NR-63', f'U+000D ohne U+000A in Zeile {at}')


def atom_end(text, i):
    while i < len(text) and not text[i].isspace() and text[i] not in '()[]{}";':
        i += 1
    return i


def is_call(node):
    return isinstance(node, Seq) and node.open == '(' and len(node.items) > 0 and isinstance(node.items[0], Atom)
```
