---
type: chapter
title: "Zeit"
status: draft
date: 2026-12-17
needs:
  - "[[73-library]]"
---
# Zeit

Das Kapitel bringt die Regeln des Pakets Bibliothek Teil 1 zur Zeit ([[ADR-0088]], Karte 1, P18 bis P23): die Typen `ShowTime` und `Duration`, die Werte `now` und `tick-dt`, wie Zeiten rechnen und vergleichen, `seconds` in beide Richtungen und `cycle`. Eine Zeit ist eine ganze Zahl von Einheiten der Show-Zeit ([[ISLAND-01]]); wo die Ticks einer Island liegen, sagt [[60-islands]].

```python
@dataclass(frozen=True, order=True)
class ShowTime:
    """A point of the show in units of 1/254016000000 second (ISLAND-01)."""
    units: int

    def __str__(self):
        return f'(ShowTime {self.units})'


@dataclass(frozen=True, order=True)
class Duration:
    """A span in the same units."""
    units: int

    def __str__(self):
        return f'(Duration {self.units})'


library_calls('seconds', 'cycle')
```

## Typen

![[TIME-01]]

![[TIME-02]]

## `now` und `tick-dt`

![[TIME-03]]

![[TIME-04]]

Den Wert von `now` in einem Tick ohne Nummer, wie ihn ein Treiber allein rechnet, kennt das Modell nicht (Kasten `time-values` in [[60-islands]]).

## Rechnen und vergleichen

![[TIME-05]]

![[TIME-15]]

![[TIME-16]]

![[TIME-06]]

![[TIME-07]]

![[TIME-08]]

## `seconds`

![[TIME-09]]

![[TIME-17]]

![[TIME-18]]

![[TIME-10]]

![[TIME-11]]

Ebenso wird die Zahl hinter `:max-dt` am Kopf einer Island zu einer Zeit ([[ISLAND-40]]):

```python
SPAN_OF.append(lambda x: duration_of_int(x) if is_int(x) else duration_of_float(x))
```

## `cycle`

![[TIME-12]]

![[TIME-19]]

![[TIME-20]]

![[TIME-13]]

![[TIME-14]]

![[NR-68]]
