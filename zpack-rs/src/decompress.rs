//! Decompression implementation

use crate::{stats::ZpackStats, BlockType, DATA_MAX, MAX_OFFSET};
use std::io::{self, Error, ErrorKind};

/// Bit reader for the compressed stream
struct BitReader<'a> {
    input: &'a [u8],
    size: usize,
    mask: u8,
    idx: usize,
    val: u8,
    bits: usize,
}

impl<'a> BitReader<'a> {
    fn new(input: &'a [u8]) -> Self {
        BitReader {
            input,
            size: input.len(),
            mask: 0,
            idx: 0,
            val: 0,
            bits: 0,
        }
    }

    fn read_byte(&mut self) -> io::Result<u8> {
        if self.idx >= self.size {
            return Err(Error::new(ErrorKind::UnexpectedEof, "Read past end of input buffer"));
        }
        self.bits += 8;
        let byte = self.input[self.idx];
        self.idx += 1;
        Ok(byte)
    }

    fn read_bit(&mut self) -> io::Result<bool> {
        self.mask >>= 1;
        if self.mask == 0 {
            self.mask = 128;
            self.val = self.read_byte()?;
            self.bits -= 8;
        }
        self.bits += 1;
        Ok(self.val & self.mask != 0)
    }

    fn read_length(&mut self) -> io::Result<(usize, usize)> {
        let pre = self.bits;
        let mut len = 1;
        while self.read_bit()? {
            len <<= 1;
            if self.read_bit()? {
                len |= 1;
            }
        }
        let bits = self.bits - pre;
        Ok((len, bits))
    }
}

/// Unpack the compressed data
fn unpack(br: &mut BitReader, out: &mut Vec<u8>, stats: &mut ZpackStats) -> io::Result<()> {
    let mut o = 1; // Initial offset is 1
    out.clear();

    stats.hist[BlockType::Literal as usize].bits = 0; // Will be adjusted for first block
    stats.blocks = 1; // Include EOF block

    loop {
        // Read literal block
        let (len, bits) = br.read_length()?;
        stats.update(BlockType::Literal, len, bits);

        for _ in 0..len {
            if out.len() >= DATA_MAX {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("Decoded payload exceeds {}", DATA_MAX),
                ));
            }
            let byte = br.read_byte()?;
            out.push(byte);
        }

        // Read copy/update blocks
        let mut n = br.read_bit()?;
        loop {
            if n {
                // Update offset
                let offset_byte = br.read_byte()?;
                o = (MAX_OFFSET - offset_byte as usize) as usize;

                // offset 0 means EOF reached
                if o == 0 {
                    // Check for trailing bits
                    if br.val & (br.mask.wrapping_sub(1)) != 0 {
                        return Err(Error::new(
                            ErrorKind::InvalidData,
                            format!("Trailing bits not zero: {}", br.val),
                        ));
                    }
                    if br.idx != br.size {
                        return Err(Error::new(
                            ErrorKind::InvalidData,
                            format!("Did not read all input: {} != {}", br.idx, br.size),
                        ));
                    }

                    stats.size = out.len();
                    stats.bits = br.bits;
                    stats.packed = br.size;
                    return Ok(());
                }
            }

            let (len, bits) = br.read_length()?;
            let typ = if n { BlockType::Update } else { BlockType::Copy };
            stats.update(typ, len, bits);

            for _ in 0..len {
                if out.len() >= DATA_MAX {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        format!("Decoded payload exceeds {}", DATA_MAX),
                    ));
                }
                if out.len() < o {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        format!("Invalid offset: {} at position {}", o, out.len()),
                    ));
                }
                let byte = out[out.len() - o];
                out.push(byte);
            }

            n = br.read_bit()?;
            if !n {
                break;
            }
        }
    }
}

/// Decompress input data
pub fn decompress(input: &[u8]) -> io::Result<(Vec<u8>, ZpackStats)> {
    let mut br = BitReader::new(input);
    let mut out = Vec::new();
    let mut stats = ZpackStats::new();

    unpack(&mut br, &mut out, &mut stats)?;

    Ok((out, stats))
}
