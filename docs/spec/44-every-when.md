---
type: chapter
title: "every-when"
status: draft
date: 2026-12-09
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[40-state]]"
---
# `every-when`

Ein langsamerer Kontext (E14): `(every-when c körper)` rechnet seinen Körper nur in manchen Ticks und hält dazwischen dessen Wert. Das Kapitel bringt die Form ins Modell, mit ihrem Lauf und ihrem Zustand. Was an ihr Zeit, Events oder Wirkungen braucht, enthält das Modell noch nicht; das steht in den Kästen am Ende.

## Die Form

![[EVERY-01]]

## Was der Prüfer an einem `every-when` aufschreibt

Der Prüfer liest Bedingung und Körper wie jeden anderen Ausdruck an dieser Stelle und merkt sich die Form für [[EVERY-03]]. Liest der Körper die Zeit, bleibt das Programm nicht bestimmt (Kasten `tick-dt` unten). Liest die Bedingung eines `reset-when` im Körper einen Namen von außerhalb, hält das Modell an einer offenen Frage an (`cue_from_outside` unten bei [[NR-50]]).

```python
@scanner('every-when')
def scan_every_when(node, scope, owner, facts):
    parts = every_when_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'every-when ist nicht als (every-when c körper) geschrieben'))
        return
    condition, body = parts
    facts.note('every-whens', node)
    scan(condition, scope, owner, facts)
    before, resets = len(facts.uses), len(facts.notes.get('resets', []))
    for e in body:
        scan(e, scope, owner, facts)
    for use in facts.uses[before:]:
        if use.binding is None and use.name in ('tick-dt', 'tick-rate'):
            leave_open(facts, 'tick-dt', f'{use.name} im Körper von every-when, Zeile {use.line}')
    cue_from_outside(node, facts.notes.get('resets', [])[resets:], facts.uses[before:], facts)
```

```fuga finding=E-NAME-01@1
(let [a (every-when b 1)
      b true]
  a)
```

```fuga finding=E-NAME-01@1
(let [a (every-when true b)
      b 2]
  a)
```

Ein Kreis durch `every-when` ist ein Kreis ([[CYCLE-01]]). Die Form hält zwar einen Wert, aber ihr Körper läuft im selben Tick wie das, was ihn liest:

```fuga finding=E-KAUSAL-01@1
(let [a (every-when false (+ a 1))]
  a)
```

```fuga clean value=1,1,1
(let [a (every-when false (+ (prev a 0) 1))]
  a)
```

## Wann der Körper läuft

![[EVERY-02]]

## Zustand

![[EVERY-03]]

![[EVERY-05]]

![[EVERY-06]]

![[NR-18]]

![[EVERY-04]]

## Ein `reset-when` im Körper

![[NR-50]]

Bis zur Antwort hält das Modell an, wo die Bedingung eines `reset-when` im Körper einen Namen liest, der außerhalb des Körpers gebunden ist. Der Kopf eines Aufrufs zählt nicht als ein solcher Name. Steht das `reset-when` in einem `defop`, den der Körper aufruft, hält [[DEFOP-03]] an.

```python
def cue_from_outside(node, resets, uses, facts):
    """Where the model stops: the condition of a reset-when in the body of this every-when reads a name bound outside the body (NR-50)."""
    heads = [id(h) for h in facts.notes.get('called', [])]
    for form in resets:
        for use in uses:
            if (lies_in(use.path, form.items[1].path) and use.binding is not None and id(use) not in heads
                    and not any(lies_in(use.binding.place, e.path) for e in node.items[2:])):
                leave_open(facts, 'NR-50', f'die Bedingung des reset-when in Zeile {form.line} liest {use.name} von außerhalb des every-when in Zeile {node.line}')
```

## Was das Modell noch nicht enthält

### Zeit

