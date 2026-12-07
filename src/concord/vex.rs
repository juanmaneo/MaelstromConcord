pub const UPSTREAM_HEADERS: &[&str] = &["vex.h"];

/// Inclusive bounds for a VEX vector, preserving its declared direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VectorRange {
    left: i16,
    right: i16,
}

impl VectorRange {
    /// Creates a vector range from its declared left and right bounds.
    ///
    /// # Errors
    ///
    /// This constructor is infallible; all `i16` bound pairs are valid.
    pub const fn new(left: i16, right: i16) -> Self {
        Self { left, right }
    }

    /// Returns the declared left bound.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub const fn left(self) -> i16 {
        self.left
    }

    /// Returns the declared right bound.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub const fn right(self) -> i16 {
        self.right
    }

    /// Returns the lesser of the declared bounds.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub const fn minimum(self) -> i16 {
        if self.left < self.right {
            self.left
        } else {
            self.right
        }
    }

    /// Returns the greater of the declared bounds.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub const fn maximum(self) -> i16 {
        if self.left > self.right {
            self.left
        } else {
            self.right
        }
    }

    /// Returns the number of indexes in the inclusive range.
    ///
    /// # Errors
    ///
    /// This calculation is infallible.
    pub fn width(self) -> u32 {
        u32::from(self.left.abs_diff(self.right)) + 1
    }

    /// Maps a declared index to its zero-based storage position.
    ///
    /// Positions follow the declared order: the left bound is position zero.
    ///
    /// # Errors
    ///
    /// This lookup is infallible; an index outside the range is represented by `None`.
    pub fn position(self, index: i16) -> Option<u32> {
        if index < self.minimum() || index > self.maximum() {
            return None;
        }

        Some(u32::from(self.left.abs_diff(index)))
    }

    /// Maps a zero-based storage position to its declared index.
    ///
    /// # Errors
    ///
    /// This lookup is infallible; a negative or out-of-range position is represented by `None`.
    pub fn index_at(self, position: i16) -> Option<i16> {
        if position < 0 || i64::from(position) >= i64::from(self.width()) {
            return None;
        }

        if self.left >= self.right {
            Some(self.left - position)
        } else {
            Some(self.left + position)
        }
    }
}

/// Returns Alliance's bit count for a signed integer width operand.
///
/// Alliance reports zero for negative values, one for zero, and at most 32 bits for
/// non-negative values.
///
/// # Errors
///
/// This calculation is infallible.
pub const fn integer_bit_width(value: i64) -> u32 {
    if value < 0 {
        return 0;
    }

    if value == 0 {
        return 1;
    }

    let mut remaining = value;
    let mut bits = 0;
    while remaining > 0 && bits < 32 {
        remaining /= 2;
        bits += 1;
    }
    bits
}

/// Returns the signed bit width needed to represent an inclusive interval.
///
/// The endpoints may be supplied in either order. As in Alliance, the result is capped
/// at 32 magnitude bits, with one additional sign bit for intervals beginning below zero.
///
/// # Errors
///
/// This calculation is infallible.
pub const fn interval_bit_width(left: i64, right: i64) -> u32 {
    let (lower, upper) = if left <= right {
        (left, right)
    } else {
        (right, left)
    };

    if lower == i64::MIN {
        return 33;
    }

    let mut maximum = if lower >= 0 { upper } else { -lower };
    if lower < 0 && upper > maximum {
        maximum = upper;
    }

    let magnitude_bits = integer_bit_width(maximum);
    if lower < 0 {
        magnitude_bits + 1
    } else {
        magnitude_bits
    }
}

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
        match Self::from_char(character as char) {
            Some(literal) => literal,
            None => Self::Unknown,
        }
    }
}

