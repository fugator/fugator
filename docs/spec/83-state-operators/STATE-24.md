---
type: rule
id: STATE-24
title: "`smooth`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-24 `smooth`

> `(smooth x t)` ist `(lerp y x w)`, mit y dem Ergebnis der vorigen Aktivierung und w gleich `(- 1.0 (exp (/ (- (seconds tick-dt)) t)))`.

Satz N24, die Antwort A auf Karte 1 ([[ADR-0113]]): t ist eine Zeitkonstante. Nach t Sekunden sind 63 % des Wegs geschafft, nach 3 · t 95 %, nach 4.6 · t 99 %. So rechnet `korpus/08-smooth`.

Auf welches Bit `exp` rundet, sagt [[NR-77]] noch nicht; solange sich der Wert bewegt, hält das Modell dort an. Springt x im dritten Tick von 1.0 auf 5.0, kommt mit t = 0.1 rund 1.61 heraus und im Tick danach 2.13:

```fuga clean open=NR-77 ticks=3
(let [t (+ (prev t 0) 1)]
  (smooth (if (< t 3) 1.0 5.0) 0.1))
```

Die ersten beiden Ticks sind bestimmt ([[STATE-27]]):

```fuga clean value=1.0,1.0
(let [t (+ (prev t 0) 1)]
  (smooth (if (< t 3) 1.0 5.0) 0.1))
```

Wie der Schritt rechnet, zeigt ein Operator im Text mit einem Gewicht von Hand; 0.28346872 ist w bei 60 Ticks in der Sekunde und t = 0.05, die Werte sind das Saallicht in SZ-07 nach dem Sprung von 0.8 auf 0.0:

```fuga clean value=0.800000011920929,0.5732250213623047,0.4107336699962616,0.2943035066127777
(let [t (+ (prev t 0) 1)
      licht (if (< t 2) 0.8 0.0)
      y (lerp (prev y 0.8) licht 0.28346872)]
  y)
```

Gemischt wird alles, was `Lerp` hat ([[FADE-19]], [[LIB-40]]); anderes ist `E-TYP-12`:

```fuga clean value=2.0
(let [v (smooth (vec2 1.0 2.0) 0.1)]
  v.y)
```

```fuga finding=E-TYP-12@1
(smooth 3 0.1)
```

```fuga finding=E-TYP-12@1
(smooth true 0.1)
```

```fuga clean open=signatures ticks=2
(defisland ohr :tick 60
  :out [(n Int :init 0)]
  (send 1 -> n))
(smooth (port ohr n) 0.1)
```

Die Zeit ist eine Zahl in Sekunden, keine Dauer, und sie ist Pflicht:

```fuga finding=E-TYP-09@1
(smooth 1.0 (seconds 0.1))
```

```fuga finding=E-AUFRUF-01@1
(smooth 1.0)
```

Über einem Raster nimmt `smooth` das ganze Bild als einen Wert. Ob ein Raster `Lerp` hat, fragt das Paket „Rechnen mit Bildern“; bis dahin hält das Modell dort an wie an `mix` ([[LIB-29]]):

```fuga clean open=library size=2x1
(smooth (generate (rel 1.0) (fn [p] 1.0)) 0.5)
```

## Modell

```python
def mixes(node, t):
    """What smooth gives over a raster only the library knows (as with mix, LIB-29)."""
    typ = t.facts.notes['instantiated'][node.path]['t']
    t.known(typ, lambda: is_raster(seen(typ, t)) and leave_open(t.facts, 'library', f'smooth über einem Raster in Zeile {node.line}'))


@state_operator(Signature('smooth', [Con('t'), FLOAT], {}, Con('t'), {'t': Con('t')}, [('Lerp', 't')]), 'hält das vorige Ergebnis', mixes)
def step_smooth(before, node, run, x, t):
    if not isinstance(x, (float, Vector, Color, Record, Case)):    # what has Lerp; the type of what a port gives the checker does not see
        stop(x, node)
    if before is None or t <= 0.0 or same_bits(before[0], x):      # STATE-25, STATE-26, STATE-27
        return x, (x,)
    open_question('NR-77', f'exp in smooth in Zeile {node.line}')
```
