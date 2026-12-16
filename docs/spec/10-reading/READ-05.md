---
type: rule
id: READ-05
title: "String"
status: proposed
decisions:
  - "[[ADR-0030]]"
diagnostic: E-READ-01
implementation: "die Meldung entsteht in `check_text` (Kapitel 90)"
---
# READ-05 String

> Ein Blatt in Anführungszeichen ist ein String.

Der String reicht vom einen Anführungszeichen bis zum nächsten. Was dazwischen steht, gehört zu ihm, auch Leerraum, eine Klammer und ein `;`:

```pycon
>>> [is_string(Atom(t, 1)) for t in ('"a"', '""', 'a', ':a')]
[True, True, False, False]
>>> [text_of(t) for t in read('"" "a" "ab" "v w" "(" "a;b" x')]
['""', '"a"', '"ab"', '"v w"', '"("', '"a;b"', 'x']
```

Fehlt das zweite Anführungszeichen, ist das der Fehler `E-READ-01`:

```fuga finding=E-READ-01@2
(+ 1 2)
"ohne Ende
```

Der Prüfer liest einen String als ein Blatt und liest danach weiter. Sein Wert ist ein Wert vom Typ `String` ([[ADR-0063]], Z5); zwei gleiche Strings sind gleich:

```fuga clean value=true
(= "ein String" "ein String")
```

Was ein Backslash in einem String heißt, sagt [[READ-10]].

## Modell

```python
def is_string(node):
    return isinstance(node, Atom) and node.text.startswith('"')


def string_end(text, i, line):
    j = i + 1
    while j < len(text) and text[j] != '"':
        if text[j] == '\\':
            j = escape_end(text, j, line + text.count('\n', i, j))     # READ-10; the line of the backslash
        else:
            no_lone_cr(text, j, line + text.count('\n', i, j))         # READ-19
            j += 1
    if j >= len(text):
        raise ReadError(line, 'String wird nicht geschlossen')
    return j + 1
```
