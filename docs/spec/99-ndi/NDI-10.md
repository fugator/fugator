---
type: rule
id: NDI-10
title: "Unter welchem Namen andere die Show sehen"
status: decided
decisions:
  - "[[ADR-0204]]"
---
# NDI-10 Unter welchem Namen andere die Show sehen

> Andere sehen einen `NdiOut` unter dem Text hinter `:name`; fehlt `:name`, unter dem Namen der Deklaration.

Satz N10 zu P4 ([[ADR-0204]]). Davor setzt NDI den Namen des Rechners:

```pycon
>>> [seen_as(d, 'FUGATOR') for d in read('(NdiOut sende) (NdiOut titel :name "Fugator Programm")')]
['FUGATOR (sende)', 'FUGATOR (Fugator Programm)']
```

Zwei, die gleich heißen, sind dasselbe Gerät ([[DEVICE-59]]), auch wo der eine Name die Deklaration ist:

```fuga finding=E-GERAET-04@1,E-GERAET-04@3
(NdiOut a)
(NdiOut b)
(NdiOut c :name "a")
(ok? a)
```
```fuga clean value=true
(NdiOut a :name "b")
(NdiOut b :name "a")
(ok? a)
```

Ändert ein Swap `:name`, `:size` oder `:fps`, öffnet der Host ihn neu ([[DEVICE-54]]), und wer zusieht, sieht eine kurze Lücke. Es kommt darauf an, was gilt, und nicht darauf, ob es dasteht:

```pycon
>>> def stays(before, after):
...     return opening(read(before)[0], {}) == opening(read(after)[0], {})
>>> [stays('(NdiOut a)', f'(NdiOut a {options})') for options in (':name "a"', ':size [1920 1080]', ':fps 60')]
[True, True, True]
>>> [stays('(NdiOut a)', f'(NdiOut a {options})') for options in (':name "b"', ':size [1280 720]', ':fps 30')]
[False, False, False]
```

Was kein Text ist, liest das Modell nicht (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(NdiOut a :name b)
(ok? a)
```

## Modell

```python
def seen_as(tree, computer):
    """The name under which the network shows an NdiOut."""
    return f'{computer} ({string_of(options_of(tree)[":name"])})'
```
