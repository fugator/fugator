---
type: rule
id: PORT-19
title: "Der Name eines Eingangs"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-PORT-03
---
# PORT-19 Der Name eines Eingangs

> Ein Eingang `(n Typ :from q)` liest den Ausgang `n` der Island `q`; hat `q` keinen, meldet der Prüfer `E-PORT-03`.

Aus P2 ([[ADR-0056]]), als Satz N27. Er beantwortet NR8 aus `brainstorming/formal.md` (Zeile 191) mit Ja: „Heißt ein Eingang im Kopf einer Island wie der Ausgang seiner Quelle?“ Ist `q` keine Island des Programms, hält das Modell am Kasten `sources` ([[PORT-18]]).

Der Fall G15 der Probe, auf den Eingang `fest` gekürzt: `fest` liest den Ausgang `fest` von `quelle`. `leser` sendet in Tick 0 den Startwert des Ports, 0.0, und in Tick 1 den Wert 2.0:

```fuga clean value=0.0,0.0,2.0
(defisland quelle :tick 120 :out [(fest Float :init 0.0)] (send 2.0 -> fest))
(defisland leser :tick 60 :in [(fest Float :from quelle)] :out [(summe Float :init 0.0)]
  (send fest -> summe))
(port leser summe)
```

Hieße der Eingang `fix`, hätte `quelle` keinen Ausgang dieses Namens:

```fuga finding=E-PORT-03@2
(defisland quelle :tick 120 :out [(fest Float :init 0.0)] (send 2.0 -> fest))
(defisland leser :tick 60 :in [(fix Float :from quelle)] :out [(summe Float :init 0.0)]
  (send fix -> summe))
```

`tasten` ist keine Island des Programms:

```fuga clean open=sources
(defisland klang :tick 60 :in [(noten (Events Int) :from tasten)] :out [(m Int :init 0)]
  (send 1 -> m))
```

## Modell

```python
@rule('PORT-19')
def input_without_output(facts):
    heads = island_heads(facts.top)
    for b, e in facts.notes.get('inputs', []):
        source = text_of(e.get(':from')) if e.get(':from') is not None else None
        if (source in heads and source != 'show' or source == 'main') and output_of(heads, source, e.name.text) is None:
            yield Finding('E-PORT-03', e.node.line, f'die Island {source} hat keinen Ausgang {e.name.text}')
```
