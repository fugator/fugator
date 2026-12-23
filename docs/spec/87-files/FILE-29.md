---
type: rule
id: FILE-29
title: "Füllen oder verzerren"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`fitted` in [[DEVICE-36]], `on_the_target` in [[FILE-28]]"
---
# FILE-29 Füllen oder verzerren

> `:fit :cover` und `:fit :stretch` an der Deklaration füllen stattdessen, mit abgeschnittenem Rand oder verzerrt.

Satz N29 zu F8 ([[ADR-0133]]). Zu Karte 8. Der Film von 1920 × 1080 in 1920 × 1200: Mit `:cover` ist er 2133⅓ Pixel breit, und links und rechts fehlen je 96 seiner Spalten; mit `:stretch` ist er um ein Neuntel höher.

```pycon
>>> fitted((1920, 1080), (1920, 1200), ':cover')
(-106.66666666666674, 0.0, 2133.3333333333335, 1200.0)
>>> round(106.6667 / 2133.3333 * 1920)
96
>>> fitted((1920, 1080), (1920, 1200), ':stretch')
(0.0, 0.0, 1920.0, 1200.0)
```

Ein Logo von 1 × 1 auf einer Leinwand von 3 × 1 füllt sie mit beiden ganz, ohne Angabe nicht ([[FILE-28]]):

```pycon
>>> def logo(fit):
...     return pictures(f'''(Image logo :file "logo.png"{fit})
... (texture logo)
... ;; @ 0 logo (Image :size 1 1)''', 1, (3, 1))
>>> logo(' :fit :cover'), logo(' :fit :stretch'), logo(' :fit :contain')
([1.0], [1.0], [[None, 1.0, None]])
```
