---
type: rule
id: DEVICE-58
title: "Ein Gerät, das nicht eingerichtet ist"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: W-HINWEIS-23
---
# DEVICE-58 Ein Gerät, das nicht eingerichtet ist

> Fehlt einem Gerät eine Angabe, ohne die der Host es nicht öffnen kann, ist es nicht da, und `check` gibt den Hinweis `W-HINWEIS-23`.

Satz N58 zu P17 ([[ADR-0124]]). So kann das Programm fertig sein, bevor die Technik steht: `ok?` ist falsch, und es gilt der Startwert.

```fuga finding=W-HINWEIS-23@1 value=false,false
(OscIn sensor :out [(abstand Float :init 3.0)])
(ok? sensor)
```
```fuga finding=W-HINWEIS-23@1 value=false
(OscOut qlab :address "10.0.0.5")
(ok? qlab)
```
```fuga clean value=true
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(ok? sensor)
```

Es kommt auch nicht wieder, und nach einem Swap, der die Angabe streicht, ist es weg ([[DEVICE-54]]):

```pycon
>>> run_session('(OscIn s :out [(x Float :init 3.0)])\n(ok? s)\n;; @ 1 s :back', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: s ist nicht eingerichtet und kommt nicht wieder
```
```fuga finding=W-HINWEIS-23@4 value=true,true,true,false
(OscIn s :port 9000 :out [(x Float :init 3.0)])
(ok? s)
;; === swap 2
(OscIn s :out [(x Float :init 3.0)])
(ok? s)
```
```fuga finding=W-HINWEIS-23@1 value=false,false,false,true
(OscIn s :out [(x Float :init 3.0)])
(ok? s)
;; === swap 2
(OscIn s :port 9000 :out [(x Float :init 3.0)])
(ok? s)
```

## Modell

```python
@rule('DEVICE-58')
def not_set_up(facts):
    for d in facts.notes.get('devices', []):
        missing = [word for word in DEVICES[d.items[0].text].needed if option(read_parts(d, 1)[1], word) is None]
        if missing:
            yield Finding('W-HINWEIS-23', d.line, f'{d.items[1].text} ist nicht eingerichtet und darum nicht da; es fehlt {", ".join(missing)}')
```
