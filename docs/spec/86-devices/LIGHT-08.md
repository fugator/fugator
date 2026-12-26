---
type: rule
id: LIGHT-08
title: "Eine Nummer, die es nicht gibt"
status: proposed
decisions:
  - "[[ADR-0176]]"
diagnostic: E-GERAET-02
---
# LIGHT-08 Eine Nummer, die es nicht gibt

> Steht hinter `:universe` eine Zahl, die das Protokoll nicht hat, mit sACN 1 bis 63999 und mit Art-Net 0 bis 32767, meldet der Prüfer `E-GERAET-02`.

Antwort 1 auf [[NR-243]] ([[ADR-0176]]). Ein `DmxOut` ohne `:protocol` sendet sACN ([[LIGHT-01]]), und dort beginnt die Zählung bei 1. Wer `:universe 0` schreibt, meint meist Art-Net; die Lampen blieben sonst dunkel, und niemand sagte warum.

```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 0 :in [(front Float :at 1)])
(ok? licht)
```

```fuga clean value=true
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(ok? licht)
```

Mit Art-Net ist 0 die erste, und mit `:protocol :sacn` gilt dasselbe wie ohne Angabe ([[LIGHT-04]]):

```fuga clean value=true
(DmxOut licht :universe 0 :protocol :art-net :address "10.0.0.7" :in [(front Float :at 1)])
(ok? licht)
```

```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 0 :protocol :sacn :in [(front Float :at 1)])
(ok? licht)
```

Die Grenzen:

```pycon
>>> def fehler(rest):
...     return [f.code for f in number_not_there(gather(read(f'(DmxOut licht {rest} :in [(front Float :at 1)])')))]
>>> [fehler(f':universe {n}') for n in (-1, 0, 1, 63999, 64000)]
[['E-GERAET-02'], ['E-GERAET-02'], [], [], ['E-GERAET-02']]
>>> [fehler(f':universe {n} :protocol :art-net') for n in (-1, 0, 32767, 32768)]
[['E-GERAET-02'], [], [], ['E-GERAET-02']]
>>> fehler(':universe 1.5'), fehler(':universe eins'), fehler(':universe 0 :protocol _'), fehler(':universe _')
(['E-GERAET-02'], ['E-GERAET-02'], [], [])
```

Auch was keine ganze Zahl ist, gibt es dort nicht. Steht hinter `:protocol` ein falsches Wort oder ein Loch, zählt nur das ([[LIGHT-07]]), denn dann ist offen, welche Zählung gilt:

```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 0 :protocol :artnet :in [(front Float :at 1)])
(ok? licht)
```

## Modell

```python
UNIVERSES = {'sACN': range(1, 64000), 'Art-Net': range(32768)}      # ANSI E1.31, and Art-Net 4 with its 15 bits


@rule('LIGHT-08')
def number_not_there(facts):
    for d in facts.notes.get('devices', []):
        pairs = read_parts(d, 1)[1] if d.items[0].text == 'DmxOut' else []
        number, word = option(pairs, ':universe'), option(pairs, ':protocol')
        if number is not None and not is_blank(number) and (word is None or text_of(word) in PROTOCOLS):
            protocol = PROTOCOLS[':sacn' if word is None else text_of(word)]
            there = UNIVERSES[protocol]
            if not is_whole(number) or integer(number.text) not in there:
                yield Finding('E-GERAET-02', number.line, f'mit {protocol} gibt es {there[0]} bis {there[-1]}, nicht :universe {text_of(number)}')
```
