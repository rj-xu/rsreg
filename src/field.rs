
#[macro_export]
macro_rules! BitField {
    ($field:ident, $mask:expr) => {
        const $field: Mask = $mask;
        paste::paste! {
            pub fn [<$field:lower>](&self) -> u32 {
                return self.reg.extract(Self::$field);
            }
            pub fn [<set_$field:lower>](&self, v: u32) {
                self.reg.modify(Self::$field,v);
            }
        }
    };
}

#[macro_export]
macro_rules! BitBool {
    ($field:ident, $mask:expr) => {
        const $field: Mask = $mask;
        paste::paste! {
            pub fn [<$field:lower>](&self) -> bool {
                return self.reg.extract(Self::$field) != 0;
            }
            pub fn [<set_$field:lower>](&self, v: bool) {
                self.reg.modify(Self::$field,v as u32);
            }
        }
    };
}

#[macro_export]
macro_rules! BitEnum{
    ($field:ident, $mask:expr) => {
        const $field: Mask = $mask;
        paste::paste! {
            pub fn [<$field:lower>](&self) -> bool {
                return self.reg.extract(Self::$field) != 0;
            }
            pub fn [<set_$field:lower>](&self, v: bool) {
                self.reg.modify(Self::$field,v as u32);
            }
        }
    };
}
