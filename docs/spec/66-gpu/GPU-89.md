---
type: rule
id: GPU-89
title: "append holt einen Pool der GPU nur über readback"
status: proposed
decisions:
  - "[[ADR-0174]]"
diagnostic: E-GPU-19
---
# GPU-89 append holt einen Pool der GPU nur über readback

> Einen Pool auf der GPU ohne `readback` mit `append` an eine Sammlung auf der CPU zu hängen ist ein Fehler, `E-GPU-19`.

Antwort auf einer Karte ([[ADR-0174]]). `append` rechnet auf der CPU, wenn sein Ziel dort liegt, und zurück geht es nur über `readback` ([[GPU-11]]), den der Compiler nie von selbst einfügt ([[GPU-09]]). Der Fehler steht am `append`, und die Meldung nennt den Ausweg ([[GPU-10]]):

```fuga finding=E-GPU-19@2
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append (pool Int :capacity 4 :domain :cpu) funken))
```

Mit `readback` kommen die Werte einen Tick später, wie überall sonst ([[GPU-59]]), und der Hinweis auf die Kosten steht daneben ([[GPU-72]]):

```fuga finding=W-HINWEIS-11@3 value=<_|_|_|_>,<5|5|_|_>
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append (pool Int :capacity 4 :domain :cpu)
          (readback funken [])))
```

An einer Liste ist es dasselbe, denn sie liegt auf der CPU ([[GPU-06]]), auch wenn erst ein Name oder ein `filter` den Pool weiterreicht:

```fuga finding=E-GPU-19@3
(let [funken (pool Int :capacity 2 :init (fn [i] i))
      alt (filter funken (fn [x] (> x 0)))]
  (append [1] alt))
```

```fuga finding=W-HINWEIS-11@2 value=[1],[1|5|5]
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append [1] (readback funken [])))
```

Hin zur GPU braucht es nichts, und zwischen zwei Pools auf derselben Seite auch nicht:

```fuga clean value=gpu<5|5|_|_>
(let [neu (pool Int :capacity 2 :domain :cpu :init (fn [i] 5))]
  (append (pool Int :capacity 4) neu))
```

```fuga clean value=gpu<5|5|_|_>
(let [neu (pool Int :capacity 2 :init (fn [i] 5))]
  (append (pool Int :capacity 4) neu))
```

```fuga clean value=<5|5|_|_>
(let [neu (pool Int :capacity 2 :domain :cpu :init (fn [i] 5))]
  (append (pool Int :capacity 4 :domain :cpu) neu))
```

In einem GPU-Körper legt `append` etwas an, und das ist dort schon ein Fehler ([[GPU-29]]); `readback` hülfe da nicht:

```fuga finding=E-GPU-04@3
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (generate (vox 2 1 1) (fn [p]
    (count (append [1] funken)))))
```

An einer `Seq` auch; dass sie nie ein Ziel ist, steht daneben ([[COLL-65]]):

```fuga finding=E-GPU-19@2,E-SAMMLUNG-08@2
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append (range 2) funken))
```

Wo ein Loch noch sagen kann, auf welcher Seite ein Pool liegt, ist nichts sicher falsch ([[TYPE-35]]):

```fuga clean unfinished=1 value=_
(let [funken (pool Int :capacity 2 :domain _ :init (fn [i] 5))]
  (append [1] funken))
```

```fuga clean unfinished=2 value=_
(let [funken (pool Int :capacity 2 :init (fn [i] 5))
      ziel (pool Int :capacity 4 :domain _)]
  (append ziel funken))
```

```fuga clean unfinished=2 value=_
(let [funken (pool Int :capacity 2 :init (fn [i] 5))]
  (append _ funken))
```

Sieht der Prüfer nicht, auf welcher Seite ein Pool liegt, und macht das Programm Pools auf beiden, hält das Modell an (Kasten `pool-domains` in [[64-collections]]), wo es darauf ankommt:

```fuga clean open=pool-domains
(let [auf-gpu (pool Int :capacity 2 :init (fn [i] 5))
      auf-cpu (pool Int :capacity 2 :domain :cpu)
      f (fn [x] x)]
  (append [1] (f auf-gpu)))
```

```fuga clean open=pool-domains
(let [auf-gpu (pool Int :capacity 2 :init (fn [i] 5))
      auf-cpu (pool Int :capacity 2 :domain :cpu)
      f (fn [x] x)]
  (append (f auf-cpu) auf-gpu))
```

```fuga clean value=<5|_>
(let [auf-gpu (pool Int :capacity 2 :init (fn [i] 5))
      auf-cpu (pool Int :capacity 2 :domain :cpu)
      f (fn [x] x)
      neu (fn [x] [x])]
  (append (f auf-cpu) (neu 5)))
```

Liegen alle auf der GPU, liegt auch dieser dort:

```fuga finding=E-GPU-19@3
(let [funken (pool Int :capacity 2 :init (fn [i] 5))
      f (fn [x] x)]
  (append [1] (f funken)))
```

## Modell

Ob das Ziel oder die Sammlung dahinter ein Pool ist, sagt der Typ, und auf welcher Seite er liegt, `pool_domain` in [[64-collections]].

```python
@rule('GPU-89')
def append_to_the_cpu(facts):
    """At the append. The model asks for a side that the text does not show only where the finding hangs on it."""
    t, bodies = typing(facts), gpu_bodies(facts)
    for node in facts.notes.get('operations', []):
        if node.items[0].text != 'append' or len(node.items) != 3 or reported(node, bodies):
            continue
        to, what = node.items[1:]
        names, kinds = [getattr(final_type(n, t), 'name', '') for n in (to, what)], [collection_kind(n, facts) for n in (to, what)]
        if names not in (['List', 'Pool'], ['Pool', 'Pool']) or kinds[0] in ('gpu-pool', 'either-pool') or kinds[1] in ('pool', 'either-pool'):
            continue                                           # nothing that comes back, whatever the other side is
        if (names[0] == 'List' or pool_domain(to, t) is False) and pool_domain(what, t):
            yield Finding('E-GPU-19', node.line, 'append holt einen Pool der GPU auf die CPU; dazwischen gehört ein readback, (append xs (readback pool []))')
```
