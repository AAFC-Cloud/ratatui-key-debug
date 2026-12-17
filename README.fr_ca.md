<div align="center">
    <h1>Ratatui Key Debug</h1>
    <img src="logo.png" width="230">
    <br/>

[Voir la version anglaise](./README.md)

</div>


## Description

Une application TUI simple pour afficher les entrées clavier reçues par Ratatui, car Windows Terminal et VSCode interceptent certains raccourcis clavier avant que Ratatui ne les reçoive.

Sous Windows, les lignes cyan **Crossterm** affichent les événements reçus par Ratatui. Les lignes jaunes **Win32 only** affichent les appuis et relâchements des touches Ctrl, Maj et Alt lus directement avec `ReadConsoleInputW`. Les raccourcis interceptés avant leur arrivée dans la console restent invisibles.

[![Capture d'écran de l'application TUI](./Screenshot%202025-07-29%20103538.png)]

## Droits d’auteur

Droits d’auteur appartiennent à © Sa Majesté le Roi du chef du Canada, qui est représenté par le ministre de l’Agriculture et de l’Agroalimentaire, 2025.