/// A VEX standard-library function identifier from Alliance's `vex.h`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StandardFunction {
    /// Convert to `BIT`.
    ToBit,
    /// Convert to a bit vector.
    ToBitVector,
    /// Convert to `STD_ULOGIC`.
    ToStdUlogic,
    /// Convert to a standard logic vector.
    ToStdLogicVector,
    /// Convert to a standard unresolved logic vector.
    ToStdUlogicVector,
    /// Convert to `X01`.
    ToX01,
    /// Convert to `X01Z`.
    ToX01Z,
    /// Convert to `UX01`.
    ToUx01,
    /// Test for a rising edge.
    RisingEdge,
    /// Test for a falling edge.
    FallingEdge,
    /// Test whether a logic value is unknown.
    IsX,
    /// Absolute value.
    Abs,
    /// Shift left.
    Shl,
    /// Shift right.
    Shr,
    /// Convert to integer.
    ConvInteger,
    /// Convert to unsigned.
    ConvUnsigned,
    /// Convert to signed.
    ConvSigned,
    /// Convert to standard logic vector.
    ConvStdLogicVector,
    /// Sign-extend.
    Ext,
    /// Sign-extend using the standard logic representation.
    Sxt,
    /// Shift left using the standard logic package.
    ShiftLeft,
    /// Shift right using the standard logic package.
    ShiftRight,
    /// Rotate left.
    RotateLeft,
    /// Rotate right.
    RotateRight,
    /// Resize a vector.
    Resize,
    /// Convert to integer.
    ToInteger,
    /// Convert to unsigned with a specified width.
    ToUnsigned,
    /// Convert to signed with a specified width.
    ToSigned,
    /// Construct a standard logic vector.
    StdLogicVector,
    /// Construct a standard unresolved logic vector.
    StdUlogicVector,
    /// Interpret a vector as signed.
    Signed,
    /// Interpret a vector as unsigned.
    Unsigned,
}

impl StandardFunction {
    /// The number of standard-function identifiers defined by Alliance.
    pub const MAX_ID: i32 = 32;

