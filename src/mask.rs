pub struct Mask {
    mask: u32,
    s: u8,
    // l: u8,
}

impl Mask {
    pub const fn bits(s: u8, l: u8) -> Mask {
        Mask {
            mask: ((1u32 << l) - 1) << s,
            s,
            // l,
        }
    }
    pub const fn bit(s: u8) -> Mask {
        return Mask::bits(s, 1);
    }

    pub fn extract(&self, v: u32) -> u32 {
        (v & self.mask) >> self.s
    }

    pub fn insert(&self, v: u32, x: u32) -> u32 {
        (v & !self.mask) | ((x << self.s) & self.mask)
    }
}
