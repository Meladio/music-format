// music-format — .music container format and metadata extraction
// Copyright (c) 2026 Meladio project authors
// SPDX-License-Identifier: Apache-2.0

/* Header
 * Header is exactly 9 bytes.
 * 5 byte magic number + 2 byte version number + 2 byte flags
 */
const MAGIC: &[u8; 5] = b"NUMTL";

const VERSION_MAJOR: u8 = 1;
const VERSION_MINOR: u8 = 0;
// little-endian [major, minor]: 01 00 for 1.0.
const VERSION: u16 = u16::from_le_bytes([VERSION_MAJOR, VERSION_MINOR]);

const _: () = assert!(VERSION.to_le_bytes()[0] == VERSION_MAJOR);
const _: () = assert!(VERSION.to_le_bytes()[1] == VERSION_MINOR);
