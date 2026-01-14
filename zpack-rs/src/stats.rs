//! Statistics tracking for compression/decompression

use crate::BlockType;

/// Statistics for a single block type
#[derive(Debug, Clone, Copy, Default)]
pub struct BlockStats {
    pub count: usize,
    pub bits: usize,
    pub bytes: usize,
}

/// Overall compression statistics
#[derive(Debug, Clone, Default)]
pub struct ZpackStats {
    pub size: usize,
    pub bits: usize,
    pub packed: usize,
    pub hist: [BlockStats; 3],
    pub blocks: usize,
}

impl ZpackStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, typ: BlockType, len: usize, bits: usize) {
        self.blocks += 1;
        let idx = typ as usize;
        self.hist[idx].count += 1;
        self.hist[idx].bits += 1 + bits + if typ == BlockType::Update { 8 } else { 0 }
            + if typ == BlockType::Literal { len * 8 } else { 0 };
        self.hist[idx].bytes += len;
    }

    pub fn compression_ratio(&self) -> f64 {
        if self.size == 0 {
            0.0
        } else {
            100.0 * self.packed as f64 / self.size as f64
        }
    }

    pub fn efficiency(&self, idx: usize) -> f64 {
        let bytes = self.hist[idx].bytes;
        if bytes == 0 {
            0.0
        } else {
            100.0 * self.hist[idx].bits as f64 / (bytes * 8) as f64
        }
    }
}
