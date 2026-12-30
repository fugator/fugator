---
type: rule
id: PLUG-08
title: "Ein Touch auf einem Ausgang, den es nicht gibt"
status: proposed
decisions:
  - "[[ADR-0176]]"
diagnostic: E-GERAET-02
---
# PLUG-08 Ein Touch auf einem Ausgang, den es nicht gibt

> Steht hinter `:output` kein Bild-Ausgang des Programms, meldet der Prüfer `E-GERAET-02`.

Zu #912, Punkt 7 ([[ADR-0176]]). Ein Schreibfehler fiele sonst erst auf, wenn an der Wand kein Finger ankommt:

```fuga finding=E-GERAET-02@3
(Venue Foyer
  (Output wand :display 1))
(Touch tisch :output wnad)
(count (port tisch held))
```

Auf einem `NdiOut` kommt keiner an ([[NDI-19]]).

```fuga clean value=0
(Venue Foyer
  (Output wand :display 1))
(Touch tisch :output wand)
(count (port tisch held))
```

Ohne `Venue` heißt der eine Ausgang `main` ([[DEVICE-72]]):

```fuga clean value=0
(Touch tisch :output main)
(count (port tisch held))
```

```fuga finding=E-GERAET-02@1
(Touch tisch :output wand)
(count (port tisch held))
```

Eine Lampe ist kein Bild, und eine Zahl kein Name:

```fuga finding=E-GERAET-02@2
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(Touch tisch :output licht.front)
(count (port tisch held))
```

```fuga finding=E-GERAET-02@1
(Touch tisch :output 1)
(count (port tisch held))
```

Die Meldung sagt, woran es liegt:

```pycon
>>> said = lambda lines: [f.text for f in RULES['PLUG-08'](gather(read(lines + '\n(count (port tisch held))')))]
>>> said('(Touch tisch :output wand)')
['wand ist kein Bild-Ausgang des Programms']
>>> said('(DmxOut licht :universe 1 :in [(front Float :at 1)])\n(Touch tisch :output licht.front)')
['licht.front ist kein Bild-Ausgang des Programms']
>>> said('(NdiOut sende)\n(Touch tisch :output sende)')
['sende schickt sein Bild nur hinaus, auf ihm kommt kein Finger an']
```

Ein Loch ist noch kein Fehler, auch nicht dort, wo die `Venue` ihre Ausgänge nennt; es kann `wand` werden:

```fuga clean open=holes unfinished=1
(Touch tisch :output _)
(count (port tisch held))
```

```fuga clean open=holes unfinished=2
(Venue Foyer
  (Output _ :display 1))
(Touch tisch :output wand)
(count (port tisch held))
```

```fuga finding=E-GERAET-02@4 open=holes unfinished=2
(Venue Foyer
  (Output _ :display 1))
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(Touch tisch :output licht.front)
(count (port tisch held))
```

## Modell

```python
@rule('PLUG-08')
def no_such_picture(facts):
    for d in facts.notes.get('devices', []):
        where = option(read_parts(d, 1)[1], ':output') if d.items[0].text == 'Touch' else None
        sink = None if where is None else heads_in(facts).sinks.get(text_of(where))
        may_come = sink is None and is_name(where) and venue_unfinished(facts)
        if where is not None and not is_blank(where) and not may_come and (sink is None or sink.what != 'image' or is_device(sink.node)):
            why = 'ist kein Bild-Ausgang des Programms' if sink is None or sink.what != 'image' else 'schickt sein Bild nur hinaus, auf ihm kommt kein Finger an'
            yield Finding('E-GERAET-02', where.line, f'{text_of(where)} {why}')
```
