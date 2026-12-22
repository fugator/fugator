---
type: rule
id: ANIM-03
title: "Der Schlüssel"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# ANIM-03 Der Schlüssel

> Der Schlüssel einer Animation ist ein Record mit dem Feld `t` vom Typ `Duration`.

Satz N25 ([[ADR-0105]], F6). Sonst darf er jedes Feld haben, einen Ort, eine Farbe und einen Winkel zugleich; was `anim-at` mit welchem Feld tut, sagen [[ANIM-10]] und [[ANIM-11]]. Jeder Schlüssel braucht ein `t`, auch ein Griff, und dort zählt es nicht (F6, „Was A kostet“):

```fuga clean
(defrecord Flug (t Duration) (pos Vec3) (farbe Color) (winkel Float) (cue Int))
(anim (list (Flug :t (seconds 0) :pos (vec3 0.0 0.0 0.0) :farbe (rgb 1.0 1.0 1.0) :winkel 0.0 :cue 1)))
```

`t` ist eine `Duration`, die Zeit seit dem Start einer Animation, keine `ShowTime`; wie die übrigen Felder heißen, ist frei:

```fuga clean
(defrecord Zeitpunkt (t Duration) (zeit ShowTime))
(anim (list Zeitpunkt))
```

## Modell

```python
def animation_key(whole, t):
    """A record with the field t of type Duration, as its definition writes it. A type with arguments is never a
    Duration, so only a written name is read again."""
    return is_record(whole, t) and any(f.text == 't' and is_name(written) and written.text not in BARE_TYPES
                                       and seen(type_from(written, t), t) == DURATION
                                       for f, written, options in defined_in(t.facts).records[whole.name][1])
```
