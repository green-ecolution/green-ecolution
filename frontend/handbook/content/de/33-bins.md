---
slug: bins
title: Abfallbehälter
part: planning
summary: Abfallbehälter erfassen, einen Sensor zuordnen, die Detailseite lesen und sie auf der Karte finden, auch ohne den Aufgabenbereich Entleerung.
routes: ['/bins', '/bins/$binId', '/bins/new', '/bins/$binId/edit']
module: bins
---

Der Bestand **Abfallbehälter** erweitert Green Ecolution um Behälter mit Nummer, Volumen,
Tiefe und Standort. Er steht einem Mandanten erst zur Verfügung, wenn der Betreiber der
Instanz ihn für ihn [freigegeben](./admin-tenants.md#module-freigeben-und-sperren) hat.
Ob der Mandant ihn nutzt, ergibt sich aus seinen Aufgabenbereichen: Ein Bestand ist
eingeschaltet, solange mindestens ein Aufgabenbereich darauf aufbaut, siehe
[Aufgabenbereiche](./settings-areas.md#aufgabenbereiche-ein-und-ausschalten). Für
Abfallbehälter ist das die [Entleerung](./bin-emptying.md). Sobald der Bestand
eingeschaltet ist, erscheinen der Bereich **Abfallbehälter** unter **Bestand** in der
Seitennavigation und die Behälter auf der Karte.

Der Bestand zeigt nur, was zu einem Behälter selbst gehört. Füllstufe, Füllstand,
Schwellwert und Leerungstouren liefert der Aufgabenbereich Entleerung. Ist er
ausgeschaltet, trägt kein Behälter eine Füllstufe, weder in der Liste noch auf der Karte,
auf der Detailseite oder in der Auswahl eines Sensors. Die Füllmessungen der Sensoren
erfasst die Anwendung trotzdem weiter, sodass die Füllstufe nach dem Einschalten der
Entleerung gleich wieder aktuell ist.

## Die Behälterliste lesen

Unter **Abfallbehälter** stehen alle Behälter, auf die du zugreifen darfst. Über das
Suchfeld findest du einen Behälter anhand seiner Nummer. Jede Zeile nennt die
Behälternummer, das Volumen und den zugeordneten Sensor, sofern es einen gibt. Behälter
ohne Sensor tragen den Hinweis **Kein Sensor**. Ist die Entleerung eingeschaltet, trägt
jede Zeile zusätzlich die Füllstufe, und der Filter **Füllstufe** schränkt die Liste auf
Behälter in einem bestimmten Zustand ein.

![Die Liste der Abfallbehälter mit Suche, Füllstufenfilter und der Füllstufe jedes Behälters](../images/bins-list.png)

## Einen Behälter erfassen

Über **Neuen Behälter erfassen** öffnet sich das Formular. Du trägst die Behälternummer
ein, etwa B-0042, das Volumen in Litern und die Tiefe in Zentimetern. Die Tiefe ist der
Abstand vom Sensor bis zum Behälterboden; aus ihr berechnet sich später der Füllstand.
Dazu wählst du die Organisation, der der Behälter gehört, und setzt den Standort mit einem
Klick auf die Karte. Den Marker kannst du danach noch verschieben. Nach dem Speichern
erscheint der Behälter in der Liste. Über **Behälter bearbeiten** auf der Detailseite
änderst du Nummer, Größe und Standort später, und im Menü **Weitere Aktionen** löschst du
einen Behälter nach einer Rückfrage. Dabei wird er aus allen geplanten Leerungstouren
genommen, seine Kommentare werden gelöscht, und ein verbundener Sensor wird freigegeben,
bleibt aber aktiviert.
Im selben Menü steht **In andere Organisation verschieben**, sofern du Behälter in
mindestens einer weiteren Organisation bearbeiten darfst; ein verbundener Sensor zieht
mit dem Behälter um.

## Einen Sensor zuordnen

Den Füllstand meldet ein Abstandssensor, der von oben die Entfernung zur Füllung misst.
Als Sensormodell steht bislang **GE Distance (simuliert)** zur Verfügung, ein simulierter
Ultraschallsensor, der den Abstand vom Deckel zur Füllung meldet. Im Messprofil seiner
Detailseite steht dieser Wert als **Abstand** in cm. Die Zuordnung läuft über die
[Sensorverwaltung](./sensor-installation.md). Beim Aktivieren
eines Sensors wählst du als Ziel einen Abfallbehälter aus, den die Anwendung nach der
Entfernung zu deinem Standort sortiert. Alternativ weist du in der Sensordetailansicht
einen anderen Behälter zu oder hebst die Verknüpfung über **Behälterverknüpfung
aufheben** wieder auf. Ein Behälter kann höchstens einen Sensor haben, und ein Sensor
sitzt an höchstens einem Behälter. Beide müssen zur selben Organisation gehören.

## Die Detailseite

Die Detailseite eines Behälters zeigt die **Stammdaten** mit Nummer, Volumen, Tiefe,
Koordinaten, Datenquelle, dem Zeitpunkt der letzten Änderung und dem verbundenen Sensor.
Ist die Entleerung eingeschaltet, steht rechts daneben der Bereich **Füllstand**, den
das Kapitel [Entleerung](./bin-emptying.md#fullstufe-in-liste-und-detailseite)
beschreibt.

Darunter können alle, die auf den Behälter zugreifen dürfen, Kommentare hinterlassen,
etwa zu einem beschädigten Deckel oder einem zugestellten Standplatz. Eigene Kommentare
lassen sich nachträglich bearbeiten, was als **(bearbeitet)** vermerkt wird, oder nach
einer Rückfrage löschen. Kommentare anderer lassen sich nur lesen.

![Die Detailseite eines Abfallbehälters mit Stammdaten und Füllstand](../images/bin-detail.png)

## Behälter auf der Karte

Die Karte zeigt die Behälter als Marker. Die Marker bleiben einfarbig, solange die
Entleerung ausgeschaltet ist, und die Legende hat keinen Abschnitt für Behälter. Mit
eingeschalteter Entleerung färbt die Karte sie nach Füllstufe, siehe
[Entleerung](./bin-emptying.md#behalter-auf-der-karte). Ein Klick auf einen Behälter
öffnet ein Fenster mit der Behälternummer und dem Link **Zum Behälter**, der zur
Detailseite führt. Führt ein gespeicherter Link auf einen Behälter, der inzwischen
gelöscht oder für dich nicht sichtbar ist, meldet das Fenster stattdessen, dass der
Behälter nicht gefunden wurde.

## Rechte

Die Berechtigung `waste_bin` regelt, wer Behälter ansehen, anlegen, bearbeiten und
löschen darf. Sie wirkt nur in Organisationen, in denen der Bestand eingeschaltet ist,
siehe [Mitarbeitende und Rollen](./settings-team.md#der-berechtigungskatalog).
