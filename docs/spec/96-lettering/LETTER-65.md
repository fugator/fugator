---
type: rule
id: LETTER-65
title: "Was der Fehler an einem Keyword sagt"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`choices` in [[LETTER-22]]"
---
# LETTER-65 Was der Fehler an einem Keyword sagt

> Scheitert ein Aufruf an `:align`, `:anchor` oder `:digits`, steht im Fehler `"align"`, `"anchor"` oder `"digits"`, bei mehreren falschen Keywords das erste im Text.

Satz N65 aus dem dritten Nachtrag ([[ADR-0161]]). [[FAIL-18]] sagt es nur für `:blend`, und ein Programm kann den Text des Fehlers anzeigen:

```fuga clean value="align"
(let [art (fn [k] k)]
  (match (catch (layout "a" :align (art :links))) ((Ok l) "ok") ((Err f) f.text)))
```

```fuga clean value="digits" size=4x2
(let [art (fn [k] k)]
  (match (catch (text "a" :digits (art :breit) :anchor (art :oben))) ((Ok b) "ok") ((Err f) f.text)))
```

`:blend` zählt mit:

```fuga clean value="blend" size=4x2
(let [art (fn [k] k)]
  (match (catch (text "a" :blend (art :mix) :anchor (art :oben))) ((Ok b) "ok") ((Err f) f.text)))
```

```fuga clean value="anchor" size=4x2
(let [art (fn [k] k)]
  (match (catch (text "a" :anchor (art :oben) :blend (art :mix))) ((Ok b) "ok") ((Err f) f.text)))
```
