---
type: rule
id: RASTER-17
title: "Ohne Bezugsgröße ist (rel k) ein Fehler"
status: decided
diagnostic: E-GROESSE-02
decisions:
  - "[[ADR-0058]]"
---
# RASTER-17 Ohne Bezugsgröße ist (rel k) ein Fehler

> Hat eine Island keine Bezugsgröße, ist ein `(rel k)` in ihr `E-GROESSE-02`.

Satz N14 zu P4, Karte 7 ([[ADR-0058]]). Im Dokument ist es eine Island ohne `:size`, die nur sendet und `(rel 0.5)` benutzt. Im Modell hat `main` keine Bezugsgröße, wenn das Beispiel keine nennt ([[RASTER-15]]):

```fuga finding=E-GROESSE-02@1
(generate (rel 0.5) (fn [p] 1.0))
```

Ein Volumen braucht keine Bezugsgröße:

```fuga clean value=1x1x1[1.0]
(generate (vox 1 1 1) (fn [p] 1.0))
```

## Modell

```python
@rule('RASTER-17')
def rel_without_size(facts):
    if facts.size is None:
        for node in facts.notes.get('rel', []):
            yield Finding('E-GROESSE-02', node.line, '(rel k) braucht die Bezugsgröße der Island: :size oder einen Ausgang')
```
