<div align="center">
    <h1>Ratatui Key Debug</h1>
    <img src="logo.png" width="230">
    <br/>

[Voir la version française](./README.fr_ca.md)


</div>


## Description

A simple TUI application for displaying what keyboard inputs Ratatui is receiving, as the Windows Terminal and VSCode intercept some keyboard shortcuts before Ratatui receives them.

On Windows, cyan **Crossterm** rows show events delivered by the Ratatui input backend. Yellow **Win32 only** rows show standalone Ctrl, Shift and Alt presses and releases read directly with `ReadConsoleInputW`. Shortcuts intercepted before reaching the console remain invisible.

![A screenshot of the TUI application](./Screenshot%202025-07-29%20103538.png)

## Copyright

Copyright belongs to © His Majesty the King in Right of Canada, as represented by the Minister of Agriculture and Agri-Food, 2025.
