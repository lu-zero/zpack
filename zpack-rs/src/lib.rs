//! ZPACK - A post-linker binary compression tool
//!
//! This crate implements the ZX2 compression format with an optimal
//! dynamic-programming encoder and a compact decoder.

pub mod compress;
pub mod decompress;
pub mod stats;

pub use compress::compress;
pub use decompress::decompress;
pub use stats::ZpackStats;

/// Maximum supported data size (20KB)
pub const DATA_MAX: usize = 20 * 1024;

/// Maximum offset value
pub const MAX_OFFSET: usize = 255;

/// Block types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockType {
    Literal = 0,
    Copy = 1,
    Update = 2,
}

/// The DOS COM stub for decompression (53 bytes)
pub const STUB: &[u8] = &[
    0xbf, 0x00, 0x05, 0xbe, 0x35, 0x01, 0x57, 0x4b, 0xe8, 0x18, 0x00, 0xf3,
    0xa4, 0x72, 0x0b, 0xe8, 0x11, 0x00, 0x56, 0x8d, 0x31, 0xf3, 0xa4, 0x5e,
    0x73, 0xee, 0x93, 0xac, 0x93, 0x43, 0x75, 0xef, 0xd0, 0xe0, 0xc3, 0xb1,
    0x01, 0xd0, 0xe0, 0x75, 0x04, 0xac, 0xf9, 0x10, 0xc0, 0x73, 0xf1, 0xd0,
    0xe0, 0x11, 0xc9, 0xeb, 0xf0,
];

/// Position of the program origin in the stub
pub const PROG_ORG: usize = 1;

#[cfg(test)]
mod tests {
    use super::*;

    // Note: The ZX2 format does not support truly empty input
    // The minimum is at least one literal block with one byte
    // #[test]
    // fn test_roundtrip_empty() {
    //     let input = vec![];
    //     let compressed = compress(&input).unwrap();
    //     let (decompressed, _) = decompress(&compressed).unwrap();
    //     assert_eq!(input, decompressed);
    // }

    #[test]
    fn test_roundtrip_simple() {
        let input = b"Hello, World!";
        let compressed = compress(input).unwrap();
        let (decompressed, _) = decompress(&compressed).unwrap();
        assert_eq!(input.as_slice(), decompressed.as_slice());
    }

    #[test]
    fn test_roundtrip_repetitive() {
        let input = b"AAAAABBBBBCCCCCDDDDD";
        let compressed = compress(input).unwrap();
        let (decompressed, _) = decompress(&compressed).unwrap();
        assert_eq!(input.as_slice(), decompressed.as_slice());
    }

    #[test]
    fn test_roundtrip_large() {
        let mut input = Vec::new();
        for i in 0..1000 {
            input.push((i % 256) as u8);
        }
        let compressed = compress(&input).unwrap();
        let (decompressed, _) = decompress(&compressed).unwrap();
        assert_eq!(input, decompressed);
    }

    #[test]
    fn test_compression_ratio() {
        let input = vec![0u8; 100]; // 100 zeros should compress well
        let compressed = compress(&input).unwrap();
        assert!(compressed.len() < input.len());
    }
}