    /// Returns the standard function for an Alliance identifier.
    ///
    /// # Errors
    ///
    /// This conversion is infallible; invalid identifiers are represented by `None`.
    pub const fn from_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::ToBit),
            1 => Some(Self::ToBitVector),
            2 => Some(Self::ToStdUlogic),
            3 => Some(Self::ToStdLogicVector),
            4 => Some(Self::ToStdUlogicVector),
            5 => Some(Self::ToX01),
            6 => Some(Self::ToX01Z),
            7 => Some(Self::ToUx01),
            8 => Some(Self::RisingEdge),
            9 => Some(Self::FallingEdge),
            10 => Some(Self::IsX),
            11 => Some(Self::Abs),
            12 => Some(Self::Shl),
            13 => Some(Self::Shr),
            14 => Some(Self::ConvInteger),
            15 => Some(Self::ConvUnsigned),
            16 => Some(Self::ConvSigned),
            17 => Some(Self::ConvStdLogicVector),
            18 => Some(Self::Ext),
            19 => Some(Self::Sxt),
            20 => Some(Self::ShiftLeft),
            21 => Some(Self::ShiftRight),
            22 => Some(Self::RotateLeft),
            23 => Some(Self::RotateRight),
            24 => Some(Self::Resize),
            25 => Some(Self::ToInteger),
            26 => Some(Self::ToUnsigned),
            27 => Some(Self::ToSigned),
            28 => Some(Self::StdLogicVector),
            29 => Some(Self::StdUlogicVector),
            30 => Some(Self::Signed),
            31 => Some(Self::Unsigned),
            _ => None,
        }
    }

    /// Returns the Alliance identifier of this standard function.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn id(self) -> i32 {
        match self {
            Self::ToBit => 0,
            Self::ToBitVector => 1,
            Self::ToStdUlogic => 2,
            Self::ToStdLogicVector => 3,
            Self::ToStdUlogicVector => 4,
            Self::ToX01 => 5,
            Self::ToX01Z => 6,
            Self::ToUx01 => 7,
            Self::RisingEdge => 8,
            Self::FallingEdge => 9,
            Self::IsX => 10,
            Self::Abs => 11,
            Self::Shl => 12,
            Self::Shr => 13,
            Self::ConvInteger => 14,
            Self::ConvUnsigned => 15,
            Self::ConvSigned => 16,
            Self::ConvStdLogicVector => 17,
            Self::Ext => 18,
            Self::Sxt => 19,
            Self::ShiftLeft => 20,
            Self::ShiftRight => 21,
            Self::RotateLeft => 22,
            Self::RotateRight => 23,
            Self::Resize => 24,
            Self::ToInteger => 25,
            Self::ToUnsigned => 26,
            Self::ToSigned => 27,
            Self::StdLogicVector => 28,
            Self::StdUlogicVector => 29,
            Self::Signed => 30,
            Self::Unsigned => 31,
        }
    }

    /// Returns the exact uppercase Alliance function name.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ToBit => "TO_BIT",
            Self::ToBitVector => "TO_BITVECTOR",
            Self::ToStdUlogic => "TO_STDULOGIC",
            Self::ToStdLogicVector => "TO_STDLOGICVECTOR",
            Self::ToStdUlogicVector => "TO_STDULOGICVECTOR",
            Self::ToX01 => "TO_X01",
            Self::ToX01Z => "TO_X01Z",
            Self::ToUx01 => "TO_UX01",
            Self::RisingEdge => "RISING_EDGE",
            Self::FallingEdge => "FALLING_EDGE",
            Self::IsX => "IS_X",
            Self::Abs => "ABS",
            Self::Shl => "SHL",
            Self::Shr => "SHR",
            Self::ConvInteger => "CONV_INTEGER",
            Self::ConvUnsigned => "CONV_UNSIGNED",
            Self::ConvSigned => "CONV_SIGNED",
            Self::ConvStdLogicVector => "CONV_STD_LOGIC_VECTOR",
            Self::Ext => "EXT",
            Self::Sxt => "SXT",
            Self::ShiftLeft => "SHIFT_LEFT",
            Self::ShiftRight => "SHIFT_RIGHT",
            Self::RotateLeft => "ROTATE_LEFT",
            Self::RotateRight => "ROTATE_RIGHT",
            Self::Resize => "RESIZE",
            Self::ToInteger => "TO_INTEGER",
            Self::ToUnsigned => "TO_UNSIGNED",
            Self::ToSigned => "TO_SIGNED",
            Self::StdLogicVector => "STD_LOGIC_VECTOR",
            Self::StdUlogicVector => "STD_ULOGIC_VECTOR",
            Self::Signed => "SIGNED",
            Self::Unsigned => "UNSIGNED",
        }
    }

    /// Looks up a standard function by its exact Alliance name.
    ///
    /// Alliance interns these names in uppercase and performs a case-sensitive hash lookup.
    ///
    /// # Errors
    ///
    /// This lookup is infallible; an unknown name is represented by `None`.
    pub fn from_name(name: &str) -> Option<Self> {
        let mut identifier = 0;
        while identifier < Self::MAX_ID {
            if let Some(function) = Self::from_id(identifier)
                && function.name() == name
            {
                return Some(function);
            }
            identifier += 1;
        }
        None
    }
}

/// A VHDL-compatible type code from Alliance's VEX API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VhdlType {
    /// Severity type.
    Severity,
    /// Boolean type.
    Boolean,
    /// Character type.
    Character,
    /// String type.
    String,
    /// Bit type.
    Bit,
    /// Integer type.
    Integer,
    /// Natural type.
    Natural,
    /// Bit-vector type.
    BitVector,
    /// Unresolved standard logic scalar.
    StdUlogic,
    /// Standard logic scalar.
    StdLogic,
    /// Unresolved standard logic vector.
    StdUlogicVector,
    /// Standard logic vector.
    StdLogicVector,
    /// `X01` logic scalar.
    X01,
    /// `X01Z` logic scalar.
    X01Z,
    /// `UX01` logic scalar.
    Ux01,
    /// `UX01Z` logic scalar.
    Ux01Z,
    /// Unsigned vector type.
    Unsigned,
    /// Signed vector type.
    Signed,
    /// Small integer type.
    SmallInt,
    /// Register bit type.
    RegBit,
    /// Register vector type.
    RegVector,
    /// Mux bit type.
    MuxBit,
    /// Mux vector type.
    MuxVector,
    /// Wired-OR bit type.
    WorBit,
    /// Wired-OR vector type.
    WorVector,
    /// Enumerated type.
    Enumerate,
    /// Array type.
    Array,
}

