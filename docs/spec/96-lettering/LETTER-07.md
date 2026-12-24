---
type: rule
id: LETTER-07
title: "Die Endung einer Schriftdatei"
status: decided
decisions:
  - "[[ADR-0161]]"
diagnostic: E-DATEI-01
---
# LETTER-07 Die Endung einer Schriftdatei

> Eine Schriftdatei endet auf `.ttf` oder `.otf`; eine andere Endung ist `E-DATEI-01`.

Satz N7 zu P1 ([[ADR-0161]]). Groß- und Kleinbuchstaben zählen ([[FILE-75]]):

```fuga finding=E-DATEI-01@1
(Font f :file "inter.zip")
(ok? f)
```

```fuga finding=E-DATEI-01@3
(Font a :file "a.ttf")
(Font b :file "b.otf")
(Font c :file "C.TTF")
(ok? a)
```

Diese beiden sind recht:

```fuga clean value=false
(Font a :file "a.ttf")
(Font b :file "schriften/b.otf")
(ok? a)
```

## Modell

```python
def fonts(facts):
    """The declarations of a font, in the order of the text."""
    return [tree for tree in facts.notes.get('devices', []) if tree.items[0].text == 'Font']


@rule('LETTER-07')
def font_file(facts):
    for tree in fonts(facts):
        if path_of(tree) is not None and not path_of(tree).endswith(('.ttf', '.otf')):
            yield Finding('E-DATEI-01', tree.line, f'eine Schrift steht in einer Datei .ttf oder .otf, nicht in {path_of(tree)}')
```
