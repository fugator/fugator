---
type: rule
id: LET-04
title: "Verdecken"
status: decided
diagnostic: E-NAME-03
decisions:
  - "[[ADR-0080]]"
---
# LET-04 Verdecken

> Verdecken über Ebenen ist erlaubt, außer ein Vorwärtsverweis in `prev` oder `readback` würde dadurch mehrdeutig.

Der Wortlaut steht so in [[ADR-0080]] (Karte 3). Davor stand hier der Satz aus kern 2 Nr. 1 (W10, E5), „Verdecken über Ebenen ist erlaubt, außer ein Vorwärtsverweis in `prev` würde dadurch mehrdeutig.“ Vorwärtsverweise gibt es seit [[ADR-0058]] auch in `readback` ([[LET-03]]).

```fuga finding=E-NAME-03@2
(let [x 1]
  (let [y (prev x 0)
        x 2]
    y))
```

Liegt der innere Name schon vor dem `prev`, ist nichts mehrdeutig:

```fuga clean value=0,2
(let [x 1]
  (let [x 2
        y (prev x 0)]
    y))
```

```fuga clean value=3,3
(let [x 1]
  (let [x (+ x 2)]
    x))
```

Mehrdeutig ist der Verweis auch dann, wenn der äußere Name dort selbst noch nicht gebunden ist:

```fuga finding=E-NAME-03@1
(let [x (let [x (prev x 1)] 1)] 1)
```

Ebenso in einem `readback` (aus SZ-04 „Rückkopplung“): Außen steht ein Startwert für die Helligkeit, innen wird sie neu gemessen, und `hell` in Zeile 2 kann beide meinen:

```fuga finding=E-NAME-03@2 size=2x1
(let [hell 0.5]
  (let [alt  (readback hell 0.0)
        hell (mean (generate (rel 1.0) (fn [p] p.uv.x)) :else 0.0)]
    alt))
```

Die Meldung nennt die Form, die dasteht:

```pycon
>>> [f.text for f in forward_ambiguous(gather(read('(let [x 1]\n  (let [y (prev x 0)\n        x 2]\n    y))')))]
['(prev x …) kann den späteren Namen im selben let meinen oder den äußeren']
>>> [f.text for f in forward_ambiguous(gather(read('(let [x 1.0]\n  (let [y (readback x 0.0)\n        x 2.0]\n    y))')))]
['(readback x …) kann den späteren Namen im selben let meinen oder den äußeren']
```

## Modell

Ein `readback` blickt wie ein `prev` zurück ([[GPU-49]]); welche der beiden Formen auf den Namen blickt, zeigen die `readback`, die der Prüfer aufschreibt ([[66-gpu]]).

```python
def looking_back(use, facts):
    """The form that looks back at a use: readback if one of the readbacks noted has it as what it reads, else prev."""
    return 'readback' if any(node.items[1].path == use.path for node in facts.notes.get('readbacks', [])) else 'prev'


@rule('LET-04')
def forward_ambiguous(facts):
    for use in facts.uses:
        if use.how == 'ambiguous':
            yield Finding('E-NAME-03', use.line, f"({looking_back(use, facts)} {use.name} …) kann den späteren Namen im selben let meinen "
                          'oder den äußeren')
```