impl VhdlType {
    /// The number of VHDL type identifiers defined by Alliance.
    pub const MAX_ID: i32 = 27;

    /// Returns the VHDL type for an Alliance identifier.
    ///
    /// # Errors
    ///
    /// This conversion is infallible; invalid identifiers are represented by `None`.
    pub const fn from_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::Severity),
            1 => Some(Self::Boolean),
            2 => Some(Self::Character),
            3 => Some(Self::String),
            4 => Some(Self::Bit),
            5 => Some(Self::Integer),
            6 => Some(Self::Natural),
            7 => Some(Self::BitVector),
            8 => Some(Self::StdUlogic),
            9 => Some(Self::StdLogic),
            10 => Some(Self::StdUlogicVector),
            11 => Some(Self::StdLogicVector),
            12 => Some(Self::X01),
            13 => Some(Self::X01Z),
            14 => Some(Self::Ux01),
            15 => Some(Self::Ux01Z),
            16 => Some(Self::Unsigned),
            17 => Some(Self::Signed),
            18 => Some(Self::SmallInt),
            19 => Some(Self::RegBit),
            20 => Some(Self::RegVector),
            21 => Some(Self::MuxBit),
            22 => Some(Self::MuxVector),
            23 => Some(Self::WorBit),
            24 => Some(Self::WorVector),
            25 => Some(Self::Enumerate),
            26 => Some(Self::Array),
            _ => None,
        }
    }

    /// Returns the Alliance identifier of this VHDL type.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn id(self) -> i32 {
        match self {
            Self::Severity => 0,
            Self::Boolean => 1,
            Self::Character => 2,
            Self::String => 3,
            Self::Bit => 4,
            Self::Integer => 5,
            Self::Natural => 6,
            Self::BitVector => 7,
            Self::StdUlogic => 8,
            Self::StdLogic => 9,
            Self::StdUlogicVector => 10,
            Self::StdLogicVector => 11,
            Self::X01 => 12,
            Self::X01Z => 13,
            Self::Ux01 => 14,
            Self::Ux01Z => 15,
            Self::Unsigned => 16,
            Self::Signed => 17,
            Self::SmallInt => 18,
            Self::RegBit => 19,
            Self::RegVector => 20,
            Self::MuxBit => 21,
            Self::MuxVector => 22,
            Self::WorBit => 23,
            Self::WorVector => 24,
            Self::Enumerate => 25,
            Self::Array => 26,
        }
    }

    /// Returns the uppercase Alliance VHDL type name.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Severity => "SEVERITY",
            Self::Boolean => "BOOLEAN",
            Self::Character => "CHARACTER",
            Self::String => "STRING",
            Self::Bit => "BIT",
            Self::Integer => "INTEGER",
            Self::Natural => "NATURAL",
            Self::BitVector => "BIT_VECTOR",
            Self::StdUlogic => "STD_ULOGIC",
            Self::StdLogic => "STD_LOGIC",
            Self::StdUlogicVector => "STD_ULOGIC_VECTOR",
            Self::StdLogicVector => "STD_LOGIC_VECTOR",
            Self::X01 => "X01",
            Self::X01Z => "X01Z",
            Self::Ux01 => "UX01",
            Self::Ux01Z => "UX01Z",
            Self::Unsigned => "UNSIGNED",
            Self::Signed => "SIGNED",
            Self::SmallInt => "SMALL_INT",
            Self::RegBit => "REG_BIT",
            Self::RegVector => "REG_VECTOR",
            Self::MuxBit => "MUX_BIT",
            Self::MuxVector => "MUX_VECTOR",
            Self::WorBit => "WOR_BIT",
            Self::WorVector => "WOR_VECTOR",
            Self::Enumerate => "ENUMERATE",
            Self::Array => "ARRAY",
        }
    }

    /// Returns the scalar element type used by Alliance for this type.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn scalar_type(self) -> Self {
        match self {
            Self::String => Self::Character,
            Self::BitVector => Self::Bit,
            Self::StdUlogicVector => Self::StdUlogic,
            Self::StdLogicVector => Self::StdLogic,
            Self::RegVector => Self::RegBit,
            Self::MuxVector => Self::MuxBit,
            Self::WorVector => Self::WorBit,
            _ => self,
        }
    }

    /// Returns whether Alliance classifies this type as a vector.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn is_vector(self) -> bool {
        matches!(
            self,
            Self::String
                | Self::Integer
                | Self::Natural
                | Self::BitVector
                | Self::StdUlogicVector
                | Self::StdLogicVector
                | Self::Unsigned
                | Self::Signed
                | Self::RegVector
                | Self::MuxVector
                | Self::WorVector
                | Self::Enumerate
                | Self::Array
        )
    }

    /// Returns whether Alliance classifies this type as divisible into indexed elements.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn is_divisible(self) -> bool {
        matches!(
            self,
            Self::String
                | Self::BitVector
                | Self::StdUlogicVector
                | Self::StdLogicVector
                | Self::Unsigned
                | Self::Signed
                | Self::RegVector
                | Self::MuxVector
                | Self::WorVector
                | Self::Array
        )
    }
}

