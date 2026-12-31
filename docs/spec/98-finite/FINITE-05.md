---
type: rule
id: FINITE-05
title: "Eine Zelle behält ihren alten Wert"
status: decided
decisions:
  - "[[ADR-0162]]"
---
# FINITE-05 Eine Zelle behält ihren alten Wert

> Wäre der neue Wert einer Zelle am Ende des Ticks nicht endlich, behält sie ihren alten.

Satz N29 zu P5 ([[ADR-0162]]), wörtlich aus `ne-abschluss.md` 6.5 Punkt 3. `x` zählt um 1.0 weiter; in Tick 3 käme NaN heraus. `d` zeigt, was die Zelle vor dem Tick hält:

```fuga clean value=0.0,1.0,2.0,2.0,3.0
(let [t (+ (prev t 0) 1)
      x (+ (prev x 0.0) (if (= t 3) (/ 0.0 0.0) 1.0))
      d (prev x 0.0)]
  d)
```

Eine Rückkopplung, die überläuft, hört damit auf zu wachsen, statt für immer Unendlich zu sein (6.5 Fall 2). Hier wächst `x` je Tick auf das 2⁴⁰-Fache, und in Tick 4 wäre es mit 2¹⁶⁰ über dem Bereich; danach halbiert es sich, und es klingt ab:

```fuga clean value=1099511627776.0,1.2089258196146292e+24,1.329227995784916e+36,1.329227995784916e+36,6.64613997892458e+35
(let [t (+ (prev t 0) 1)
      x (* (prev x 1.0) (if (< t 5) 1099511627776.0 0.5))]
  x)
```

So nimmt auch ein `prev` an, das keinen Namen liest, und ein `every-when` ([[EVERY-02]]):

```fuga finding=W-ZUSTAND-03@2 value=0.0,1.0,2.0,2.0,4.0
(let [t (+ (prev t 0) 1)]
  (prev (if (= t 3) (/ 1.0 0.0) (float t)) 0.0))
```

```fuga clean value=1.0,1.0,inf,1.0,5.0,5.0
(let [t (+ (prev t 0) 1)
      x (if (= t 3) (/ 1.0 0.0) (float t))]
  (every-when (= 1 (mod t 2)) x))
```

Auch ein Name im Muster eines `states` hat eine Zelle, wenn hinter der Gruppe ein `prev` auf ihn steht. In Tick 2 wäre `x` Unendlich; die Zelle nimmt es nicht an, und so ist `(prev x 5.0)` in Tick 3 nicht größer als 100.0:

```fuga clean value=0,1,1,1
(defenum Z (Zu) (Auf Float))
(let [n (+ (prev n 0) 1)]
  (match (states (Zu)
           ((Zu) (to (Auf (/ 1.0 0.0)) :when (= n 2)))
           ((Auf x) (to (Zu) :when (> (prev x 5.0) 100.0))))
    ((Zu) 0) ((Auf y) 1)))
```

Was `:nan-guard false` ändert, sagt [[ISLAND-43]].

## Modell

`cell_takes` geht den neuen Wert und den alten Teil für Teil durch ([[FINITE-06]], [[FINITE-11]]). Für einen Teil, der nie endlich war, steht in der Zelle ein `Unheld` ([[FINITE-13]]). `GUARD` gibt den anderen Kapiteln, was hier steht.

```python
def has_guard(head):
    """Do the cells of the island with this head refuse what is not finite (ISLAND-43)? main has no head and always does."""
    return head is None or not takes_everything(head)


def is_guarded(run):
    return has_guard(getattr(run.island, 'head', None))


def is_finite(value):
    """Is every number in the value finite? What was never held is not."""
    return all(not isinstance(v, Unheld) and all(not isinstance(c, float) or math.isfinite(c) for c in inner_of(v)) for v in singles(value))


def inner_of(single):
    """What stands in a single: the directions of a vector or a colour, the arguments of a message for OscOut (NR-254), else the value itself."""
    return single.arguments if isinstance(single, OscMessage) else components(single) or (single,)


def cell_takes(new, old):
    """What a cell with a guard holds of a new value, with what it held, None for nothing."""
    def leaf(part, before):
        if is_finite(part):
            return part
        if isinstance(part, OscMessage):
            open_question('NR-254', f'eine Zelle soll {part} annehmen')
        return before if before is not None else part if isinstance(part, Unheld) else Unheld(by_parts(lambda c: 0.0, part))
    return part_by_part(new, old, leaf)


def into_guarded(new, old, run):
    return cell_takes(new, old) if is_guarded(run) else new


def lasts(event, run):
    """Is this event held beyond its tick? Without a guard, too, one with a part that was never taken is not (SWAP-68)."""
    return is_finite(event) or not (is_guarded(run) or any(isinstance(part, Unheld) for part in singles(event)))


GUARD.update({'into': into_guarded, 'finite': is_finite, 'lasts': lasts})
```
