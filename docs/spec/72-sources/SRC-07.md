---
type: rule
id: SRC-07
title: "Geräte in der Folge der Sender"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "keiner: `in_order` ([[ISLAND-06]]) ordnet nach dem Namen des Senders; Nachrichten eines Geräts stellt das Modell erst zu, wenn es Werte vom Typ `PenEvent` hält ([[SRC-06]]), und bis dahin zeigen die Beispiele den Satz an `in_order` allein"
---
# SRC-07 Geräte in der Folge der Sender

> Geräte stehen in der Folge von ISLAND-08 wie Islands, nach ihrem Namen.

Aus F3, Antwort A ([[ADR-0090]], ohne Karte), als Satz N7: [[ISLAND-25]] bleibt, Islands, Geräte und `show` bilden eine Folge. [[MOD-15]] verbietet ein Gerät und eine Island desselben Namens; die Folge ist also eindeutig. Wer ein Gerät umbenennt, kann die Folge ändern, wie bei einer Island ([[NR-46]]).

Das Beispiel von F3: Ein Strich von `huion` und `Clear` aus `show` kommen im selben Tick an. `huion` steht vor `show`, `tablett` dahinter:

```pycon
>>> in_order((Message('show', 16800, 0, 0), Message('huion', 16800, 0, 0)))
(huion16800, show16800)
>>> in_order((Message('show', 16800, 0, 0), Message('tablett', 16800, 0, 0)))
(show16800, tablett16800)
```
