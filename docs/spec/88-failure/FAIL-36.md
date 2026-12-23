---
type: rule
id: FAIL-36
title: "Das `!` in der Bibliothek"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-36 Das `!` in der Bibliothek

> In der Bibliothek endet ein Name genau dann auf `!`, wenn sein Operator an seinen Argumenten scheitern kann; `raise` hat keines, und Größen, die erst zur Laufzeit feststehen, und Grenzen zählen dabei nicht.
