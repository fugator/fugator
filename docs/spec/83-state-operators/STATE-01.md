---
type: rule
id: STATE-01
title: "Die Namen liegen in `core`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-01 Die Namen liegen in `core`

> `rising`, `falling`, `changed?`, `added`, `removed`, `first?`, `time-true`, `since-enter`, `smooth`, `debounce`, `history`, `gather`, `pulse-every`, `pulse-rate`, `ease-in`, `ease-out` und `ease-in-out` liegen in `core`.

Satz N1 zu P1 ([[ADR-0113]]), wie die Namen von Teil 1 außer der Zeit und `StrokeId` ([[LIB-02]]). `became?` und `hold-when` sind Köpfe von Umschreibungen wie `is` und `every`; sie sind eingebaut und liegen in keinem Modul. Wo `age` liegt, sagt das Paket Geräte ([[STATE-23]]).

```fuga clean value=false,false,false,false
(use core :as c)
(c/rising true)
```

```fuga clean value=true,false,true,false
(use core :as c)
(c/pulse-every 2)
```

```fuga finding=E-NAME-07@2
(use time :as c)
(c/rising true)
```

Ein Kopf einer Umschreibung liegt in keinem Modul:

```fuga finding=E-NAME-07@3
(use core :as c)
(defenum Farbe (Nass) (Trocken))
(c/became? (Nass) Trocken)
```

```fuga finding=E-NAME-07@2
(use core :as c)
(c/hold-when true 1 :init 0)
```

Ein eigener Operator desselben Namens verdeckt den der Bibliothek ([[DEFOP-08]]):

```fuga clean value=true,true
(defop rising [(c Bool)] -> Bool c)
(rising true)
```

## Modell

```python
STATE_NAMES = {'rising', 'falling', 'changed?', 'added', 'removed', 'first?', 'time-true', 'since-enter', 'smooth', 'debounce', 'history',
               'gather', 'pulse-every', 'pulse-rate', 'ease-in', 'ease-out', 'ease-in-out'}
LIBRARY_MODULES['core'].update(STATE_NAMES)
LIBRARY_NAMES.extend(sorted(STATE_NAMES - set(LIBRARY_NAMES)))
IN_NO_MODULE.extend(['became?', 'hold-when'])
```
