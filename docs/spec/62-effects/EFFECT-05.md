---
type: rule
id: EFFECT-05
title: "for-each über Wirkungen"
status: decided
decisions:
  - "[[ADR-0041]]"
implementation: "`unit_kind_of_for_each` unten gibt dem Prüfer den Typ eines `for-each` für [[LET-12]]; den Wert `Unit` gibt ihm das Modell in `result_of` ([[EACH-03]])"
---
# EFFECT-05 `for-each` über Wirkungen

> Hat der Körper eines `for-each` den Typ `Unit`, hat der `for-each` den Typ `Unit`.

Aus F2, Antwort A ([[ADR-0041]]), als Satz N2. kern 5.2 sagt: "Das Ergebnis ist der Wert des Körpers pro Element (E2)." (Nr. 1), über einen Pool "Ergebnis mit gleicher Belegung" (Nr. 4) und "Über eine `Seq` entsteht wieder eine `Seq`" (Nr. 5). Für einen Körper vom Typ `Unit` gilt stattdessen dieser Satz: Der `for-each` hat dann selbst den Typ `Unit`. So darf er vor dem letzten Ausdruck eines Körpers stehen ([[LET-12]]) und im Körper eines `when`, das nach K4 nur `Unit` nimmt. Für jeden anderen Körper bleibt es bei kern 5.2.

Nach dem Satz sendet das Programm in jedem Tick 1, 2 und 3 an `p` ([[EFFECT-16]]); `p` ist ein Ausgang von `main` ([[PORT-32]]):

```fuga clean value=() effects=1->p;2->p;3->p
(for-each [x [1 2 3]]
  (send x -> p))
```

Im Körper eines `when` ist der `for-each` gültig, wie die Karte zu F2 sagt:

```fuga clean value=() effects=1->p;2->p
(let [neu true
      xs [1 2]]
  (when neu
    (for-each [x xs] (send x -> p))))
```

Aus 35-speichern, gekürzt und mit einem Trigger und einem Bild des Programms statt der beiden Ports: ein `for-each` über Wirkungen vor dem letzten Ausdruck. Sein Körper, ein `send`, hat den Typ `Unit` ([[LET-12]]); nach dem Satz hat der `for-each` ihn auch, und das Programm bleibt, wie es ist. Im ersten Tick ist noch kein Event da; `files` ist hier ein Ausgang von `main` ([[PORT-32]]), in eine Datei schreibt erst ein `Folder` ([[FILE-88]]):

```fuga clean value=() effects=2x1[1.0;1.0]->main size=2x1
(Trigger foto)
(let [pic (generate (rel 1.0) (fn [p] 1.0))]
  (for-each [_ (port show foto)]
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

Über einer leeren Sammlung läuft der Körper nie. Seinen Typ liest der Prüfer trotzdem am Text ([[54-types]]): Hier ist er ein `Int`, und das Ergebnis ist eine leere Liste:

```fuga clean value=[]
(for-each [x (list Int)] 0)
```

Hier ist er `Unit`, und der Wert ist `()`:

```fuga clean value=()
(for-each [x (list Int)] (nothing))
```

Steht der Typ des Körpers erst später fest, weil er eine Funktion aufruft, deren Typ erst ihr Aufruf festlegt, gilt der Satz ebenso; als Bedingung eines `if`, die ein `Bool` ist, ist der `for-each` dann ein Fehler ([[IF-04]]):

```fuga finding=E-TYP-09@2
(let [g (fn [q] (nothing))]
  (if (for-each [q [1 2]] (g q)) 1 2))
```

Auch wo erst der Zweig sagt, dass der Körper Unit gibt:

```fuga clean value=()
(for-each [x [1 2]]
  (match (Some x)
    ((Some y) (send y -> aus))
    ((None) (send 0 -> aus))))
```

## Modell

Der Prüfer liest den Typ eines `for-each` am letzten Ausdruck seines Körpers: Hat der den Typ `Unit`, hat ihn der `for-each` auch, sonst ist sein Ergebnis eine Sammlung ([[EACH-03]]). Den Wert `Unit` gibt das Modell dem `for-each` beim Rechnen ([[EACH-03]]).