> [!missing] tick-dt
> `tick-dt` im Körper ist die Summe seit dem letzten Lauf (kern 7 Nr. 9), `tick-rate` ihr Kehrwert (E14). Das Modell kennt keine Zeit. Liest der Körper einen der beiden Namen und bindet ihn kein `let`, ist das Programm nicht bestimmt.

```fuga clean open=tick-dt
(every-when true tick-dt)
```

```fuga clean open=tick-dt
(every-when true (+ tick-rate 1))
```

In der Bedingung ist `tick-dt` die Zeit des Kontexts, in dem die Form steht, ein Wert der Bibliothek wie außerhalb:

```fuga clean open=library
(every-when (< tick-dt 1) 1)
```

### Events

> [!missing] events
> Events direkt im Körper zu lesen ist ein Fehler, auch über einen aufgerufenen Operator, der Events liest, und über eine Funktion von außen, die Events liest oder einfängt und im Körper aufgerufen wird (kern 7 Nr. 9 mit dem Nachtrag vom 03.12.2026). Das Modell kennt keine Events, keine Ports und kein `defop`; einen `fn`, der Events liest oder einfängt, gibt es in ihm deshalb nicht. Was Events liefert, ist ein Operator der Bibliothek; ein Programm, das ihn benutzt, ist deshalb nicht bestimmt (Kasten `library`).

Zum Lesen über die Grenze gibt E14 noch einen Hinweis, wenn `history` oder `delay` im Körper auf einem äußeren Namen steht. Beide gehören der Bibliothek; auch hier ist das Programm nicht bestimmt.

### Wirkungen

Wirkungen im Körper geschehen nur, wenn er läuft (kern 7 Nr. 9). Nach E14 gibt `output` im Körper einen Hinweis, und auf oberster Ebene fallen in den übrigen Ticks die Passes weg. Das Modell kennt keine Wirkung (Kasten `effects` in [[30-names]]): Läuft ein `every-when` mit mehr als einem Ausdruck im Körper, ist das Programm nicht bestimmt, wie bei `let`.

```fuga clean open=effects
(every-when true 1 2)
```

### `(every n k)`

`(every n k)` steht für `(every-when (pulse-every n) k)` (kern 1.2). Umschreibungen löst das Modell noch nicht auf (Kasten `rewrites` in [[40-state]]), und `pulse-every` gehört der Bibliothek.

Der Prüfer liest trotzdem `k`, wie es nach der Umschreibung stünde: als Körper an dieser Stelle. Was er dort findet, meldet er, etwa den Hinweis zu einem `prev` ohne Namen ([[PREV-05]]) oder einen Vorwärtsverweis in `(let [a (every 2 b) b 1] a)`; bestimmt ist das Programm trotzdem nicht. `n` stünde im Aufruf von `pulse-every`, und unter einem Kopf, den das Modell nicht kennt, liest der Prüfer nichts ([[ADR-0010]]).

```python
@scanner('every')
def scan_every(node, scope, owner, facts):
    for e in node.items[2:]:
        scan(e, scope, owner, facts)
    leave_open(facts, 'rewrites', f'every in Zeile {node.line}')
```

```fuga clean open=rewrites
(every 2 1)
```

```fuga finding=W-ZUSTAND-03@1 open=rewrites
(every 2 (prev (+ 1 1) 0))
```

```fuga clean open=rewrites
(let [a (every b 1)
      b 2]
  a)
```

Was `pulse-every` zählt und ob es damit Zustand hat, ist offen:

![[NR-52]]

### `(entered?)`

In einem `every-when` ist `(entered?)` durchsichtig und gehalten bis zum nächsten Lauf (E14); in einem langsameren Kontext gilt der Eintritt bis zur nächsten Aktivierung des Lesers (kern 4.4 Nr. 3). `(entered?)` steht in [[46-entered]]. Im Körper eines `every-when` enthält das Modell diesen Satz noch nicht und hält an (Kasten `slower-entry`); in der Bedingung liest `(entered?)` den Kontext, in dem die Form steht.

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(every-when {} {})
```
