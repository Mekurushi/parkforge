# PokePark Wii demo project

This is a source-only Parkforge project for the Japanese PokePark Wii release
(`R8AJ01`). It does not contain game data or generated output.

The project demonstrates three source patterns:

- `ParkforgeCustomGate.fsc` is a shared source compiled into a new FSB file.
- `Gk0101Gate.fsb.patch/` replaces functions in an existing revision-specific
  FSB using addresses from `symbols.toml`.
- `Gk0101MuffinBox.fsb.patch/` keeps shared patch logic separate from its
  revision-specific `symbols.toml`.

Loose sources create new files. Existing files are modified through matching
`.patch/` directories.
