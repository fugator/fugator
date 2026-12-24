---
type: rule
id: DEVICE-02
title: "Die Adresse eines Eintrags"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-02 Die Adresse eines Eintrags

> Ein Eintrag von `OscIn` nimmt die Nachrichten mit der Adresse hinter `:at`; ohne `:at` ist die Adresse `/` und der Name des Eintrags.

Satz N2 zu F1 ([[ADR-0124]]). `(abstand Float :init 3.0)` hört auf `/abstand`.

```pycon
>>> sensor, = read('(OscIn s :port 9000 :out [(abstand Float :init 3.0) (nah Float :at "/tor/abstand" :init 3.0)])')
>>> [address_of(e) for e in own_entries(sensor)]
['/abstand', '/tor/abstand']
>>> delivered([sensor], '/tor/abstand', [0.5])
[('nah', 0.5)]
>>> delivered([sensor], '/tor', [0.5])
[]
```

Mit der Adresse hinter `:at`, wie auf Karte 1:

```fuga clean value=false,false,true,true,true
(OscIn sensor :port 9000
  :out [(abstand Float :at "/abstand" :init 3.0)])
(< (port sensor abstand) 1.0)
;; @ 2 sensor abstand 0.8
```

## Modell

```python
def address_of(entry):
    """The address an entry of an OscIn listens to."""
    return '/' + entry.name.text if entry.get(':at') is None else string_of(entry.get(':at').text)
```
