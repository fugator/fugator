---
type: rule
id: SRC-03
title: "Der Ausgang von Pen"
status: decided
decisions:
  - "[[ADR-0090]]"
---
# SRC-03 Der Ausgang von `Pen`

> Ein Gerät der Art `Pen` hat einen Ausgang `pen` vom Typ `(Events PenEvent)`.

Aus F1 ([[ADR-0090]]), als Satz N3. Eine Angabe, die den Typ bestimmt, hat `Pen` nicht; was `:api`, `:filter` und `:fit` tun, wertet der Host aus, bevor das Gerät liefert (P8). `PenEvent` bringt das Modul `input` der Bibliothek ([[SRC-04]]). Andere Arten bringt das Paket Geräte.

```pycon
>>> text_of(output_of(island_heads(read('(Pen stift)')), 'stift', 'pen').type)
'(Events PenEvent)'
>>> output_of(island_heads(read('(Pen stift)')), 'stift', 'stroke') is None
True
```

## Modell

```python
DEVICES = {'Pen': {'pen': '(Events PenEvent)'}}     # the kinds of device the model knows: their outputs and types
```
