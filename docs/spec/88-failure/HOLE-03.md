---
type: rule
id: HOLE-03
title: "Wo ein Loch stehen darf"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "scan in 20-expressions und typed in 54-types nehmen `_` am Kopf eines Aufrufs an, value_at rechnet die Argumente"
---
# HOLE-03 Wo ein Loch stehen darf

> Ein Loch steht überall, wo ein Ausdruck stehen darf, auch am Kopf eines Aufrufs und als Ziel eines `prev`; der Aufruf hat dann keinen Wert, und seine Argumente werden gerechnet.
