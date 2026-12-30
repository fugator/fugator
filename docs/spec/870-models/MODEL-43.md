---
type: rule
id: MODEL-43
title: "Die Deckkraft eines Teils"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-43 Die Deckkraft eines Teils

> Die Deckkraft in `color` ist die des Materials, wenn eine Datei in glTF `BLEND` sagt, und sonst 1; das Bild behält in jedem Fall seine eigene.

Satz N43 ([[ADR-0200]]). In glTF gilt die Deckkraft einer Grundfarbe nur, wo das Material `BLEND` sagt; sonst zeigt jedes Programm die Figur voll. In FBX sagen die Programme sie auf verschiedene Weisen, und oft steht dort versehentlich 0. Wer eine Figur durchscheinen lassen will, tut es im Programm. Nur das Bild behält seine: Hat es durchsichtige Stellen, sieht man durch sie hindurch, auch wo ein Programm für 3D sie voll zeigte oder bei `MASK` hart abschnitte. Ein Material mit der Deckkraft 0.5:

```pycon
>>> opacity_of('gltf', 'BLEND', 0.5), opacity_of('gltf', 'MASK', 0.5), opacity_of('gltf', None, 0.5), opacity_of('fbx', None, 0.5)
(0.5, 1.0, 1.0, 1.0)
```

## Modell

```python
def opacity_of(form, mode, opacity):
    """form: glTF or FBX, mode: what the material says of its opacity."""
    return opacity if form == 'gltf' and mode == 'BLEND' else 1.0
```
