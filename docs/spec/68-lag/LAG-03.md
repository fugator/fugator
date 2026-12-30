---
type: rule
id: LAG-03
title: "Eine Zehntelsekunde"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-03 Eine Zehntelsekunde

> Ohne Angabe ist `:max-catchup` 0.1.

Satz R3 ([[ADR-0181]], Karte 1: „A: Eine Zehntelsekunde“). Mehr fühlt sich an der Hand träge an, und viel weniger verlöre schon bei einem kleinen Ruckler Ticks. Genau eine Zehntelsekunde holt sie noch auf, einen Tick mehr nicht. Hier steht sie ab Tick 12 einmal bis zu ihrem Tick 24 und einmal bis Tick 25:

```pycon
>>> def bis(sekunden):
...     text = f"""(defisland welt :tick 120 :out [(n Int :init 0)]
...       (let [n (+ (prev n 0) 1)] (send n -> n) (round-int (* 120.0 (seconds now)))))
...     ;; @ 12 :stands {sekunden}"""
...     return island_values(text, 'welt', 13)[-1]
>>> bis('0.1'), bis('0.1084')
(12, 14)
```

Für den Bildtakt gilt [[LAG-08]]; dort ist es nichts:

```pycon
>>> [caught_up(None, clock) for clock in (Clock(120), Clock(60, screen=True))] == [SECOND // 10, 0]
True
```

Die Zeit von 0,1 Sekunden ist die Länge, die `:max-dt` ohne Angabe hat ([[ISLAND-28]]).

## Modell

Wie weit eine Island aufholt, steht an ihrem Kopf; `main` und `show` haben keinen.

```python
def caught_up(head, clock):
    """How far back a tick of the island may be due and is still computed (LAG-02, LAG-04), in units of show time; 0 on the
    display clock, and on the sample clock where the head does not say it (LAG-08)."""
    written = head and head.get(':max-catchup')
    if written:
        return SPAN_OF[0](number_of(written)).units
    skips = head is not None and (head.get(':on-overrun') is not None and text_of(head.get(':on-overrun')) == ':skip' or head.get(':block') is not None)
    return 0 if skips or clock.screen else SECOND // 10
```
