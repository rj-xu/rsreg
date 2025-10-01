use crate::mask::Mask;

pub struct Reg {
    pub addr: u32,
    pub size: u32,
}

impl Reg {
    pub fn read(&self) -> u32 {
        // let mut v = 0;
        // unsafe {
        //     v = core::ptr::read_volatile(self.addr as *const u32);
        // }
        // return v;
        println!("read addr {} size {}", self.addr, self.size);
        return 0xFF;
    }
    pub fn write(&self, v: u32) {
        // unsafe {
        //     core::ptr::write_volatile(self.addr as *mut u32, v);
        // }
        println!("write {} to {}", v, self.addr);
        return;
    }
    pub fn modify(&self, mask: Mask, v: u32) {
        let rv = self.read();
        self.write(mask.insert(rv, v));
    }
    pub fn extract(&self, mask: Mask) -> u32 {
        mask.extract(self.read())
    }
}

#[macro_export]
macro_rules! RegRw {
    ($name:ident{ $($field:tt)* }) => {
        pub struct $name {
            reg:Reg
        }

        #[allow(dead_code)]
        impl $name {
            $(
                $field
            )*
        }
    };
}
