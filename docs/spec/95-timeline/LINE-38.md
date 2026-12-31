---
type: rule
id: LINE-38
title: "Eine Spur oder eine Quelle"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`or_a_source` in [[95-timeline]]"
---
# LINE-38 Eine Spur oder eine Quelle

> `texture` und `audio` lesen eine `Timeline`, wo hinter ihnen ein Name mit Punkt oder der Name einer `Timeline` steht und keine Bindung seinen Anfang verdeckt; sonst lesen sie eine Quelle.

Aus dem Bau des Pakets ([[ADR-0145]], Nachtrag 3). Er zieht die Grenze zwischen [[LINE-28]] und [[FILE-76]]: Wo eine `Timeline` gemeint ist, fehlt ein Teil von ihr, sonst eine Quelle:

```fuga finding=E-TIMELINE-02@3,E-TIMELINE-02@4,E-TIMELINE-02@5,E-DATEI-03@6 size=1x1
(Image titel :file "titel.png")
(Timeline stueck (Track wind (Key 0:00 0.0)))
(let [a (texture stuck.wind (seconds 0.0))
      b (audio stueck (seconds 0.0))
      c (texture titel.wind (seconds 0.0))
      d (texture stuck (seconds 0.0))]
  1)
```

Auch eine `Timeline` ohne Teile ist eine, und ohne Stelle ebenso:

```fuga finding=E-TIMELINE-02@2 size=1x1
(Timeline uhr)
(texture uhr)
```

Ein gebundener Name an `texture` meint weiter seinen Wert ([[87-files]]); daran hält das Modell an, wie bei jedem, der kein Bild einer Datei ist:

```fuga clean open=library
(Timeline stueck (Track v (Key 0:00 0.0)))
(let [stueck 1] (texture stueck.v))
```

Ein `defop` bindet nichts; heißt er wie die `Timeline`, verdeckt er sie nicht ([[87-files]]). Hier fehlt in der Spur, was `texture` liest:

```fuga finding=E-TIMELINE-02@3 size=1x1
(Timeline stueck (Track v (Key 0:00 0.0)))
(defop stueck [] -> Int 1)
(texture stueck.w (seconds 0.0))
```
