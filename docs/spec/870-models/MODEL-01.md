---
type: rule
id: MODEL-01
title: "Was `model` liest"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-01 Was `model` liest

> `(Model x :file pfad)` ist eine Quelle, deren Wert der Inhalt einer Modelldatei ist, gelesen mit `(model x)`; dazu kennt sie `:watch` und `:preload`.

Satz N1 ([[ADR-0200]]). Eine Figur steht als Deklaration auf oberster Ebene wie ein Bild. Hier hat sie einen Arm, an dem eine Hand hängt; was in Tick 4 von `show` ankommt, sieht `main` ab Tick 3 ([[FILE-65]]), und dann kommt ein Finger dazu:

```fuga clean value=2,2,2,3
(Model puppe :file "puppe.fbx" :watch true)
(let [m (model puppe)] (count m.joints))
;; @ 0 puppe (Model :joints [(Joint :name "arm" :parent -1 :rest (pose)) (Joint :name "hand" :parent 0 :rest (pose))])
;; @ 4 puppe (Model :joints [(Joint :name "arm" :parent -1 :rest (pose)) (Joint :name "hand" :parent 0 :rest (pose)) (Joint :name "finger" :parent 1 :rest (pose))])
```

`:preload` sagt wie bei einem Bild, wann der Host lädt ([[FILE-40]]). Einen Hinweis ohne `:watch` gibt es nicht, denn [[FILE-68]] nennt nur `File` und `Images`:

```fuga clean value=0
(Model puppe :file "puppe.fbx" :preload :on-use)
(let [m (model puppe)] (count m.joints))
```

Eine Angabe wie `:else` oder `:size` kennt sie nicht ([[DEVICE-57]]), und ohne `:file` ist sie nicht eingerichtet ([[DEVICE-58]]):

```fuga finding=E-GERAET-01@1
(Model puppe :file "puppe.fbx" :size :original)
(ok? puppe)
```

```fuga finding=W-HINWEIS-23@1 value=false,false
(Model puppe)
(ok? puppe)
```

Ein Wort mehr hinter dem Namen kennt `model` nicht:

```fuga clean open=signatures
(Model puppe :file "puppe.fbx")
(model puppe 1.0)
```

Der Wert steht, wo die Datei steht; ein Raster oder eine Zahl ist er nicht:

```fuga finding=E-TYP-09@2
(Model puppe :file "puppe.fbx")
(+ 1.0 (model puppe))
```

## Modell

```python
MODEL = LIBRARY_TYPES['Model']
TYPERS['model'] = typed_read(lambda node, t: MODEL)


@form('model')
def eval_model(node, env, run):
    return last_model(run.island, node.items[1].text)
```
