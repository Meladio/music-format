# Metadata Extractor Specification

<!--toc:start-->
- [Metadata Extractor Specification](#metadata-extractor-specification)
  - [1. Overview](#1-overview)
  - [2. Design Principles](#2-design-principles)
  - [3. Input](#3-input)
  - [4. Output](#4-output)
  - [5. Metadata Schema](#5-metadata-schema)
    - [5.1. Extension Fields](#51-extension-fields)
  - [6. Extraction Rules](#6-extraction-rules)
    - [6.1. MP3 (ID3)](#61-mp3-id3)
    - [6.2. FLAC and Ogg (Vorbis Comments)](#62-flac-and-ogg-vorbis-comments)
    - [6.3. M4A / MP4](#63-m4a-mp4)
    - [6.4. WAV](#64-wav)
  - [7. Auxiliary Resources](#7-auxiliary-resources)
    - [7.1. Cover Artwork (`COVR`)](#71-cover-artwork-covr)
    - [7.2. Lyrics (`LYRC`)](#72-lyrics-lyrc)
  - [8. Validation and Error Handling](#8-validation-and-error-handling)
  - [9. Determinism and Conformance](#9-determinism-and-conformance)
  - [10. Out of Scope](#10-out-of-scope)
<!--toc:end-->

**Version:** 1.0\
**Status:** Draft\
**Related:** [FORMAT.md](FORMAT.md)

## 1. Overview

The metadata extractor reads an audio file and produces the `META` asset
described in [FORMAT.md](FORMAT.md), plus any auxiliary resources needed for
the `COVR` and `LYRC` assets.

The extractor is **read-only**. It does not modify, re-encode, or rewrite the
input file.

The extractor is **application-independent**. Any compatible implementation
should produce equivalent metadata for the same input.

## 2. Design Principles

1. **Non-destructive:** The input file must never be modified.
2. **Best effort:** Missing or malformed tags must not prevent extraction of
   the remaining metadata.
3. **No fabrication:** Values must come from the file or its stream properties.
   Do not infer metadata from the filename or path.
4. **Preservation:** Unknown metadata fields should be retained where practical
   so later rewrites do not lose information.
5. **Resource separation:** Binary resources (cover art) and lyrics are not
   embedded in the metadata JSON as base64 or similar encodings.
6. **Safety:** Untrusted sizes and offsets in tag data must be validated before
   allocation or reading.
7. **Determinism:** The same input must produce the same output.

## 3. Input

The extractor accepts the bytes of an audio file, or a path to one.

Supported container formats:

| Container | Typical extensions | Primary metadata |
|-----------|--------------------|------------------|
| MP3       | `.mp3`             | ID3v2, ID3v1      |
| FLAC      | `.flac`            | Vorbis comments   |
| Ogg       | `.ogg`, `.oga`, `.opus` | Vorbis comments |
| M4A/MP4   | `.m4a`, `.mp4`, `.aac` | iTunes `ilst` atoms |
| WAV       | `.wav`             | RIFF `INFO`, embedded ID3 |

Additional formats may be supported.

The container type must be detected from file content (magic bytes), not
solely from the file extension. An unrecognised container is an error.

## 4. Output

A successful extraction produces an `ExtractedTrack` conceptually containing:

| Field | Required | Description |
| ------- | ---------- | ------------- |
| `metadata` | yes | UTF-8 JSON object for the `META` asset. May be `{}`. |
| `cover` | no | Original image bytes and MIME type for the `COVR` asset. |
| `lyrics` | no | Lyrics text encoded as UTF-8 for the `LYRC` asset. |

`metadata` is a valid UTF-8 JSON object encoded as bytes. A file with no tags
still yields a valid result whose metadata object is `{}`.

Cover art bytes must be the original, unmodified image data. If no cover is
present, `cover` is absent.

## 5. Metadata Schema

The metadata JSON must be a JSON object. It must not be a top-level array or
primitive.

Suggested fields, all optional:

| Field | JSON type | Description |
| ------- | ----------- | ------------- |
| `title` | string | Track title |
| `artist` | string | Performing artist |
| `album` | string | Album title |
| `album_artist` | string | Album-level artist |
| `genre` | string | Genre name |
| `track_number` | integer | Track number, non-negative |
| `disc_number` | integer | Disc number, non-negative |
| `year` | integer | Four-digit year |
| `duration_ms` | integer | Duration in milliseconds, non-negative |

Rules:

- Absent fields must be omitted, not written as `null`.
- Empty or whitespace-only values must be omitted.
- Numbers must be JSON numbers, not strings.
- Text values must be valid Unicode strings.
- All fields are optional. `{}` is valid.

### 5.1. Extension Fields

Fields not listed above are allowed.

- `track_total` and `disc_total` may be emitted as integers when the source
  tag contains `N/M` form and the total is non-negative.
- Unknown tag data should be preserved under container-qualified keys so that
  rewriting the file can retain it:

  | Source | Key form | Example |
  | -------- | ---------- | --------- |
  | ID3v2 frame | `id3:<FRAME_ID>` | `"id3:TSOP"` |
  | Vorbis comment | `vorbis:<FIELD>` | `"vorbis:REPLAYGAIN_TRACK_GAIN"` |
  | MP4 atom | `mp4:<ATOM>` | `"mp4:©wrt"` |
  | RIFF INFO | `riff:<FOURCC>` | `"riff:ISFT"` |

  Qualified values may be strings or numbers. Binary frames must be skipped
  rather than encoded into JSON. Explicit `FORMAT.md` fields must not be
  duplicated under qualified keys unless the raw source value differs from the
  normalised field (for example a full date string under `id3:TDRC`).

## 6. Extraction Rules

### 6.1. MP3 (ID3)

Read ID3v2 (versions 2.2, 2.3, 2.4) first, then ID3v1 as a fallback. ID3v2
takes precedence over ID3v1 for the same field.

| ID3 frame | Field | Notes |
| ----------- | ------- | ------- |
| `TIT2` (`TT2`) | `title` | |
| `TPE1` (`TP1`) | `artist` | |
| `TALB` (`TAL`) | `album` | |
| `TPE2` (`TP2`) | `album_artist` | |
| `TCON` (`TCO`) | `genre` | Resolve numeric ID3v1 genre references when possible |
| `TRCK` (`TRK`) | `track_number` | `N/M` form also yields `track_total` |
| `TPOS` (`TPA`) | `disc_number` | `N/M` form also yields `disc_total` |
| `TDRC` / `TYER` (`TYE`) | `year` | Prefer `TDRC`; take four-digit leading year |
| ID3v1 fields | various | Fallback only when ID3v2 field is absent |

- Text frames may use Latin-1, UTF-16, UTF-16BE, or UTF-8. Decode according to
  the frame encoding byte.
- Remove trailing NUL terminators; preserve the remaining text.
- A genre listing such as `None` in tool output is an absent value, not a
  literal genre.
- `TDRC` may contain a full date. Store the leading four-digit year in `year`
  and preserve the raw date string under `id3:TDRC`.
- If a numeric field cannot be parsed, omit the numeric field and preserve the
  raw value under its qualified key.
- Duration comes from the MPEG stream properties (frame count/bitrate/sample
  rate), not from a tag.
- Do not take `track_number` from a filename prefix.

### 6.2. FLAC and Ogg (Vorbis Comments)

Field names are ASCII case-insensitive.

| Comment | Field |
| --------- | ------- |
| `TITLE` | `title` |
| `ARTIST` | `artist` |
| `ALBUM` | `album` |
| `ALBUMARTIST`, `ALBUM_ARTIST` | `album_artist` |
| `GENRE` | `genre` |
| `TRACKNUMBER` | `track_number` (and `track_total` for `N/M`) |
| `DISCNUMBER` | `disc_number` (and `disc_total` for `N/M`) |
| `DATE`, `YEAR` | `year` |

- Repeated fields for a text key should be joined in order with `", "`.
- Full date strings preserve their raw value under the qualified key as in
  §6.1.
- Duration comes from the stream properties.

### 6.3. M4A / MP4

Read the `ilst` metadata atoms.

| Atom | Field |
| ------ | ------- |
| `©nam` | `title` |
| `©ART` | `artist` |
| `©alb` | `album` |
| `aART` | `album_artist` |
| `©gen` / `gnre` | `genre` |
| `trkn` | `track_number` (and `track_total` when present) |
| `disk` | `disc_number` (and `disc_total` when present) |
| `©day` | `year` |

- Atom names use the four-byte identifiers including the `©` byte.
- Duration comes from the movie/mdia header, not from a tag.

### 6.4. WAV

Read the RIFF `INFO` list chunk and any embedded ID3 chunk. Embedded ID3 maps
as in §6.1.

| INFO ID | Field |
| --------- | ------- |
| `INAM` | `title` |
| `IART` | `artist` |
| `IPRD` | `album` |
| `IGNR` | `genre` |
| `ITRK` | `track_number` |
| `ICRD` | `year` |

Duration comes from the `fmt`/`data` chunks.

## 7. Auxiliary Resources

### 7.1. Cover Artwork (`COVR`)

- MP3: first `APIC` frame, preferring picture type `Front Cover` (`3`).
- FLAC: `METADATA_BLOCK_PICTURE` or `PICTURE` block, preferring front cover.
- Ogg: `METADATA_BLOCK_PICTURE` comment.
- MP4: `covr` atom.
- WAV: embedded ID3 `APIC`.

The image bytes must be stored unchanged. The extractor should report the
image MIME type when the container provides it. If no cover exists, the
resource is absent.

### 7.2. Lyrics (`LYRC`)

- MP3: `USLT` (unsynchronised) or `SYLT` (synchronised) frames.
- Other containers: `LYRICS` / `UNSYNCEDLYRICS` comments, `©lyr`, or embedded
  ID3 as applicable.

Lyrics must be decoded to UTF-8 text. The original text content should be
preserved where possible. Format conversion (for example producing LRC from
plain text) is outside the scope of extraction; the resource is the decoded
lyrics content as found.

## 8. Validation and Error Handling

- Extraction must never modify the input.
- Malformed or unknown tag frames must be skipped, not cause a panic.
- All frame sizes, block lengths, and offsets must be bounds-checked against
  the remaining file or tag data.
- Integer arithmetic on untrusted sizes must not overflow.
- Memory must not be allocated based on an unvalidated size field.
- A truncated or unreadable container returns an error.
- A readable container with no tags, or only malformed tags, returns a valid
  empty or partial metadata object.
- Unsupported containers return a clear "unsupported" error.
- Errors must be distinguishable from valid empty metadata.

## 9. Determinism and Conformance

- The same input bytes must produce the same extracted fields.
- JSON key order may vary between implementations, but an implementation
  should produce deterministic output for the same input.
- Serialisation must be valid UTF-8 JSON; a BOM should not be emitted.
- An extractor implementation conforms if, for every supported container, its
  output matches the mappings above and obeys §5 and §8.

Example output for an MP3 with ID3v2 tags for title, artist, album, and year:

```json
{
  "title": "Numb",
  "artist": "Linkin Park",
  "album": "Meteora",
  "year": 2003,
  "duration_ms": 187000
}
```

## 10. Out of Scope

- Transcoding or re-encoding audio.
- Editing or writing tags back to the source file.
- Reading cover art or lyrics into the metadata JSON.
- Online metadata lookup.
- Filename-based metadata inference.
- Checksums or signatures.
- Deciding whether extracted lyrics qualify as LRC.
