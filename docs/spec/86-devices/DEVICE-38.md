---
type: rule
id: DEVICE-38
title: "NoteEvent"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-38 NoteEvent

> Das Modul `input` der Bibliothek hat das Enum `NoteEvent` mit den Fällen `(NoteOn (note Int) (velocity Float))` und `(NoteOff (note Int))`.

Satz N38 zu P7 ([[ADR-0124]]). Nummern gehen von 0 bis 127, Stärken von 0.0 bis 1.0.

```fuga clean value=1.0
(let [e (NoteOn 60 1.0)]
  (match e
    ((NoteOn note staerke) staerke)
    ((NoteOff note)        0.0)))
```
```fuga finding=E-AUFRUF-02@1
(let [e (NoteOn 60)] 1)
```
```fuga finding=E-AUFRUF-02@1
(let [e NoteOff] 1)
```

Es liegt im Modul `input` ([[LIB-01]], [[MOD-21]]), und ein eigener Fall gleichen Namens verdeckt es:

```fuga clean value=60
(use input :as in)
(match (in/NoteOff 60) ((NoteOn n s) 0) ((NoteOff n) n))
```
```fuga clean value=60
(use input :only [NoteEvent])
(defop nummer [(e NoteEvent)] -> Int
  (match e ((NoteOn n s) n) ((NoteOff n) n)))
(nummer (NoteOff 60))
```
```fuga clean value=2
(defenum Note (NoteOn) (NoteOff))
(let [e (NoteOff)] (match e ((NoteOn) 1) ((NoteOff) 2)))
```

## Modell

```python
of_the_library('input', '''
(defenum NoteEvent (NoteOn (note Int) (velocity Float)) (NoteOff (note Int)))
''')
```
