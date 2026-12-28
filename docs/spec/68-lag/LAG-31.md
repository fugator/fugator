---
type: rule
id: LAG-31
title: "Was `play` meldet"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-31 Was `play` meldet

> Lässt eine Island Ticks aus, meldet `play` es: welche Island, wie viele von wie vielen Ticks, wie lange einer braucht und wie viel Zeit er hat, und nach einem Swap, seit welchem.

Satz M1 ([[ADR-0181]]). 
6.6 Punkt 3 will die Zeiten „je Island, Ausdruck und Pass“; die Meldung nennt den teuersten Ausdruck oder Pass. Wie sie genau lautet, ist nicht festgelegt, nur, was darin steht:

```pycon
>>> print(lags('main', 26, 60, 'Bildern', 38, 16.7, ('raymarch', 31, 29), swap=4))
main kommt nicht mit: 26 von 60 Bildern in der Sekunde, 38 ms statt 16,7 für eines, seit Swap 4
  am längsten braucht raymarch in Zeile 31: 29 ms
>>> print(lags('klang', 176, 188, 'Blöcken', 5.6, 5.3, ('chor', 12, 4.1)))
klang kommt nicht mit: 176 von 188 Blöcken in der Sekunde, 5,6 ms statt 5,3 für einen
  am längsten braucht chor in Zeile 12: 4,1 ms
```

## Modell

Wie lange ein Tick braucht, misst der Host.

```python
def lags(island, computed, due, ticks, takes, has, longest, swap=None):
    """What play says of an island that leaves out ticks: ticks is what they are called there, longest the expression or
    pass that takes most, with its line and its time."""
    (what, line, time), one = longest, 'eines' if ticks == 'Bildern' else 'einen'
    takes, has, time = (str(ms).replace('.', ',') for ms in (takes, has, time))
    since = '' if swap is None else f', seit Swap {swap}'
    return (f'{island} kommt nicht mit: {computed} von {due} {ticks} in der Sekunde, {takes} ms statt {has} für {one}{since}\n'
            f'  am längsten braucht {what} in Zeile {line}: {time} ms')
```
