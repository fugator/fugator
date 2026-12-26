---
type: rule
id: CUE-56
title: "Ein Swap und was noch wartet"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-56 Ein Swap und was noch wartet

> Nach einem Swap geschieht eine wartende Aktion nur, wenn sie hinter `:then` ihres Cues noch dasteht, und eine, die dazukommt, erst beim nächsten `Go` auf ihn.

Satz N56 zu P11 und W4 ([[ADR-0170]]). Cue 1 läuft und leert bei `k` = 14 die Leinwand. Wer das `Clear` vorher streicht, rettet das Bild; ein neues, das dazukommt, geht erst beim nächsten `Go` auf diesen Cue hinaus. Es bleibt bei der Zeit, die beim `Go` galt, und mit dem Cue geht auch, was hinter ihm wartet:

```pycon
>>> text = '''(defenum CanvasCmd (Clear) (Blau))
... (defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Int :init 0)]
...   (let [n (+ (prev n 0) (fold 0 cmd (fn [s c] (+ s (match c ((Clear) 1) ((Blau) 10))))))] (send n -> n)))
... (Cues M (Cue 1 :fade 0.1 :then [(Send welt cmd (Clear))]))
... (port welt n)
... ;; @ 2 (Go M)'''
>>> over_swaps(text, 10, 3, text)
[0, 0, 0, 0, 0, 0, 0, 0, 1, 1]
>>> over_swaps(text, 10, 3, text.replace(' :then [(Send welt cmd (Clear))]', ''))
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
>>> over_swaps(text, 10, 3, text.replace('(Send welt cmd (Clear))]', '(Send welt cmd (Blau)) (Send welt cmd (Clear)) (Send welt cmd (Clear))]'))
[0, 0, 0, 0, 0, 0, 0, 0, 1, 1]
>>> over_swaps(text, 10, 3, text.replace(':fade 0.1', ':fade 0.05'))
[0, 0, 0, 0, 0, 0, 0, 0, 1, 1]
>>> over_swaps(text, 10, 3, text.replace('Cue 1', 'Cue 2'))
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
```

Wer die Zeile streicht und sie dann doch zurückholt, bevor es so weit ist, holt das Leeren nicht zurück: Was wiederkommt, ist neu dazugekommen.

```pycon
>>> text = '''(defenum CanvasCmd (Clear))
... (defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Int :init 0)]
...   (let [n (+ (prev n 0) (count cmd))] (send n -> n)))
... (Cues M (Cue 1 :fade 0.1 :then [(Send welt cmd (Clear))]))
... (port welt n)
... ;; @ 2 (Go M)'''
>>> over_swaps(text, 10, 3, text.replace(' :then [(Send welt cmd (Clear))]', ''), 5, text)
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
```

## Modell

```python
def still_there(islands, name, waits):
    """What waits after a swap: the actions that still stand behind the :then of the active cue, as the new version writes them."""
    waiting, out = [text_of(a) for a in waits.actions], []
    for action in behind_word(written_now(islands, name)[1], ':then'):
        if text_of(action) in waiting:
            waiting.remove(text_of(action))
            out.append(action)
    return Waits(tuple(out), waits.since, waits.lasts)
```
