---
type: rule
id: NDI-12
title: "Wie oft ein NdiOut schickt"
status: decided
decisions:
  - "[[ADR-0204]]"
diagnostic: E-GERAET-02
---
# NDI-12 Wie oft ein NdiOut schickt

> Ein `NdiOut` schickt so oft in der Sekunde, wie `:fps` sagt, ohne Angabe 60-mal, was er gerade zeigt, auch wenn es sich nicht geändert hat.

Satz N12 zu P1 ([[ADR-0204]]). Wer sich später dazuschaltet, sieht so sofort etwas. Dieses Programm rechnet 60 Bilder in der Sekunde; mit `:fps 30` geht jedes zweite hinaus, mit `:fps 120` jedes zweimal:

```pycon
>>> show = """(NdiOut sende{})
... (let [n (+ (prev n -1) 1)] (output sende (generate (pixels 1 1) (fn [p] (float n)))))"""
>>> [[str(leaves(run_until(show.format(fps), 8), 'sende', i)) for i in range(4)] for fps in ('', ' :fps 30', ' :fps 120')]
[['1x1[0.0]', '1x1[1.0]', '1x1[2.0]', '1x1[3.0]'], ['1x1[0.0]', '1x1[2.0]', '1x1[4.0]', '1x1[6.0]'], ['1x1[0.0]', '1x1[0.0]', '1x1[1.0]', '1x1[1.0]']]
```

Steht das Programm nach zwei Ticks, geht das letzte Bild weiter hinaus:

```pycon
>>> show = '(NdiOut sende)\n(let [n (+ (prev n -1) 1)] (output sende (generate (pixels 1 1) (fn [p] (float n)))))'
>>> [str(leaves(run_until(show, 2), 'sende', i)) for i in (0, 1, 2, 600)]
['1x1[0.0]', '1x1[1.0]', '1x1[1.0]', '1x1[1.0]']
```

Eine Zahl mit Komma geht auch. Bei 7.5 liegen zwei Bilder acht Ticks auseinander, bei 29.97 fast genau zwei:

```pycon
>>> show = """(NdiOut sende :fps {})
... (let [n (+ (prev n -1) 1)] (output sende (generate (pixels 1 1) (fn [p] (float n)))))"""
>>> [[str(leaves(run_until(show.format(fps), 18), 'sende', i)) for i in range(3)] for fps in ('7.5', '29.97')]
[['1x1[0.0]', '1x1[8.0]', '1x1[16.0]'], ['1x1[0.0]', '1x1[2.0]', '1x1[4.0]']]
```

Steht dort 0 oder weniger, ist es `E-GERAET-02`, wie bei `:rate` ([[LAG-22]]):

```fuga finding=E-GERAET-02@1
(NdiOut sende :fps 0)
(ok? sende)
```
```fuga finding=E-GERAET-02@1
(NdiOut sende :fps -30)
(ok? sende)
```
```fuga clean value=true
(NdiOut sende :fps 29.97)
(ok? sende)
```
```fuga clean value=true
(NdiOut sende :fps 0.5)
(ok? sende)
```

Was keine Zahl ist, liest das Modell nicht (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(NdiOut sende :fps schnell)
(ok? sende)
```

## Modell

```python
def leaves(islands, target, i):
    """The picture an NdiOut sends as its i-th, from 0 on, as long as no Panic is on (NDI-17); None for a transparent one
    (NDI-16)."""
    written = option(read_parts(islands.heads.sinks[target].node, 1)[1], ':fps')
    n, d = exact('60' if written is None else written.text)[:2]
    return stands(islands, target, i * SECOND * d // n)


@rule('NDI-12')
def never_sends(facts):
    for d in facts.notes.get('devices', []):
        fps = number_option(d, ':fps') if d.items[0].text == 'NdiOut' else None
        if fps is not None and fps <= 0:
            yield Finding('E-GERAET-02', d.line, f'hinter :fps steht eine Zahl über 0, nicht {text_of(option(read_parts(d, 1)[1], ":fps"))}')
```
