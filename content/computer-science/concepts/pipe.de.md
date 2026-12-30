---
title: Pipe
original: "4c80000d"
---

Eine Verbindung zwischen zwei laufenden Programmen: Was das erste schreibt, kann
das zweite lesen. In der Shell erzeugt `|` eine.

In `grep error app.log | wc -l` laufen beide Programme gleichzeitig. `grep` findet die
Zeilen, und `wc` zählt sie. Keines weiß vom anderen, denn beide benutzen nur ihre
[Standardkanäle](concept:standard-streams).

Die Daten landen nie auf der Festplatte. Sie gehen durch einen kleinen Puffer im
Arbeitsspeicher, und wenn der voll ist, muss das erste Programm warten.
