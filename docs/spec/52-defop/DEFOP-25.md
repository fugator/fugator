---
type: rule
id: DEFOP-25
title: "Was ein Paar ist, sagt die Signatur"
status: decided
source: "K1 Regel 2, Satz 2"
decisions:
  - "[[ADR-0063]]"
implementation: "`call_with` in [[54-types]] und `call_parts` in [[64-collections]]"
---
# DEFOP-25 Was ein Paar ist, sagt die Signatur

> Was ein Paar ist, sagt die Signatur: Nach den positionellen Argumenten ist jedes Keyword ein Parametername; davor ist es ein Wert (`(= l.betrieb :closed)`, `(tonemap pic :aces)`).

Z1.17 ([[ADR-0063]]). Hier ist `:closed` ein Wert, denn `=` hat nur positionelle Parameter ([[DEFOP-26]]); der Wert ist true:

```fuga clean value=true
(defrecord Lage (betrieb Keyword))
(let [l (Lage :betrieb :closed)] (= l.betrieb :closed))
```

Nach dem positionellen Argument ist `:modus` ein Parametername, und `:hart` sein Wert; der Wert ist 1.0:

```fuga clean value=1.0
(defop stufe [(x Float) :modus (modus Keyword :default :weich)] -> Float x)
(stufe 1.0 :modus :hart)
```

Ebenso bei einem Operator der Bibliothek: `fold` hat drei positionelle Parameter, und der erste, `:leise`, ist der Startwert:

```fuga clean value=:leise
(fold :leise [1 2] (fn [stand x] stand))
```

`tonemap` gehört der Bibliothek; daran hält das Modell an (Kasten `library` in [[20-expressions]]).
