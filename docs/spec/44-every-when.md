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

Ein langsamerer Kontext (E14): `(every-when c körper)` rechnet seinen Körper nur in manchen Ticks und hält dazwischen dessen Wert. Das Kapitel bringt die Form ins Modell, mit ihrem Lauf, ihrem Zustand, der Zeit in ihrem Körper und dem Verbot, dort Events zu lesen. Was an ihr Wirkungen braucht, steht am Ende.

## Die Form

![[EVERY-01]]

## Was der Prüfer an einem `every-when` aufschreibt

Der Prüfer liest Bedingung und Körper wie jeden anderen Ausdruck an dieser Stelle und merkt sich die Form für [[EVERY-03]] und [[EVERY-11]].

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
    for e in body:
        scan(e, scope, owner, facts)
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

## Wer wissen muss, dass der Körper läuft

Bevor der Körper läuft, sagt das `every-when` jeder Funktion in `RUNNING`, dass er läuft. Spätere Kapitel halten darüber Zustand: Im Körper ist `(entered?)` durchsichtig und gehalten bis zum nächsten Lauf (E14), und was ein Lauf dabei sieht, sagt [[ENTER-08]] in [[46-entered]]. In der Bedingung liest `(entered?)` den Kontext, in dem die Form steht.

```python
RUNNING = []      # functions(node, run), told that the body of an every-when runs, before it runs
FORCED = []       # functions(node, run) -> True where the body runs in this tick although the condition does not hold (69-swap)
```

## Zustand

![[EVERY-03]]

![[EVERY-05]]

![[EVERY-06]]

![[NR-18]]

![[EVERY-04]]

## Die Zeit im Körper

Ein `every-when` ist ein langsamerer Kontext: Läuft sein Körper nur in manchen Ticks, ist ein Schritt dort länger als ein Tick außen (E14).

![[EVERY-07]]

![[EVERY-08]]

Anders als ein Zweig eines `if`, der nicht rechnet:

![[EVERY-12]]

![[EVERY-13]]

## Events im Körper

Events gibt es nur im Tick, in dem sie ankommen ([[PORT-05]]). Ein Körper, der nur in manchen Ticks läuft, sähe die Events der Ticks dazwischen nie.

![[EVERY-09]]

![[EVERY-10]]

![[EVERY-11]]

Zum Lesen über die Grenze gibt E14 noch einen Hinweis, wenn `history` oder `delay` im Körper auf einem äußeren Namen steht. Beide gehören der Bibliothek (Kasten `library` in [[20-expressions]]).

## Ein `reset-when` im Körper

![[NR-50]]

Bis zur Antwort hält das Modell an, wo die Bedingung eines `reset-when` im Körper einen Namen von außerhalb des Körpers lesen kann. Den Code trägt [[52-defop]], weil er dafür den Aufrufen eines `defop` folgt.

## Nach einem Swap

Ein Swap behält die Zelle eines `every-when`, wo er sie zuordnet ([[69-swap]]). Ob der Körper im ersten Tick danach läuft, ohne dass seine Bedingung gilt, sagen diese Regeln; `FORCED` oben fragt danach.

![[EVERY-16]]

![[EVERY-17]]

![[EVERY-18]]

![[EVERY-19]]

![[EVERY-20]]

## Was das Modell noch nicht enthält

### Wirkungen

Wirkungen im Körper geschehen nur, wenn er läuft (kern 7 Nr. 9, [[EFFECT-09]]). Nach E14 gibt `output` im Körper einen Hinweis ([[EFFECT-11]]), und auf oberster Ebene fallen in den übrigen Ticks die Passes weg. Der Körper ist eine Folge wie bei `let`: Vor seinem letzten Ausdruck steht nur, was den Typ `Unit` hat ([[LET-12]]). Hier ist `1` ein Fehler in Zeile 1:

```fuga finding=E-TYP-08@1
(every-when true 1 2)
```

```fuga clean value=2,2
(every-when true (nothing) 2)
```

### `(every n k)`

`(every n k)` steht für `(every-when (pulse-every n) k)` (kern 1.2). Umschreibungen löst das Modell noch nicht auf (Kasten `rewrites` in [[40-state]]), und `pulse-every` gehört der Bibliothek.

Der Prüfer liest trotzdem `k`, wie es nach der Umschreibung stünde: als Körper an dieser Stelle. Was er dort findet, meldet er, etwa den Hinweis zu einem `prev` ohne Namen ([[PREV-05]]) oder einen Vorwärtsverweis in `(let [a (every 2 b) b 1] a)`; bestimmt ist das Programm trotzdem nicht. `n` stünde im Aufruf von `pulse-every`, und unter einem Kopf, den das Modell nicht kennt, liest der Prüfer nichts ([[ADR-0010]]). Für [[EFFECT-11]] merkt er sich die Form.

```python
@scanner('every')
def scan_every(node, scope, owner, facts):
    facts.note('everys', node)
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

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(every-when {} {})
```
