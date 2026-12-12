---
type: rule
id: EFFECT-05
title: "for-each über Wirkungen"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "`unit_kind_of_for_each` unten gibt dem Prüfer den Typ eines `for-each` für [[LET-12]]; den Wert `Unit` gibt ihm das Modell in `result_of` ([[EACH-03]])"
---
# EFFECT-05 `for-each` über Wirkungen

> Hat der Körper eines `for-each` den Typ `Unit`, hat der `for-each` den Typ `Unit`.

Aus F2, Antwort A ([[ADR-0041]]), als Satz N2. kern 5.2 sagt: "Das Ergebnis ist der Wert des Körpers pro Element (E2)." (Nr. 1), über einen Pool "Ergebnis mit gleicher Belegung" (Nr. 4) und "Über eine `Seq` entsteht wieder eine `Seq`" (Nr. 5). Für einen Körper vom Typ `Unit` gilt stattdessen dieser Satz: Der `for-each` hat dann selbst den Typ `Unit`. So darf er vor dem letzten Ausdruck eines Körpers stehen ([[LET-12]]) und im Körper eines `when`, das nach K4 nur `Unit` nimmt. Für jeden anderen Körper bleibt es bei kern 5.2.

Nach dem Satz sendet das Programm in jedem Tick 1, 2 und 3 an `p` ([[EFFECT-16]]). Das Modell hält am Ziel `p` an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(for-each [x [1 2 3]]
  (send x -> p))
```

Im Körper eines `when` ist der `for-each` gültig, wie die Karte zu F2 sagt. Das Modell hält am Ziel `p` an:

```fuga clean open=main-ports
(let [neu true
      xs [1 2]]
  (when neu
    (for-each [x xs] (send x -> p))))
```

Aus 35-speichern, gekürzt: ein `for-each` über Wirkungen vor dem letzten Ausdruck. Sein Körper, ein `send`, hat den Typ `Unit` ([[LET-12]]); nach dem Satz hat der `for-each` ihn auch, und das Programm bleibt, wie es ist. Das Modell hält an `WriteImage` an (Kasten `library` in [[20-expressions]]), an den beiden `port` (Kasten `sources` in [[61-ports]]), am Ziel `files` und an `output` (Kästen `main-ports` und `outputs` in [[62-effects]]):

```fuga clean open=library
(let [pic (port painting canvas)]
  (for-each [_ (port foto fired)]
    (send (WriteImage "out/bild.png" pic) -> files))
  (output main pic))
```

Hat der Körper nicht den Typ `Unit`, gilt kern 5.2 Nr. 1: Das Ergebnis ist der Wert des Körpers pro Element, hier 2, 4 und 6, und der `for-each` hat nicht den Typ `Unit`. Vor dem letzten Ausdruck ist er deshalb ein Fehler in Zeile 2 ([[LET-12]]):

```fuga finding=E-TYP-08@2
(let [xs [1 2 3]]
  (for-each [x xs] (* x 2))
  xs)
```

Ohne Wirkung im Körper rechnet das Modell das Programm. Hier hat der Körper den Typ `Unit`, nach dem Satz also auch der `for-each`, und er darf vor dem letzten Ausdruck stehen:

```fuga clean value=[1|2]
(let [xs [1 2]]
  (for-each [x xs] (nothing))
  xs)
```

Der Wert des `for-each` ist dann der einzige Wert von `Unit`, im Beispiel `()`:

```fuga clean value=()
(for-each [x [1 2]] (nothing))
```

Ebenso über eine `Seq` und über einen Pool, wo sonst kern 5.2 Nr. 5 und Nr. 4 gälten:

```fuga clean value=()
(for-each [i (range 2)] (nothing))
```

```fuga clean value=()
(for-each [p (pool Int :capacity 2 :domain :cpu :init (fn [i] i))] (nothing))
```

Über einer leeren Sammlung läuft der Körper nie. Dass er nicht den Typ `Unit` hat, sieht das Modell dann nur an einer Zahl, einem Wahrheitswert oder einer Liste, die dasteht, am Aufruf eines der Operatoren aus [[20-expressions]] und an einem Element, dessen Art seine Sammlung zeigt:

```fuga clean value=[]
(for-each [x (list Int)] 0)
```

Sonst hält es an, auch wo der Körper sichtbar den Typ `Unit` hat (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(for-each [x (list Int)] (nothing))
```

## Modell

Der Prüfer liest den Typ eines `for-each` am letzten Ausdruck seines Körpers: Hat der den Typ `Unit`, hat ihn der `for-each` auch, sonst ist sein Ergebnis eine Sammlung ([[EACH-03]]); wo der Prüfer es am Körper nicht sagen kann, kann er es am `for-each` auch nicht ([[LET-12]]). Den Wert `Unit` gibt das Modell dem `for-each` beim Rechnen ([[EACH-03]]).

```python
def unit_kind_of_for_each(node, facts, seen):
    """A for-each has the type Unit where the last expression of its body has it; otherwise its result is a collection (EACH-03)."""
    if not is_call(node) or node.items[0].text != 'for-each' or each_parts(node) is None:
        return None
    return unit_kind(each_parts(node)[2][-1], facts, seen)


UNIT_KINDS.append(unit_kind_of_for_each)
```
