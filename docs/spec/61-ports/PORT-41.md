---
type: rule
id: PORT-41
title: "Ein Control nur mit :latest oder :interpolated"
status: decided
decisions:
  - "[[ADR-0099]]"
implementation: "noch keine: `:read :all` an einem Control meldet die Signatur von `control` und `port`, und die kennt das Modell nicht; `reading_stops` und `all_from_show` in [[61-ports]] halten dort am Kasten `signatures` in [[20-expressions]] an"
---
# PORT-41 Ein Control nur mit `:latest` oder `:interpolated`

> Ein Control liest man nur mit `:latest` oder `:interpolated`, auch über `(port show c)` und über einen Eingang mit `:from show`.

Aus F5, Antwort 2 ([[ADR-0099]], ohne Karte; beantwortet [[NR-75]]): E15 nennt die Lese-Arten eines Control in einer eigenen Klammer ([[PORT-25]]) und lässt `:all` dort weg. Wer jede Stellung eines Faders braucht, liest mit `:interpolated`. Einen eigenen Code gibt der Satz nicht: `:read :all` an einem Control ist eine Lese-Art, die es dort nicht gibt, und die meldet die Signatur von `control` und `port` wie jede andere (Abschnitt „Eine Lese-Art, die es nicht gibt“ in [[61-ports]]). Die Signaturen kennt das Modell nicht; dort hält es an.

```fuga open=signatures
(Control helligkeit :default 0.5)
(control helligkeit :read :all)
```

```fuga open=signatures
(Control helligkeit :default 0.5)
(count (port show helligkeit :read :all))
```

Ebenso ohne `:default`, wo der Control den Typ hat, den ihm seine Leser geben ([[SRC-29]]):

```fuga open=signatures
(Control helligkeit)
(count (port show helligkeit :read :all))
```

```fuga open=signatures
(Control helligkeit :default 0.5)
(defisland licht :tick 60 :in [(helligkeit Float :from show :read :all)] (count helligkeit))
```

Mit `:latest` liest ein Control, wie [[PORT-25]] es nennt; vor der ersten Nachricht aus `show` gilt der `:default` ([[PORT-29]]):

```fuga clean value=0.5,0.5,0.5
(Control helligkeit :default 0.5)
(control helligkeit :read :latest)
```
