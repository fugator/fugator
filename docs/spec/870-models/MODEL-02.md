---
type: rule
id: MODEL-02
title: "Die Endung"
status: decided
decisions:
  - "[[ADR-0200]]"
diagnostic: E-DATEI-01
---
# MODEL-02 Die Endung

> Endet der Pfad hinter `:file` an einem `Model` nicht auf `.fbx`, `.glb` oder `.gltf`, groß oder klein geschrieben, ist es `E-DATEI-01`.

Satz N2 ([[ADR-0200]]). USD kommt über Blender als glTF. Manche Programme schreiben die Endung groß:

```fuga finding=E-DATEI-01@1
(Model puppe :file "puppe.usd")
(ok? puppe)
```

```fuga clean value=false,false
(Model puppe :file "PUPPE.FBX")
(ok? puppe)
```

```pycon
>>> [f.text for name in ('a.fbx', 'a.glb', 'a.gltf', 'a.fbx.zip', 'fbx') for f in ending_of_a_model(gather(read(f'(Model puppe :file "{name}")')))]
['eine Figur kommt aus einer Datei mit der Endung .fbx, .glb oder .gltf, nicht aus a.fbx.zip', 'eine Figur kommt aus einer Datei mit der Endung .fbx, .glb oder .gltf, nicht aus fbx']
```

Ohne `:file` und mit etwas anderem als einem Text dahinter ([[FILE-73]]) sagt der Satz nichts:

```fuga finding=E-FORM-03@1
(Model puppe :file 3)
(ok? puppe)
```

## Modell

```python
@rule('MODEL-02')
def ending_of_a_model(facts):
    for tree in declared(facts, 'Model'):
        path = path_of(tree)
        if path is not None and not path.lower().endswith(('.fbx', '.glb', '.gltf')):
            yield Finding('E-DATEI-01', tree.line, f'eine Figur kommt aus einer Datei mit der Endung .fbx, .glb oder .gltf, nicht aus {path}')
```
