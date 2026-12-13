---
type: chapter
title: "Islands und Zustellung"
status: draft
date: 2026-12-09
needs:
  - "[[00-foundations]]"
---
# Islands und Zustellung

Eine Island rechnet in ihrem eigenen Takt, und zwei Islands schicken einander Nachrichten. Dieses Kapitel enthält davon die Zustellung zwischen zwei Islands auf dem Raster der Show-Zeit, als kleinen Automaten: wann ein Tick liegt, welche Sendezeit eine Nachricht trägt, wann sie abgeht, welcher Tick des Empfängers sie liest und in welcher Reihenfolge. Es ist der erste Punkt des Einstiegs, der am 04.12.2026 entschieden wurde (`brainstorming/formal.md` Abschnitt 12); der Automat soll dabei die Tick-Ordnung klären (Abschnitt 10 dort).

Ein Programm in Fuga kommt hier noch nicht vor: Wie man eine Island und eine Nachricht schreibt, enthält das Modell noch nicht (Kasten `island-syntax` unten). Was eine Island rechnet, sieht der Automat nur von außen, als Zahl der Nachrichten, die jeder ihrer Ticks an die andere Island sendet. Die Beispiele sind deshalb Sitzungen in Python.

Der Treiber `model/drivers/islands.py` geht für einige Paare von Islands jeden Zustand durch, den der Automat erreicht, bis kein neuer mehr kommt (KR22 in `brainstorming/formal.md` 13.5), und legt jede Lesung der Zusage [[ZS-19]] vor. Weil der Takt ohne Ende weiterläuft, begrenzt der Treiber die Show-Zeit: Jede Island rechnet die Ticks, die vor dieser Grenze liegen.

## Eine Island im Modell

Eine Island hat einen Namen, einen Takt auf dem Raster (Ticks je Sekunde) und für ihre ersten Ticks die Zahl der Nachrichten, die jeder davon an die andere Island sendet. Alle späteren Ticks senden nichts.

```python
from dataclasses import replace


@dataclass(frozen=True)
class Island:
    name: str
    rate: int              # ticks per second on the raster
    sends: tuple = ()      # sends[k]: how many messages tick k sends to the other island; later ticks send none

    def count(self, k):
        return self.sends[k] if k < len(self.sends) else 0
```

```pycon
>>> [Island('a', 120, (2, 0, 1)).count(k) for k in range(5)]
[2, 0, 1, 0, 0]
```

## Der Takt

![[ISLAND-01]]

## Die Nachricht

Eine Nachricht trägt die Island und den Tick, die sie senden, eine Nummer, die die Nachrichten desselben Ticks in der Folge zählt, in der er sie sendet ([[EFFECT-17]]), und ihre Sendezeit. In den Beispielen steht `a0` für die erste Nachricht von Tick 0 der Island a und `a0.1` für die zweite; die Sendezeit zeigt diese Kurzform nicht.

```python
@dataclass(frozen=True)
class Message:
    sender: str            # the island that sends it
    tick: int              # the tick that sends it
    n: int                 # counts the messages of one tick in the order in which the tick sends them
    sent: int              # the send time

    def __repr__(self):
        return f'{self.sender}{self.tick}' + (f'.{self.n}' if self.n else '')
```

```pycon
>>> Message('a', 0, 0, 0), Message('a', 0, 1, 0), Message('b', 12, 0, 25401600000)
(a0, a0.1, b12)
```

![[ISLAND-02]]

## Die Zustellung

![[ISLAND-03]]

## Zwei Islands nebeneinander

Der Automat hält von jeder der beiden Islands fest, wie viele ihrer Ticks begonnen haben, ob der zuletzt begonnene noch rechnet, und welche Nachrichten ihr zugestellt, aber noch von keinem Tick gelesen sind, jede mit dem Tick, der sie lesen wird. Am Anfang hat keine Island einen Tick begonnen. Ein Schritt ist der Beginn oder das Ende eines Ticks einer Island. Was dazwischen geschieht, sieht die andere Island nicht: Ein Tick liest bei seinem Beginn ([[ISLAND-05]]), und was er sendet, geht bei seinem Ende ab ([[ISLAND-07]]).

