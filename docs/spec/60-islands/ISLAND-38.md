---
type: rule
id: ISLAND-38
title: "Was Zustand aus Nachrichten von außen rechnet"
status: decided
decisions:
  - "[[ADR-0106]]"
implementation: "`outside_state`, `outside_events`, `reads_outside` und `cell_bindings` in [[61-ports]]"
---
# ISLAND-38 Was Zustand aus Nachrichten von außen rechnet

> Ein Ausdruck rechnet Zustand aus Nachrichten von außen, wenn er Events aus einer Quelle liest, die weder eine Island des Programms noch `show` noch ein `Trigger` ist, auch über einen Aufruf, und in der Bindung eines Namens steht, dessen Zelle ein `prev` liest.

Aus N3 ([[ADR-0106]], ohne Karte). kern 7 Nr. 11 sagt „Nachrichten von außen“, und W5 Regel 4 meint „Protokolle, Geräte-Dialoge, Sitzungen“. Quellen von außen sind damit Geräte und die übrigen Deklarationen wie `WebSocket`, `OscIn` oder `Tracker`; ein `Control` liefert keine Events, und ein `Trigger` ist ein Knopf: Was er auslöst, kommt im nächsten Bild an. Events liest ein Ausdruck, an dem sie in die Rechnung kommen: `(port q n)` an einer solchen Quelle, der Name eines Eingangs mit `:from` an einer, oder ein Name, den ein `let` an einen solchen Wert bindet; ein Ausdruck um ihn herum, etwa das `count`, zählt nicht noch einmal. Ein Parameter ist keine solche Stelle: Dort kommen die Events am Argument des Aufrufs in die Rechnung. „Auch über einen Aufruf“ heißt wie bei [[EVERY-11]]: über einen aufgerufenen Operator oder eine Funktion, die Events liest oder einfängt.

Events ohne Zelle: Kein `prev` liest einen Namen, in dessen Bindung das Lesen steht.

```fuga clean value=0,0,0,0
(Pen stift)
(count (port stift pen))
```

Events einer Island des Programms kommen nicht von außen:

```fuga clean value=0,2,4,6
(Pen stift)
(defisland licht :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [s (fold (prev s 0) (port licht e) (fn [a k] (+ a k)))] s)
```

Auch nicht über einen Eingang, hier in einer Island im Bildtakt:

```fuga clean value=0,0,2,4
(Pen stift)
(defisland licht :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland bild :tick :display :in [(e (Events Int) :from licht)] :out [(summe Int :init 0)]
  (let [s (+ (prev s 0) (count e))] (send s -> summe)))
(port bild summe)
```

Eine Zelle ohne Events:

```fuga clean value=1,2,3,4
(Pen stift)
(let [n (+ (prev n 0) 1)] n)
```

Ein Name, den ein `let` an die Events bindet, liest sie dort, wo er steht, in Zeile 3:

```fuga finding=W-HINWEIS-20@3 value=0,0,0,0
(Pen stift)
(let [es (port stift pen)
      s (+ (prev s 0) (count es))]
  s)
```

Ein Name, den ein `let` an ein `match` bindet, dessen Zweige die Events geben, liest sie ebenso, in Zeile 4:

```fuga finding=W-HINWEIS-20@4 value=0,0,0,0
(Pen stift)
(defenum Phase (A) (B))
(let [es (match (A) ((A) (port stift pen)) ((B) (port stift pen)))
      s (+ (prev s 0) (count es))]
  s)
```

Ein Zweig, der die Events gibt, genügt, auch wenn das Modell es dem anderen nicht ansieht (dazu die letzten Beispiele); bei einem `if` steht der Hinweis in Zeile 3:

```fuga finding=W-HINWEIS-20@3 value=0,0,0,0
(Pen stift)
(let [es (if true (port stift pen) (let [a 1] (port stift pen)))
      s (+ (prev s 0) (count es))]
  s)
```

und bei einem `match` in Zeile 5:

```fuga finding=W-HINWEIS-20@5 value=0,0,0,0
(Pen stift)
(defenum Phase (A) (B))
(let [es (match (A) ((A) (port stift pen))
                    ((B) (let [a 1] (port stift pen))))
      s (+ (prev s 0) (count es))]
  s)
```

Über den Aufruf einer Funktion, die die Events liest:

```fuga finding=W-HINWEIS-20@3 value=0,0,0,0
(Pen stift)
(let [lies (fn [] (port stift pen))
      s (+ (prev s 0) (count (lies)))]
  s)
```

Über einen Operator, der die Events gibt; danach hält das Modell an, weil es den Typ `PenEvent` in einer Signatur nicht kennt (Kasten `library` in [[73-library]]):

```fuga finding=W-HINWEIS-20@4 open=library
(Pen stift)
(defop lies [] -> (Events PenEvent) (port stift pen))
(let [es (lies)
      s (+ (prev s 0) (count es))]
  s)
```

Fängt eine Funktion einen solchen Namen ein, liest ihr Aufruf die Events, in Zeile 5:

```fuga finding=W-HINWEIS-20@5 open=library
(Pen stift)
(defop lies [] -> (Events PenEvent) (port stift pen))
(let [es (lies)
      f (fn [] es)
      s (+ (prev s 0) (count (f)))]
  s)
```

Wo ein `let` einen Namen an einen Aufruf bindet, der Events bekommt, sieht das Modell nicht, ob sein Wert Events sind, und hält an (Kasten `signatures` in [[20-expressions]]):

```fuga open=signatures
(Pen stift)
(let [f (fn [x] x)
      es (f (port stift pen))
      s (+ (prev s 0) (count es))]
  s)
```

Ebenso, wo eine andere Form die Events umgibt, etwa ein `let`:

```fuga open=signatures
(Pen stift)
(let [es (let [a 1] (port stift pen))
      s (+ (prev s 0) (count es))]
  s)
```

Ebenso, wo der Name an den Aufruf einer Funktion gebunden ist, die Events liest:

```fuga open=signatures
(Pen stift)
(let [lies (fn [] (port stift pen))
      es (lies)
      s (+ (prev s 0) (count es))]
  s)
```

und wo eine Funktion einen Namen einfängt, dem das Modell es nicht ansieht:

```fuga open=signatures
(Pen stift)
(let [g (fn [x] x)
      es (g (port stift pen))
      f (fn [] es)
      s (+ (prev s 0) (count (f)))]
  s)
```

Ein Sender, den es nicht gibt, und eine Island, deren Kopf einen Fehler hat, sind keine Quellen von außen; sie gelten wie ein Loch ([[FIND-12]]):

```fuga finding=E-PORT-03@2
(Pen stift)
(defisland welt :tick 60 :in [(p (Events Int) :from nix)]
  (let [s (if true (+ (prev s 0) (count p)) 1)] (nothing)))
```

```fuga finding=E-FORM-03@2
(Pen stift)
(defisland quelle :tick 60 :tick 60 :out [(p (Events Int))] (nothing))
(defisland welt :tick 60 :in [(p (Events Int) :from quelle)]
  (let [s (if true (+ (prev s 0) (count p)) 1)] (nothing)))
```

Trägt ein Gerät den Namen einer Island, ist der Name eine Island des Programms:

```fuga finding=E-NAME-02@2
(Pen x)
(defisland x :tick 60 :out [(p (Events Int))] (nothing))
(let [s (if true (+ (prev s 0) (count (port x p))) 1)] s)
```
