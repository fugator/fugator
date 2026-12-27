---
type: rule
id: LIGHT-07
title: "Ein anderes Wort hinter :protocol"
status: proposed
decisions:
  - "[[ADR-0168]]"
diagnostic: E-GERAET-02
---
# LIGHT-07 Ein anderes Wort hinter :protocol

> Steht hinter `:protocol` etwas anderes als `:sacn` oder `:art-net`, meldet der Prüfer `E-GERAET-02`.

Antwort 1 auf [[NR-220]] ([[ADR-0168]]). Es gibt zwei Wörter, und jedes andere ist ein Versehen. So fällt der Tippfehler beim Schreiben auf und nicht erst vor der dunklen Lampe.

```fuga finding=E-GERAET-02@1
(DmxOut licht :universe 1 :protocol :artnet :in [(front Float :at 1)])
(ok? licht)
```

```fuga clean value=true
(DmxOut licht :universe 1 :protocol :art-net :in [(front Float :at 1)])
(ok? licht)
```

```fuga clean value=true
(DmxOut licht :universe 1 :protocol :sacn :in [(front Float :at 1)])
(ok? licht)
```

Ein Text ist keines der beiden Wörter:

```fuga finding=E-GERAET-02@2
(DmxOut licht :universe 1
  :protocol "sacn" :in [(front Float :at 1)])
(ok? licht)
```

Neben einem Loch ist noch nichts falsch:

```fuga clean open=holes unfinished=1
(DmxOut licht :universe 1 :protocol _ :in [(front Float :at 1)])
(ok? licht)
```

Von einer Zahl, die es nicht gibt, wie `:universe 0` mit sACN oder `:port 70000` an einem `OscIn`, spricht der Satz nicht; das sagen [[LIGHT-08]] und [[PLUG-03]].

## Modell

```python
@rule('LIGHT-07')
def unknown_protocol(facts):
    for d in facts.notes.get('devices', []):
        word = option(read_parts(d, 1)[1], ':protocol') if d.items[0].text == 'DmxOut' else None
        if word is not None and text_of(word) not in PROTOCOLS and not is_blank(word):
            yield Finding('E-GERAET-02', word.line, f'hinter :protocol steht {" oder ".join(PROTOCOLS)}, nicht {text_of(word)}')
```
