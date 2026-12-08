---
slug: bin-emptying
title: Entleerung
part: planning
summary: Füllstand und Füllstufe der Abfallbehälter lesen, den Schwellwert für voll einstellen sowie Leerungstouren planen und abschließen.
routes: []
module: waste
---

Der Aufgabenbereich **Entleerung** steht für Füllstand und Leerungstouren. Er baut auf
dem Bestand [Abfallbehälter](./bins.md) auf und ergänzt dessen Behälter um alles, was
mit ihrer Leerung zu tun hat: eine Füllstufe in Liste, Karte und Detailseite, den Filter
**Füllstufe**, die Leerungstouren in der Einsatzplanung und die Müllabfuhr in der Stadt
der Einrichtung auf dem [Dashboard](./dashboard.md).

Der Aufgabenbereich steht einem Mandanten erst zur Verfügung, wenn der Betreiber der
Instanz ihn für ihn [freigegeben](./admin-tenants.md#module-freigeben-und-sperren) hat. Der
Mandant schaltet ihn danach auf der Seite
[Aufgabenbereiche](./settings-areas.md#aufgabenbereiche-ein-und-ausschalten) ein, seine
Unterorganisationen folgen ihm. Damit ist auch der Bestand Abfallbehälter eingeschaltet,
und die Anwendung hält ihn an, solange die Entleerung läuft. Schaltest du die Entleerung
aus, bleiben die Behälter erhalten, tragen aber keine Füllstufe mehr, und die
Leerungstouren sind nicht mehr erreichbar. Die Messwerte der Sensoren an den Behältern
werden auch dann weiter erfasst. Schaltest du die Entleerung wieder ein, ist die Füllstufe
deshalb sofort aktuell und beginnt nicht erst mit der nächsten Messung.

## Füllstufe in Liste und Detailseite

In der Behälterliste trägt jede Zeile die Füllstufe, und der Filter **Füllstufe**
schränkt die Liste auf Behälter in einem bestimmten Zustand ein. Auf der Detailseite
eines Behälters steht rechts neben den Stammdaten der Bereich **Füllstand** mit der
Füllstufe, dem Füllstand in Prozent, dem Zeitpunkt der letzten Messung und der letzten
Leerung. Beim Zuordnen eines Sensors zeigt die Auswahl der Behälter dieselbe Füllstufe,
ebenso die Sensorseite beim verknüpften Behälter.

## Wie die Füllstufe zustande kommt

Der Füllstand ergibt sich aus der letzten Abstandsmessung des Sensors. Misst der Sensor
60 cm bei einer Behältertiefe von 120 cm, ist der Behälter zu 50 Prozent gefüllt; allgemein
gilt Füllstand gleich eins minus Abstand durch Tiefe. Daraus leitet Green Ecolution eine
von vier Füllstufen ab. **Voll** heißt, der Füllstand hat den Schwellwert der Organisation
erreicht, der der Behälter gehört. **Normal** gilt darunter. Auch der Filter nach Füllstufe
in der Liste beurteilt jeden Behälter nach dem Schwellwert seiner eigenen Organisation,
sodass ein gefilterter Behälter immer die Füllstufe trägt, nach der du gefiltert hast.

**Unbekannt** erscheint zuerst, wenn es noch keine Messung gibt oder die letzte Messung
älter ist als die Offline-Grenze der Organisation. Das ist dieselbe Grenze, nach der ein
Sensor als offline gilt, siehe
[Die Verbindungszustände](./sensors.md#die-verbindungszustande-vorbereitet-online-und-offline).
Ein Behälter, der nie gemessen hat, etwa weil er keinen Sensor trägt, bleibt deshalb
dauerhaft auf Unbekannt, auch wenn eine Leerungstour für ihn abgeschlossen wird.

**Geleert** steht ein Behälter nur dann, wenn die letzte Messung noch innerhalb der
Offline-Grenze liegt und der Behälter danach durch eine abgeschlossene Leerungstour
geleert wurde, denn die alte Messung beschreibt dann nicht mehr den Behälter. Ist die
Messung bereits zu alt, zeigt der Behälter Unbekannt. Sobald der Sensor wieder misst,
gilt die neue Messung.

## Den Schwellwert für voll einstellen

Ab welchem Füllstand ein Behälter als voll gilt, legt jede Organisation selbst fest.
Üblich sind 80 Prozent. Den Wert findest du in den Einstellungen der Organisation unter
[Aufgabenbereiche](./settings-areas.md#werte) im Feld **Behälter gilt als voll ab**, und
zwar auf der Karte **Entleerung**. Ohne eigene Eingabe gilt der Wert der übergeordneten
Organisation. Der Schwellwert bestimmt die Füllstufe in Liste und Karte und welche
Behälter die Tourenplanung vorschlägt. Bereits geplante Touren bleiben bei einer
Änderung unverändert.

## Behälter auf der Karte

Wenn die Entleerung eingeschaltet ist, zeigt die Karte die Behälter nach Füllstufe
eingefärbt. Was die Farben bedeuten, erklärt der Abschnitt **Füllzustand** in der
Legende, die du über das Fragezeichen unten links einblendest. Ohne die Entleerung hat
die Legende diesen Abschnitt nicht, und die Behälter erscheinen einfarbig. Das Fenster
eines Behälters mit dem Link **Zum Behälter** ist im Kapitel
[Abfallbehälter](./bins.md#behalter-auf-der-karte) beschrieben.

## Leerungstouren planen

Leerungstouren legst du auf demselben Board an wie Bewässerungseinsätze, siehe
[Einsatzpläne](./watering-plans.md). Sind mehrere Planungsmodule aktiv, wechselst du über
den Umschalter zwischen **Bewässerung** und **Leerung**; die Leerung hat die Adresse
`/plans?module=waste`. In der Spalte **Vorschläge** stehen dann die vollen Behälter. Du
markierst einen oder mehrere und klickst auf **Zu Leerungstour bündeln**, oder du wählst
die Behälter im Formular über **Behälter auswählen** aus. Dort wählt **Alle vollen
auswählen** sämtliche Behälter ab dem Schwellwert auf einmal aus.

Wie bei jedem Einsatzplan brauchst du ein Datum, ein Fahrzeug, die Mitarbeitenden und
einen Startpunkt. Für Leerungstouren gelten zwei zusätzliche Voraussetzungen. Das
Fahrzeug muss einen **Laderaum** haben, den du im
[Fahrzeugformular](./vehicles.md) einträgst, und unter **Einstellungen → Stationen** muss
es mindestens eine Station mit der Angabe **Laderaum entladen** geben, siehe
[Stationen](./settings-stations.md). An dieser Entladestelle leert das Fahrzeug seinen
Laderaum, bevor es zurückkehrt. Fehlt eine von beiden, kann Green Ecolution keine Route
berechnen und weist darauf hin.

Der Bedarf eines Behälters ist sein Volumen mal sein Füllstand. Ein Behälter mit der
Füllstufe Geleert zählt mit null Litern. Ist die Füllung unbekannt, rechnet die Planung
vorsichtig mit dem vollen Volumen. Aus der Summe berechnet Green Ecolution, wie viel
Laderaum die Tour braucht.

## Eine Leerungstour abschließen

Beim Beenden einer Tour fragt Green Ecolution für jeden Behälter, ob er geleert wurde.
Vorausgewählt ist **geleert**. Einen Behälter, den die Fahrerin oder der Fahrer nicht
leeren konnte, schaltest du aus. Zusätzlich kannst du für jeden Behälter die gesammelte
Menge in Litern eintragen; die Angabe ist freiwillig. Auf der Detailseite der Tour steht
danach, wie viele Behälter geleert wurden. Deren Füllstufe wechselt auf **Geleert**,
solange ihre letzte Messung noch nicht älter als die Offline-Grenze ist, sonst steht sie
auf Unbekannt, siehe
[Wie die Füllstufe zustande kommt](./bin-emptying.md#wie-die-fullstufe-zustande-kommt).

![Der Dialog zum Beenden einer Leerungstour mit der Angabe je Behälter, ob er geleert wurde](../images/bin-emptying-outcome.png)

## Rechte und Rolle

Die Berechtigung `collection_plan` regelt, wer Leerungstouren ansehen, anlegen,
bearbeiten und löschen darf. Das Anlegen einer Tour setzt zusätzlich das Recht voraus,
Startpunkte anzusehen. Die Behälter selbst steuert die Berechtigung `waste_bin`, siehe
[Abfallbehälter](./bins.md#rechte). Die mitgelieferte Rollenvorlage **Abfallsammlung**
bündelt alles, was für die tägliche Arbeit nötig ist: Behälter und Touren verwalten
sowie Sensoren, Fahrzeuge, Regionen und Startpunkte ansehen. Die Rechte wirken nur in
Organisationen, in denen der jeweilige Bereich eingeschaltet ist, siehe
[Mitarbeitende und Rollen](./settings-team.md#der-berechtigungskatalog).
