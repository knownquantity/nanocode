pub(crate) struct BitWriter<'a> {
    out: &'a mut Vec<u8>,
    container: u64,
    count: u32,
}

pub(crate) const BITS_PER_ADD_MAX: u32 = 56;

impl<'a> BitWriter<'a> {
    pub(crate) const fn new(out: &'a mut Vec<u8>) -> Self {
        Self {
            out,
            container: 0,
            count: 0,
        }
    }

    #[inline]
    pub(crate) fn add(&mut self, value: u64, bits: u32) {
        debug_assert!(bits <= BITS_PER_ADD_MAX, "{bits} bits added at once");
        debug_assert!(value >> bits == 0, "the value fits the bits added");
        if self.count + bits >= u64::BITS {
            self.flush();
        }
        self.container |= value << self.count;
        self.count += bits;
    }

    #[inline]
    fn push(&mut self, word: [u8; 8], bytes: usize) {
        debug_assert!(bytes <= word.len());
        let start = self.out.len();
        self.out.extend_from_slice(&word);
        self.out.truncate(start + bytes);
    }

    #[inline]
    fn flush(&mut self) {
        let bytes = (self.count / 8) as usize;
        self.push(self.container.to_le_bytes(), bytes);
        self.container = self.container.checked_shr(bytes as u32 * 8).unwrap_or(0);
        self.count -= bytes as u32 * 8;
    }

    pub(crate) fn close(mut self) {
        self.add(1, 1);
        self.flush();
        if self.count > 0 {
            self.push(self.container.to_le_bytes(), 1);
        }
    }
}
