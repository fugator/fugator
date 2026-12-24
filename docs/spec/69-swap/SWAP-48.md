---
type: rule
id: SWAP-48
title: "Ein Moved, das gewirkt hat"
status: decided
decisions:
  - "[[ADR-0144]]"
diagnostic: W-HINWEIS-28
implementation: "`hints_of_block` und `hints_between`; [[90-program]] ruft sie"
---
# SWAP-48 Ein Moved, das gewirkt hat

> Steht ein `Moved` schon in der Fassung, die läuft, gibt `check` den Hinweis `W-HINWEIS-28`, dass es entfernbar ist.

Satz 14 ([[ADR-0144]]), nach N8 („und wird danach als entfernbar gemeldet (wie `:was`, B2 Regel 6)“):

```fuga finding=W-HINWEIS-28@6 value=1,2,7,17
(let [a (+ (prev a 0) 1)] a)
;; === swap 2
(Moved [main a] [main b])
(let [b (+ (prev b 0) 5)] b)
;; === swap 3
(Moved [main a] [main b])
(let [b (+ (prev b 0) 10)] b)
```

Es zählt die Fassung, die läuft, nicht die, die zuletzt dastand. Hier war der erste Swap abgelehnt, weil `u` fehlte; im zweiten wirkt der Zuordnungshinweis erst, und niemand meldet ihn:

```fuga clean value=101,202,303,1304
(let [t (+ (prev t 0) 1)
      u (+ (prev u 0) 100)]
  (+ t u))
;; === swap 2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 1)] takt)
;; === swap 3
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 1)
      u (+ (prev u 0) 1000)]
  (+ takt u))
```

In der ersten Fassung eines Programms meldet ihn niemand; der Prüfer sieht einer einzelnen Fassung nicht an, ob sie auf eine andere folgt ([[SWAP-35]]).

Hat eine spätere Fassung einen Fehler, sagt `check` trotzdem, was davor keine Wirkung hatte ([[SWAP-52]]):

```fuga finding=W-SWAP-01@3,E-KAUSAL-01@6
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main tt] [main t])
(let [t (+ (prev t 0) 1)] t)
;; === swap 3
(let [t (+ t 1)] t)
```

Und auch in einem Programm, dessen Bild so groß ist, wie der Ausgang es vorgibt:

```fuga finding=W-SWAP-01@4 size=2x1
(let [t (+ (prev t 0) 1)]
  (texel (fill (rel 1.0) t) (ivec2 0 0) :edge :zero))
;; === swap 2
(Moved [main tt] [main t])
(let [t (+ (prev t 0) 1)]
  (texel (fill (rel 1.0) t) (ivec2 0 0) :edge :zero))
```

## Modell

```python
def hints_of_block(text, size=None, facts=None):
    """What the checker says of the Moved in the versions of a block (SWAP-45, SWAP-48), each seen from the one that runs when
    it comes: a swap that was refused leaves the one before (SWAP-01). Where the block does not run, it says nothing. What
    hangs on how a swap takes a became? is open in `facts`."""
    vs, out = versions(text), []
    try:
        for i, v in enumerate(vs[1:], 1):
            if written_hints(read(v.text)) and all(runs(read(u.text), size) for u in vs[:i + 1]):
                old, new = read(vs[0].text) if i == 1 else session_after(text, v.after, size)[1].islands.trees, read(v.text)
                found, *other = [{(f.line, f.code): f for f in hints_between(old, new, short)} for short in readings(old, new)]
                if any(o.keys() != found.keys() for o in other):
                    leave_open(facts or Facts(), 'NR-233', 'ob ein Moved wirkt, das ein became? oder ein rising nennt')
                out += [f for place, f in found.items() if all(place in o for o in other)]
    except (ReadError, Unspecified):
        pass
    return list(dict.fromkeys(out))


def runs(trees, size):
    facts = gather(trees)
    facts.size = size
    return not any(is_error(f) for rule in RULES.values() for f in rule(facts)) and not facts.undetermined


def hints_between(old, new, short):
    kept_on = [t for t in written_hints(new) if text_of(t) in map(text_of, written_hints(old))]
    return ([Finding('W-HINWEIS-28', t.line, f'{text_of(t)} steht schon in der Fassung, die läuft, und ist entfernbar') for t in kept_on]
            + [Finding('W-SWAP-01', t.line, f'{text_of(t)} hat keine Wirkung: {why}') for t, why in hints_of(side_of(old, short), side_of(new, short))[1]])
```
