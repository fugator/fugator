---
type: rule
id: STORE-02
title: "Jede Änderung im Journal"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "kern 4.2 Nr. 3"
---
# STORE-02 Jede Änderung im Journal

> In `:exact`-Islands steht jede Änderung im Journal.

Aus kern 4.2 Nr. 3, Satz 2 ([[ADR-0074]], Satz N2). Das Journal fehlt dem Modell (Kasten `journal` in [[60-islands]]). Ein `Save`, das eine exakte Island erreicht, in ihrem Körper oder über einen Aufruf, hält deshalb dort an; ohne `:replicate :exact` rechnet dieselbe Island:

```fuga clean open=journal
(Stored n :type Int :else 0)
(defisland zaehler :tick 60 :replicate :exact
  :out [(o Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (Save n k)
    (send k -> o)))
(port zaehler o)
```

```fuga clean value=0,1,2
(Stored n :type Int :else 0)
(defisland zaehler :tick 60
  :out [(o Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (Save n k)
    (send k -> o)))
(port zaehler o)
```

## Modell

```python
@rule('STORE-02')
def journaled(facts):
    """A Save that an exact island reaches stands in the journal, which the model lacks."""
    exact = [node.items[1].text for node in facts.notes.get('islands', []) if is_exact(island_head(node))]
    for node, islands in savers(facts):
        if set(islands) & set(exact):
            leave_open(facts, 'journal', f'Save in Zeile {node.line} in einer exakten Island')
    return []
```
