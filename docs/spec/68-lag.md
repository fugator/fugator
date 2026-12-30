---
type: chapter
title: "Rückstand und Bildtakt"
status: draft
date: 2026-12-28
needs:
  - "[[44-every-when]]"
  - "[[46-entered]]"
  - "[[52-defop]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[62-effects]]"
  - "[[63-transitions]]"
  - "[[65-stored]]"
  - "[[67-rasters]]"
---
# Rückstand und Bildtakt

Was eine Show tut, die nicht mitkommt, und wie oft `main` rechnet, wenn ein Bildschirm da ist. Die Sätze stehen in [[ADR-0181]], dem Paket „Rückstand“; das Dokument mit den Karten liegt in `brainstorming/packages/rueckstand.md`.

Zwei Fälle sind auseinanderzuhalten. Bei einem **Hänger** steht der Rechner kurz und ist danach wieder schnell genug. Bei **Überlast** braucht jeder Tick länger, als Zeit ist. In beiden kommt ein Tick, der fällig war, erst später an die Reihe oder fällt aus.

Im Modell rechnet jeder Tick ohne Dauer ([[60-islands]]). Damit etwas zurückliegen kann, sagt ein Beispiel in seinem Drehbuch, wann der Rechner stillsteht ([[LAG-27]]): `;; @ 2 :stands 2.0`, oder dass ein Tick eine Weile rechnet ([[LAG-34]]): `;; @ 2 main :takes 0.05`. Die Uhr einer Island weiß dann, wann ein Tick beginnt und welche ausfallen; den Rest des Laufs rechnet [[61-ports]] wie immer.

```python
def paced(islands, name, clock):
    """The clock of an island as the computer keeps up with it: the display clock as its screen has it, and the times in
    which the island computes nothing or one tick."""
    clock = islands.display if clock is DISPLAY else clock
    stands = tuple((begins, ends) for who, begins, ends in islands.host.stands if who in (None, name))
    busy = tuple((moment, ends) for who, moment, ends in islands.busy.values() if who == name)
    return replace(clock, stands=stands, busy=busy, catchup=caught_up(islands.heads.get(name), clock), swap=islands.coming.get(name, (math.inf, math.inf))) if stands or busy else clock

PACED.append(paced)
```

## Welche Ticks eine Island rechnet

![[LAG-01]]

![[LAG-02]]

![[LAG-03]]

![[LAG-04]]

![[LAG-05]]

![[LAG-06]]

![[LAG-07]]

![[LAG-08]]

![[LAG-09]]

![[LAG-10]]

![[LAG-11]]

![[LAG-12]]

![[LAG-13]]

## Die Zeit nach einer Lücke

Eine Lücke ist, was zwischen zwei gerechneten Ticks einer Island mehr als eine Periode ist.

![[LAG-14]]

![[LAG-15]]

![[LAG-16]]

![[LAG-17]]

![[LAG-18]]

![[LAG-19]]

![[LAG-20]]

## Der Takt des Bildschirms

![[LAG-21]]

![[LAG-22]]

![[LAG-23]]

![[LAG-24]]

![[LAG-25]]

![[LAG-26]]

Wo etwas je Bild verklingt statt je Zeit, gibt `check` einen Hinweis ([[STATE-55]]).

## Im Drehbuch und in der Aufnahme

Die Zeilen `:stands`, `:takes` und `:shows` sagen etwas vom Rechner und nicht vom Programm. Sie dürfen deshalb auch in einem Block mit Trennzeilen `;; ===` stehen ([[65-stored]]) und gelten dort über alle Fassungen; die Namen in ihnen sind die der ersten.

```python
def positive(text, zero=False):
    """A number of the script above 0, exactly as it stands there, as (numerator, denominator), or 0 where that is allowed;
    ValueError for anything else."""
    try:
        written = read(text)
    except ReadError:
        written = []
    number = exact(text) if len(written) == 1 and is_number(written[0]) else None
    if number is None or number[2] or not (number[0] or zero):
        raise ValueError(f'{text or "nichts"} ist keine Zahl ' + ('ab' if zero else 'über') + ' 0')
    return number[:2]
```

![[LAG-27]]

![[LAG-34]]

![[LAG-28]]

![[LAG-29]]

![[LAG-30]]

## Was man davon sieht

![[LAG-31]]

![[LAG-32]]

![[LAG-33]]

## Was der Text nicht sagt

![[NR-253]]

## Was das Modell weglässt

> [!missing] lag-swaps
> Mehrere Swaps in einer Lücke, von denen ein späterer nur deshalb abgelehnt wird, weil ein Tick zwischen ihnen Zustand anlegt: Welcher Tick vor dem ersten der letzte fällige war ([[LAG-12]]), hängt dann an dem Tick, der danach kommt.

`uhr` steht hier über beide Swaps. In der mittleren Fassung legt `main` den Zähler `z` an, den die dritte verlöre:

```fuga clean open=lag-swaps ticks=5
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)] (send 1 -> n))
(port uhr n)
;; @ 1 uhr :stands 0.0542
;; === swap 2
(defisland uhr :tick 10 :max-catchup 0.0 :out [(n Int :init 0)] (send 2 -> n))
(let [z (+ (prev z 0) 1)] (+ (* 10 z) (port uhr n)))
;; === swap 3
(defisland uhr :tick 120 :max-catchup 0.0 :out [(n Int :init 0)] (send 3 -> n))
(port uhr n)
```

Kommt der zweite Swap erst nach der Lücke, steht alles fest. `uhr` steht hier von 42 bis 70 Millisekunden, der erste Swap kommt bei 67, der zweite bei 83. Er wird abgelehnt, denn `main` hat da schon ihren Zähler:

```fuga clean value=0,1,1,1,11,21,31,42
(defisland uhr :tick 20 :out [(n Int :init 0)] (send 1 -> n))
(port uhr n)
;; @ 5 uhr :stands 0.028
;; === swap 4
(defisland uhr :tick 20 :out [(n Int :init 0)] (send 2 -> n))
(let [z (+ (prev z 0) 1)] (+ (* 10 z) (port uhr n)))
;; === swap 5
(defisland uhr :tick 20 :out [(n Int :init 0)] (send 3 -> n))
(port uhr n)
```

> [!missing] lag-order
> In welcher Folge es nach einem gemeinsamen Stillstand weitergeht ([[LAG-11]]), wenn eine Island mehrere Ticks nachholt und einer davon lange rechnet ([[LAG-34]]): Die anderen Islands warten dann mit ihren Ticks, die später fällig waren, auf ihre, eine im Bildtakt höchstens eine Periode. Das Modell hält an, wo die erste andere weiterrechnen könnte.