```python
@dataclass(frozen=True)
class Side:
    begun: int = 0         # how many ticks of the island have begun
    busy: bool = False     # the tick that began last is still computing
    inbox: tuple = ()      # (tick, message) for every message delivered to the island that no tick has read yet
```

Die Beispiele spielen die Schritte vom Anfang an in einer Folge durch, die sie selbst wählen: `play(islands, order)` lässt bei `0` die erste Island ihren nächsten Schritt tun, bei `1` die zweite, und gibt zurück, was bei jedem Schritt geschah. Beim Beginn eines Ticks ist das, was er liest; beim Ende, was er sendet, jede Nachricht mit dem Tick des Empfängers, der sie lesen wird.

```python
def play(islands, order):
    """From the start, the islands take their steps in the given order; what happened at each step."""
    sides, steps = (Side(), Side()), []
    for i in order:
        happened, sides = take_turn(islands, sides, i)
        steps.append(happened)
    return steps
```

![[ISLAND-04]]

![[ISLAND-05]]

![[ISLAND-07]]

## Die Reihenfolge

Liest ein Tick mehr als eine Nachricht, kommt es auf ihre Reihenfolge an: `:latest` liest den letzten Wert vor dem eigenen Tick, `:all` eine Liste, ein Event-Port Events "mit Position in der Tick-Ordnung" (E2). Was die Tick-Ordnung ist, sagte lange kein entschiedener Text (`brainstorming/formal.md` Abschnitt 10). Seit dem 10.12.2026 sagt es [[ISLAND-08]] ([[ADR-0041]]), bis auf die feste Kennung, nach der die Islands geordnet werden ([[NR-46]]).

![[ISLAND-06]]

![[ISLAND-08]]

![[NR-16]]

![[NR-46]]

## Was das Modell weglässt

> [!missing] island-syntax
> Die Schreibweise von Islands und Nachrichten: `defisland`, `:tick`, ein `send`, das nicht als `(send wert -> ziel)` dasteht ([[62-effects]]), und die Deklaration von Ports. Im Modell beschreibt `Island(name, rate, sends)` eine Island von außen.

> [!missing] display-clock
> Der Bildtakt (`:tick :display`, kern 7 Nr. 2 und 3). Seine Ticks liegen nicht auf dem Raster, und die Sendezeit einer Island im Bildtakt ist der Zeitpunkt des Rechnens (E15). Auch die Island `main` rechnet im Bildtakt ([[TICK-01]]).

> [!missing] block-clock
> Die Ausführung in Blöcken (`:tick 48000 :block 256`) und die Island im Block-Takt (kern 7 Nr. 2, E13): Zwischen Islands bestimmt die Blockgröße, wann Nachrichten ankommen. Dazu Events an eine Klang-Island mit `:offset`.

> [!missing] journal
> `:exact` und das Journal (kern 7 Nr. 5 und 6): In `:exact`-Islands steht der Tick der Zustellung im Journal, für eine nicht exakte Island als Nummer des sendenden Ticks (NE 8.2). Der Automat zeigt, welche Ticks möglich sind; welcher es in einem Lauf war, hielte das Journal fest.

> [!missing] overrun
> Rückstand und Überlast (kern 7 Nr. 5, `brainstorming/ne-abschluss.md` 6.6): `:on-overrun`, `:max-catchup`, ausgelassene Ticks und Hänger. Im Automaten rechnet jede Island jeden ihrer Ticks, und wie lange ein Tick dauert, lässt er offen.

> [!missing] ports
> Ports (kern 7 Nr. 7 und 8): Wert-Ports mit `:latest` und `:all`, Startwerte (`:init`), Event-Ports mit mehreren Schreibern, Controls aus der Island `show`. Im Automaten kommt jede Nachricht an einem einzigen Eingang der Island an.

> [!missing] phase
> `:phase` an festen Takten, das die Verzögerung zwischen Islands verkleinert (E15).
