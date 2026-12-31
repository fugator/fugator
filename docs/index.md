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

Stand vom 17.12.2026, mit dem Paket Reparaturen ([[ADR-0080]]). Der Abschnitt ist von Hand geführt und nennt keine Zahlen, die veralten; die Zahlen von heute geben die Befehle:

| Was | Befehl |
| --- | --- |
| wie viele nummerierte Sätze von `brainstorming/kern.md` eine Regel haben | `python model/spec.py sources` |
| was der Spezifikation noch fehlt | `python model/spec.py gaps` |
| was auf Johannes wartet | `python model/spec.py queue` |
| wie viele Regeln, Fragen und Zusagen es gibt | die Zeile „Specification:“ von `python model/spec.py check` |

Entschieden ist mehr, als im Vault steht. Der Bestand steht in `brainstorming/kern.md`, ausführlich in `brainstorming/nd-abschluss.md`, `ne-abschluss.md` und `nf-abschluss.md`.

Was wartet und in der Tabelle oben fehlt, weil es noch keine Notiz ist:

| Was | Wo es steht |
| --- | --- |
| NF Schritt 3, zweiter Teil (Rechnen neben dem Tick): vorgelegt am 03.12.2026, nicht entschieden | `brainstorming/nf-abschluss.md` Abschnitt 6 |
| die offenen Gruppen NG bis NM und die einzelnen Punkte | `brainstorming/kern.md` 10.3 |
| das Vorgehen: Gruppen schließen, Spezifikation v0.3, Blueprint v5, Schlussprüfung | `brainstorming/abgleich.md` Abschnitt 0 |
| Formalisieren: offene Punkte; der Automat für die Zustellung zwischen zwei Islands steht in [[60-islands]], gezählt ist noch nicht, was er und der Interpreter gefunden haben (Abschnitt 12, Punkt 3) | `brainstorming/formal.md` Abschnitte 9, 11 und 12 |
| die Frage aus Punkt 7, ob die alten Kennungen `ZS`, `AN`, `NR` und die Codes der Meldungen englische Namen bekommen | `brainstorming/aufbau.md` Abschnitt 8; [[ADR-0001]] unter "Folgen" |

Ältere Texte, auf die Notizen verweisen: `brainstorming/blueprint-v4.md`, `brainstorming/spec-v0.2.md` und `brainstorming/agents-draft-0.1.md`. Die Recherchen stehen unter `research/`, die Machbarkeitsprobe unter `brainstorming/probe/`.

## Warum

![[decisions.base#All]]

## Was gilt

Die Spezifikation in Lesereihenfolge: [[00-foundations]], [[10-reading]], [[20-expressions]], [[30-names]], [[35-if]], [[36-cond]], [[40-state]], [[42-reset-when]], [[44-every-when]], [[46-entered]], [[48-for-each]], [[50-fn]], [[52-defop]], [[53-purity]], [[54-types]], [[56-records]], [[58-match]], [[59-interfaces]], [[60-islands]], [[61-ports]], [[62-effects]], [[63-transitions]], [[64-collections]], [[65-stored]], [[66-gpu]], [[67-rasters]], [[68-lag]], [[69-swap]], [[70-modules]], [[71-incremental]], [[72-sources]], [[73-library]], [[74-time]], [[75-identity]], [[76-camera]], [[77-draw]], [[78-math]], [[79-poses]], [[81-animation]], [[80-guarantees]], [[82-text]], [[83-state-operators]], [[84-own-signs]], [[85-data]], [[86-devices]], [[87-files]], [[88-failure]], [[89-native]], [[90-program]], [[91-sequences]], [[92-findings]], [[93-library-over-rasters]], [[94-states]], [[95-timeline]], [[96-lettering]], [[97-stereo]], [[98-finite]], [[99-cues]].

![[rules.base#All]]

## Wie wir arbeiten

[[conventions]] sagt, wo was hingehört und was geprüft wird. Begriffe stehen unter `glossary/`, die Sätze, mit denen Fugator Fehler und Knoten erklärt, unter `texts/` ([[findings]], [[nodes]]), die Arbeitsdateien bis hierher unter `brainstorming/`. Wie Agenten in diesem Ordner arbeiten, steht in `AGENTS.md` eine Ebene über dem Vault.
