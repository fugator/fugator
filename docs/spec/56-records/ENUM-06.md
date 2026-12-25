---
type: rule
id: ENUM-06
title: "Ein Keyword im Payload"
status: interpretation
source: "Auslegung von K1 Regel 2 und Regel 7 in `kern.md` 10.2: im Payload stehen nur positionelle Argumente, und vor deren Ende ist ein Keyword ein Wert"
implementation: "`build_case` in [[56-records]], `type_some` in [[LIB-44]]"
---
# ENUM-06 Ein Keyword im Payload

> Ein Keyword im Aufruf eines Enum-Falls ist ein Wert wie jedes andere Argument, nie der Name eines Teils.

Kein entschiedener Satz sagt das von einem Fall. [[DEFOP-25]] sagt: „Nach den positionellen Argumenten ist jedes Keyword ein Parametername; davor ist es ein Wert“, und meint die Signatur eines Operators. [[ENUM-05]] sagt: „Der Payload eines Enum-Falls ist positionell“. Ein Fall hat also nur positionelle Teile, wie `=` nur positionelle Parameter hat, und ein Keyword steht dort immer davor. „Ein Keyword in einer Argumentliste ist immer ein Parametername“ steht unter K1 als geprüft und verworfen.

```fuga clean value=:rot
(defenum Licht (Auf (farbe Keyword)) (Aus))
(match (Auf :rot)
  ((Auf f) f)
  ((Aus) :aus))
```
```fuga clean value=:rot
(let [o (Some :rot)] (or-else o :weiss))
```

Hinter einem Namen war es schon so; beide Male ist es derselbe Wert:

```fuga clean value=true
(defenum Licht (Auf (farbe Keyword)) (Aus))
(let [f :rot] (= (Auf f) (Auf :rot)))
```

Hat der Teil einen anderen Typ, passt das Keyword nicht, wie jeder falsche Wert ([[TYPE-05]]):

```fuga finding=E-TYP-09@2
(defenum Form (Kreis (r Float)) (Punkt))
(let [f (Kreis :r)] 1)
```

Wer jeden Teil nach Namen schreibt, schreibt doppelt so viele Argumente, wie der Fall Teile hat, und das bleibt `E-AUFRUF-02`:

```fuga finding=E-AUFRUF-02@2
(defenum Form (Kreis (r Float)) (Punkt))
(let [f (Kreis :r 2.0)] 1)
```
```fuga finding=E-AUFRUF-02@1
(let [o (Some :value 1)] 1)
```

Der Preis: Wer nach Namen schreibt und dabei die Hälfte der Teile vergisst, trifft die Zahl. Meist meldet der Prüfer dann den falschen Typ am Keyword. Sind die Teile selbst Keywords, meldet er nichts, und der Fall hat einen Wert, den niemand meinte:

```fuga finding=E-TYP-09@2
(defenum Tree (Leaf) (Branch (len Float) (turn Float)))
(let [t (Branch :len 1.0)] 1)
```
```fuga clean value=:farbe
(defenum Licht (Auf (farbe Keyword) (art Keyword)) (Aus))
(match (Auf :farbe :rot)
  ((Auf farbe art) farbe)
  ((Aus) :aus))
```

So ist es auch an einem Operator mit zwei positionellen Parametern vom Typ `Keyword`. K1 kennt den Preis: „Ein Parameter, der ein Keyword erwartet, nennt die erlaubte Menge, damit ein vergessenes Argument auffällt.“ Eine solche Menge gibt es noch nicht.

Die andere Lesart: Ein Keyword, das im Aufruf eines Falls dasteht, ist ein Name und damit ein Fehler. So rechnete die Probe (`enum_payload` in `probe/v2/fuga_check.py`), und das Modell bis hierher. Dann wäre `(Auf :rot)` `E-AUFRUF-02`, und man schriebe `(let [f :rot] (Auf f))`.
