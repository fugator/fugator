---
type: rule
id: READ-02
title: "Kommentar"
status: interpretation
source: "v0.2 Syntax, Tabelle Lexik (dort nur das Zeichen und ein Beispiel)"
---
# READ-02 Kommentar

> Ein Kommentar beginnt mit `;` und reicht bis zum Ende der Zeile.

```fuga clean value=3
; eine Klammer im Kommentar zählt nicht: (
(+ 1 2) ; auch hier nicht: )
```

```fuga clean value=3
;a
(+ 1 2)
```

```fuga clean value=3
;ab
(+ 1 2)
```

## Modell

```python
def comment_end(text, i):
    while i < len(text) and text[i] != '\n':
        i += 1
    return i
```
