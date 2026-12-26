---
type: rule
id: NATIVE-49
title: "Was nativer Code auf der GPU gibt"
status: proposed
decisions:
  - "[[ADR-0168]]"
diagnostic: E-NATIV-02
---
# NATIVE-49 Was nativer Code auf der GPU gibt

> Mit `:domain :gpu` ist, was ein `defnative` gibt, ein Raster, ein Pool oder ein Typ, der nur aus solchen besteht; sonst ist es `E-NATIV-02` an der Definition.

Antwort 1 auf [[NR-181]] ([[ADR-0168]]). Was auf der GPU gerechnet ist, liegt dort. Wer eine Zahl daraus auf der CPU braucht, schreibt `readback` und sieht damit den Tick, den es kostet ([[GPU-09]]).

Ein Strömungsfeld auf der GPU soll ein `Float` geben:

```fuga finding=E-NATIV-02@1 open=native-code
(defnative wirbel [(kraft Float)] -> Float
  :crate "fugator-test" :symbol "wirbel" :domain :gpu)
1
```

Als `(GpuValue Float)` stimmt es. Zahlen der CPU gehen hinein, wie bei jeder Rechnung auf der GPU:

```fuga clean open=native-code
(defnative wirbel [(kraft Float)] -> (GpuValue Float)
  :crate "fugator-test" :symbol "wirbel" :domain :gpu)
(readback (wirbel 0.5) 0.0)
```

Auch ein Record oder eine Liste geht, wenn jeder Teil auf der GPU liegt:

```fuga clean open=native-code
(defrecord Fluss (tempo (Texture Vec2)) (hell (GpuValue Float)))
(defnative stroemung [(kraft Float)] -> Fluss
  :crate "fugator-test" :symbol "stroemung" :domain :gpu)
1
```

```fuga clean open=native-code
(defnative stufen [(t (Texture Float))] -> (List (Texture Float))
  :crate "fugator-test" :symbol "stufen" :domain :gpu)
1
```

Eine Zahl neben einem Raster käme ohne `readback` auf die CPU:

```fuga finding=E-NATIV-02@2 open=native-code
(defrecord Fluss (tempo (Texture Vec2)) (hell Float))
(defnative stroemung [(kraft Float)] -> Fluss
  :crate "fugator-test" :symbol "stroemung" :domain :gpu)
1
```

Den Typ `(Pool T)` liest das Modell noch nicht. Es hält an und meldet nichts:

```fuga clean open=library
(defnative streue [(n Int)] -> (Pool Vec2)
  :crate "fugator-test" :symbol "streue" :domain :gpu)
1
```

Was eine Typvariable an fremdem Code bedeutet, ist noch offen (Kasten `native-variables` in [[89-native]]), und so lange meldet der Prüfer dort nichts:

```fuga clean open=native-variables
(defnative zuletzt [(x (Texture a))] -> a
  :crate "fugator-test" :symbol "zuletzt" :domain :gpu)
1
```

Auch eine Liste aus Listen besteht nur dann aus Rastern, wenn die inneren es tun:

```fuga finding=E-NATIV-02@1 open=native-code
(defnative stufen [(x Float)] -> (List (List Float))
  :crate "fugator-test" :symbol "stufen" :domain :gpu)
1
```

```fuga clean open=native-code
(defnative stufen [(x Float)] -> (List (List (Texture Float)))
  :crate "fugator-test" :symbol "stufen" :domain :gpu)
1
```

## Modell

```python
@rule('NATIVE-49')
def number_from_the_gpu(facts):
    for node, sig, raster, number in sides(facts):
        if ':domain' in native_options(node) and number:
            yield Finding('E-NATIV-02', node.line, f'{sig.name} rechnet auf der GPU, und in dem, was er gibt, läge etwas auf der CPU; gib ein (GpuValue …) und lies es mit readback')
```
