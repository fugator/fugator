---
type: rule
id: FADE-30
title: "`:time` trägt Zellen"
status: decided
decisions:
  - "[[ADR-0070]]"
---
# FADE-30 `:time` trägt Zellen

> `xfade … :time` trägt Zellen wie jeder Operator der Bibliothek mit Zustand

Aus der Tabelle zu E16 Regel 1 in `nd-abschluss.md` ([[ADR-0070]], Z1.10). In einem `fn` ist das `E-REIN-01` ([[FN-02]]):

```fuga finding=E-REIN-01@4
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (let [f (fn [x] (xfade x :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25)))]
    (f l)))
```

Ein `defop`, der es enthält, hat Zustand ([[DEFOP-19]]), und ein `reset-when` lässt die Blende neu beginnen ([[RESET-02]]): Im vierten Tick hat `(Dunkel)` danach das Gewicht 1.

```fuga clean value=1.0,1.0,0.8125,0.25,0.25,0.25
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (reset-when (= t 4) (xfade l :time 0.06666667 ((Hell) 1.0) ((Dunkel) 0.25))))
```

Im Startwert eines `prev` und hinter `:key` hat es Zustand, wo keiner stehen darf ([[PREV-09]], [[COLL-58]]):

```fuga finding=E-REIN-05@2
(defenum Look (Hell) (Dunkel))
(let [x (prev x (xfade (Hell) :time 1.0 ((Hell) 1.0) ((Dunkel) 0.25)))]
  x)
```

## Modell

Mit `:inactive :reset` steht in jedem Zweig ein `(entered?)` in einem eigenen Zweig ([[FADE-25]]); auch das ist Zustand, den kein `prev` des Textes zeigt (`CELLS` in [[40-state]]).

```python
def fade_cells(facts):
    xfades = facts.notes.get('xfades', [])
    return ([(n, 'der Operator hinter :time') for n in xfades if TIME in xfade_parts(n)[1]]
            + [(n, 'das Bit eines eigenen Zweigs mit (entered?), :inactive :reset') for n in xfades if resets(n)])


CELLS.append(fade_cells)
```
