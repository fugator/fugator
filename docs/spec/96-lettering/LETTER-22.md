---
type: rule
id: LETTER-22
title: "Ein Keyword, das erst der Lauf zeigt"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-22 Ein Keyword, das erst der Lauf zeigt

> Ist das Keyword dort erst im Lauf ein anderes, scheitert der Aufruf in diesem Tick.

Satz N22 zu P7 ([[ADR-0161]]), wie an `:blend` ([[DRAW-96]]). In diesem Tick hat der Aufruf keinen Wert ([[88-failure]]):

```fuga clean value=_ size=4x2
(let [art (fn [k] k)]
  (text "a" :align (art :links)))
```

```fuga clean value=Satz[1.0|a@0.0/-0.5]
(let [art (fn [k] k)]
  (layout "a" :size 1.0 :align (art :left)))
```

Im nächsten Tick kann es wieder stimmen:

```fuga clean value=Satz[1.0|a@-0.5/-0.5],_,Satz[1.0|a@-0.5/-0.5]
(let [n (+ (prev n 0) 1)
      art (fn [k] k)]
  (layout "a" :size 1.0 :digits (if (= n 2) (art :breit) :natural)))
```

## Modell

Was der Fehler sagt, steht in [[LETTER-65]]. In einem `catch` gibt es dann etwas zu fangen, wie an `:blend` ([[FAIL-38]]).

```python
KNOWN = {**CHOICE, ':blend': BLENDS}
SEEN_LATE.extend(CHOICE)


def choices(options):
    """The keywords behind :align, :anchor and :digits, or those that hold without them. Another, which the checker did not
    see, fails the call in this tick; of several, also behind :blend, the first in the text."""
    for word, given in options.items():
        if word in KNOWN and given.text not in KNOWN[word]:
            failed(word[1:])
    return [options[word].text if word in options else words[0] for word, words in CHOICE.items()]
```
