---
type: rule
id: SIGN-07
title: "Ein eigenes Rechenzeichen ist umgebungsfrei"
status: decided
diagnostic: E-FREI-01
decisions:
  - "[[ADR-0130]]"
---
# SIGN-07 Ein eigenes Rechenzeichen ist umgebungsfrei

> Ein eigenes Rechenzeichen ist umgebungsfrei: Liest es etwas, auch über einen Aufruf, oder hat es Zustand oder eine Wirkung, ist das `E-FREI-01`.

Satz N7 zu P7 ([[ADR-0130]]), wie [[PURE-22]] es für Methoden sagt. Der Befund steht in der Zeile dessen, was liest, sich etwas merkt oder wirkt ([[PURE-34]]). Zustand, auch wenn niemand das Zeichen ruft:

```fuga finding=E-FREI-01@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter
  (let [n (prev n 0)]
    a))
```

```fuga finding=E-FREI-01@3
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter
  (Meter :wert (every-when true (* k m.wert))))
```

Es liest die Zeit, ein Control oder den Kontext des Aufrufs:

```fuga finding=E-FREI-01@3
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter
  (Meter :wert (* k m.wert (seconds tick-dt))))
```

```fuga finding=E-FREI-01@4
(Control faktor :default 0.5)
(defrecord Meter (wert Float))
(defop * [(k Float) (m Meter)] -> Meter
  (Meter :wert (* k m.wert (control faktor))))
```

```fuga finding=E-FREI-01@3
(defrecord Meter (wert Float))
(defop - [(a Meter)] -> Meter
  (if (entered?) a (Meter :wert (- a.wert))))
```

Es wirkt. Ein `when` steht nur, wo Wirkungen stehen dürfen, und bekommt denselben Code, auch wenn nichts darin wirkt ([[EFFECT-21]]):

```fuga finding=E-FREI-01@4
(Stored summe :type Float :else 0.0)
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter
  (do (Save summe a.wert) a))
```

```fuga finding=E-FREI-01@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter
  (do (when (< a.wert b.wert) (nothing)) a))
```

Über einen Aufruf steht der Befund am Aufruf ([[PURE-10]]):

```fuga finding=E-FREI-01@6
(defrecord Meter (wert Float))
(defop frisch [] -> Bool (entered?))
(defop weiter [] -> Bool (frisch))
(defop + [(a Meter) (b Meter)] -> Meter
  (if
    (weiter)
    a
    b))
```

Auch über ein anderes eigenes Rechenzeichen; das liest selbst und bekommt auch einen:

```fuga finding=E-FREI-01@2,E-FREI-01@4
(defrecord Meter (wert Float))
(defop - [(a Meter)] -> Meter (if (entered?) a a))
(defop - [(a Meter) (b Meter)] -> Meter
  (- b))
```

Je Zeile gibt es einen Befund, auch wo zwei Stellen darin liegen:

```fuga finding=E-FREI-01@3
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter
  (if (= (entered?) (entered?)) a b))
```

Was das Zeichen aus seinen Parametern rechnet, darf durch andere Operatoren, ein `let`, einen `fn` und ein `fold` gehen:

```fuga clean value=5.0
(defrecord Meter (wert Float))
(defop laenge [(m Meter)] -> Float m.wert)
(defop + [(a Meter) (b Meter)] -> Meter
  (let [f (fn [s m] (+ s (laenge m)))]
    (Meter :wert (fold 0.0 [a b] f))))
(let [m (+ (Meter :wert 2.0) (Meter :wert 3.0))]
  m.wert)
```

Was außen steht, beim Aufrufer, ist davon nicht berührt:

```fuga clean value=2.0,1.0
(defrecord Meter (wert Float))
(defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))
(let [m (+ (Meter :wert 1.0) (Meter :wert (if (entered?) 1.0 0.0)))]
  m.wert)
```

Der Befund nennt, was dort steht, und an einem Aufruf den Weg ([[PURE-10]]):

```pycon
>>> text = """(defrecord Meter (wert Float))
... (defop frisch [] -> Bool (entered?))
... (defop + [(a Meter) (b Meter)] -> Meter
...   (if (entered?)
...     (if (frisch) a b)
...     b))"""
>>> [(f.line, f.text) for f in sign_not_free(gather(read(text)))]
[(4, 'das Rechenzeichen (+ Meter Meter) ist nicht umgebungsfrei: (entered?)'), (5, 'das Rechenzeichen (+ Meter Meter) ist nicht umgebungsfrei: frisch: (entered?) in Zeile 2')]
```

## Modell

```python
@rule('SIGN-07')
def sign_not_free(facts):
    """E-FREI-01 where the body of an own sign reads, holds state or acts, or names an operator that does; once per line,
    and at a call with the way that leads there (PURE-10)."""
    places = environment_places(facts) + [n.path for n in facts.notes.get('whens', [])]
    leading = [use.path for use, defop in operator_names(facts) if in_body(defop, places, facts)]
    ways = {call.path + (0,): next(filter(None, found), None) for call, *found in derived(facts)}
    for node, b in facts.notes.get('defop-names', []):
        if is_sign(b.name):
            for line, n in sorted({n.line: n for n in inside(node) if n.path in places + leading}.items()):
                way = ways.get(n.path) or text_of(n)
                yield Finding('E-FREI-01', line, f'das Rechenzeichen {written_sign(b.name)} ist nicht umgebungsfrei: {way}')
```
