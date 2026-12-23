---
type: rule
id: FILE-74
title: "Ein Pfad im Projekt"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-DATEI-02
---
# FILE-74 Ein Pfad im Projekt

> Ein solcher Pfad zählt ab dem Ordner des Projekts; ein absoluter und einer mit `..` ist `E-DATEI-02`.

Satz N74 zu P18 ([[ADR-0133]]). So läuft ein Programm auf jedem Rechner. Für `Stored` gilt [[STORE-10]].

```fuga finding=E-DATEI-02@1
(Images b :folder "C:/fotos" :watch true)
(count b)
```

```fuga finding=E-DATEI-02@1
(Images b :folder "../fotos" :watch true)
(count b)
```

```pycon
>>> [path for path in ('/fotos', '\\\\server\\fotos', 'c:\\fotos', 'C:fotos', 'a/../../b', 'a\\..\\b', '..') if not leaves_the_project(path)]
[]
>>> [path for path in ('fotos/', 'a/b/c.jpg', 'a..b.jpg', '.fotos', './a.jpg', 'ab:c', '') if leaves_the_project(path)]
[]
```

```fuga clean value=0
(Images b :folder "./fotos/2026..2027/" :watch true)
(count b)
```

## Modell

```python
def leaves_the_project(path):
    """Is the path absolute, or does it go up with ..? Both signs that part a path count on every system."""
    parts = path.replace('\\', '/').split('/')
    return '..' in parts or parts[0] == '' and len(parts) > 1 or path[1:2] == ':' and path[0].isalpha()


@rule('FILE-74')
def path_outside(facts):
    for tree in declared(facts, *FILES):
        if path_of(tree) is not None and leaves_the_project(path_of(tree)):
            yield Finding('E-DATEI-02', tree.line, f'{path_of(tree)} liegt nicht im Ordner des Projekts')
```
