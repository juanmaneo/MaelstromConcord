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

/// A language used by Alliance's expression viewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ViewLanguage {
    /// VHDL expression output.
    Vhdl,
    /// Verilog expression output.
    Verilog,
}

impl ViewLanguage {
    /// Converts an Alliance view-language code to its typed value.
    ///
    /// # Errors
    ///
    /// Returns `None` for codes other than `0` and `1`.
    pub const fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Vhdl),
            1 => Some(Self::Verilog),
            _ => None,
        }
    }

    /// Returns the Alliance view-language code.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn code(self) -> i32 {
        match self {
            Self::Vhdl => 0,
            Self::Verilog => 1,
        }
    }
}

/// The encoded kind of a VEX expression node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// An atom node.
    Atom,
    /// An operator node.
    Operator,
    /// A function node.
    Function,
}

impl NodeKind {
    /// Converts an Alliance node-kind bit pattern into its typed value.
    ///
    /// # Errors
    ///
    /// Returns `None` for values other than the atom, operator, and function masks.
    pub const fn from_code(code: u16) -> Option<Self> {
        match code {
            0x1000 => Some(Self::Atom),
            0x2000 => Some(Self::Operator),
            0x4000 => Some(Self::Function),
            _ => None,
        }
    }

    /// Returns the Alliance bit pattern for this node kind.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn code(self) -> u16 {
        match self {
            Self::Atom => 0x1000,
            Self::Operator => 0x2000,
            Self::Function => 0x4000,
        }
    }
}

/// A mutable boolean property stored in the VEX node type word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeProperty {
    /// The node is tagged.
    Tag,
    /// The atom name represents a literal.
    AtomLiteral,
    /// The node is signed.
    Signed,
    /// The node represents a bit value.
    Bit,
    /// The node's vector direction is downward.
    Down,
    /// The node has variable width.
    VariableWidth,
    /// The first user-defined bit.
    User1,
    /// The second user-defined bit.
    User2,
}

impl NodeProperty {
    const fn mask(self) -> u16 {
        match self {
            Self::Tag => 0x8000,
            Self::AtomLiteral => 0x0100,
            Self::Signed => 0x0200,
            Self::Bit => 0x0400,
            Self::Down => 0x0800,
            Self::VariableWidth => 0x0080,
            Self::User1 => 0x0020,
            Self::User2 => 0x0040,
        }
    }
}

/// The VEX node's packed type and property bits, represented without a C node pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct NodeFlags(u16);

impl NodeFlags {
    /// Creates node flags from their raw Alliance type word.
    ///
    /// # Errors
    ///
    /// This conversion is infallible and preserves all 16 input bits.
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    /// Returns the raw Alliance type word.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub const fn raw(self) -> u16 {
        self.0
    }

    /// Returns the encoded node kind when the type bits contain a recognized kind.
    ///
    /// # Errors
    ///
    /// Returns `None` when no recognized node kind is encoded.
    pub const fn kind(self) -> Option<NodeKind> {
        NodeKind::from_code(self.0 & 0x7000)
    }

    /// Replaces the node kind while preserving all non-kind bits.
    ///
    /// # Errors
    ///
    /// This mutation is infallible.
    pub fn set_kind(&mut self, kind: NodeKind) {
        self.0 = (self.0 & !0x7000) | kind.code();
    }

    /// Returns whether the selected node property is set.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn has(self, property: NodeProperty) -> bool {
        self.0 & property.mask() != 0
    }

    /// Sets or clears the selected node property.
    ///
    /// # Errors
    ///
    /// This mutation is infallible.
    pub fn set(&mut self, property: NodeProperty, enabled: bool) {
        let mask = property.mask();
        if enabled {
            self.0 |= mask;
        } else {
            self.0 &= !mask;
        }
    }

    /// Returns the VHDL type code embedded in the low type bits.
    ///
    /// # Errors
    ///
    /// This lookup is infallible; the raw five-bit code may not map to a declared [`VhdlType`].
    pub const fn vhdl_type_code(self) -> u16 {
        self.0 & 0x001f
    }

    /// Returns the VHDL type when the embedded code is declared by Alliance.
    ///
    /// # Errors
    ///
    /// Returns `None` for reserved type codes.
    pub fn vhdl_type(self) -> Option<VhdlType> {
        VhdlType::from_id(i32::from(self.vhdl_type_code()))
    }

    /// Replaces the embedded VHDL type code, preserving all other bits.
    ///
    /// Only the low five bits of `code` are stored, matching the type-field width.
    ///
    /// # Errors
    ///
    /// This mutation is infallible.
    pub fn set_vhdl_type_code(&mut self, code: u16) {
        self.0 = (self.0 & !0x001f) | (code & 0x001f);
    }
}