/// An Alliance VEX expression operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Operator {
    /// The concatenation operator (`&`).
    Concat,
    /// The logical negation operator (`NOT`).
    Not,
    /// The arithmetic negation operator (`NEG`).
    Neg,
    /// The event operator (`EVENT`).
    Event,
    /// The logical disjunction operator (`OR`).
    Or,
    /// The logical conjunction operator (`AND`).
    And,
    /// The exclusive disjunction operator (`XOR`).
    Xor,
    /// The negated disjunction operator (`NOR`).
    Nor,
    /// The negated conjunction operator (`NAND`).
    Nand,
    /// The negated exclusive disjunction operator (`XNOR`).
    Nxor,
    /// Equality comparison (`=`).
    Equal,
    /// Inequality comparison (`/=`).
    NotEqual,
    /// Less-than comparison (`<`).
    LessThan,
    /// Less-than-or-equal comparison (`<=`).
    LessEqual,
    /// Greater-than comparison (`>`).
    GreaterThan,
    /// Greater-than-or-equal comparison (`>=`).
    GreaterEqual,
    /// Addition (`+`).
    Add,
    /// Subtraction (`-`).
    Subtract,
    /// Multiplication (`*`).
    Multiply,
    /// Division (`/`).
    Divide,
    /// Exponentiation (`**`).
    Exponent,
    /// Modulo (`MOD`).
    Modulo,
    /// Remainder (`REM`).
    Remainder,
    /// Ascending range direction (`TO`).
    To,
    /// Descending range direction (`DOWNTO`).
    Downto,
    /// Vector or array indexing (`INDEX`).
    Index,
    /// Left-bound attribute (`LEFT`).
    Left,
    /// Right-bound attribute (`RIGHT`).
    Right,
    /// Low-bound attribute (`LOW`).
    Low,
    /// High-bound attribute (`HIGH`).
    High,
    /// Length attribute (`LENGTH`).
    Length,
    /// Range attribute (`RANGE`).
    Range,
    /// Reversed-range attribute (`REV_RANGE`).
    ReverseRange,
    /// Driver attribute (`DRIVER`).
    Driver,
    /// Conditional expression operator (`IFT`).
    Ift,
    /// Array construction operator (`ARRAY`).
    Array,
    /// N-dimensional index operator (`INDEX_N`).
    IndexN,
    /// `OTHERS =>` aggregate choice.
    Others,
    /// Bit-count operator (`NUM_BIT`).
    NumBit,
    /// Absolute-value operator (`ABS`).
    Abs,
    /// CTL all-futures operator (`AF`).
    Af,
    /// CTL all-globally operator (`AG`).
    Ag,
    /// CTL all-next operator (`AX`).
    Ax,
    /// CTL all-until operator (`AU`).
    Au,
    /// CTL exists-future operator (`EF`).
    Ef,
    /// CTL exists-globally operator (`EG`).
    Eg,
    /// CTL exists-next operator (`EX`).
    Ex,
    /// CTL exists-until operator (`EU`).
    Eu,
    /// Logical equivalence (`<->`).
    Equiv,
    /// Logical implication (`->`).
    Imply,
}

