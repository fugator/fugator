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

Der Prüfer liest Bedingung und Körper wie jeden anderen Ausdruck an dieser Stelle und merkt sich die Form für [[EVERY-03]]. Liest der Körper die Zeit, bleibt das Programm nicht bestimmt (Kasten `tick-dt` unten).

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
    before = len(facts.uses)
    for e in body:
        scan(e, scope, owner, facts)
    for use in facts.uses[before:]:
        if use.binding is None and use.name in ('tick-dt', 'tick-rate'):
            leave_open(facts, 'tick-dt', f'{use.name} im Körper von every-when, Zeile {use.line}')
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

Kurze Pulse zwischen zwei Läufen sind innen nicht sichtbar (E14). Im Beispiel läuft der Körper in den Ticks 1, 2 und 4, und `puls` ist nur im dritten Tick wahr:

```fuga clean value=false,false,false,false,false
(let [t (+ (prev t 0) 1)
      an (not (prev an true))
      puls (= t 3)]
  (every-when an puls))
```

Fällt der Puls auf einen Lauf, sieht ihn der Körper:

```fuga clean value=false,false,false,true,true
(let [t (+ (prev t 0) 1)
      an (not (prev an true))
      puls (= t 4)]
  (every-when an puls))
```

## Zustand

![[EVERY-03]]

![[EVERY-04]]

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
> Events direkt im Körper zu lesen ist ein Fehler, auch über einen aufgerufenen Operator, der Events liest, und über eine Funktion von außen, die Events liest oder einfängt und im Körper aufgerufen wird (kern 7 Nr. 9 mit dem Nachtrag vom 03.12.2026). Das Modell kennt keine Events und keine Ports, dazu weder `defop` noch `fn` (Kasten `functions` in [[20-expressions]]). Was Events liefert, ist ein Operator der Bibliothek; ein Programm, das ihn benutzt, ist deshalb nicht bestimmt (Kasten `library`).

Zum Lesen über die Grenze gibt E14 noch einen Hinweis, wenn `history` oder `delay` im Körper auf einem äußeren Namen steht. Beide gehören der Bibliothek; auch hier ist das Programm nicht bestimmt.

### Wirkungen

Wirkungen im Körper geschehen nur, wenn er läuft (kern 7 Nr. 9). Nach E14 gibt `output` im Körper einen Hinweis, und auf oberster Ebene fallen in den übrigen Ticks die Passes weg. Das Modell kennt keine Wirkung (Kasten `effects` in [[30-names]]): Ein `every-when` mit mehr als einem Ausdruck im Körper ist nicht bestimmt.

```fuga clean open=effects
(every-when true 1 2)
```

### `(every n k)`

`(every n k)` steht für `(every-when (pulse-every n) k)` (kern 1.2). Umschreibungen löst das Modell noch nicht auf (Kasten `rewrites` in [[40-state]]), und `pulse-every` gehört der Bibliothek.

```python
@scanner('every')
def scan_every(node, scope, owner, facts):
    leave_open(facts, 'rewrites', f'every in Zeile {node.line}')
```

```fuga clean open=rewrites
(every 2 1)
```

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(every-when {} {})
```
