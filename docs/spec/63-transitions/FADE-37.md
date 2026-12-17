---
type: rule
id: FADE-37
title: "`xfade` in einem `fn`"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "folgt aus `fade_cells` in [[FADE-30]]: ohne `:time` und ohne `:inactive :reset` nennt es keine Zelle"
---
# FADE-37 `xfade` in einem `fn`

> `xfade` ohne `:time` und mit `:inactive :freeze` darf in einem `fn` stehen.

Z5 ([[ADR-0070]]), aus F1 A und kern 1.2: Die Umschreibung hat keine Zelle ([[FN-02]]).

```fuga clean value=1.0,1.0,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (let [f (fn [x] (xfade x :inactive :freeze ((Hell) 1.0) ((Dunkel) 0.25)))]
    (f l)))
```

Mit `:time` hat es Zustand ([[FADE-30]]), mit `:inactive :reset` ebenso ([[FADE-25]]).
