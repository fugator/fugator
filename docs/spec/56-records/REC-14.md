---
type: rule
id: REC-14
title: "Namen von Typen gelten im ganzen Programm"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0063]]"
---
# REC-14 Namen von Typen gelten im ganzen Programm

> Ein solcher Name gilt im ganzen Programm, auch vor seiner Definition; zwei Records, Enums oder Interfaces desselben Namens und zwei Fälle desselben Namens in einem Enum sind `E-NAME-02`.

N17 zu P11 ([[ADR-0063]]). Für `defop` sagt [[ADR-0040]] dasselbe ([[DEFOP-11]]), und seine Gründe gelten ebenso. `P` gilt schon vor seiner Definition; der Wert ist 0.5:

```fuga clean value=0.5
(defop f [(p P)] -> Float p.x)
(defrecord P (x Float))
(f (P :x 0.5))
```

Ein Record und ein Enum desselben Namens:

```fuga finding=E-NAME-02@2
(defrecord P (x Float))
(defenum P (A) (B))
```

Welches der beiden Enums gemeint ist, zeigt erst die Reparatur. Ein Fall, den nur das zweite hat, gilt deshalb wie ein Loch ([[TYPE-33]]), und es bleibt bei dem einen Befund:

```fuga finding=E-NAME-02@2
(defenum Ampel (Rot))
(defenum Ampel (Gruen))
(let [a (Gruen)] a)
```

Zwei Fälle desselben Namens in einem Enum:

```fuga finding=E-NAME-02@1
(defenum Ampel (Rot) (Rot))
```

Gleiche Fälle in zwei Enums (H8), ein Fall, der wie ein Record, ein Enum oder ein Interface heißt, und ein Name, den die Sprache schon trägt, gehören zum Namensraum (NH). Was dort gilt, sagt [[ADR-0073]]: In einem Modul sind zwei Fälle desselben Namens `E-NAME-02` ([[MOD-17]]), ebenso ein Fall, der wie ein Typ heißt ([[MOD-18]]), und ein Typ oder Fall, der wie ein eingebauter heißt ([[MOD-31]]):

```fuga finding=E-NAME-02@2
(defenum Ampel (Rot) (Gruen))
(defenum Farbe (Rot) (Blau))
```

```fuga finding=E-NAME-02@2
(defrecord Rot (x Float))
(defenum Ampel (Rot) (Gruen))
```

```fuga finding=E-NAME-02@1
(defenum Wahl (Some) (Keins))
```

Ein eigenes Interface, das wie eines der Interfaces heißt, die K5 der Bibliothek gibt ([[IFACE-07]]), verdeckt dieses ([[MOD-30]]); zwei Interfaces desselben Namens sind `E-NAME-02`:

```fuga clean
(definterface Eq [t] (gleich [(a t) (b t)] -> Bool))
```

```fuga finding=E-NAME-02@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(definterface Mischen [t] (teilen [(a t)] -> t))
```

## Modell

```python
LIBRARY_NAMES = list(KNOWN + TYPE_HEADS + RASTERS + ('Pool', 'Retained', 'Option', 'Result', 'Some', 'None', 'Ok', 'Err',     # names decided text gives the library
                                          'Lerp', 'Eq', 'Hash', 'Ord'))                           # the interfaces K5 names (IFACE-07); chapter 73 adds


@rule('REC-14')
def type_named_twice(facts):
    """Two records, enums or interfaces of one name, and two cases of one name in one enum, are E-NAME-02 (N17); a case
    named like a case of another enum or like a type, and a name of the language, are chapter 70's (ADR-0073)."""
    names = type_names_of(facts)
    for k, (name, kind, enum, line) in enumerate(names):
        before = [(kd, e) for n, kd, e, _ in names[:k] if n.text == name.text]
        if any(kd != 'case' and kind != 'case' or kd == kind == 'case' and e == enum for kd, e in before):
            yield Finding('E-NAME-02', line, f'{name.text} ist schon definiert')
```
