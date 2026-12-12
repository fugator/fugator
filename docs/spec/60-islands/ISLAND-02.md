---
type: rule
id: ISLAND-02
title: "Die Sendezeit"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-02 Die Sendezeit

> Eine Nachricht aus einer Island auf dem Raster trägt als Sendezeit die Zeit des Ticks, der sie sendet.

Entschieden durch [[ADR-0056]] (F2, Antwort A, Satz N8), so wie der Satz bis dahin als Auslegung stand; in einer Island im Sample-Takt ist der Tick ein Sample ([[ISLAND-22]]). Entschieden war die Sendezeit vorher nur für den Bildtakt (E15: "Die Sendezeit einer Island im Bildtakt ist der Zeitpunkt des Rechnens."); für das Raster nannte keine Entscheidung sie. Die Zeit des Ticks ist die Show-Zeit, für die er rechnet ([[ISLAND-01]]), und das Nächstliegende. v0.2 kannte daneben eine Sendezeit als Datenfeld (`:at`), "etwa um einen Beat innerhalb des Frames zu platzieren"; das ist nicht entschieden, und `send` kennt keine solche Angabe ([[PORT-13]]).

Dasselbe sagt der Vorschlag zu NF Schritt 3, zweiter Teil (`brainstorming/nf-abschluss.md` Abschnitt 6, Punkt 2; vorgelegt am 03.12.2026, nicht entschieden). Er sagt es von der Arbeits-Island und zählt es zu dem, was "aus Regeln, die schon gelten" folgt: "Sendezeit ist die Zeit ihres Ticks, wie bei jeder Island im Raster (E15 nennt eigens nur den Bildtakt)." Die Karte zu F2 hat es für jede Island auf dem Raster entschieden.

Die Sendezeit ist die Zeit des sendenden Ticks, nicht die des nächsten und nicht der Augenblick, in dem der Tick fertig wird und die Nachricht abgeht ([[ISLAND-07]]):

```pycon
>>> a = Island('a', 165, (1,) * 7)
>>> message(a, 6, 0), message(a, 6, 0).sent
(a6, 9236945454)
>>> [message(a, k, 0).sent for k in range(3)]
[0, 1539490909, 3078981818]
```

Zwei Nachrichten desselben Ticks tragen dieselbe Sendezeit. `n` unterscheidet sie und zählt sie in der Folge, in der der Tick sie sendet ([[EFFECT-17]]); in dieser Folge liest der Empfänger sie ([[ISLAND-08]]):

```pycon
>>> a = Island('a', 120, (2,))
>>> message(a, 0, 0), message(a, 0, 1)
(a0, a0.1)
>>> message(a, 0, 0) == message(a, 0, 1), message(a, 0, 0).sent == message(a, 0, 1).sent
(False, True)
```

## Modell

```python
def message(island, k, n):
    return Message(island.name, k, n, tick_time(island.rate, k))
```
