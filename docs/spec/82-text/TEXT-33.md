---
type: rule
id: TEXT-33
title: "`<` an Strings"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# TEXT-33 `<` an Strings

> `<` ordnet zwei Strings nach dem ersten Codepunkt, in dem sie sich unterscheiden, und stellt einen String vor jeden längeren, der mit ihm beginnt.

Satz N52 zu Karte 5 und P11 ([[ADR-0112]]). Dass `String` das Interface `Ord` hat, sagt [[IFACE-21]].

```fuga clean value=true
(< "bar" "foyer")
```

```fuga clean value=true
(< "bar" "barbara")
```

```fuga clean value=false
(< "bar" "bar")
```

Nach Codepunkten, nicht nach dem Alphabet einer Sprache: Große Buchstaben stehen vor kleinen, und „Öl“ steht hinter „Zoo“ und hinter „anna“:

```fuga clean value=[true|true|true]
[(< "Zoo" "anna") (< "Zoo" "Öl") (< "anna" "Öl")]
```

## Modell

```python
LESS.append(lambda a, b: a < b if isinstance(a, str) and isinstance(b, str) else None)
```
