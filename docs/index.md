---
type: page
title: "Fugator"
---
# Fugator

Der Einstieg in den Vault. Diese Seite und die Kapitel sind von Hand geführte Karten; die Tabellen füllen sich aus den Eigenschaften der Notizen.

## Wozu

[[PRD]]: Zweck, Ziele, Nicht-Ziele, Szenarien.

## Was wartet

![[queue.base]]

## Stand

Stand vom 09.12.2026, zum Wechsel in das Repository ([[ADR-0009]]). Der Abschnitt ist von Hand geführt und wird kürzer, sobald die offenen Punkte Notizen sind.

Entschieden ist mehr, als im Vault steht. Der Bestand steht in `brainstorming/kern.md`, ausführlich in `brainstorming/nd-abschluss.md`, `ne-abschluss.md` und `nf-abschluss.md`. Im Vault stehen davon 13 von 110 nummerierten Sätzen; die Zahl von heute nennt `python model/spec.py gaps`.

Was wartet und in der Tabelle oben fehlt, weil es noch keine Notiz ist:

| Was | Wo es steht |
| --- | --- |
| NF Schritt 3, zweiter Teil (Rechnen neben dem Tick): vorgelegt am 03.12.2026, nicht entschieden | `brainstorming/nf-abschluss.md` Abschnitt 6 |
| die offenen Gruppen NG bis NM und die einzelnen Punkte | `brainstorming/kern.md` 10.3 |
| das Vorgehen: Gruppen schließen, Spezifikation v0.3, Blueprint v5, Schlussprüfung | `brainstorming/abgleich.md` Abschnitt 0 |
| Formalisieren: offene Punkte; der Automat für die Zustellung zwischen zwei Islands ist nicht gebaut | `brainstorming/formal.md` Abschnitte 9, 11 und 12 |
| Aufbau und Arbeitsweise: [[ADR-0001]], [[ADR-0006]], [[ADR-0007]] und [[ADR-0008]] sind am 09.12.2026 entschieden; Punkt 28 wartet weiter | `brainstorming/aufbau.md` Abschnitt 8 |
| zwei Befunde aus der Probe am Korpus: Das Modell urteilt unter Formen, die es nicht kennt; `run` stürzt bei einem langen Programmtext ab | `brainstorming/aufbau.md` 13.6 |

Seit dem 09.12.2026 gelaufen sind die Prüfung bei GitHub, mit `check` unter Windows und Linux, und die Skills `record-decision` und `review-change` in den Händen frischer Agenten (#10 bis #13). Nie gelaufen ist der Vault in Obsidian, soweit bekannt (`brainstorming/aufbau.md` 12.5 und 13.4).

Ältere Texte, auf die Notizen verweisen: `brainstorming/blueprint-v4.md`, `brainstorming/spec-v0.2.md` und `brainstorming/agents-draft-0.1.md`. Die Recherchen stehen unter `research/`, die Machbarkeitsprobe unter `brainstorming/probe/`.

## Warum

![[decisions.base#All]]

## Was gilt

Die Spezifikation in Lesereihenfolge: [[00-foundations]], [[10-reading]], [[20-expressions]], [[30-names]], [[35-if]], [[40-state]], [[80-guarantees]], [[90-program]].

![[rules.base#All]]

## Wie wir arbeiten

[[conventions]] sagt, wo was hingehört und was geprüft wird. Begriffe stehen unter `glossary/`, die Arbeitsdateien bis hierher unter `brainstorming/`. Wie Agenten in diesem Ordner arbeiten, steht in `AGENTS.md` eine Ebene über dem Vault.
