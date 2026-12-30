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

Mit einem anderen `:name` ist er nach einem Swap ein anderes Gerät; wer zusieht, sieht eine kurze Lücke. Hier kommt es auf den Namen an und nicht darauf, ob er dasteht:

```pycon
>>> [identity(d) == identity(e) for d, e in [read('(NdiOut a) (NdiOut a :name "a")'), read('(NdiOut a) (NdiOut a :name "b")')]]
[True, False]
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
