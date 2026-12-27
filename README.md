# music-format

A binary container format for a music track, its artwork, lyrics and metadata.

## Overview

A `.music` file stores:

- One original audio stream, unchanged
- Optional cover artwork
- Optional synchronized lyrics
- Optional descriptive metadata

The format is application-independent and designed to be easy to read and write
without depending on Meladio.

## File Layout

A `.music` file is laid out as a header, an asset index, and the asset data:

![.music file layout](assets/file-layout.svg)

See [specs/FORMAT.md](specs/FORMAT.md) for the full specification.

## Status

Version 1.0 is a draft. The repository also contains the beginnings of a Rust
implementation.
