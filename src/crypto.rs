use crate::BitBool;
use crate::BitField;
use crate::RegRw;
use crate::mask::Mask;
use crate::reg::Reg;

RegRw!(Config{
    BitBool!(EVENT_EN, Mask::bit(0));
    BitField!(EVENT_ID, Mask::bits(1, 2));
});

pub const CONFIG: Config = Config {
    reg: Reg {
        addr: 0x1000,
        size: 4,
    },
};
