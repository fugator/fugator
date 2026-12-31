---
type: rule
id: LINE-46
title: "Ohne :else"
status: decided
decisions:
  - "[[ADR-0195]]"
diagnostic: E-AUFRUF-01
implementation: "`track_typed` in [[95-timeline]]"
---
# LINE-46 Ohne :else

> Fehlt `:else` an einem `track` über einer solchen Spur, ist es `E-AUFRUF-01`.

Aus dem Dokument des Pakets ([[ADR-0195]], Karte 9): Wer die Spur liest, schreibt dazu, was in den Lücken gilt.

```fuga finding=E-AUFRUF-01@2
(Timeline stueck (Track licht (Clip (fn [t] 1.0) 0:01)))
(track stueck.licht (seconds 5.0))
```

Eine Spur aus `Key` hat nie eine Lücke ([[LINE-11]]); ein `:else` dort täte nichts und ist ein Wort, das `track` nicht kennt ([[LINE-09]]):

```fuga finding=E-AUFRUF-01@2
(Timeline stueck (Track licht (Key 0:01 1.0)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

Steht statt eines Eintrags noch ein Loch, kann beides richtig werden, und der Prüfer sagt nur, dass die Spur unfertig ist:

```fuga clean open=holes unfinished=1
(Timeline stueck (Track licht _))
[(track stueck.licht (seconds 5.0)) (track stueck.licht (seconds 5.0) :else 0.0)]
```

Dasselbe gilt für ein Loch an der Stelle der Quelle neben einem `Clip`, der rechnet:

```fuga clean open=holes unfinished=1
(Timeline stueck (Track licht (Clip _ 0:00) (Clip (fn [t] 1.0) 0:01)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

Fehlt auch die Stelle, ist nur das der Fehler ([[LINE-10]]):

```fuga finding=E-FORM-03@2
(Timeline stueck (Track licht (Clip (fn [t] 1.0) 0:01)))
(track stueck.licht)
```

```fuga clean value=1.0
(Timeline stueck (Track licht (Clip (fn [t] 1.0) 0:01)))
(track stueck.licht (seconds 5.0) :else 0.0)
```
