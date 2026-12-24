---
type: rule
id: ENUM-06
title: "Ein Keyword im Payload"
status: interpretation
source: "Auslegung von K1 Regel 2 und Regel 7 in `kern.md` 10.2: im Payload stehen nur positionelle Argumente, und vor deren Ende ist ein Keyword ein Wert"
diagnostic: E-AUFRUF-02
implementation: "`build_case` in [[56-records]]"
---
# ENUM-06 Ein Keyword im Payload

> Ein Keyword im Aufruf eines Enum-Falls ist ein Wert wie jedes andere Argument, nie der Name eines Teils.

Kein entschiedener Text sagt das von einem Fall. [[DEFOP-25]] sagt: „Nach den positionellen Argumenten ist jedes Keyword ein Parametername; davor ist es ein Wert“, und meint die Signatur eines Operators. [[ENUM-05]] sagt: „Der Payload eines Enum-Falls ist positionell“. Ein Fall hat also nur positionelle Teile, wie `=` nur positionelle Parameter hat, und ein Keyword steht dort immer davor. So liest das Modell auch `(Some :k)`, den Fall der Bibliothek.

```fuga clean value=:rot
(defenum Licht (Auf (farbe Keyword)) (Aus))
(match (Auf :rot)
  ((Auf f) f)
  ((Aus) :aus))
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

Wer die Teile nach Namen schreibt, schreibt doppelt so viele Argumente, wie der Fall Teile hat, und das bleibt `E-AUFRUF-02`:

```fuga finding=E-AUFRUF-02@2
(defenum Form (Kreis (r Float)) (Punkt))
(let [f (Kreis :r 2.0)] 1)
```

Wer den Satz nicht will: Ein Keyword im Aufruf eines Falls wäre dann immer ein Name und ein Fehler. Ein Fall mit einem Teil vom Typ `Keyword` ließe sich nur über einen Namen bauen, `(let [f :rot] (Auf f))`.
