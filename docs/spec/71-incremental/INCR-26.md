---
type: rule
id: INCR-26
title: "Was explain zum Rechnen zeigt"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 6.5, Nachtrag vom 03.12.2026 (NF Schritt 3, erster Teil)"
implementation: "`report` in [[71-incremental]] zeigt, wie oft ein Ausdruck läuft; Speicher und Budget kennt das Modell nicht (Kasten `memory`)"
---
# INCR-26 Was explain zum Rechnen zeigt

> Dazu zeigt `explain` je Ausdruck, der nicht klein ist, wie oft er läuft und warum ("läuft nicht", "einmal", "bei Änderung von …", "in jedem Tick, wegen …", "mit seinem Verbraucher"), und was steht, seit wann und mit wie viel Speicher; stehende Raster zählen ins Budget.

Aus dem Nachtrag vom 03.12.2026 zu kern 6.5, wörtlich ([[ADR-0085]]); „Dazu“ bezieht sich auf den Satz davor, der sagt, was `explain` sonst liefert: „`explain` liefert Daten (Passes, Raster mit Größe, Format und Speicher, Doppel-Buffer mit Grund, Readbacks, Ort), auch über MCP und in Tests prüfbar.“ Das Modell zeigt davon, wie oft ein Ausdruck läuft, als Bericht ([[71-incremental]], Z7). Aus der Folge der Zeichen ergeben sich die Wörter: „läuft nicht“ für eine Folge aus `-`, „einmal“ für L und danach S, „bei Änderung von …“ mit den Eingängen, die sich geändert haben, „in jedem Tick, wegen …“, und „mit seinem Verbraucher“ für Kleines, das im Bericht nicht steht. Zum Beispiel unter [[INCR-02]] sagt `explain` für den `for-each` „läuft nicht“ in Tick 2, sonst „bei Änderung von `n`“; hier für beide Zeilen „einmal“:

```pycon
>>> report('(sum [1 2 3])')
L S S S  (sum [1 2 3])
L S S S  [1 2 3]
```
