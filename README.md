# Parkforge

Parkforge is a source-to-ISO toolchain for PokéPark Wii mods. It extracts a
clean game ISO, applies project sources and patches, and rebuilds the result as
a development ISO.

Parkforge is under development. Project formats and APIs may still change.

## Project layout

```text
project.toml
original/<game-id>/
src/shared/
src/<game-id>/
build/<game-id>/
dist/
```

- `original/` contains immutable extracted game data.
- `src/shared/` contains sources shared by every supported revision.
- `src/<game-id>/` contains revision-specific sources and metadata.
- `build/` contains generated game trees.
- `dist/` contains rebuilt ISOs.

Loose sources create new files. A `<target>.patch/` directory modifies an
existing file. Shared and revision-specific patch directories at the same path
are merged before the patch is applied.

Extracted `.dan` and `.dac` archives remain directories in the project tree and
are repacked during ISO rebuilds.

## Project metadata

```toml
[project]
name = "Example mod"
version = "0.1.0"
maker-code = "99"
title-id-prefix = 0x99
# game-title = "Optional title override"

[games.R8AJ01]
display-name = "PokéPark Wii (Japan)"
```

The game title defaults to the project name followed by `v<version>`.
`game-title` overrides it.

`maker-code` changes the disc maker code.
`title-id-prefix` changes the TMD and ticket title IDs, giving the modified game
a separate title and save-data namespace.

## Workflow

```text
clean ISO -> original/ + src/ -> build/ -> patched ISO
```

Use `parkforge --help` for the available commands.

See the [PokéPark Wii demo project](examples/pokepark-wii-demo/) for a small
source and patch example.

Parkforge is licensed under the [MIT License](LICENSE).
