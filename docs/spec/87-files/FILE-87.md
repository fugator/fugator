---
type: rule
id: FILE-87
title: "Zwei schreiben in eine Datei"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-GERAET-04
---
# FILE-87 Zwei schreiben in eine Datei

> Nennen zwei Deklarationen, die schreiben, dieselbe Datei, meldet der Prüfer `E-GERAET-04` an beiden.

Satz N87 zu P16 ([[ADR-0133]]). 

```fuga finding=E-GERAET-04@2,E-GERAET-04@3
(defrecord R (n Int))
(CsvLog a :file "besucher.csv" :type R)
(CsvLog b :file "./besucher.csv" :type R)
(ok? a)
```

Auch `\` trennt in einem Pfad ([[FILE-74]]):

```fuga finding=E-GERAET-04@2,E-GERAET-04@3
(defrecord R (n Int))
(CsvLog a :file "a/besucher.csv" :type R)
(CsvLog b :file "a\\besucher.csv" :type R)
(ok? a)
```

```fuga clean value=true
(defrecord R (n Int))
(CsvLog a :file "a/besucher.csv" :type R)
(CsvLog b :file "besucher.csv" :type R)
(ok? a)
```

Lesen darf sie jeder, auch das Programm, das sie schreibt:

```fuga clean value=true
(defrecord R (n Int))
(CsvLog a :file "besucher.csv" :type R)
(File b :file "besucher.csv" :type (List R) :else (list R) :watch true)
(ok? a)
```

Zwei `Folder` schreiben in einen Ordner, nicht in eine Datei; wie eine Datei heißt, entsteht erst zur Laufzeit ([[FILE-90]]):

```fuga clean value=true
(Folder a :folder "fotos/")
(Folder b :folder "fotos/")
(ok? a)
```

## Modell

```python
@rule('FILE-87')
def two_write_one_file(facts):
    logs = [tree for tree in declared(facts, 'CsvLog') if path_of(tree) is not None]
    for tree in logs:
        others = [given_name(o) for o in logs if o is not tree and plain_path(path_of(o)) == plain_path(path_of(tree))]
        if others:
            yield Finding('E-GERAET-04', tree.line, f'{given_name(tree)} und {others[0]} schreiben beide {path_of(tree)}')
```
