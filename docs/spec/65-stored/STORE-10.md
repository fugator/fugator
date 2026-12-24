---
type: rule
id: STORE-10
title: ":file"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-FORM-03"
---
# STORE-10 :file

> `:file` nennt mit einem String-Literal die Datei im Datenordner des Projekts; ohne `:file` wählt der Host sie.

Aus P2 ([[ADR-0074]], Satz N10). Dateien kennt das Modell nicht ([[65-stored]]); was hinter `:file` steht, ändert keinen Wert:

```fuga clean value=0,0
(Stored n :file "zahl.fuga" :type Int :else 0)
(stored n)
```

```fuga finding=E-FORM-03@1
(Stored n :file 3 :type Int :else 0)
(stored n)
```

## Modell

```python
def no_file(node):
    file = option(read_parts(node, 1)[1], ':file')
    return None if file is None or is_string(file) or with_hole(file) else f'hinter :file steht {text_of(file)}, kein String-Literal'


STORED_FAULTS.append(no_file)


@rule('STORE-10')
def stored_file(facts):
    for node in facts.notes.get('stored-written', []):
        if no_file(node):
            yield Finding('E-FORM-03', node.line, no_file(node))
```