impl Operator {
    /// The number of operators declared by Alliance.
    pub const MAX_OPERATOR: i64 = 50;

    /// Converts an Alliance operator code to its typed value.
    ///
    /// # Errors
    ///
    /// Returns `None` for codes outside `0..MAX_OPERATOR`.
    pub const fn from_code(code: i64) -> Option<Self> {
        match code {
            0 => Some(Self::Concat),
            1 => Some(Self::Not),
            2 => Some(Self::Neg),
            3 => Some(Self::Event),
            4 => Some(Self::Or),
            5 => Some(Self::And),
            6 => Some(Self::Xor),
            7 => Some(Self::Nor),
            8 => Some(Self::Nand),
            9 => Some(Self::Nxor),
            10 => Some(Self::Equal),
            11 => Some(Self::NotEqual),
            12 => Some(Self::LessThan),
            13 => Some(Self::LessEqual),
            14 => Some(Self::GreaterThan),
            15 => Some(Self::GreaterEqual),
            16 => Some(Self::Add),
            17 => Some(Self::Subtract),
            18 => Some(Self::Multiply),
            19 => Some(Self::Divide),
            20 => Some(Self::Exponent),
            21 => Some(Self::Modulo),
            22 => Some(Self::Remainder),
            23 => Some(Self::To),
            24 => Some(Self::Downto),
            25 => Some(Self::Index),
            26 => Some(Self::Left),
            27 => Some(Self::Right),
            28 => Some(Self::Low),
            29 => Some(Self::High),
            30 => Some(Self::Length),
            31 => Some(Self::Range),
            32 => Some(Self::ReverseRange),
            33 => Some(Self::Driver),
            34 => Some(Self::Ift),
            35 => Some(Self::Array),
            36 => Some(Self::IndexN),
            37 => Some(Self::Others),
            38 => Some(Self::NumBit),
            39 => Some(Self::Abs),
            40 => Some(Self::Af),
            41 => Some(Self::Ag),
            42 => Some(Self::Ax),
            43 => Some(Self::Au),
            44 => Some(Self::Ef),
            45 => Some(Self::Eg),
            46 => Some(Self::Ex),
            47 => Some(Self::Eu),
            48 => Some(Self::Equiv),
            49 => Some(Self::Imply),
            _ => None,
        }
    }

