use zpack::{compress, decompress};

#[test]
fn test_single_byte() {
    let input = vec![42u8];
    let compressed = compress(&input).unwrap();
    let (decompressed, stats) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
    assert_eq!(stats.size, input.len());
}

#[test]
fn test_two_bytes_different() {
    let input = vec![1u8, 2u8];
    let compressed = compress(&input).unwrap();
    let (decompressed, stats) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
    assert_eq!(stats.size, input.len());
}

#[test]
fn test_two_bytes_same() {
    let input = vec![42u8, 42u8];
    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
    // Note: For very small inputs, compression overhead may make output larger
    // This is expected and the important thing is that it roundtrips correctly
}

#[test]
fn test_alphabet() {
    let input = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let compressed = compress(input).unwrap();
    let (decompressed, stats) = decompress(&compressed).unwrap();
    assert_eq!(input.as_slice(), decompressed.as_slice());
    assert_eq!(stats.size, input.len());
}

#[test]
fn test_repeated_pattern() {
    let input = b"ABCABCABCABCABC";
    let compressed = compress(input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input.as_slice(), decompressed.as_slice());
    // Should compress well due to repetition
    assert!(compressed.len() < input.len());
}

#[test]
fn test_long_repetition() {
    let input = vec![0xAAu8; 100];
    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
    // Should compress very well
    assert!(compressed.len() < input.len() / 2);
}

#[test]
fn test_mixed_content() {
    let mut input = Vec::new();
    // Mix of literals and potential copies
    input.extend_from_slice(b"Hello, World! ");
    input.extend_from_slice(b"Hello, World! ");
    input.extend_from_slice(b"Goodbye, World!");

    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
}

#[test]
fn test_binary_data() {
    let input: Vec<u8> = (0..=255).collect();
    let compressed = compress(&input).unwrap();
    let (decompressed, stats) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
    assert_eq!(stats.size, 256);
}

#[test]
fn test_large_random_pattern() {
    let mut input = Vec::new();
    // Create a pattern that has some structure
    for i in 0..200 {
        input.push((i % 16) as u8);
    }
    let compressed = compress(&input).unwrap();
    let (decompressed, stats) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
    assert_eq!(stats.size, input.len());
}

#[test]
fn test_highly_compressible() {
    // All zeros should compress very well
    let input = vec![0u8; 200];
    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
    // Should achieve excellent compression
    assert!(compressed.len() < 20);
}

#[test]
fn test_alternating_pattern() {
    let mut input = Vec::new();
    for i in 0..100 {
        input.push(if i % 2 == 0 { 0xAA } else { 0x55 });
    }
    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
}

#[test]
fn test_text_content() {
    let input = b"The quick brown fox jumps over the lazy dog. The quick brown fox jumps over the lazy dog.";
    let compressed = compress(input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input.as_slice(), decompressed.as_slice());
    // Repeated text should compress well
    assert!(compressed.len() < input.len());
}

#[test]
fn test_dos_com_style_data() {
    // Simulate some DOS COM program-like data
    let mut input = Vec::new();
    // Start with some code-like bytes
    input.extend_from_slice(&[0xB8, 0x00, 0x4C, 0xCD, 0x21]); // MOV AX, 4C00; INT 21
    // Add some repeated data
    for _ in 0..10 {
        input.extend_from_slice(&[0x90, 0x90, 0x90]); // NOP NOP NOP
    }
    // Add some string data
    input.extend_from_slice(b"Hello World$");

    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
}

#[test]
fn test_statistics_accuracy() {
    let input = b"AAABBBCCCDDDEEE";
    let compressed = compress(input).unwrap();
    let (decompressed, stats) = decompress(&compressed).unwrap();

    assert_eq!(input.as_slice(), decompressed.as_slice());
    assert_eq!(stats.size, input.len());
    assert_eq!(stats.packed, compressed.len());

    // Check that block counts make sense
    assert!(stats.blocks > 0);
    assert!(stats.bits > 0);

    // Sum of all block type counts should be reasonable
    let total_blocks: usize = stats.hist.iter().map(|h| h.count).sum();
    assert!(total_blocks > 0);
}

#[test]
fn test_max_offset_boundary() {
    // Test data that exercises the offset boundary
    let mut input = Vec::new();
    // Create a pattern where bytes are 255+ positions apart
    for i in 0..300 {
        input.push((i / 10) as u8);
    }
    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
}

#[test]
fn test_various_lengths() {
    // Test various input lengths to exercise edge cases
    for len in [1, 2, 3, 4, 5, 10, 50, 100, 500, 1000, 5000] {
        let input: Vec<u8> = (0..len).map(|i| (i % 256) as u8).collect();
        let compressed = compress(&input).unwrap();
        let (decompressed, stats) = decompress(&compressed).unwrap();
        assert_eq!(
            input, decompressed,
            "Failed for length {}",
            len
        );
        assert_eq!(stats.size, len);
    }
}

#[test]
fn test_sparse_repetitions() {
    // Test pattern where repetitions are far apart
    let mut input = Vec::new();
    for _i in 0..20 {
        input.push(0xFF);
        for j in 0..20 {
            input.push((j % 10) as u8);
        }
    }
    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
}

#[test]
fn test_literal_heavy() {
    // Test data with few repetitions (worst case for compression)
    let mut input = Vec::new();
    for i in 0..100 {
        input.push((i * 7 + 13) as u8); // Pseudo-random but deterministic
    }
    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
    // May not compress well, but should still roundtrip
}

#[test]
fn test_copy_heavy() {
    // Test data with many repetitions (best case for compression)
    let mut input = Vec::new();
    let pattern = b"PATTERN";
    for _ in 0..50 {
        input.extend_from_slice(pattern);
    }
    let compressed = compress(&input).unwrap();
    let (decompressed, _) = decompress(&compressed).unwrap();
    assert_eq!(input, decompressed);
    // Should compress extremely well
    assert!(compressed.len() < input.len() / 5);
}
