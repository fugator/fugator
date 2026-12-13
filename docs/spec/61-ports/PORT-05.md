---
type: rule
id: PORT-05
title: "Was ein Event-Port liest"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-05 Was ein Event-Port liest

> Ein Event-Port liest die Events, die diesem Tick zugestellt sind, in der Folge von ISLAND-08; ist ihm keines zugestellt, liest er keine.

Aus Z12 ([[ADR-0056]]), mit E2 („Events leben einen Tick, mit Position in der Tick-Ordnung“), E15 („Event-Ports wie in E2“) und [[ISLAND-03]].

`licht` aus F4 sendet in jedem Tick ein Event. `main` zählt in Tick 1 die Events der Ticks 0 und 1, in Tick 2 die der Ticks 2 und 3:

```fuga clean value=0,2,2
(defisland licht :tick 120 :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)] (send k -> e)))
(count (port licht e))
```

In der Folge von [[ISLAND-08]]: `fold` schreibt die Nummern der Ticks als Ziffern hintereinander, 0 und 1, dann 2 und 3, dann 4 und 5:

```fuga clean value=0,1,23,45
(defisland licht :tick 120 :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)] (send k -> e)))
(fold 0 (port licht e) (fn [s x] (+ (* s 10) x)))
```

Mit 30 Hz kommt nicht in jedem Tick von `main` ein Event an; dann liest er keines, nicht das vorige:

```fuga clean value=0,1,0,1,0
(defisland licht :tick 30 :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)] (send k -> e)))
(count (port licht e))
```

## Modell

Events sind im Modell eine Sammlung, aber keine Liste ([[48-for-each]]): die Werte in der Folge, in der der Tick sie liest. Ein `prev` über Events hält an [[NR-86]] an: Events „leben einen Tick“ (E2), und was ein `prev` über sie gibt, sagt kein entschiedener Text eindeutig. Sieht das Modell schon der Form des Ziels an, dass es Events sind (`has_events` in [[61-ports]]), hält es beim Prüfen an, auch wo das `prev` nie rechnet; sonst, sobald ein `prev` Events aus einem früheren Tick liest (`CARRIED` in [[TICK-01]]). Sieht es keines von beiden, gibt es einen Wert: etwa wo das Ziel eines `prev` der Wert eines Aufrufs `(f es)` oder eines `for-each` über Events ist und das `prev` im Zweig eines `if` steht, der nicht läuft. Diesen Zweig rechnet das Modell nur probeweise, und der Tick behält davon nichts außer den Arten, die die Probe einem `fn` gibt ([[ADR-0046]]); was die Probe aus einer Zelle liest oder in eine schriebe, sieht die Prüfung am Ende des Ticks nicht, wie bei den bekannten Mängeln im Kasten `signatures` in [[20-expressions]]. Was das Modell sonst mit Events tut, steht in [[61-ports]] unter „Lesen“.

```python
def carried_events(value):
    """NR-86: a prev reads events of an earlier tick."""
    if isinstance(value, Events):
        open_question('NR-86', f'ein prev liest die Events {show_value(value)} aus einem früheren Tick')


def carried_stops(facts):
    """NR-86: a prev over what the form shows to be events, also where the prev never runs."""
    for p in facts.notes.get('prevs', []):
        if has_events(tree_at(facts, p.place).items[1], facts, island_heads(facts.top)) is True:
            leave_open(facts, 'NR-86', f'das prev in Zeile {p.line} trüge Events in einen späteren Tick')


CARRIED.append(carried_events)
AFTER.append(carried_stops)
```
