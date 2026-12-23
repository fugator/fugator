---
type: rule
id: FAIL-35
title: "Der Name eines `defop` sagt darüber nichts"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "kein Befund fragt nach einem `!` im Namen; ob ein defop scheitern kann, sagt can_fail in FAIL-34 seinem Körper an"
---
# FAIL-35 Der Name eines `defop` sagt darüber nichts

> Der Name eines `defop` sagt darüber nichts: Er darf auf `!` enden und muss es nicht.
