---
type: rule
id: FAIL-28
title: "`Result` mit der falschen Zahl von Typen"
status: decided
diagnostic: E-TYP-03
decisions:
  - "[[ADR-0125]]"
implementation: "type_from in 54-types nimmt Result mit einem oder zwei Typen (LEFT_OUT)"
---
# FAIL-28 `Result` mit der falschen Zahl von Typen

> `Result` mit keinem oder mit mehr als zwei Typen ist `E-TYP-03`.
