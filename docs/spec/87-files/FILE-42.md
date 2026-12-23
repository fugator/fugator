---
type: rule
id: FILE-42
title: "`:type` und `:else` müssen dastehen"
status: decided
decisions:
  - "[[ADR-0133]]"
diagnostic: E-FORM-03
---
# FILE-42 `:type` und `:else` müssen dastehen

> Fehlt an einem `File` `:type` oder `:else`, meldet der Prüfer `E-FORM-03`.

Satz N42 zu W4 ([[ADR-0133]]), wie an einem `Stored` ([[STORE-09]]). Einen neutralen Wert gibt es für einen eigenen Record nicht.

```fuga finding=E-FORM-03@1
(File a :file "a.txt" :type String :watch true)
(file a)
```

```fuga finding=E-FORM-03@1
(File a :file "a.json" :else 1 :watch true)
(file a)
```

Fehlt beides, ist es ein Befund:

```fuga finding=E-FORM-03@1
(File a :file "a.txt" :watch true)
(ok? a)
```

```fuga clean value=1
(File a :file "a.json" :type Int :else 1 :watch true)
(file a)
```

## Modell

```python
@rule('FILE-42')
def file_complete(facts):
    for tree in declared(facts, 'File'):
        missing_ = [word for word in (':type', ':else') if option(read_parts(tree, 1)[1], word) is None]
        if missing_:
            yield Finding('E-FORM-03', tree.line, f'dem File {given_name(tree)} fehlt ' + ' und '.join(missing_))
```
