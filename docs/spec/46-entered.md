---
type: chapter
title: "Eintritt: (entered?)"
status: draft
date: 2026-12-09
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[35-if]]"
  - "[[40-state]]"
  - "[[42-reset-when]]"
  - "[[44-every-when]]"
---
# Eintritt: `(entered?)`

`(entered?)` sagt, ob ein Teil des Programms gerade zu laufen beginnt (E7). Es ist keine Form, sondern ein eingebauter Wert (kern 1.3), geschrieben als Aufruf ohne Argument; dass es sich im Modell mit `@form` einträgt, sagt nur, wie ein solcher Aufruf ausgewertet wird. Das Kapitel bringt `(entered?)` für die Zweige von `if` und für die oberste Ebene ins Modell (kern 4.4 Nr. 1, 4 und 5). Was es in den übrigen Kontexten bedeutet, was ein `reset-when` oder ein langsamerer Kontext an ihm ändert und was ein Swap als Eintritt zählt, enthält das Modell noch nicht; das steht in den Kästen am Ende.

## Was der Prüfer an `(entered?)` aufschreibt

Der Prüfer schreibt jedes `(entered?)` auf; [[ENTER-04]] liest daraus. Er hält an, wo der Satz, der den Wert bestimmt, noch nicht im Modell steht: im Körper eines `reset-when` und eines `every-when` (Kästen `reset-entry` und `slower-entry` unten). Mit Argumenten ist der Aufruf nicht bestimmt (Kasten `signatures`), auch in einem Zweig, der nie läuft.

Bindet ein `let` oder ein Parameter den Namen `entered?`, ist sein Aufruf der Aufruf dieses Werts, wie am Kopf jedes Aufrufs ([[20-expressions]]); ist der Wert keine Funktion, ist das Programm nicht bestimmt (Kasten `signatures`). Ein solcher Aufruf ist kein `(entered?)`, und der Prüfer schreibt ihn nicht auf. Ob ein Aufruf, der im selben `let` vor der Bindung steht, den eingebauten Wert meint, fragt [[NR-31]]. Die Argumente liest der Prüfer in jedem Fall wie bei jedem Aufruf.

Das Bit eines Kontexts ist eine Zelle (E16 Regel 6: "`entered?` ist eine Zelle"). Sie trägt den Ort des Zweigs, dessen Eintritt sie festhält, und einen Namen, den kein Name in Fuga haben kann. Dieser Ort liegt im umgebenden Kontext, dem das Bit gehört ([[ENTER-04]]); die oberste Ebene hat den leeren Ort.

```python
ENTRY = '(entered?)'    # the name of the cell that holds the bit of a context; no name in Fuga looks like it
TOP = ()                # the place of the top level, around every other place


@scanner('entered?')
def scan_entered(node, scope, owner, facts):
    head = resolve(node.items[0], scope, owner, False)
    if head.how == 'forward':
        leave_open(facts, 'NR-31', f'entered? in Zeile {node.line} steht vor der Bindung dieses Namens')
    elif head.binding is not None:           # a let or a parameter binds the name: a call of its value, as at every head
        facts.uses.append(head)
        facts.note('called', head)
    elif len(node.items) > 1:
        leave_open(facts, 'signatures', f'entered? mit Argumenten in Zeile {node.line}')
    else:
        facts.note('entered', node)
        for form in facts.notes.get('resets', []):
            if any(lies_in(node.path, e.path) for e in form.items[2:]):
                leave_open(facts, 'reset-entry', f'(entered?) in Zeile {node.line} im Körper eines reset-when')
        for form in facts.notes.get('every-whens', []):
            if any(lies_in(node.path, e.path) for e in form.items[2:]):
                leave_open(facts, 'slower-entry', f'(entered?) in Zeile {node.line} im Körper eines every-when')
    for item in node.items[1:]:
        scan(item, scope, owner, facts)
```

```fuga clean value=5,5
(let [entered? (fn [] 5)]
  (entered?))
```

```fuga clean value=4,4
(let [entered? (fn [x] (* x 2))]
  (entered? 2))
```

```fuga clean open=signatures
(let [entered? true]
  (entered?))
```

Weil der Prüfer einen solchen Aufruf nicht aufschreibt, hält das Modell auch im Körper eines `reset-when` nicht an:

```fuga clean value=5,5
(let [entered? (fn [] 5)]
  (reset-when false (entered?)))
```

![[NR-31]]

```fuga finding=W-ZUSTAND-03@1 open=signatures
(entered? (prev 1 0))
```

```fuga clean open=signatures
(if true 1 (entered? 5))
```

## Der Wert

![[ENTER-01]]

## Kontext

![[ENTER-02]]

## Oberste Ebene

![[ENTER-03]]

## Das Bit

![[ENTER-04]]

![[NR-19]]

![[ENTER-05]]

## Wozu

Was beim Eintritt geschehen soll, schreibt man mit `(entered?)` (E7). `:on-enter :reset` steht für `(reset-when (entered?) k)` (kern 1.2). Die Umschreibung selbst löst das Modell noch nicht auf (Kasten `rewrites` in [[40-state]]); die ausgeschriebene Form rechnet es. Ein Zähler, der bei jedem Eintritt in seinen Zweig von vorn beginnt; der Zweig pausiert im zweiten Tick:

```fuga clean value=1,0,1,2
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (reset-when (entered?)
        (let [n (+ (prev n 0) 1)] n))
      0))
```

