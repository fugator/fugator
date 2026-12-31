---
type: rule
id: MODEL-12
title: "Die Records bauen"
status: decided
decisions:
  - "[[ADR-0200]]"
diagnostic: E-TYP-04
implementation: "`build_library_record` in [[POSE-25]] meldet den Befund"
---
# MODEL-12 Die Records bauen

> Ein Aufruf mit dem Namen `Model`, `Joint`, `Motion`, `Part` oder `Corner` und Feldern baut diesen Record nach Feldnamen wie einen eigenen.

Satz N12 ([[ADR-0200]]). Wie `Quat`, `Pose` und `Hit` ([[POSE-25]]), etwa um eine Figur ohne Datei zu schreiben:

```fuga clean value=1
(let [m (Model :images (list (Texture Color)) :joints [(Joint :name "arm" :parent -1 :rest (pose))] :motions (list Motion) :parts (list Part))] (count m.joints))
```

```fuga finding=E-TYP-04@1
(let [m (Model :joints (list Joint))] 1)
```

```fuga finding=E-TYP-04@1
(let [j (Joint "arm" -1 (pose))] 1)
```

Steht dahinter zuerst ein Name, ist `Model` die Quelle, und die steht nur auf oberster Ebene ([[SRC-01]]):

```fuga clean open=library
(let [m (Model puppe :file "puppe.fbx")] 1)
```

Ein eigener Record verdeckt auch hier den der Bibliothek ([[MOD-30]]):

```fuga clean value=0.5
(defrecord Part (breite Float))
(let [t (Part :breite 0.5)] t.breite)
```

## Modell

```python
def is_source(node):
    """(Model name angaben…) is the source, (Model :feld wert …) the record."""
    return text_of(node.items[0]) == 'Model' and len(node.items) > 1 and is_name(node.items[1])


def scan_model(node, scope, owner, facts):
    (scan_source if is_source(node) else scan_arguments)(node, scope, owner, facts)


for name in ('Model', 'Joint', 'Motion', 'Part', 'Corner'):
    library_calls(name)
    TYPERS[name] = lambda node, t, name=name: ANY if is_source(node) else build_library_record(name, node, t)
    FORMS[name] = eval_library_record
SCANNERS['Model'] = scan_model
BOTH.append(is_source)
```