    /// Returns this operator's Alliance numeric code.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn code(self) -> i64 {
        match self {
            Self::Concat => 0,
            Self::Not => 1,
            Self::Neg => 2,
            Self::Event => 3,
            Self::Or => 4,
            Self::And => 5,
            Self::Xor => 6,
            Self::Nor => 7,
            Self::Nand => 8,
            Self::Nxor => 9,
            Self::Equal => 10,
            Self::NotEqual => 11,
            Self::LessThan => 12,
            Self::LessEqual => 13,
            Self::GreaterThan => 14,
            Self::GreaterEqual => 15,
            Self::Add => 16,
            Self::Subtract => 17,
            Self::Multiply => 18,
            Self::Divide => 19,
            Self::Exponent => 20,
            Self::Modulo => 21,
            Self::Remainder => 22,
            Self::To => 23,
            Self::Downto => 24,
            Self::Index => 25,
            Self::Left => 26,
            Self::Right => 27,
            Self::Low => 28,
            Self::High => 29,
            Self::Length => 30,
            Self::Range => 31,
            Self::ReverseRange => 32,
            Self::Driver => 33,
            Self::Ift => 34,
            Self::Array => 35,
            Self::IndexN => 36,
            Self::Others => 37,
            Self::NumBit => 38,
            Self::Abs => 39,
            Self::Af => 40,
            Self::Ag => 41,
            Self::Ax => 42,
            Self::Au => 43,
            Self::Ef => 44,
            Self::Eg => 45,
            Self::Ex => 46,
            Self::Eu => 47,
            Self::Equiv => 48,
            Self::Imply => 49,
        }
    }

    /// Returns Alliance's uppercase display name for this operator.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Concat => "&",
            Self::Not => "NOT",
            Self::Neg => "NEG",
            Self::Event => "EVENT",
            Self::Or => "OR",
            Self::And => "AND",
            Self::Xor => "XOR",
            Self::Nor => "NOR",
            Self::Nand => "NAND",
            Self::Nxor => "XNOR",
            Self::Equal => "=",
            Self::NotEqual => "/=",
            Self::LessThan => "<",
            Self::LessEqual => "<=",
            Self::GreaterThan => ">",
            Self::GreaterEqual => ">=",
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
            Self::Divide => "/",
            Self::Exponent => "**",
            Self::Modulo => "MOD",
            Self::Remainder => "REM",
            Self::To => "TO",
            Self::Downto => "DOWNTO",
            Self::Index => "INDEX",
            Self::Left => "LEFT",
            Self::Right => "RIGHT",
            Self::Low => "LOW",
            Self::High => "HIGH",
            Self::Length => "LENGTH",
            Self::Range => "RANGE",
            Self::ReverseRange => "REV_RANGE",
            Self::Driver => "DRIVER",
            Self::Ift => "IFT",
            Self::Array => "ARRAY",
            Self::IndexN => "INDEX_N",
            Self::Others => "OTHERS =>",
            Self::NumBit => "NUM_BIT",
            Self::Abs => "ABS",
            Self::Af => "AF",
            Self::Ag => "AG",
            Self::Ax => "AX",
            Self::Au => "AU",
            Self::Ef => "EF",
            Self::Eg => "EG",
            Self::Ex => "EX",
            Self::Eu => "EU",
            Self::Equiv => "<->",
            Self::Imply => "->",
        }
    }

    /// Looks up an operator by its exact Alliance name.
    ///
    /// # Errors
    ///
    /// Returns `None` when `name` is not an exact operator name.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "&" => Some(Self::Concat),
            "NOT" => Some(Self::Not),
            "NEG" => Some(Self::Neg),
            "EVENT" => Some(Self::Event),
            "OR" => Some(Self::Or),
            "AND" => Some(Self::And),
            "XOR" => Some(Self::Xor),
            "NOR" => Some(Self::Nor),
            "NAND" => Some(Self::Nand),
            "XNOR" => Some(Self::Nxor),
            "=" => Some(Self::Equal),
            "/=" => Some(Self::NotEqual),
            "<" => Some(Self::LessThan),
            "<=" => Some(Self::LessEqual),
            ">" => Some(Self::GreaterThan),
            ">=" => Some(Self::GreaterEqual),
            "+" => Some(Self::Add),
            "-" => Some(Self::Subtract),
            "*" => Some(Self::Multiply),
            "/" => Some(Self::Divide),
            "**" => Some(Self::Exponent),
            "MOD" => Some(Self::Modulo),
            "REM" => Some(Self::Remainder),
            "TO" => Some(Self::To),
            "DOWNTO" => Some(Self::Downto),
            "INDEX" => Some(Self::Index),
            "LEFT" => Some(Self::Left),
            "RIGHT" => Some(Self::Right),
            "LOW" => Some(Self::Low),
            "HIGH" => Some(Self::High),
            "LENGTH" => Some(Self::Length),
            "RANGE" => Some(Self::Range),
            "REV_RANGE" => Some(Self::ReverseRange),
            "DRIVER" => Some(Self::Driver),
            "IFT" => Some(Self::Ift),
            "ARRAY" => Some(Self::Array),
            "INDEX_N" => Some(Self::IndexN),
            "OTHERS =>" => Some(Self::Others),
            "NUM_BIT" => Some(Self::NumBit),
            "ABS" => Some(Self::Abs),
            "AF" => Some(Self::Af),
            "AG" => Some(Self::Ag),
            "AX" => Some(Self::Ax),
            "AU" => Some(Self::Au),
            "EF" => Some(Self::Ef),
            "EG" => Some(Self::Eg),
            "EX" => Some(Self::Ex),
            "EU" => Some(Self::Eu),
            "<->" => Some(Self::Equiv),
            "->" => Some(Self::Imply),
            _ => None,
        }
    }

    /// Returns Alliance's encoded operator operand class.
    ///
    /// Zero denotes unary operators; two denotes binary operators; three is Alliance's
    /// variadic/ternary marker; four is the ARRAY marker.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn operand_class_code(self) -> u8 {
        match self {
            Self::Not
            | Self::Neg
            | Self::Event
            | Self::Left
            | Self::Right
            | Self::Low
            | Self::High
            | Self::Length
            | Self::Range
            | Self::ReverseRange
            | Self::Driver
            | Self::Others
            | Self::Abs
            | Self::Af
            | Self::Ag
            | Self::Ax
            | Self::Ef
            | Self::Eg
            | Self::Ex => 0,
            Self::Equal
            | Self::NotEqual
            | Self::LessThan
            | Self::LessEqual
            | Self::GreaterThan
            | Self::GreaterEqual
            | Self::Subtract
            | Self::Divide
            | Self::Exponent
            | Self::Modulo
            | Self::Remainder
            | Self::Index
            | Self::Ift
            | Self::NumBit
            | Self::Au
            | Self::Eu
            | Self::Equiv
            | Self::Imply => 2,
            Self::Concat
            | Self::Or
            | Self::And
            | Self::Xor
            | Self::Nor
            | Self::Nand
            | Self::Nxor
            | Self::Add
            | Self::Multiply
            | Self::To
            | Self::Downto
            | Self::IndexN => 3,
            Self::Array => 4,
        }
    }

    /// Returns whether Alliance treats this operator as unary.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn is_unary(self) -> bool {
        self.operand_class_code() == 0
    }

    /// Returns whether Alliance's binary-operator predicate considers this operator non-unary.
    ///
    /// Alliance returns a truthy arity marker for variadic and ARRAY operators as well as binary
    /// operators, so this reports the C predicate's truth value rather than exact arity.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn is_non_unary(self) -> bool {
        self.operand_class_code() != 0
    }

    /// Returns whether Alliance classifies this operator with its ternary marker.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn is_ternary(self) -> bool {
        self.operand_class_code() == 3
    }

    /// Returns whether Alliance marks this operator as positive.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn is_positive(self) -> bool {
        !self.is_negative()
    }

    /// Returns whether Alliance marks this operator as negative.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn is_negative(self) -> bool {
        matches!(self, Self::Not | Self::Nor | Self::Nand | Self::Nxor)
    }

    /// Returns the Verilog spelling where Alliance defines one.
    ///
    /// A `None` result means Alliance's table contains a null entry.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn verilog_name(self) -> Option<&'static str> {
        match self {
            Self::Concat => Some(","),
            Self::Not => Some("~"),
            Self::Neg => Some("-"),
            Self::Or => Some("|"),
            Self::And => Some("&"),
            Self::Xor => Some("^"),
            Self::Nor | Self::Nand | Self::Nxor => Some("#"),
            Self::Equal => Some("=="),
            Self::NotEqual => Some("!="),
            Self::LessThan => Some("<"),
            Self::LessEqual => Some("<="),
            Self::GreaterThan => Some(">"),
            Self::GreaterEqual => Some(">="),
            Self::Add => Some("+"),
            Self::Subtract => Some("-"),
            Self::Multiply => Some("*"),
            Self::Divide => Some("/"),
            Self::Exponent => Some("**"),
            Self::Modulo | Self::Remainder => Some("%"),
            Self::Ift => Some("IFT"),
            Self::Event
            | Self::To
            | Self::Downto
            | Self::Index
            | Self::Left
            | Self::Right
            | Self::Low
            | Self::High
            | Self::Length
            | Self::Range
            | Self::ReverseRange
            | Self::Driver
            | Self::Array
            | Self::IndexN
            | Self::Others
            | Self::NumBit
            | Self::Abs
            | Self::Af
            | Self::Ag
            | Self::Ax
            | Self::Au
            | Self::Ef
            | Self::Eg
            | Self::Ex
            | Self::Eu
            | Self::Equiv
            | Self::Imply => None,
        }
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
