---
type: rule
id: SWAP-11
title: "Nur bei verträglichem Typ"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 4"
---
# SWAP-11 Nur bei verträglichem Typ

> In beiden Fällen nur bei verträglichem Typ, sonst entscheidet E17.

Aus Schritt 4, Satz 4 ([[ADR-0074]], Satz N42). Was E17 entscheidet, gehört zum Ablauf eines Swaps (Kasten `shapes` in [[69-swap]]); das Modell nimmt eine Zelle nur, wo ihr Typ gleich bleibt, und hält sonst an:

```fuga clean open=shapes ticks=4
(let [n (+ (prev n 0) 1)]
  n)
;; === swap 3
(let [n (+ (prev n 0.0) 1.0)]
  n)
```

Ebenso die Zelle eines `every-when`, die der Bindung folgt, deren ganzer Wert es ist ([[SWAP-18]]):

```fuga clean open=shapes ticks=4
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) t)]
  h)
;; === swap 3
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) 2.5)]
  h)
```

Es zählt der Typ der Zelle, nicht der der Form, die ihren Namen bindet. Hier gibt das `let` nach dem Swap ein Float statt eines Bool, `t` bleibt ein Int und zählt weiter:

```fuga clean value=true,true,true,5.0,7.0,9.0
(let [t (+ (prev t 0) 1)] (< t 5))
;; === swap 3
(let [t (+ (prev t 0) 2)] (float t))
```

Das gilt auch für eine Bindung, die wie eine Form heißt, etwa `retain`:

```fuga clean value=true,true,true,4,5,6
(let [retain (+ (prev retain 0) 1)] (< retain 4))
;; === swap 3
(let [retain (+ (prev retain 0) 1)] retain)
```

Auch die Zelle, in der ein `xfade` mit `:time` seine Gewichte hält ([[FADE-29]]), und die eines Namens in einem Muster haben einen Typ: den dessen, worauf das `xfade` blickt, und den des Payloads:

```fuga clean open=shapes ticks=4
(defenum Look (Hell) (Dunkel))
(let [l (if (< 0 1) (Hell) (Dunkel))]
  (+ 1.0 (xfade l :time 0.1 ((Hell) 1.0) ((Dunkel) 0.25))))
;; === swap 3
(defenum Licht (Hell) (Dunkel))
(let [l (if (< 0 1) (Hell) (Dunkel))]
  (+ 1.0 (xfade l :time 0.1 ((Hell) 1.0) ((Dunkel) 0.25))))
```

```fuga clean open=shapes ticks=4
(defenum Befehl (Leeren) (Weg (id Int)))
(let [t (+ (prev t 0) 1)
      b (Weg t)]
  (match b ((Weg id) (< (prev id 0) 5)) (_ true)))
;; === swap 3
(defenum Befehl (Leeren) (Weg (id Float)))
(let [t (+ (prev t 0) 1)
      b (Weg (float t))]
  (match b ((Weg id) (< (prev id 0.0) 5.0)) (_ true)))
```

Eine Nachricht, die schon gesendet ist, hat den Typ ihres Ports. Ändert der Swap ihn, liest `main` sie nach dem Swap unter dem neuen; was dann gilt, sagt E17, und das Modell hält an ([[69-swap]]):

```fuga clean open=shapes ticks=4
(defisland a :tick 60
  :out [(o Int :init 0)]
  (send 1 -> o))
(port a o)
;; === swap 2
(defisland a :tick 60
  :out [(o Float :init 0.0)]
  (send 1.5 -> o))
(port a o)
```

Ebenso eine Nachricht an einen Ausgang von `main`, dessen Typ die Typprüfung aus dem gibt, was `main` an ihn sendet ([[PORT-34]]):

```fuga clean open=shapes ticks=4
(defisland w :tick 60 :out [(y Int :init 0)] (send (if (< 0 (port main p :init 0)) 1 0) -> y))
(send 1 -> p)
(port w y)
;; === swap 2
(defisland w :tick 60 :out [(y Int :init 0)] (send (if (< 0.0 (port main p :init 0.0)) 1 0) -> y))
(send 1.5 -> p)
(port w y)
```

## Modell

```python
def type_stays(p, here, there):
    """A cell is taken over only where its type stays; where it changes, E17 decides (box shapes)."""
    ta, tb = p.a.types.get(here and here.path), p.b.types.get(there and there.path)
    if ta != tb:
        raise Unspecified('shapes', f'die Zelle in Zeile {here.line} hat in der neuen Fassung den Typ {tb}, nicht {ta}')
```
