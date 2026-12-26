---
type: rule
id: SWAP-35
title: "Was ein Moved sagt"
status: decided
decisions:
  - "[[ADR-0144]]"
---
# SWAP-35 Was ein Moved sagt

> `(Moved [alt] [neu])` steht auf oberster Ebene der neuen Fassung und ist ein Zuordnungshinweis: Was die Stelle `[alt]` in der alten Fassung nennt, ist das, was die Stelle `[neu]` in der neuen nennt.

Satz 1 ([[ADR-0144]]), nach N8 („`(Moved alt neu)` und `(Keep stelle)` sind Deklarationen und nennen eine einzelne Stelle“). Wer `t` in `takt` umbenennt, sagt dem Swap, welche Zelle `takt` ist, und sie zählt weiter, jetzt in Zehnern:

```fuga clean value=1,2,12,22
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 10)] takt)
```

Ohne ihn verlöre der Swap die Zelle; er wird abgelehnt, und die alte Fassung läuft weiter ([[SWAP-01]]). Dass es die alte ist, zeigt der Schritt:

```fuga clean value=1,2,3,4
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(let [takt (+ (prev takt 0) 10)] takt)
```

In SZ-02 („Klang treibt Bild“) heißt die Hüllkurve mitten im Anstieg statt `env` jetzt `pegel`. Sie steigt weiter, von 0.75 auf 1.0:

```fuga clean value=0.0,0.0,0.25,0.5,0.75,1.0,1.0,1.0,0.875
(defop huelle [(gate Bool) (an Float) (ab Float)] -> Float
  (let [lvl (if gate
              (let [x (+ (prev lvl 0.0) an)] (if (< 1.0 x) 1.0 x))
              (let [x (- (prev lvl 0.0) ab)] (if (< x 0.0) 0.0 x)))]
    lvl))
(let [t    (+ (prev t 0) 1)
      gate (if (< t 3) false (< t 9))
      env  (huelle gate 0.25 0.125)]
  env)
;; === swap 5
(Moved [main env] [main pegel])
(defop huelle [(gate Bool) (an Float) (ab Float)] -> Float
  (let [lvl (if gate
              (let [x (+ (prev lvl 0.0) an)] (if (< 1.0 x) 1.0 x))
              (let [x (- (prev lvl 0.0) ab)] (if (< x 0.0) 0.0 x)))]
    lvl))
(let [t     (+ (prev t 0) 1)
      gate  (if (< t 3) false (< t 9))
      pegel (huelle gate 0.25 0.125)]
  pegel)
```

Ohne ihn beginnt sie von vorn, wenn man den Verlust bestätigt:

```fuga clean value=0.0,0.0,0.25,0.5,0.75,0.25,0.5,0.75,0.625
(defop huelle [(gate Bool) (an Float) (ab Float)] -> Float
  (let [lvl (if gate
              (let [x (+ (prev lvl 0.0) an)] (if (< 1.0 x) 1.0 x))
              (let [x (- (prev lvl 0.0) ab)] (if (< x 0.0) 0.0 x)))]
    lvl))
(let [t    (+ (prev t 0) 1)
      gate (if (< t 3) false (< t 9))
      env  (huelle gate 0.25 0.125)]
  env)
;; === swap 5 confirm
(defop huelle [(gate Bool) (an Float) (ab Float)] -> Float
  (let [lvl (if gate
              (let [x (+ (prev lvl 0.0) an)] (if (< 1.0 x) 1.0 x))
              (let [x (- (prev lvl 0.0) ab)] (if (< x 0.0) 0.0 x)))]
    lvl))
(let [t     (+ (prev t 0) 1)
      gate  (if (< t 3) false (< t 9))
      pegel (huelle gate 0.25 0.125)]
  pegel)
```

In der ersten Fassung eines Programms gibt es nichts zuzuordnen, und ein `Moved` sagt dort nichts:

```fuga clean value=1,2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 1)] takt)
```

Anders geschrieben ist es keines. Es hat zwei Stellen, jede ein Vektor, der mit einem Namen beginnt:

```fuga finding=E-FORM-03@1,E-FORM-03@2,E-FORM-03@3,E-FORM-03@4,E-FORM-03@5,E-FORM-03@6,E-FORM-03@7
(Moved [main t])
(Moved main.t main.takt)
(Moved [] [main takt])
(Moved [main t] [main 3])
(Moved [main (Sturm 1.5)] [main takt])
(Moved [main for-each (key true) n] [main n])
(Moved [main for-each (key) n] [main n])
1
```

Steht ein `_` für eine ganze Stelle, fehlt sie noch: ein Loch und kein Fehler ([[HOLE-01]]). Was ein Loch in einer Deklaration tut, rechnet das Modell nicht (Kasten `holes`):

```fuga clean open=holes unfinished=3 ticks=4
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] _)
(let [t (+ (prev t 0) 1)] t)
```

```fuga clean open=holes unfinished=3 ticks=4
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved _ [main t])
(let [t (+ (prev t 0) 1)] t)
```

```fuga finding=E-FORM-04@1
[1 (Moved [main t] [main takt])]
```

```fuga finding=E-FORM-04@2
(let [takt (+ (prev takt 0) 1)
      m (Moved [main t] [main takt])]
  takt)
```

## Modell

```python
@rule('SWAP-35')
def hint_not_written_as_one(facts):
    for node in facts.notes.get('moved', []):
        if len(node.path) > 1:
            yield Finding('E-FORM-04', node.line, 'ein Moved steht nur auf oberster Ebene')
        elif len(node.items) != 3 or any(segments(n) is None and not is_blank(n) for n in node.items[1:]):
            yield Finding('E-FORM-03', node.line, 'Moved ist nicht als (Moved [stelle] [stelle]) geschrieben')
```
