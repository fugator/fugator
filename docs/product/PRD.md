---
type: page
title: "PRD"
---
# Fugator: Anforderungen an das Produkt

Gerüst. Hier steht, wozu es Fugator gibt und woran es gemessen wird. Entscheidungen stehen unter `decisions/`, Regeln unter `spec/`. Die Abschnitte nennen, woraus sie geschrieben werden; geschrieben sind sie noch nicht.

## Zweck

Aus Blueprint v4 Abschnitt 1 ("Zweck und Leitentscheidungen") und Spezifikation v0.2 ("Zweck und Leitprinzipien").

## Für wen

## Ziele

## Nicht-Ziele

## Szenarien

Die Szenarien der Schlussprüfung (`brainstorming/abgleich.md` Abschnitt 0): `20a`/`20b`, A1 bis A6, ein Abend, Ausfall, Springen, Neustart. Je Szenario eine Notiz unter `product/`; durchgespielt werden sie von einem Treiber unter `model/drivers/`.

Geschrieben sind sieben, je eine Seite:

| Seite | Szenario | Thema aus der Liste oben |
| --- | --- | --- |
| [[SZ-01]] | Cues und Takt: eine Show-Minute mit Cues, Takt und einer Taste, die erst auf der nächsten Eins wirkt | |
| [[SZ-02]] | Klang treibt Bild: der Ton in seiner eigenen Island, das Bild folgt der Hüllkurve | |
| [[SZ-03]] | Partikel: Teilchen und Halos, die mit den Besuchern entstehen und vergehen | |
| [[SZ-04]] | Rückkopplung: ein Bild, das sein voriges Bild weiterträgt | |
| [[SZ-05]] | Ausfall, Springen und Neustart | Ausfall, Springen, Neustart |
| [[SZ-06]] | Live ändern: fünf Änderungen vor Publikum, jede ein Swap | Live ändern wie `20a`/`20b` |
| [[SZ-07]] | Ein Abend: Pult, drei Akte, Pause, Notfall und Saallicht | ein Abend (Automat aus Korpus 16) |

Jede Seite hat Lage, Ablauf und Programm, dazu was `python model/spec.py run` zum ganzen Programm sagt und was es an kleinen Programmen rechnet. Lage und Ablauf sagen, was die Show erwartet. Die Blöcke mit Fuga tragen keine Angaben und werden nicht geprüft; die Werte daneben gab `run`, und bis ein Treiber die Szenarien durchspielt, rechnet sie niemand nach. Die Programme sind neu geschrieben, nur SZ-07 übernimmt den Automaten aus Korpus 16. Noch ohne Seite sind die Programme `20a`/`20b` selbst und die Änderungsaufgaben A1 bis A6 (`brainstorming/korpus/aenderungen`).

## Woran es gemessen wird

Was Fuga zusagt, steht als Satz mit einer Funktion in der Spezifikation, Kapitel [[80-guarantees]]; das Modell legt jeder Zusage alle kleinen Fälle vor. Übernommen ist bisher [[ZS-10]]; die übrigen stehen in `brainstorming/formal.md` Abschnitt 5.

![[guarantees.base]]

## Zuschnitt des MVP

Aus Blueprint v4 Abschnitt 15.
