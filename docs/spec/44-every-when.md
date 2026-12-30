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

![[EVERY-26]]

## Was der Prüfer an einem `every-when` aufschreibt

Der Prüfer liest Bedingung und Körper wie jeden anderen Ausdruck an dieser Stelle und merkt sich die Form für [[EVERY-03]] und [[EVERY-11]].

```python
@scanner('every-when')
def scan_every_when(node, scope, owner, facts):
    parts = every_when_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'every-when ist nicht als (every-when c körper) geschrieben'))
        return apart(node, node.items[1:], scope, owner, facts)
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

Zum Lesen über die Grenze gibt E14 noch einen Hinweis, wenn `history` oder `delay` im Körper auf einem äußeren Namen steht. Er heißt `W-HINWEIS-22`, für `history` nach [[STATE-32]] und für `delay` nach [[NATIVE-21]].

## Ein `reset-when` im Körper

![[EVERY-15]]

![[NR-50]]

## Nach einem Swap

Ein Swap behält die Zelle eines `every-when`, wo er sie zuordnet ([[69-swap]]). Ob der Körper im ersten Tick danach läuft, ohne dass seine Bedingung gilt, sagen diese Regeln; `FORCED` oben fragt danach.

![[EVERY-16]]

![[EVERY-17]]

![[EVERY-18]]

![[EVERY-19]]

![[EVERY-20]]

![[EVERY-25]]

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

`(every n k)` steht für `(every-when (pulse-every n) k)` (kern 1.2). `pulse-every` zählt die Aktivierungen seines Kontexts ([[EVERY-14]], [[ADR-0070]]); `(every n k)` läuft deshalb bei der ersten Aktivierung und dann bei jeder n-ten danach. Das Modell rechnet `(every n k)` wie das `every-when`, für das es steht, mit allen Regeln dieses Kapitels: Es schreibt die Form um, so wie die Umschreibung sie hinschreibt, und gibt jedem Teil die Stelle, die er im umgeschriebenen Baum hat ([[REWRITE-02]]). Der Körper steht dort, wo er im Text steht; die Bedingung `(pulse-every n)` steht an der Stelle von `n`. Den Kopf `pulse-every`, den die Umschreibung einsetzt, verdeckt keine Bindung ([[REWRITE-01]]): Der Prüfer und der Lauf nehmen dafür den Operator der Bibliothek, ohne den Namen zu suchen; den Typ gibt [[54-types]].

```python
def rewritten_every(node):
    """(every n k …) as (every-when (pulse-every n) k …): the body at its written places, the beat at the place of n."""
    head, *rest = node.items
    pulse = Seq('(', (Atom('pulse-every', head.line, head.path),) + tuple(rest[:1]), node.line, node.path + (1,))
    return Seq('(', (Atom('every-when', head.line, head.path), pulse) + tuple(rest[1:]), node.line, node.path)


@scanner('every')
def scan_every(node, scope, owner, facts):
    whole = rewritten_every(node)
    if every_when_parts(whole) is None:
        facts.malformed.append((node.line, 'every ist nicht als (every n körper) geschrieben'))
        return apart(node, node.items[1:], scope, owner, facts)
    if not counted(node.items[1]) and not unwritten(node):
        facts.note('miscounted', node)                   # E-FORM-03 (EVERY-21)
        return apart(node, node.items[1:], scope, owner, facts)
    facts.note('everys', node)
    facts.note('every-whens', whole)
    SCANNERS['pulse-every'](whole.items[1], scope, owner, facts)    # the beat of the library, whatever binds the name
    for e in whole.items[2:]:
        scan(e, scope, owner, facts)


@form('every')
def eval_every(node, env, run):
    whole = rewritten_every(node)
    return run_slower(whole, FORMS['pulse-every'](whole.items[1], env, run), env, run)
```

![[EVERY-22]]

Auf oberster Ebene läuft der Kontext in jedem Tick; `(every 2 t)` läuft in den Ticks 1, 3 und 5 und hält dazwischen:

```fuga clean value=1,1,3,3,5,5
(let [t (+ (prev t 0) 1)]
  (every 2 t))
```

Beide Zellen, der Lauf-Zustand des `every-when` und die Zählung des Schlags, stehen für den Prüfer in der Zeile, in der das `every` beginnt, auch wenn `n` in einer anderen steht ([[PURE-34]], [[ADR-0070]]: „zweimal in derselben Zeile“):

```fuga finding=E-REIN-06@2,E-REIN-06@2
(defop f [] -> Int :pure
  (every
    2
    7))
(f)
```

Eine Bindung namens `pulse-every`, auch eine spätere im selben `let`, ändert das `every` nicht ([[REWRITE-01]]):

```fuga clean value=1,1,3
(let [t (+ (prev t 0) 1)
      a (every 2 t)
      pulse-every 5]
  a)
```

Die Bedingung `(pulse-every n)` hat ihre eigene Stelle, die von `n`. Ein `pulse-every` im Körper zählt für sich, hier die Läufe des `every`:

```fuga clean value=true,true,false,false,true,true,false,false
(every 2 (pulse-every 2))
```

`n` ist eine ganze Zahl im Text, mindestens 1 ([[EVERY-21]]).

Den Körper liest der Prüfer wie den eines `every-when`, hier ein `prev` ohne Namen ([[PREV-05]]). Es blickt auf den vorigen Lauf des Körpers:

```fuga finding=W-ZUSTAND-03@1 value=0,0,2,2
(every 2 (prev (+ 1 1) 0))
```

![[EVERY-14]]

![[NR-52]]

![[EVERY-21]]

![[EVERY-23]]

![[EVERY-24]]

![[NR-88]]

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(every-when {} {})
```
