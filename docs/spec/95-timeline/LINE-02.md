---
type: rule
id: LINE-02
title: "Verschiedene Namen"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-NAME-02
---
# LINE-02 Verschiedene Namen

> `Track` und `Marker` haben in einer `Timeline` verschiedene Namen.

Aus T1 des Pakets ([[ADR-0145]], Karte 4). Der Befund steht am späteren:

```fuga finding=E-NAME-02@3
(Timeline stueck
  (Track wind (Key 0:00 0.0))
  (Track wind (Key 0:00 1.0)))
1
```

Auch eine Spur und eine Marke:

```fuga finding=E-NAME-02@3,E-NAME-02@4
(Timeline stueck
  (Track sturm (Key 0:00 0.0))
  (Marker sturm 2:00)
  (Marker sturm 3:00))
1
```

In zwei Timelines darf derselbe Name stehen, und eine Spur darf heißen wie ihre Timeline oder wie ein Film:

```fuga clean value=1.0
(Video film :file "wal.mp4")
(Timeline a (Track film (Clip film 0:00)) (Track a (Key 0:00 0.25)))
(Timeline b (Track film (Key 0:00 0.75)))
(let [k (seconds 0.0)] (+ (track a.a k) (track b.film k)))
```

Zwei Löcher an der Stelle des Namens haben keinen gleichen, denn jedes kann noch ein anderer werden ([[HOLE-02]]):

```fuga clean open=holes unfinished=2,3
(Timeline stueck
  (Track _ (Key 0:00 1.0))
  (Track _ (Key 0:00 2.0)))
1
```

Die Meldung nennt beide:

```pycon
>>> [f.text for f in two_parts_of_one_name(gather(read('(Timeline stueck (Track a (Key 0:00 0.0)) (Marker a 0:01))')))]
['stueck hat schon einen Teil a']
```

## Modell

```python
@rule('LINE-02')
def two_parts_of_one_name(facts):
    for tree in facts.notes.get('timelines', []):
        named = sorted(named_parts(tree, 'Track') + named_parts(tree, 'Marker'), key=lambda p: p.path)
        for k, p in enumerate(named):
            if not is_blank(p.items[1]) and any(text_of(q.items[1]) == text_of(p.items[1]) for q in named[:k]):
                yield Finding('E-NAME-02', p.line, f'{text_of(tree.items[1])} hat schon einen Teil {text_of(p.items[1])}')
```
