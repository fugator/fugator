---
type: rule
id: TIME-43
title: "Der Text einer Zeit"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# TIME-43 Der Text einer Zeit

> Der Text eines `Date` ist `jjjj-mm-tt`, der einer `TimeOfDay` `hh:mm:ss` und der eines `WallTime` beides mit einem Leerzeichen dazwischen.

Satz N116 zu P4 ([[ADR-0133]]). `str` und `format` schreiben ihn ([[TEXT-06]], [[TEXT-12]]); einen Bruchteil der Sekunde lassen sie weg.

```fuga clean value="18:30:00"
(format "{}" 18:30)
```

```fuga clean value="2026-12-24"
(str 2026-12-24)
```

```fuga clean value=true
(= (str wall-clock) "2026-12-22 19:47:21")
;; @ 0 wall-clock 2026-12-22T19:47:21.9+01:00
```

Der Text eines `WallTime` hängt an der Zone des Rechners; wer ihn schreibt, ist nicht umgebungsfrei. Der Text eines Tags und einer Uhrzeit hängt an nichts:

```fuga finding=E-FREI-01@2
(defop text [(z WallTime)] -> String (str z))
(Stored s :type String :else (let [f text] ""))
1
```

```fuga clean value="18:30:00"
(Stored s :type String :else (str 18:30))
(stored s)
```

## Modell

```python
def time_text(value, run):
    """The text of a WallTime, a Date or a TimeOfDay."""
    if isinstance(value, WallTime):
        return ' '.join(time_text(part, run) for part in local(value, zone_of(run)))
    return str(value).partition('.')[0]
```
