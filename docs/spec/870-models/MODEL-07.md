---
type: rule
id: MODEL-07
title: "Keine Quelle, die eine Figur liefert"
status: decided
decisions:
  - "[[ADR-0200]]"
diagnostic: E-DATEI-03
implementation: "`nothing_to_read` in [[FILE-76]] meldet den Befund auch für `model`"
---
# MODEL-07 Keine Quelle, die eine Figur liefert

> Nennt `model` keine Deklaration der Art `Model`, meldet der Prüfer `E-DATEI-03`.

Satz N7 ([[ADR-0200]]). Wie an den anderen Quellen ([[FILE-76]]):

```fuga clean value=0
(Model puppe :file "puppe.fbx")
(let [m (model puppe)] (count m.parts))
```

```fuga finding=E-DATEI-03@2
(Model puppe :file "puppe.fbx")
(model pupe)
```

```fuga finding=E-DATEI-03@2
(Image fell :file "fell.png")
(model fell)
```

```fuga finding=E-DATEI-03@2 size=1x1
(Model puppe :file "puppe.fbx")
(texture puppe)
```
