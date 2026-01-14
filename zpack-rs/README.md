# ZPACK Rust Implementation

This is a Rust implementation of ZPACK, a post-linker binary compression tool for sizecoding and retro programming enthusiasts. It provides functionally equivalent compression and decompression to the C version, with the same ZX2 format and optimal dynamic programming encoder.

## Structure

The project is organized as a Cargo workspace with two crates:

- **zpack**: The core library implementing compression/decompression
- **zpack-cli**: Command-line interface matching the C version's functionality

## Features

- Optimal dynamic programming encoder for ZX2 format
- Fast decompression with detailed statistics
- 53-byte DOS COM decompressor stub
- Command-line interface compatible with the C version
- Comprehensive test suite with roundtrip verification

## Building

```bash
# Build the library and CLI
cargo build --release

# Run tests
cargo test

# Build just the CLI
cd zpack-cli && cargo build --release
```

## Usage

The CLI interface matches the C version:

```bash
# Compress a file
zpack -o output.com -O 0x500 input.com

# Decompress a file
zpack -D -o output.com input.com

# Compress with payload only (no stub)
zpack -p -o payload.bin input.com

# Decompress payload only
zpack -D -p -o output.com payload.bin
```

### Options

- `-o, --output <file>`: Output file name for packed program
- `-O, --origin <addr>`: Program base address (default 0x1100)
- `-c, --check`: Compress stdin and print statistics
- `-p, --payload`: Write out just the payload (without DOS stub)
- `-D, --decode`: Assume packed input and decompress
- `-h, --help`: Display help message

## Library API

```rust
use zpack::{compress, decompress};

// Compress data
let input = b"Hello, World!";
let compressed = compress(input)?;

// Decompress data
let (decompressed, stats) = decompress(&compressed)?;

assert_eq!(input.as_slice(), decompressed.as_slice());
println!("Compression ratio: {:.2}%", stats.compression_ratio());
```

## Testing

The crate includes extensive tests:

- **Unit tests**: Basic compression/decompression functionality
- **Roundtrip tests**: 19 tests covering various data patterns and sizes
- **CLI integration tests**: Command-line interface functionality

Run all tests with:

```bash
cargo test
```

## Compatibility

This Rust implementation is functionally equivalent to the C version and produces compatible output. Both versions:

- Use the same ZX2 compression format
- Include the same 53-byte DOS COM decompressor stub
- Use optimal dynamic programming for encoding
- Support the same command-line options and behavior

## Performance

The Rust implementation uses the same algorithms as the C version:

- Optimal encoding via dynamic programming
- O(n²) time complexity for compression
- O(n) time complexity for decompression
- Maximum offset of 255 bytes
- Maximum input size of 20KB

## License

MIT OR Apache-2.0 (consistent with Rust community standards)

## Acknowledgments

This Rust implementation is based on the C version by unlord/xylem, which builds on compression research from the z80 retro community, particularly the ZX0, ZX1, and ZX2 tools by Einar Saukas.
