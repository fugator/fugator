---
type: rule
id: NATIVE-02
title: "Die Schnittstelle"
status: decided
source: "kern 4.1 Nr. 9"
implementation: "keiner: Fremden Code rechnet das Modell nicht (Kasten `native-code` in [[89-native]])"
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-02 Die Schnittstelle

> Native Operatoren haben undurchsichtigen Zustand mit der Schnittstelle anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen (E1; "übernehmen" kommt mit E18 dazu).

Aus `kern.md` 4.1 Nr. 9, wörtlich ([[ADR-0131]], Satz N2). „Undurchsichtig“ heißt: Fugator sieht nicht hinein. Es kann eine Instanz anlegen und freigeben, und was sie sonst kann, sagt der Operator an seiner Erklärung: sichern und wiederherstellen mit `:snapshot` ([[NATIVE-27]]). Zurücksetzen lässt sich jede, notfalls indem Fugator sie freigibt und neu anlegt ([[NATIVE-42]]); ein Wort dafür braucht es nicht. „Übernehmen“, beim Swap mit neuen Parametern weiterrechnen, hat noch kein Wort; bis dahin läuft die Instanz weiter, und ihre Argumente kommen beim nächsten Aufruf.

`delay` ist nativ und hat trotzdem keinen undurchsichtigen Zustand ([[NATIVE-09]]).

Wann Fugator was davon tut:

| Wann | Was | Regel |
| --- | --- | --- |
| Der Aufruf läuft zum ersten Mal, oder ein Element kommt dazu | anlegen, dann rechnen | [[NATIVE-41]] |
| jeder Tick seines Kontexts | rechnen, auch wenn sich kein Argument ändert | [[INCR-24]] |
| Der Zweig läuft nicht | nichts; die Instanz bleibt liegen | [[NATIVE-41]], [[PREV-03]] |
| `reset-when` | neu beginnen | [[RESET-02]], [[NATIVE-42]] |
| Das Element geht | freigeben | [[NATIVE-41]] |
| Ein Swap findet den Aufruf wieder | weiterlaufen | [[SWAP-04]] bis [[SWAP-06]] |
| Er findet ihn wieder, aber mit anderem Operator oder anderem Code | neu beginnen; ein neuer Name allein ist kein anderer Operator | [[NATIVE-44]] |
| Ein Swap findet ihn nicht wieder | freigeben, aber erst nach der Bewährungszeit; in `:develop` ohne Snapshot beiseitelegen | [[SWAP-16]], [[NATIVE-03]] |
| Neustart mit `:resume true` | wiederherstellen, ohne Snapshot neu | [[STORE-23]], [[NATIVE-46]] |
| Der Aufruf bricht ab | freigeben und neu anlegen | [[NATIVE-04]] |
| Der Aufruf kommt nicht zurück | Fugator startet neu und sperrt den Aufruf | `ne-abschluss.md` 6.6 Nr. 8 |

Nichts davon rechnet das Modell; dass eine Instanz da ist, sieht der Prüfer ([[NATIVE-40]]).

Hier kann Fugator alles davon:

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque :snapshot)
(fluss 1.0)
```
