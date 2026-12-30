---
type: rule
id: MODEL-04
title: "Die letzte Figur, die sich lesen ließ"
status: decided
decisions:
  - "[[ADR-0200]]"
implementation: "`last_model` in [[MODEL-03]]"
---
# MODEL-04 Die letzte Figur, die sich lesen ließ

> Danach gilt der letzte Inhalt, der sich seit dem Start lesen ließ.

Satz N4 ([[ADR-0200]]). Schreibt Blender die Datei neu, während sie läuft, und geht dabei etwas schief, bleibt die alte Figur stehen, wie bei einem `File` ([[FILE-43]]):

```fuga clean value=1,1,1,1,1,2
(Model puppe :file "puppe.glb" :watch true)
(let [m (model puppe)] (count m.joints))
;; @ 0 puppe (Model :joints [(Joint :name "a" :parent -1 :rest (pose))])
;; @ 2 puppe :unreadable
;; @ 4 puppe :gone
;; @ 8 puppe (Model :joints [(Joint :name "a" :parent -1 :rest (pose)) (Joint :name "b" :parent 0 :rest (pose))])
```
