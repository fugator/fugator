---
type: rule
id: LET-06
title: "Der Reihe nach"
status: interpretation
source: "gefolgert aus kern 4.1 Nr. 4; so steht es nirgends"
implementation: "in `lookup_let` (LET-03)"
---
# LET-06 Der Reihe nach

> Ein Name ist von seiner Bindung an sichtbar: in den späteren Bindungen desselben `let` und im Körper. Ein Name, der im selben `let` erst später kommt, verdeckt den äußeren noch nicht.

```fuga clean value=1
(let [x 1]
  (let [a x
        x 2]
    a))
```
