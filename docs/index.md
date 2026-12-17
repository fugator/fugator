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

Stand vom 09.12.2026, nach dem Wechsel in das Repository ([[ADR-0009]]) und den Entscheidungen zur Arbeitsweise. Der Abschnitt ist von Hand geführt und wird kürzer, sobald die offenen Punkte Notizen sind.

Entschieden ist mehr, als im Vault steht. Der Bestand steht in `brainstorming/kern.md`, ausführlich in `brainstorming/nd-abschluss.md`, `ne-abschluss.md` und `nf-abschluss.md`. Im Vault stehen davon 13 von 110 nummerierten Sätzen; die Zahl von heute nennt `python model/spec.py gaps`.

Was wartet und in der Tabelle oben fehlt, weil es noch keine Notiz ist:

| Was | Wo es steht |
| --- | --- |
| NF Schritt 3, zweiter Teil (Rechnen neben dem Tick): vorgelegt am 03.12.2026, nicht entschieden | `brainstorming/nf-abschluss.md` Abschnitt 6 |
| die offenen Gruppen NG bis NM und die einzelnen Punkte | `brainstorming/kern.md` 10.3 |
| das Vorgehen: Gruppen schließen, Spezifikation v0.3, Blueprint v5, Schlussprüfung | `brainstorming/abgleich.md` Abschnitt 0 |
| Formalisieren: offene Punkte; der Automat für die Zustellung zwischen zwei Islands steht in [[60-islands]], gezählt ist noch nicht, was er und der Interpreter gefunden haben (Abschnitt 12, Punkt 3) | `brainstorming/formal.md` Abschnitte 9, 11 und 12 |
| Aufbau und Arbeitsweise: [[ADR-0001]], [[ADR-0006]], [[ADR-0007]], [[ADR-0008]] und [[ADR-0015]] sind am 09.12.2026 entschieden, Punkt 28 ist als [[ADR-0010]] vorgelegt. Es wartet weiter die Frage aus Punkt 7, ob die alten Kennungen `ZS`, `AN`, `NR` und die Codes der Meldungen englische Namen bekommen | `brainstorming/aufbau.md` Abschnitt 8; [[ADR-0001]] unter "Folgen" |

Seit dem 09.12.2026 gelaufen sind die Prüfung bei GitHub, mit `check` und `selftest.py` unter Windows und Linux und mit `mutation.py` unter Linux, der Skill `record-decision` (#10 bis #13) und der Skill `review-change` in den Händen frischer Agenten, die die Änderung nicht geschrieben hatten. Nie gelaufen sind, soweit bekannt, der Vault in Obsidian (`brainstorming/aufbau.md` 12.5 und 13.4) und `mutation.py` unter Windows. Nicht erprobt ist, soweit bekannt, ob ein Arbeiter mit dem kleineren Modell eine Regel schreibt, die hält ([[ADR-0008]] unter "Entscheidung").

Ältere Texte, auf die Notizen verweisen: `brainstorming/blueprint-v4.md`, `brainstorming/spec-v0.2.md` und `brainstorming/agents-draft-0.1.md`. Die Recherchen stehen unter `research/`, die Machbarkeitsprobe unter `brainstorming/probe/`.

## Warum

![[decisions.base#All]]

## Was gilt

Die Spezifikation in Lesereihenfolge: [[00-foundations]], [[10-reading]], [[20-expressions]], [[30-names]], [[35-if]], [[40-state]], [[42-reset-when]], [[44-every-when]], [[46-entered]], [[48-for-each]], [[50-fn]], [[52-defop]], [[53-purity]], [[54-types]], [[56-records]], [[58-match]], [[59-interfaces]], [[60-islands]], [[61-ports]], [[62-effects]], [[63-transitions]], [[64-collections]], [[66-gpu]], [[67-rasters]], [[70-modules]], [[73-library]], [[74-time]], [[80-guarantees]], [[90-program]].

![[rules.base#All]]

## Wie wir arbeiten

[[conventions]] sagt, wo was hingehört und was geprüft wird. Begriffe stehen unter `glossary/`, die Arbeitsdateien bis hierher unter `brainstorming/`. Wie Agenten in diesem Ordner arbeiten, steht in `AGENTS.md` eine Ebene über dem Vault.