Ein `every-when` läuft nach einem erneuten Eintritt erst wieder, wenn seine Bedingung wahr ist ([[EVERY-05]]). Soll sein Körper bei jedem Eintritt laufen, steht `(entered?)` in der Bedingung:

```fuga clean value=1,0,3,3
(let [t (+ (prev t 0) 1)
      an (not (= t 2))]
  (if an
      (every-when (entered?) t)
      0))
```

In der Bedingung steht `(entered?)` nicht im Körper; es liest den Kontext, in dem die Form steht.

## Was das Modell noch nicht enthält

### Andere Kontexte

> [!missing] match-entry
> Ein Zweig von `match` ist ein Kontext wie ein Zweig von `if` (kern 4.4 Nr. 1); derselbe Zweig mit anderem Payload ist kein Eintritt (kern 4.4 Nr. 2). Das Modell kennt `match` noch nicht.

```fuga clean open=library
(let [p 1]
  (match p
    (1 (entered?))
    (_ false)))
```

> [!missing] element-entry
> Der Körper eines Elements von `for-each` ist ein Kontext (kern 4.4 Nr. 1); ein neuer Schlüssel oder Index ist ein Eintritt, auf der GPU eine neue Generation des Platzes (kern 4.4 Nr. 2). Das Modell kennt `for-each` noch nicht.

```fuga clean open=library
(for-each [p [1 2 3]]
  (entered?))
```

> [!missing] operator-entry
> Für einen Operator ist der Kontext die Aufrufstelle (kern 4.4 Nr. 1): `(entered?)` im Körper sagt, ob der Aufruf eintritt. Ein eigener Zweig mit `(entered?)` gibt dem Operator Zustand (kern 3 Nr. 1). Das Modell kennt kein `defop`.

```fuga clean open=library
(defop frisch [] -> Bool
  (entered?))
(frisch)
```

> [!missing] delegate-entry
> Für einen Delegate ist der Kontext der Ort, an dem er steht, nicht der, an dem er aufgerufen wird (kern 4.4 Nr. 1, kern 3 Nr. 4). In einem eigenen Zweig ist `(entered?)` dort nicht erlaubt ([[ENTER-05]]), aber welchen Code der Prüfer dann meldet, ist nicht entschieden: kern 9.1 nennt keinen, die Probe F50 erwartet E-REIN-04, und [[FN-02]] gibt für Zustand in einem `fn` E-REIN-01. Das Modell hält deshalb an, wo `(entered?)` in einem eigenen Zweig eines `fn` steht ([[50-fn]]); liest ein `fn` es außerhalb eines eigenen Zweigs, hält es beim Kasten `context` in [[50-fn]] an. Beispiele stehen bei ENTER-05.

> [!missing] texel-entry
> In einem eigenen Zweig eines Texel-Operators ist `(entered?)` nicht erlaubt ([[ENTER-05]]). Das Modell kennt weder Raster noch Lifting.

### Swap und `:resume`

> [!missing] swap-entry
> Auf oberster Ebene ist `(entered?)` auch für neu eingespielten Code wahr (kern 4.4 Nr. 4). Was ein Swap als Eintritt zählt, regelt E16 Regel 6: Ein zugeordneter Kontext tritt nicht ein, ein neuer tritt ein, und einer, der aus der Ablage zurückkommt, tritt ein wie ein Zweig, der inaktiv war. Das Modell kennt keinen Swap; ein Lauf hat eine Fassung des Programms.

> [!missing] resume-entry
> Nach `:resume` ist `(entered?)` auf oberster Ebene nicht wahr (kern 4.4 Nr. 4). Das Modell kennt weder `:resume` noch Snapshots; jeder Lauf beginnt mit leeren Zellen.

### `reset-when` und langsamere Kontexte

> [!missing] reset-entry
> Ein `reset-when` um einen Kontext löscht dessen Vorgeschichte; innerhalb ist es durchsichtig (kern 4.4 Nr. 3). Das Modell enthält den Satz noch nicht: Steht `(entered?)` im Körper eines `reset-when`, ist das Programm nicht bestimmt, auch wo der Satz es bestimmt.

```fuga clean open=reset-entry
(reset-when false (entered?))
```

```fuga clean open=reset-entry
(reset-when true
  (if true (entered?) false))
```

> [!missing] slower-entry
> In einem langsameren Kontext gilt der Eintritt bis zur nächsten Aktivierung des Lesers (kern 4.4 Nr. 3); für `every-when` sagt E14: "`(entered?)` ist durchsichtig und gehalten bis zum nächsten Lauf". Das Modell enthält den Satz noch nicht: Steht `(entered?)` im Körper eines `every-when`, ist das Programm nicht bestimmt.

```fuga clean open=slower-entry
(every-when true (entered?))
```

```fuga clean open=slower-entry
(every-when false
  (if true (entered?) false))
```

In der Bedingung eines `reset-when` oder `every-when` rechnet das Modell, wie die Beispiele unter "Wozu" zeigen.

### Fehlende Werte

> [!missing] missing-value-entry
> Ein Tick, in dem ein Zweig nur deshalb nicht lief, weil ein Wert fehlte, zählt für `(entered?)` nicht: Läuft danach derselbe Zweig weiter, gibt es keinen Eintritt (`ne-abschluss.md` 5.2b Regel 5). Das Modell kennt keinen Ausdruck ohne Wert; wo einer scheitern könnte, hält es vorher an.

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(entered?)
```
