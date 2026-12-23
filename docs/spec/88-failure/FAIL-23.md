---
type: rule
id: FAIL-23
title: "`try` mit `:hold`"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "attempted in FAIL-22 schreibt beide"
---
# FAIL-23 `try` mit `:hold`

> `(try e :hold start)` steht für `(let [h (match (catch e) ((Ok v) v) ((Err _) (prev h start)))] h)`, mit einem Namen für `h`, der im Programm nicht vorkommt.
