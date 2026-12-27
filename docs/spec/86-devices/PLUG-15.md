---
type: rule
id: PLUG-15
title: "Ein Mikrofon, von dem nichts mehr kommt"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Was von einem Mikrofon kommt, weiß der Host; ein Drehbuch schreibt `:gone`"
---
# PLUG-15 Ein Mikrofon, von dem nichts mehr kommt

> Kommt von einem Gerät der Art `AudioIn` drei Sekunden lang nichts, auch keine Stille, ist es nicht mehr da.

Zu #823, Punkt 7 ([[ADR-0176]]). Ein Mikrofon schickt immer etwas, auch wenn niemand spricht. Der Klang mancher Rechner kommt über einen eigenen Dienst; endet der, kommt nichts mehr, und niemand sagt es dem Programm. Nach drei Sekunden ist das Gerät darum verschwunden wie eines, das jemand abzieht: `ok?` ist falsch und `level` 0.0 ([[DEVICE-43]]). Der Host versucht weiter, es zu öffnen.

```fuga clean value=true,true,false
(AudioIn mic)
(ok? mic)
;; @ 1 mic level 0.5
;; @ 2 mic :gone
```

```fuga clean value=0.0,0.5,0.0
(AudioIn mic)
(port mic level)
;; @ 1 mic level 0.5
;; @ 2 mic :gone
```

Ein kürzeres `:timeout` macht nur `ok?` früher falsch ([[DEVICE-45]]).
