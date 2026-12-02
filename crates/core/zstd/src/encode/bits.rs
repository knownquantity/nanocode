const BYTES: usize = 1024;
const WORD: usize = 8;

pub(crate) struct BitWriter<'a> {
    out: &'a mut Vec<u8>,
    buffer: [u8; BYTES + WORD],
    position: usize,
    container: u64,
    count: u32,
}

pub(crate) const BITS_PER_ADD_MAX: u32 = 56;

impl<'a> BitWriter<'a> {
    pub(crate) const fn new(out: &'a mut Vec<u8>) -> Self {
        Self {
            out,
            buffer: [0; BYTES + WORD],
            position: 0,
            container: 0,
            count: 0,
        }
    }

    #[inline(always)]
    pub(crate) fn add(&mut self, value: u64, bits: u32) {
        debug_assert!(bits <= BITS_PER_ADD_MAX, "{bits} bits added at once");
        debug_assert!(value >> bits == 0, "the value fits the bits added");
        self.container |= value << self.count;
        self.count += bits;
        let bytes = (self.count >> 3) as usize;
        let start = self.position;
        let word = self.container.to_le_bytes();
        for (slot, byte) in self.buffer[start..start + WORD].iter_mut().zip(word) {
            *slot = byte;
        }
        self.position += bytes;
        self.container >>= bytes as u32 * 8;
        self.count &= 7;
        if self.position >= BYTES {
            self.flush();
        }
    }

    #[inline]
    fn flush(&mut self) {
        let used = self.position;
        self.out.extend_from_slice(&self.buffer[..used]);
        self.position = 0;
    }

    pub(crate) fn close(mut self) {
        self.add(1, 1);
        self.flush();
        let bytes = self.count.div_ceil(8) as usize;
        let word = self.container.to_le_bytes();
        self.out.extend_from_slice(&word[..bytes]);
    }
}
