---
type: rule
id: MODEL-05
title: "Nach einem Neustart"
status: decided
decisions:
  - "[[ADR-0200]]"
implementation: "`kept_for_the_next_start` in [[MEDIA-04]]"
---
# MODEL-05 Nach einem Neustart

> Von einem `Model` hebt der Host nichts für den nächsten Start auf.

Satz N5 ([[ADR-0200]]). Wie von einem Bild ([[MEDIA-04]]) und anders als von einem `File` ([[FILE-47]]). Ließ sich die Datei gestern lesen und heute beim Start nicht, ist keine Figur da:

```pycon
>>> [at_start(True, None, kept_for_the_next_start(kind, 'alt'), 'nichts') for kind in ('File', 'Model')]
['alt', 'nichts']
```

```fuga clean value=0
(Model puppe :file "puppe.glb")
(let [m (model puppe)] (count m.joints))
;; @ 0 puppe :unreadable
```
