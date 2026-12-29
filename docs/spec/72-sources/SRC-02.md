---
type: rule
id: SRC-02
title: "Den Ausgang eines Geräts lesen"
status: decided
decisions:
  - "[[ADR-0090]]"
  - "[[ADR-0124]]"
diagnostic: E-PORT-03
---
# SRC-02 Den Ausgang eines Geräts lesen

> Ein Eingang `(n Typ :from g)` liest den Ausgang `n` des Geräts `g`, und `(port g n)` liest ihn ebenso; hat `g` keinen, meldet der Prüfer `E-PORT-03`.

Aus F1, Antwort A ([[ADR-0090]], Karte K1), als Satz N2: wie [[PORT-18]] und [[PORT-19]] es für eine Island sagen. Gelesen wird ein Gerät wie eine Island, mit `:latest` oder als Events, je nach dem Typ seines Ausgangs ([[PORT-17]]); `input_source` und `output_of` in [[61-ports]] finden den Ausgang bei den Köpfen ([[72-sources]]). Für die Arten in [[86-devices]] gilt der Satz ebenso (Z1 in [[ADR-0124]]).

Ein Eingang liest den Ausgang `pen`; ohne Drehbuch kommt nichts an:

```fuga clean value=0,0,0
(Pen stift)
(defisland welt :tick 120 :in [(pen (Events PenEvent) :from stift)] :out [(n Int :init 0)]
  (send (count pen) -> n))
(port welt n)
```

`stift` hat keinen Ausgang `tinte`, mit `port` wie mit `:from` (das zweite Beispiel von F1):

```fuga finding=E-PORT-03@2
(Pen stift)
(count (port stift tinte))
```

```fuga finding=E-PORT-03@4
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(tinte (Events PenEvent) :from stift)]
  1)
```

Heißt auch eine Island so ([[MOD-15]]), liest `port` ihren Ausgang. Ist ihr Kopf falsch oder haben zwei Islands den Namen, gilt er wie ein Loch ([[FIND-12]], [[TYPE-33]]), und das Gerät ist nicht gemeint:

```fuga finding=E-FORM-03@1,E-NAME-02@2
(defisland stift :tick x :out [(n Int :init 0)] (send 1 -> n))
(Pen stift)
(port stift n)
```

```fuga finding=E-NAME-02@2,E-NAME-02@3
(defisland stift :tick 60 :out [(pen (Events Int))] (send 1 -> pen))
(defisland stift :tick 60 :out [(pen (Events Float))] (send 1.0 -> pen))
(Pen stift)
(for-each [p (port stift pen)] (+ p 1))
```

## Modell

```python
@rule('SRC-02')
def no_device_output(facts):
    heads = island_heads(facts.top)
    devices = {d.items[1].text for d in facts.notes.get('devices', []) if not unfinished(d)} - {*written_islands(facts.top)}
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        if q.text in devices and output_of(heads, q.text, n.text) is None:
            yield Finding('E-PORT-03', node.line, f'das Gerät {q.text} hat keinen Ausgang {n.text}')
    for b, e in facts.notes.get('inputs', []):
        source = text_of(e.get(':from')) if e.get(':from') is not None else None
        if source in devices and output_of(heads, source, e.name.text) is None:
            yield Finding('E-PORT-03', e.node.line, f'das Gerät {source} hat keinen Ausgang {e.name.text}')
```
