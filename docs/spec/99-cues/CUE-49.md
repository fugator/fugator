---
type: rule
id: CUE-49
title: "Schwarz und still"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-49 Schwarz und still

> Solange Panic an ist, zeigt jeder Ausgang für Bild ohne `:role :performer` Schwarz und jeder für Ton Stille.

Satz N49 zu F5 ([[ADR-0170]]). Was das Publikum sieht und hört, ist weg; Julia sieht auf ihrem Display weiter, was sie malt. Ein `NdiOut` schickt dann ein durchsichtiges Bild ([[NDI-17]]). Eine Sitzung, in der Panic von `k` = 2 bis `k` = 6 und wieder ab `k` = 10 an ist und das Programm die ganze Zeit dasselbe ausgibt:

```pycon
>>> text = '''(Venue saal (Output wand :size [1 1]))
... (AudioOut boxen)
... (defisland ton :tick 48000 :block 400 (output boxen 0.5))
... (output wand (generate (rel 1.0) (fn [p] 1.0)))
... ;; @ 2 (Panic)
... ;; @ 6 (Panic)
... ;; @ 10 (Panic)'''
>>> islands = run_until(text, 7, (1, 1))
>>> [str(goes_out(islands, 'wand', SHOW.time(k))) for k in (0, 1, 2, 4, 5, 6, 8, 10)]
['1x1[1.0]', '1x1[1.0]', 'None', 'None', 'None', '1x1[1.0]', '1x1[1.0]', 'None']
>>> [goes_out(islands, 'boxen', SHOW.time(k)) for k in (0, 1, 2, 4, 5, 6, 8, 10)]
[0.5, 0.5, 0.0, 0.0, 0.0, 0.5, 0.5, 0.0]
```

Welches Display eines auf der Bühne ist, sagt `:role :performer` am `Output`; mehr weiß das Modell davon nicht und hält sonst daran (Kasten `library`):

```pycon
>>> stays_bright(read('(Output julia :role :performer)')[0]), stays_bright(read('(Output wand)')[0])
(True, False)
```

## Modell

```python
def goes_out(islands, target, time):
    """What an output for a picture shows or one for sound plays at this time: None for black, 0.0 for silence, or what the
    program gives it."""
    sink = islands.heads.sinks[target]
    dark = islands.desk is not None and goes_dark([t for t in islands.desk.panics if t <= time]) and not stays_bright(sink.node)
    if sink.what == 'sound':
        return 0.0 if dark else sounds(islands, target, time)
    return None if dark and sink.what == 'image' else stands(islands, target, time)


def stays_bright(node):
    return node is not None and (':role', ':performer') in zip(map(text_of, node.items), map(text_of, node.items[1:]))
```
