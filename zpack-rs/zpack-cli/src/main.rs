use clap::Parser;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use zpack::{compress, decompress, BlockType, ZpackStats, PROG_ORG, STUB};

#[derive(Parser)]
#[command(name = "zpack")]
#[command(about = "ZPACK - A post-linker binary compression tool", long_about = None)]
struct Cli {
    /// Output file name for packed program
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Program base address (default 0x1100)
    #[arg(short = 'O', long, default_value = "0x1100", value_parser = parse_hex)]
    origin: u16,

    /// Compress stdin and print statistics
    #[arg(short, long)]
    check: bool,

    /// Write out just the payload
    #[arg(short, long)]
    payload: bool,

    /// Assume packed input and decompress
    #[arg(short = 'D', long)]
    decode: bool,

    /// Input binary file
    input: Option<PathBuf>,
}

fn parse_hex(s: &str) -> Result<u16, std::num::ParseIntError> {
    if let Some(hex) = s.strip_prefix("0x") {
        u16::from_str_radix(hex, 16)
    } else if let Some(hex) = s.strip_prefix("0X") {
        u16::from_str_radix(hex, 16)
    } else {
        s.parse()
    }
}

fn load_input(input: Option<&PathBuf>) -> io::Result<Vec<u8>> {
    match input {
        None => {
            let mut buffer = Vec::new();
            io::stdin().read_to_end(&mut buffer)?;
            Ok(buffer)
        }
        Some(path) if path.to_str() == Some("-") => {
            let mut buffer = Vec::new();
            io::stdin().read_to_end(&mut buffer)?;
            Ok(buffer)
        }
        Some(path) => fs::read(path),
    }
}

fn store_output(output: Option<&PathBuf>, data: &[u8]) -> io::Result<()> {
    match output {
        None => {
            io::stdout().write_all(data)?;
            Ok(())
        }
        Some(path) if path.to_str() == Some("-") => {
            io::stdout().write_all(data)?;
            Ok(())
        }
        Some(path) => fs::write(path, data),
    }
}

fn digits(mut v: usize) -> usize {
    let mut ret = 1;
    while v >= 10 {
        v /= 10;
        ret += 1;
    }
    ret
}

fn print_stats(stats: &ZpackStats, decode_mode: bool, payload_only: bool) {
    eprintln!("Encoded size: {} bits", stats.bits);
    eprintln!(
        "Packed ratio: {}/{} ({:.2}%)",
        stats.packed,
        stats.size,
        100.0 * stats.packed as f64 / stats.size as f64
    );

    // Size columns based on total values
    let cnt_width = digits(stats.blocks);
    let bits_width = digits(stats.bits);

    let print_stat = |label: &str, hist_idx: usize| {
        let h = &stats.hist[hist_idx];
        let efficiency = if h.bytes == 0 {
            0.0
        } else {
            100.0 * h.bits as f64 / (h.bytes * 8) as f64
        };
        eprintln!(
            "{:>9}: {:>width_cnt$}, {:>width_bits$} bits, decodes {:>4} bytes ({:.2}%)",
            label,
            h.count,
            h.bits,
            h.bytes,
            efficiency,
            width_cnt = cnt_width,
            width_bits = bits_width
        );
    };

    print_stat("Literal", BlockType::Literal as usize);
    print_stat("Update", BlockType::Update as usize);
    print_stat("Copy", BlockType::Copy as usize);
    eprintln!(
        "{:>9}: {:>width_cnt$}, {:>width_bits$} bits",
        "EOF",
        1,
        9,
        width_cnt = cnt_width,
        width_bits = bits_width
    );
    eprintln!(
        "{:>9}: {:>width_cnt$}, {:>width_bits$} bits",
        "Total",
        stats.blocks,
        stats.bits,
        width_cnt = cnt_width,
        width_bits = bits_width
    );

    if decode_mode && payload_only {
        eprintln!("Decoded size: {} bytes", stats.size);
    } else if !decode_mode {
        eprintln!("Decoder size: {} bytes", STUB.len());
        let total_size = stats.packed + STUB.len();
        eprintln!(
            "Binary ratio: {}/{} ({:.2}%)",
            total_size,
            stats.size,
            100.0 * total_size as f64 / stats.size as f64
        );
    } else {
        // Decode mode without payload flag
        eprintln!("Decoder size: {} bytes", STUB.len());
        let total_size = stats.packed + STUB.len();
        eprintln!(
            "Binary ratio: {}/{} ({:.2}%)",
            total_size,
            stats.size,
            100.0 * total_size as f64 / stats.size as f64
        );
    }
}

fn find_stub(data: &[u8], origin: u16) -> Option<usize> {
    if data.len() < STUB.len() {
        return None;
    }

    // Create a modified stub with the given origin
    let mut stub_copy = STUB.to_vec();
    stub_copy[PROG_ORG..PROG_ORG + 2].copy_from_slice(&origin.to_le_bytes());

    if data.starts_with(&stub_copy) {
        Some(STUB.len())
    } else {
        None
    }
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    // Validate arguments
    if cli.check {
        if cli.input.is_some() {
            eprintln!("Error: Do not provide <binary> with -c --check!");
            std::process::exit(1);
        }
    } else {
        if cli.output.is_none() {
            eprintln!("Error: Output -o <program> is required!");
            std::process::exit(1);
        }
        if cli.input.is_none() {
            eprintln!("Error: No <binary> specified!");
            std::process::exit(1);
        }
    }

    // Load input
    let input_path = if cli.check {
        None
    } else {
        cli.input.as_ref()
    };
    let input_data = load_input(input_path)?;

    if cli.decode {
        // Decompress mode
        let (payload_data, _origin, stats) = if cli.payload {
            // Decompress just the payload
            let (data, stats) = decompress(&input_data)?;
            (data, cli.origin, stats)
        } else {
            // Find and skip stub
            let origin = u16::from_le_bytes([input_data[PROG_ORG], input_data[PROG_ORG + 1]]);
            eprintln!("Program org: 0x{:x}", origin);

            match find_stub(&input_data, origin) {
                Some(stub_size) => {
                    let (data, stats) = decompress(&input_data[stub_size..])?;
                    (data, origin, stats)
                }
                None => {
                    eprintln!("Error: File not compressed with zpack");
                    std::process::exit(1);
                }
            }
        };

        print_stats(&stats, true, cli.payload);
        store_output(cli.output.as_ref(), &payload_data)?;
    } else {
        // Compress mode
        let compressed = compress(&input_data)?;
        let (decoded, stats) = decompress(&compressed)?;

        // Verify roundtrip
        if input_data.len() != stats.size {
            eprintln!(
                "Error: Decoded size {} does not match input size {}",
                stats.size,
                input_data.len()
            );
            std::process::exit(1);
        }
        if input_data != decoded {
            eprintln!("Error: Decoded output does not match input");
            std::process::exit(1);
        }

        print_stats(&stats, false, cli.payload);

        // Write output
        if cli.payload {
            store_output(cli.output.as_ref(), &compressed)?;
        } else {
            // Create stub with correct origin
            let mut stub = STUB.to_vec();
            stub[PROG_ORG..PROG_ORG + 2].copy_from_slice(&cli.origin.to_le_bytes());

            // Combine stub and compressed data
            let mut output = stub;
            output.extend_from_slice(&compressed);
            store_output(cli.output.as_ref(), &output)?;
        }
    }

    Ok(())
}
