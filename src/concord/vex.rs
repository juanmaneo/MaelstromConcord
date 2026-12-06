pub const UPSTREAM_HEADERS: &[&str] = &["vex.h"];

const NOT_TABLE: &str = "ux10xx10x";
const AND_TABLE: [&str; 9] = [
    "uu0uuu0uu",
    "ux0xxxx0x",
    "000000000",
    "ux01xx01x",
    "ux0xxxx0x",
    "ux0xxxx0x",
    "000000000",
    "ux01xx01x",
    "ux0xxxx0x",
];
const OR_TABLE: [&str; 9] = [
    "uuu1uuu1u",
    "uxx1xxx1x",
    "ux01xx01x",
    "111111111",
    "uxx1xxx1x",
    "uxx1xxx1x",
    "ux01xx01x",
    "111111111",
    "uxx1xxx1x",
];
const XOR_TABLE: [&str; 9] = [
    "uuuuuuuuu",
    "uxxxxxxxx",
    "ux01xx01x",
    "ux10xx10x",
    "uxxxxxxxx",
    "uxxxxxxxx",
    "ux01xx01x",
    "ux10xx10x",
    "uxxxxxxxx",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LogicLiteral {
    Uninitialized,
    Unknown,
    Zero,
    One,
    Tristate,
    WeakUnknown,
    WeakZero,
    WeakOne,
    DontCare,
}

impl LogicLiteral {
    pub const MAX_ID: i32 = 9;

    pub const fn from_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::Uninitialized),
            1 => Some(Self::Unknown),
            2 => Some(Self::Zero),
            3 => Some(Self::One),
            4 => Some(Self::Tristate),
            5 => Some(Self::WeakUnknown),
            6 => Some(Self::WeakZero),
            7 => Some(Self::WeakOne),
            8 => Some(Self::DontCare),
            _ => None,
        }
    }

    pub const fn from_char(character: char) -> Option<Self> {
        match character {
            'u' => Some(Self::Uninitialized),
            'x' => Some(Self::Unknown),
            '0' => Some(Self::Zero),
            '1' => Some(Self::One),
            'z' => Some(Self::Tristate),
            'w' => Some(Self::WeakUnknown),
            'l' => Some(Self::WeakZero),
            'h' => Some(Self::WeakOne),
            '-' => Some(Self::DontCare),
            _ => None,
        }
    }

    pub const fn id(self) -> i32 {
        match self {
            Self::Uninitialized => 0,
            Self::Unknown => 1,
            Self::Zero => 2,
            Self::One => 3,
            Self::Tristate => 4,
            Self::WeakUnknown => 5,
            Self::WeakZero => 6,
            Self::WeakOne => 7,
            Self::DontCare => 8,
        }
    }

    pub const fn as_char(self) -> char {
        match self {
            Self::Uninitialized => 'u',
            Self::Unknown => 'x',
            Self::Zero => '0',
            Self::One => '1',
            Self::Tristate => 'z',
            Self::WeakUnknown => 'w',
            Self::WeakZero => 'l',
            Self::WeakOne => 'h',
            Self::DontCare => '-',
        }
    }

    pub fn logical_not(self) -> Self {
        Self::from_table_char(NOT_TABLE.as_bytes()[self.id() as usize])
    }

    pub fn logical_and(self, other: Self) -> Self {
        Self::from_table_char(AND_TABLE[self.id() as usize].as_bytes()[other.id() as usize])
    }

    pub fn logical_or(self, other: Self) -> Self {
        Self::from_table_char(OR_TABLE[self.id() as usize].as_bytes()[other.id() as usize])
    }

    pub fn logical_xor(self, other: Self) -> Self {
        Self::from_table_char(XOR_TABLE[self.id() as usize].as_bytes()[other.id() as usize])
    }

    fn from_table_char(character: u8) -> Self {
        Self::from_char(character as char).expect("VEX truth tables contain valid literals")
    }
}
