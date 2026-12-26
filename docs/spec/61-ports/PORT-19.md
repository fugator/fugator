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

Aus P2 ([[ADR-0056]]), als Satz N27. Er beantwortet NR8 aus `brainstorming/formal.md` (Zeile 191) mit Ja: „Heißt ein Eingang im Kopf einer Island wie der Ausgang seiner Quelle?“ `show` ist eine Island, ihre Ausgänge sind die Controls und Trigger des Programms (Z1 in [[ADR-0090]]); einen Eingang an einem Gerät prüft [[SRC-02]], einen an einem Trigger [[SRC-22]]. Ist `q` nichts davon, meldet es [[PORT-44]].

`show` hat kein Control `wackeln`:

```fuga finding=E-PORT-03@2
(Control helligkeit :default 0.5)
(defisland licht :tick 60 :in [(wackeln Float :from show)] 1)
```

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

`tasten` ist keine Island und keine Deklaration des Programms ([[PORT-44]]):

```fuga finding=E-PORT-03@1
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
        if (source in heads or source in ('main', 'show')) and output_there(heads, source, e.name.text, facts) is None and not from_show_outside(source, e.node, e.name.text, facts):
            yield Finding('E-PORT-03', e.node.line, f'die Island {source} hat keinen Ausgang {e.name.text}')
```
