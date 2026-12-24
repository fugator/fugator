---
type: rule
id: MATCH-11
title: "Auswahl mit und ohne Blende"
status: decided
source: "kern 10.2 K3"
decisions:
  - "[[ADR-0070]]"
implementation: "`eval_match` in [[58-match]] und `eval_xfade` in [[63-transitions]]; eine eigene Form für eine Auswahl kennt das Modell nicht"
---
# MATCH-11 Auswahl mit und ohne Blende

> Auswahl ohne Blende ist `match`, mit Blende `xfade`.

Aus Z1.13 des Pakets Übergänge ([[ADR-0070]]), wortgleich aus K3 (kern 10.2), das `switch` als Form verwirft. Auswahl heißt hier: nach dem Fall eines Werts; nach Bedingungen wählen `if` und `cond` ([[COND-04]]). Ohne Blende springt der Wert im dritten Tick:

```fuga clean value=1.0,1.0,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (match l ((Hell) 1.0) ((Dunkel) 0.25)))
```

Mit Blende läuft er über vier Ticks von `main` ([[FADE-29]]):

```fuga clean value=1.0,1.0,0.8125,0.625,0.4375,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25)))
```

Ein `xfade`, dem nur ein Wert des Enums gegeben wird, wählt hart wie `match` ([[FADE-06]]):

```fuga clean value=1.0,1.0,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (xfade l ((Hell) 1.0) ((Dunkel) 0.25)))
```
