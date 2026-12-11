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

Wie eine Klammer geschlossen wird, sagt [[READ-04]], was ein String ist, [[READ-05]]. Welcher Leerraum außer Leerzeichen, Tab und Zeilenumbruch Blätter trennt, fragt [[NR-53]]; an jedem anderen hält das Lesen außerhalb von Strings und Kommentaren an. Die Beispiele stehen bei der Frage.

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
            if c not in ' \t\r':                         # NR-53: other whitespace, where reading meets it
                open_question('NR-53', f'Zeichen U+{ord(c):04X} in Zeile {line}')
            i += 1
        elif c == ';':
            i = comment_end(text, i)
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
            (stack[-1][1] if stack else top).append(Atom(text[i:j], line))
            line += text.count('\n', i, j)
            i = j
    if stack:
        raise ReadError(stack[-1][2], f'{stack[-1][0]} wird nicht geschlossen')
    trees = tuple(placed(tree, (k,)) for k, tree in enumerate(top))
    know_digits(text, trees)                             # box unicode (READ-13), once the whole text is read
    ask_point(trees)                                     # NR-53 (READ-06, READ-09), once the whole text is read
    return trees


def atom_end(text, i):
    while i < len(text) and not text[i].isspace() and text[i] not in '()[]{}";':
        i += 1
    return i


def is_call(node):
    return isinstance(node, Seq) and node.open == '(' and len(node.items) > 0 and isinstance(node.items[0], Atom)
```
