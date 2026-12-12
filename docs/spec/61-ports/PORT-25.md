---
type: rule
id: PORT-25
title: "Ein Control lesen"
status: decided
source: "korpus/befunde.md E15"
decisions:
  - "[[ADR-0056]]"
implementation: "`eval_control` in [[PORT-26]]: Ein Control liest wie ein Port mit `:latest`; `:read :interpolated` hält am Kasten `library` (`how_read` in [[61-ports]])"
---
# PORT-25 Ein Control lesen

> Ein Control zu lesen ist Port-Lesen (`:latest`, mindestens ein eigener Tick später; `:interpolated` für Zahlen).

Wortgleich aus E15, wie [[ADR-0056]] es unter Z1 zitiert (kern 7 Nr. 8). Woraus gelesen wird, sagt [[PORT-26]]; was vor der ersten Nachricht aus `show` gilt, [[PORT-29]]. `:interpolated` hält am Kasten `library`.

Der Fader steht beim Start auf 0.3, und `show` gibt das von ihrem Tick 0 an weiter; `main` liest es einen eigenen Tick später:

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (control helligkeit)'''
>>> island_values(text, 'main', 3, faders={'helligkeit': {0: 0.3}})
[0.800000011920929, 0.30000001192092896, 0.30000001192092896]
```

```fuga clean open=library
(Control helligkeit :default 0.8)
(control helligkeit :read :interpolated)
```
