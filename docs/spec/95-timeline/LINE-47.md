---
type: rule
id: LINE-47
title: "Was hinter :else steht"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`:else` ist ein Argument der Form wie jedes andere"
---
# LINE-47 Was hinter :else steht

> Was hinter diesem `:else` steht, rechnet in jedem Tick, und fehlt sein Wert, fehlt der der Form.

Aus dem Dokument des Pakets ([[ADR-0195]]). Es ist ein Argument wie an `xfade` und kein Zweig, denn eine Blende braucht es auch dort, wo ein `Clip` gilt ([[LINE-48]]). Ein Zähler darin zählt also immer:

```fuga clean value=5.0,5.0,3.0,4.0
(Timeline stueck (Track licht (Clip (fn [t] 5.0) 0:00 :until 0:02)))
(let [n (+ (prev n -1) 1)]
  (track stueck.licht (seconds n) :else (let [z (+ (prev z 0.0) 1.0)] z)))
```

Scheitert es, fehlt der Wert auch dort, wo ein `Clip` gilt:

```fuga finding=W-HINWEIS-30@2 effects=-,-,1.0->p
(Timeline stueck (Track licht (Clip (fn [t] 1.0) 0:00)))
(let [n (+ (prev n -1) 1) x (if (< n 2) (raise "leer") 0.0)]
  (send (track stueck.licht (seconds n) :else x) -> p))
```
