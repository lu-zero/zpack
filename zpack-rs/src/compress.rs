//! Compression implementation using optimal dynamic programming

use crate::{BlockType, MAX_OFFSET};
use std::io;

/// Calculate the Elias gamma code cost for a length
fn elias_cost(mut len: usize) -> usize {
    let mut bits = 1;
    while len > 1 {
        len >>= 1;
        bits += 2;
    }
    bits
}

/// Cost to encode a literal block
fn lit_cost(len: usize) -> usize {
    1 + 8 * len + elias_cost(len)
}

/// Cost to encode a copy block
fn cpy_cost(off_changed: bool, len: usize) -> usize {
    1 + if off_changed { 8 } else { 0 } + elias_cost(len)
}

const LARGE_COST: usize = 16 * 1024 * 8;
const EOF_COST: usize = 1 + 8;

/// Cost information for a specific position
#[derive(Debug, Clone)]
struct Cost {
    bits: usize,
    len: usize,
    off: usize,
    next: BlockType,
}

impl Cost {
    fn new() -> Self {
        Cost {
            bits: LARGE_COST,
            len: 0,
            off: 0,
            next: BlockType::Literal,
        }
    }

    fn update(&mut self, len: usize, off: usize, next: BlockType, bits: usize) {
        if bits < self.bits || (bits == self.bits && len < self.len) {
            self.bits = bits;
            self.len = len;
            self.off = off;
            self.next = next;
        }
    }
}

/// Entry in the dynamic programming table
#[derive(Debug, Clone)]
struct Entry {
    byte: u8,
    last: Option<usize>,
    lit: Vec<Cost>,
    cpy: Vec<Cost>,
}

impl Entry {
    fn new(byte: u8) -> Self {
        let mut lit = Vec::with_capacity(MAX_OFFSET);
        let mut cpy = Vec::with_capacity(MAX_OFFSET);
        for _ in 0..MAX_OFFSET {
            lit.push(Cost::new());
            cpy.push(Cost::new());
        }
        Entry {
            byte,
            last: None,
            lit,
            cpy,
        }
    }
}

fn msb(mut v: usize) -> usize {
    let mut ret = 0;
    while v > 1 {
        v >>= 1;
        ret += 1;
    }
    ret
}

/// Compute optimal costs using dynamic programming
fn compute(tbl: &mut [Entry], size: usize) {
    // Initialize EOF costs
    for o in 0..MAX_OFFSET {
        tbl[size].lit[o].bits = EOF_COST;
        tbl[size].cpy[o].bits = EOF_COST;
    }

    // Process positions from end to start
    for p in (0..size).rev() {
        // Walk backwards to each previous instance of the byte
        let mut i = tbl[p].last;
        while let Some(idx) = i {
            if p - idx > MAX_OFFSET {
                break;
            }
            let off = p - idx - 1; // MAX_OFFSET is EOF in decoder, so subtract 1
            let mut len = 0;

            while p + len < size && tbl[p + len].byte == tbl[idx + len].byte {
                len += 1;
                for o in 0..MAX_OFFSET {
                    let cost_bits = cpy_cost(off != o, len) + tbl[p + len].lit[off].bits;
                    tbl[p].cpy[o].update(len, off, BlockType::Literal, cost_bits);

                    // OK to skip literal block if next copy updates offset
                    if off != tbl[p + len].cpy[off].off {
                        let cost_bits = cpy_cost(off != o, len) + tbl[p + len].cpy[off].bits;
                        tbl[p].cpy[o].update(len, off, BlockType::Copy, cost_bits);
                    }
                }
            }
            i = tbl[idx].last;
        }

        // Cost to code literal
        for len in 1..=(size - p) {
            for o in 0..MAX_OFFSET {
                let cost_bits = lit_cost(len) + tbl[p + len].cpy[o].bits;
                tbl[p].lit[o].update(len, o, BlockType::Copy, cost_bits);
            }
        }
    }

    // No leading bit on first literal
    for o in 0..MAX_OFFSET {
        if tbl[0].lit[o].bits > 0 {
            tbl[0].lit[o].bits -= 1;
        }
    }
}

/// Pack the data using the computed costs
fn pack(out: &mut Vec<u8>, tbl: &[Entry], size: usize) -> io::Result<()> {
    let mut b = BlockType::Literal;
    let mut p = 0;
    let mut o = 0;
    let mut mask = 0u8;
    let mut byte_idx = 0;
    let mut bits = if size > 0 { tbl[p].lit[o].bits } else { EOF_COST };

    out.clear();

    macro_rules! write_bit {
        ($bit:expr) => {{
            if mask == 0 {
                mask = 128;
                byte_idx = out.len();
                out.push(0);
            }
            if $bit {
                out[byte_idx] |= mask;
            }
            mask >>= 1;
            bits -= 1;
        }};
    }

    macro_rules! write_byte {
        ($byte:expr) => {{
            out.push($byte);
            bits = bits.saturating_sub(8);
        }};
    }

    macro_rules! write_length {
        ($len:expr) => {{
            let mut j = 1 << msb($len);
            while j > 1 {
                j >>= 1;
                write_bit!(true);
                write_bit!(($len & j) != 0);
            }
            write_bit!(false);
        }};
    }

    while p < size {
        let c = match b {
            BlockType::Copy => &tbl[p].cpy[o],
            _ => &tbl[p].lit[o],
        };

        // Emit literal block
        if b == BlockType::Literal {
            // First block is always a literal with implicit leading 0
            if p > 0 {
                write_bit!(false);
            }
            write_length!(c.len);
            for i in 0..c.len {
                write_byte!(tbl[p + i].byte);
            }
        }
        // Emit copy block
        else {
            if o == c.off {
                write_bit!(false);
            } else {
                write_bit!(true);
                write_byte!((MAX_OFFSET - (c.off + 1)) as u8);
            }
            write_length!(c.len);
        }

        p += c.len;
        o = c.off;
        b = c.next;
    }

    // Write EOF flag
    write_bit!(true);
    write_byte!(MAX_OFFSET as u8);

    Ok(())
}

/// Compress input data
pub fn compress(input: &[u8]) -> io::Result<Vec<u8>> {
    let size = input.len();

    // Note: The ZX2 format requires at least one byte of input
    if size == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Cannot compress empty input - format requires at least one byte",
        ));
    }

    let mut tbl: Vec<Entry> = Vec::with_capacity(size + 1);

    // Build the table
    for (p, &byte) in input.iter().enumerate() {
        let mut entry = Entry::new(byte);
        // Find the last position this byte was seen
        for i in (0..p).rev() {
            if tbl[i].byte == byte {
                entry.last = Some(i);
                break;
            }
        }
        tbl.push(entry);
    }

    // Add sentinel entry for EOF
    tbl.push(Entry::new(0));

    // Compute optimal costs
    compute(&mut tbl, size);

    // Pack the data
    let mut out = Vec::new();
    pack(&mut out, &tbl, size)?;

    Ok(out)
}
