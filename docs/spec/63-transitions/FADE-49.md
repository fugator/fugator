---
type: rule
id: FADE-49
title: "Ein Name als ganzes Muster"
status: decided
decisions:
  - "[[ADR-0108]]"
diagnostic: E-MUSTER-04
---
# FADE-49 Ein Name als ganzes Muster

> Ein Name als ganzes Muster eines Zweigs von `xfade` ist ein Fehler.

Aus P3 ([[ADR-0108]]); der Satz beantwortet [[NR-91]] mit Antwort 1 und macht eine Ausnahme von [[MATCH-02]]. Ein Zweig, der mehrere Einträge der Gewichte trifft, läuft einmal ([[FADE-10]]), und kein Satz sagt, welchen ihrer Werte ein Name dann bände. Den Rest nennt `_` ([[FADE-11]]):

```fuga finding=E-MUSTER-04@4
(defenum Drei (A) (B) (C))
(let [t (+ (prev t 0) 1)
      d (if (< t 3) (A) (if (< t 5) (B) (C)))]
  (xfade d :time 0.06666667 ((A) 1.0) (x 3.0)))
```

Auch ohne `:time`, wo nur ein Eintrag den Zweig trifft ([[FADE-06]]):

```fuga finding=E-MUSTER-04@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) ((Dunkel) 0.0) (x 1.0))
```

Ein Rest-Zweig, der aus dem Wert eine Helligkeit rechnen will:

```fuga finding=E-MUSTER-04@6
(defenum Farbe (Rot) (Gruen) (Blau))
(defop hell [(f Farbe)] -> Float
  (match f ((Rot) 1.0) ((Gruen) 2.0) ((Blau) 4.0)))
(let [t (+ (prev t 0) 1)
      f (if (< t 3) (Rot) (if (< t 5) (Gruen) (Blau)))]
  (xfade f :time 0.06666667 ((Rot) 0.0) (andere (hell andere))))
```

Mit `_` liest er das erste Argument des `xfade`. Das ist der Wert, auf den das `xfade` gerade blickt, nicht der eines Eintrags: In Tick 5 ist es schon `Blau`, für das ganze Gewicht des Rests:

```fuga clean value=0.0,0.0,0.5,1.0,2.6666667461395264,4.0
(defenum Farbe (Rot) (Gruen) (Blau))
(defop hell [(f Farbe)] -> Float
  (match f ((Rot) 1.0) ((Gruen) 2.0) ((Blau) 4.0)))
(let [t (+ (prev t 0) 1)
      f (if (< t 3) (Rot) (if (< t 5) (Gruen) (Blau)))]
  (xfade f :time 0.06666667 ((Rot) 0.0) (_ (hell f))))
```

```fuga clean value=0.0,0.0,0.75,1.5,2.0,3.0
(defenum Farbe (Rot) (Gruen) (Blau))
(defop hell [(f Farbe)] -> Float
  (match f ((Rot) 1.0) ((Gruen) 2.0) ((Blau) 4.0)))
(let [t (+ (prev t 0) 1)
      f (if (< t 3) (Rot) (if (< t 5) (Gruen) (Blau)))]
  (xfade f :time 0.06666667 ((Rot) 0.0) (_ 3.0)))
```

Ein Name in einem Fall ist kein ganzes Muster:

```fuga clean value=0.5
(defenum Look (Hell Float) (Dunkel))
(xfade (Hell 0.5) ((Hell h) h) (_ 0.0))
```

Heißt das Wort wie ein Fall, gilt dazu [[MATCH-05]]:

```fuga finding=E-MUSTER-03@2,E-MUSTER-04@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) (Hell 1.0) (_ 0.0))
```

Die Meldung nennt den Ausweg:

```pycon
>>> [f.text for f in RULES['FADE-49'](gather(read('(defenum Look (Hell) (Dunkel))\n(xfade (Hell) (x 1.0))')))]
['ein Zweig von xfade bindet seinen Wert nicht mit einem Namen als ganzem Muster wie x; mit _ liest man im Zweig das erste Argument des xfade, den Wert, auf den es gerade blickt']
```

## Modell

```python
@rule('FADE-49')
def name_as_whole_pattern(facts):
    """E-MUSTER-04 at a name that is the whole pattern of a branch of an xfade."""
    for pattern in facts.notes.get('xfade-names', []):
        yield Finding('E-MUSTER-04', pattern.line, f'ein Zweig von xfade bindet seinen Wert nicht mit einem Namen als ganzem Muster '
                                                   f'wie {pattern.text}; mit _ liest man im Zweig das erste Argument des xfade, '
                                                   f'den Wert, auf den es gerade blickt')
```
