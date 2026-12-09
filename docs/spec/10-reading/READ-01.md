---
type: rule
id: READ-01
title: "Klammern"
status: interpretation
source: "v0.2 Syntax, Tabelle Lexik; der zweite Satz steht dort nicht"
decisions:
  - "[[ADR-0010]]"
diagnostic: E-READ-01
implementation: "die Meldung entsteht in `check_text` (Kapitel 90)"
---
# READ-01 Klammern

> Ein Aufruf steht in `( … )`, ein Vektor in `[ … ]`, eine Map in `{ … }`. Jede Klammer wird von ihrer eigenen Art geschlossen.

Die Meldung `E-READ-01` ist neu; im Fehlerkorpus steht sie noch nicht.

```pycon
>>> [text_of(tree) for tree in read('(a [b  1])  {:k "v w"}')]
['(a [b 1])', '{:k "v w"}']
>>> tree = read('(a [b 1])')[0]
>>> tree.path, tree.items[1].path, tree.items[1].items[1].path
((0,), (0, 1), (0, 1, 1))
>>> [(text_of(t), t.line) for t in read('a\n(b\n c)\n"x\ny" d')]
[('a', 1), ('(b c)', 2), ('"x\ny"', 4), ('d', 5)]
>>> [text_of(t) for t in read(r'"" "a" "ab" "\"" "\\" x')]
['""', '"a"', '"ab"', '"\\""', '"\\\\"', 'x']
```

```fuga finding=E-READ-01@1
(let [a 1) a]
```

```fuga finding=E-READ-01@2
(+ 1 2)
(+ 1 2
```

```fuga finding=E-READ-01@1
(+ 1 2))
```

```fuga finding=E-READ-01@2
(+ 1 2)
"ohne Ende
```

```fuga clean open=values
(+ 1 2) [1 2] {:a 1} (f "ein \" im String")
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
    return tuple(placed(tree, (k,)) for k, tree in enumerate(top))


def atom_end(text, i):
    while i < len(text) and not text[i].isspace() and text[i] not in '()[]{}";':
        i += 1
    return i


def string_end(text, i, line):
    j = i + 1
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == '\\' else 1
    if j >= len(text):
        raise ReadError(line, 'String wird nicht geschlossen')
    return j + 1
```
