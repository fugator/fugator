---
type: rule
id: FADE-11
title: "`_` trifft den Rest"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`matched` in [[58-match]], gerufen von `eval_xfade` in [[63-transitions]]"
---
# FADE-11 `_` trifft den Rest

> `_` als ganzes Muster eines Zweigs von `xfade` trifft jeden Fall, den kein Zweig davor trifft.

Aus P2 ([[ADR-0070]]), wie `_` in einem `match` ([[MATCH-02]]):

```fuga clean value=1.0,1.0,3.0,3.0,3.0
(defenum Drei (A) (B) (C))
(let [t (+ (prev t 0) 1)
      d (if (< t 3) (A) (if (< t 5) (B) (C)))]
  (xfade d ((A) 1.0) (_ 3.0)))
```

Ein Name als ganzes Muster bindet bei `match` den ganzen Wert; bei `xfade` können mehrere Einträge den Zweig treffen, und ein Name als ganzes Muster ist ein Fehler ([[FADE-49]]).
