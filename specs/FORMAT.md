# .music File Format Specification

<!--toc:start-->
- [.music File Format Specification](#music-file-format-specification)
  - [1. Overview](#1-overview)
  - [2. Design Principles](#2-design-principles)
  - [3. File Structure](#3-file-structure)
  - [4. Header](#4-header)
    - [4.1. Magic](#41-magic)
    - [4.2. Version](#42-version)
    - [4.3. Flags](#43-flags)
  - [5. Asset Index](#5-asset-index)
    - [5.1. Asset Types](#51-asset-types)
    - [5.2. Asset Flags](#52-asset-flags)
  - [6. Asset Data](#6-asset-data)
    - [6.1. Audio (AUDI)](#61-audio-audi)
    - [6.2. Cover Artwork (COVR)](#62-cover-artwork-covr)
    - [6.3. Lyrics (LYRC)](#63-lyrics-lyrc)
    - [6.4. Metadata (META)](#64-metadata-meta)
  - [7. Validation](#7-validation)
  - [8. Writing Files](#8-writing-files)
  - [9. Compatibility](#9-compatibility)
  - [10. Reserved for Future Versions](#10-reserved-for-future-versions)
<!--toc:end-->

**Version:** 1.0\
**Status:** Draft\
**File extension:** .music

## 1. Overview

The `.music` format is a binary container format designed to store a single
audio track alongside it's associated metadata and resources.

A `.music` may contain:

- One audio stream (.wav, .mp3, .m4a etc.).
- Album or track artwork (.jpg, .png etc.).
- Synchronized lyrics (.lrc or in other format).
- Descriptive metadata.

This format is designed to keep the original music file without transcoding or
modifying it.\
The format is application-independent. Any compatible implementation should be
able to read and write .music files without depending on Meladio.

## 2. Design Principles

1. **Audio preservation:** Audio data must remain byte for byte identical to
the original input.
2. **Self containment:** All resources associated with a audio track should be
stored in one file.
3. **Extensibility:** Future versions should be able to introduce new resource
types.
4. **Efficient access:** Implementations should be able to locate where
individual resources are without reading the whole file.
5. **Optional resources:** Artwork, lyrics or metadata must not be mandatory.
6. **Portability:** All integer fields must use explicitly defined fields
and widths.

## 3. File Structure

For now a `.music` file consists of three logical section:

1. Header
2. Asset Index
3. Asset Data

The physical layout might be:

`[Header][Asset Index][Asset Data]`

## 4. Header

The header should be exactly 8 bytes long.

|Field  |Offset|Size   |Description                  |
|-------|------|-------|-----------------------------|
|Magic  |0x00  |5 bytes|Identifier for `.music` file.|
|Version|0x05  |2 bytes|Format version.              |
|Flags  |0x07  |2 bytes|Reserved Feature Flags       |

### 4.1. Magic

First five bytes must contain the ASCII sequence:

`NUMTL` which is `4E 55 4D 54 4C` in Hex.

The reader must contain files with other magic value.

### 4.2. Version

The version is unsigned 16 bit integer in little-endian byte order.\
The format version is independent of the application version.

### 4.3. Flags

Flags are 16 bit integer in little-endian byte order.\
All bits are reserved in version 1.0 are reserved and must be written as zero.

Readers should reject files containing unsupported mandatory features.
Version 1.0 does not define any such features.

## 5. Asset Index

Asset index immediately follows header and starts at `0x09`.

It starts with 8 bit (1 byte) integer specifying the number of entries.

Each entry is exactly 24 bytes, and goes as:

|Field   |Size   |Description           |
|--------|-------|----------------------|
|Type    |4 bytes|Asset Identifier      |
|Flags   |4 bytes|Asset Specific Flags  |
|Offset  |8 bytes|Absolute file offset  |
|Size    |8 bytes|Asset size in byte    |

### 5.1. Asset Types

Version 1.0 defines following asset identifiers:

| Identifier | Asset        |
|------------|--------------|
| AUDI       | Audio Stream |
| COVR       | Cover Art    |
| LYRC       | Lyrics       |
| META       | Metadata     |

Exactly one AUDI entry is required. All other entries are optional.

An asset type must not appear more than once in a version 1 file.\
Unknown asset types should be ignored by readers when they are not
required to interpret the file.

### 5.2. Asset Flags

All asset flags are reserved in version 1.0 and must be zero.

## 6. Asset Data

Each asset occupies a contiguous range of byte in the file.

The location of the asset defined by it's offset and size (which should be
present in asset index entry):

`Asset End = Offset + Size`

An asset's offset is measured from the beginning of the file.\
Asset data must not overlap the header, index, or another asset.

### 6.1. Audio (AUDI)

The audio asset contains the original encoded audio stream.
The container does not require a particular audio codec.
The audio bytes must be stored unchanged.

The audio codec should be identified by the implementation using the audio
data or additional metadata.

### 6.2. Cover Artwork (COVR)

The artwork asset contains image data.\
Version 1 supports common image formats such as JPEG and PNG.

The image data must be stored unchanged.

### 6.3. Lyrics (LYRC)

The lyrics asset contains text encoded in UTF-8.\
Version 1 uses the LRC format for synchronized lyrics.

Implementations should preserve the original lyrics content when possible.

### 6.4. Metadata (META)

The metadata asset contains descriptive information about the track.

Version 1 uses UTF-8 encoded JSON.

Suggested fields include:

- title
- artist
- album
- album_artist
- genre
- track_number
- disc_number
- year
- duration_ms

All metadata fields are optional.

Unknown metadata fields must be preserved when rewriting a file, where
practical.

Example:

```json
{
  "title": "Example Track",
  "artist": "Example Artist",
  "album": "Example Album",
  "year": 2026
}
```

## 7. Validation

A reader must validate the following before accessing asset data:

- The file contains a complete header.
- The magic value is valid.
- The format version is supported.
- The asset index is completely present.
- Exactly one audio asset exists.
- Asset offsets and sizes are within file boundaries.
- Asset ranges do not overlap.
- Reserved fields contain valid values.

Readers must safely handle malformed files.

Offset and size calculations must detect integer overflow.

A reader must not allocate memory based solely on unvalidated sizes.

## 8. Writing Files

A writer must:

- Write a valid header.
- Write the asset index.
- Write all asset data.
- Ensure all offsets and sizes are correct.
- Ensure the resulting file passes validation.

Writers must not modify the original audio stream.

## 9. Compatibility

A reader must identify unsupported format versions and return an appropriate
error.

Future versions may introduce additional asset types, metadata fields, or
optional features.

Future changes must not silently alter the meaning of existing version 1
fields.

## 10. Reserved for Future Versions

The following features are outside the scope of version 1:

- Multiple audio streams.
- Embedded playlists.
- Audio chapters.
- Multiple artwork assets.
- Compression of individual assets.
- Digital signatures.
- Asset checksums.
- Encryption.
- Streaming-oriented layouts.

End of specification draft.
