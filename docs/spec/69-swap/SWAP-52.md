---
type: rule
id: SWAP-52
title: "Warnung vor einem Zuordnungshinweis ohne Wirkung"
status: decided
decisions:
  - "[[ADR-0144]]"
diagnostic: W-SWAP-01
implementation: "der Prüfer meldet in `hints_between` ([[SWAP-48]]), was `hints_of` ([[69-swap]]) nicht brauchen kann"
---
# SWAP-52 Warnung vor einem Zuordnungshinweis ohne Wirkung

> Hat ein Zuordnungshinweis keine Wirkung, warnt `check` mit `W-SWAP-01` und sagt, warum.

Satz 18 ([[ADR-0144]]). Wann er keine hat, sagt [[SWAP-45]]. Hier ist `tack` vertippt für `takt`, und die Warnung sagt, dass `[main tack]` in der neuen Fassung nichts nennt:

```fuga finding=W-SWAP-01@3 value=1,2,3,4
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main tack])
(let [takt (+ (prev takt 0) 10)] takt)
```

```fuga clean value=1,2,12,22
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 10)] takt)
```

Was die Warnung sagt:

```pycon
>>> for moved in ('[main t] [main tack]', '[main tack] [main takt]', '[main t] [main plus]', '[main t] [zwei]'):
...     print(*[f.text for f in hints_of_block(f'(let [t (+ (prev t 0) 1)] t)\n;; === swap 2\n(Moved {moved})\n(defop zwei [] -> Int 2)\n(let [takt (+ (prev takt 0) 1)] (+ takt (zwei) (let [plus 1] plus) (let [plus 1] plus)))')])
(Moved [main t] [main tack]) hat keine Wirkung: [main tack] nennt in der neuen Fassung nichts
(Moved [main tack] [main takt]) hat keine Wirkung: [main tack] nennt in der alten Fassung nichts
(Moved [main t] [main plus]) hat keine Wirkung: [main plus] nennt in der neuen Fassung mehreres
(Moved [main t] [zwei]) hat keine Wirkung: die beiden Stellen nennen nicht dieselbe Art von Ort
```

Er wirkt auch, wo die Stelle nichts hält, und niemand warnt; `u` hat keinen Zustand:

```fuga clean value=5,5,6,6
(let [u 5] u)
;; === swap 2
(Moved [main u] [main v])
(let [v 6] v)
```

Die alte Fassung ist die, die läuft ([[SWAP-48]]). `t` heißt schon in der abgelehnten Fassung `takt`; der Zuordnungshinweis nennt richtig das `t`, das läuft:

```fuga clean value=101,202,303,1304
(let [t (+ (prev t 0) 1)
      u (+ (prev u 0) 100)]
  (+ t u))
;; === swap 2
(let [takt (+ (prev takt 0) 1)
      u (+ (prev u 0) 1000)]
  (+ takt u))
;; === swap 3
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 1)
      u (+ (prev u 0) 1000)]
  (+ takt u))
```

Hat eine der beiden Fassungen einen Fehler, gilt der Swap nicht, und der Prüfer sagt nichts zu ihm:

```fuga finding=E-NAME-02@4
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main tack])
(let [takt (+ (prev takt 0) 1) takt 2] takt)
```
