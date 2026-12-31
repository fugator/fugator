---
type: rule
id: MODEL-09
title: "`Joint`"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-09 `Joint`

> Die Bibliothek hat den Record `Joint` mit den Feldern `name` vom Typ `String`, `parent` vom Typ `Int` und `rest` vom Typ `Pose`.

Satz N9 ([[ADR-0200]]). Die Namen kommen aus der Datei und stehen im Programm als `String`:

```fuga clean value="hand"
(Model puppe :file "puppe.fbx")
(let [m (model puppe)] (match (at m.joints 1) ((Some j) j.name) ((None) "")))
;; @ 0 puppe (Model :joints [(Joint :name "arm" :parent -1 :rest (pose)) (Joint :name "hand" :parent 0 :rest (pose))])
```

```fuga finding=E-TYP-09@1
(let [j (Joint :name "arm" :parent 0.5 :rest (pose))] j.parent)
```

## Modell

```python
library_record('Joint', {'name': STRING, 'parent': INT, 'rest': POSE})
```
