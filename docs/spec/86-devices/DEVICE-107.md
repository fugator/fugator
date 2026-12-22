---
type: rule
id: DEVICE-107
title: "Ein Startwert am Gerät ist umgebungsfrei"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-FREI-01
---
# DEVICE-107 Ein Startwert am Gerät ist umgebungsfrei

> Ein `:init` unter `:out` eines Geräts ist umgebungsfrei; was dort liest, Zustand hat oder wirkt, meldet der Prüfer mit `E-FREI-01`.

Satz N107 ([[ADR-0124]]). Wie an einer Island ([[PORT-22]]).

```fuga finding=E-FREI-01@2
(Gpio knopf :pin 17)
(OscIn sensor :port 9000 :out [(abstand Float :init (seconds (age knopf)))])
(port sensor abstand)
```
```fuga finding=E-FREI-01@1
(OscIn sensor :port 9000 :out [(n Int :init (let [n (+ (prev n 0) 1)] n))])
(port sensor n)
```
```fuga clean value=1.5
(defop halb [(x Float)] -> Float (* 0.5 x))
(OscIn sensor :port 9000 :out [(abstand Float :init (halb 3.0))])
(port sensor abstand)
```

## Modell

```python
@rule('DEVICE-107')
def start_of_a_device(facts):
    places = environment_places(facts)
    for d in facts.notes.get('devices', []):
        for e in own_entries(d) or ():
            if e.get(':init') is not None and found_in(e.get(':init'), places, facts):
                yield Finding('E-FREI-01', e.get(':init').line, f'das :init von {e.name.text} liest, hat Zustand oder wirkt')


def types_of_entries(t):
    """The type of each entry a device names is read, and its :init has it (PORT-17)."""
    for d in t.facts.notes.get('devices', []):
        for e in own_entries(d) or ():
            if ENTRY_TYPES[d.items[0].text](e, defined_in(t.facts)) is False:
                continue                                  # DEVICE-08 and the like report it
            port_type(e, t)
            if e.get(':init') is not None:
                init_type(e, e.get(':init'), e.get(':init').line, f'das :init von {e.name.text}', t)


DEFINE.append(types_of_entries)
```
