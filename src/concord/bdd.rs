/// Header files installed by the upstream Alliance `bdd` package.
pub const UPSTREAM_HEADERS: &[&str] = &["bdd.h"];

/// An operation code used by Alliance's BDD operation cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Operation {
    /// Restrict an expression by a variable substitution.
    Restrict,
    /// Compose a variable substitution into an expression.
    Compose,
    /// Simplify with don't-care values treated as active.
    SimplifyDontCareOn,
    /// Simplify with don't-care values treated as inactive.
    SimplifyDontCareOff,
    /// Intersect two BDDs.
    Intersect,
    /// Compute a cofactor.
    Cofactor,
    /// Substitute an association into a BDD.
    Substitute,
    /// Existentially quantify variables.
    Exist,
    /// Existentially quantify variables missing from an association.
    ExistMissing,
    /// Reduce a BDD using a care set.
    Reduce,
    /// Compute a relational product.
    RelationalProduct,
}

impl Operation {
    /// The literal value of Alliance's `BDD_OPER_MASK` constant.
    ///
    /// Its upstream bit pattern does not include the `RelationalProduct` operation code.
    ///
    /// # Errors
    ///
    /// Reading this constant is infallible.
    pub const MASK: u32 = 0x03ff_0000;

    /// Returns an operation for its exact Alliance code.
    ///
    /// # Errors
    ///
    /// This conversion is infallible; unknown codes are represented by `None`.
    pub const fn from_code(code: u32) -> Option<Self> {
        match code {
            0x0001_0000 => Some(Self::Restrict),
            0x0002_0000 => Some(Self::Compose),
            0x0004_0000 => Some(Self::SimplifyDontCareOn),
            0x0008_0000 => Some(Self::SimplifyDontCareOff),
            0x0010_0000 => Some(Self::Intersect),
            0x0020_0000 => Some(Self::Cofactor),
            0x0040_0000 => Some(Self::Substitute),
            0x0080_0000 => Some(Self::Exist),
            0x0100_0000 => Some(Self::ExistMissing),
            0x0200_0000 => Some(Self::Reduce),
            0x0400_0000 => Some(Self::RelationalProduct),
            _ => None,
        }
    }

    /// Returns the Alliance code for this operation.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn code(self) -> u32 {
        match self {
            Self::Restrict => 0x0001_0000,
            Self::Compose => 0x0002_0000,
            Self::SimplifyDontCareOn => 0x0004_0000,
            Self::SimplifyDontCareOff => 0x0008_0000,
            Self::Intersect => 0x0010_0000,
            Self::Cofactor => 0x0020_0000,
            Self::Substitute => 0x0040_0000,
            Self::Exist => 0x0080_0000,
            Self::ExistMissing => 0x0100_0000,
            Self::Reduce => 0x0200_0000,
            Self::RelationalProduct => 0x0400_0000,
        }
    }
}

/// The storage of an indexed BDD node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Index(u16);

impl Index {
    /// The index of the false terminal node.
    ///
    /// # Errors
    ///
    /// Reading this constant is infallible.
    pub const ZERO: Self = Self(0);
    /// The index of the true terminal node.
    ///
    /// # Errors
    ///
    /// Reading this constant is infallible.
    pub const ONE: Self = Self(1);
    /// The first non-terminal node index.
    ///
    /// # Errors
    ///
    /// Reading this constant is infallible.
    pub const MIN: Self = Self(2);
    /// The largest representable node index.
    ///
    /// # Errors
    ///
    /// Reading this constant is infallible.
    pub const MAX: Self = Self(u16::MAX);

    /// Creates an index from its raw Alliance value.
    ///
    /// # Errors
    ///
    /// This conversion is infallible; every `u16` is a representable index.
    pub const fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    /// Returns the raw Alliance index.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    pub const fn raw(self) -> u16 {
        self.0
    }

    /// Returns whether the index denotes one of the two terminal nodes.
    ///
    /// # Errors
    ///
    /// This check is infallible.
    pub const fn is_terminal(self) -> bool {
        self.0 < Self::MIN.0
    }
}

/// The width-compatible Alliance `bddref` scalar type.
pub type Reference = u16;
/// The width-compatible Alliance `bddmark` scalar type.
pub type Mark = u8;
/// The width-compatible Alliance `bddflag` scalar type.
pub type Flag = u8;
/// The width-compatible Alliance `bddvar` scalar type.
pub type Variable = u16;
/// The width-compatible Alliance `bddshort` scalar type.
pub type Short = u16;

/// A reserved BDD hash-node pointer value represented without exposing a raw pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HashNodeSentinel {
    /// The empty hash-table slot, represented upstream by a null pointer.
    Empty,
    /// A deleted hash-table slot, represented upstream by pointer value one.
    Deleted,
}

impl HashNodeSentinel {
    /// Returns the reserved numeric value used by Alliance for this sentinel.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn code(self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Deleted => 1,
        }
    }

    /// Converts a reserved Alliance sentinel value into its typed representation.
    ///
    /// # Errors
    ///
    /// Returns `None` for any value other than the two reserved sentinels.
    pub const fn from_code(code: usize) -> Option<Self> {
        match code {
            0 => Some(Self::Empty),
            1 => Some(Self::Deleted),
            _ => None,
        }
    }
}

/// The mask for the numeric bit in a BDD node flag.
///
/// # Errors
///
/// Reading this constant is infallible.
pub const FLAG_NUMBER_MASK: Flag = 0x01;
/// The maximum value representable by an Alliance BDD flag.
///
/// # Errors
///
/// Reading this constant is infallible.
pub const MAX_FLAG: Flag = u8::MAX;
/// Alliance's callback code for resetting the operation hash table.
///
/// # Errors
///
/// Reading this constant is infallible.
pub const RESET_HASH_OPERATION: i64 = 0;

/// The largest variable identifier supported by the BDD package.
///
/// # Errors
///
/// Reading this constant is infallible.
pub const MAX_VARIABLE: u16 = u16::MAX - Index::MIN.0;
/// Alliance's sentinel variable identifier representing -1.
///
/// # Errors
///
/// Reading this constant is infallible.
pub const MIN_VARIABLE: u16 = u16::MAX;
/// The largest representable BDD reference count.
///
/// # Errors
///
/// Reading this constant is infallible.
pub const MAX_REFERENCE: u16 = u16::MAX;
/// The largest representable BDD short value.
///
/// # Errors
///
/// Reading this constant is infallible.
pub const MAX_SHORT: u16 = u16::MAX;

/// The representation Alliance uses when returning BDD support.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SupportType {
    /// Linked-chain support representation.
    Chain,
    /// Property-list support representation.
    PType,
}

impl SupportType {
    /// Returns a support representation for its Alliance code.
    ///
    /// # Errors
    ///
    /// Unknown codes are represented by `None`.
    pub const fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Chain),
            1 => Some(Self::PType),
            _ => None,
        }
    }

    /// Returns the Alliance code for this representation.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn code(self) -> i32 {
        match self {
            Self::Chain => 0,
            Self::PType => 1,
        }
    }
}

/// The position where a BDD circuit input is inserted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InputMode {
    /// Insert as the first input.
    First,
    /// Insert as the last input.
    Last,
    /// Insert immediately before the selected input.
    Before,
    /// Insert immediately after the selected input.
    After,
    /// Impose the requested index.
    Impose,
}

impl InputMode {
    /// Returns an input insertion mode for its Alliance code.
    ///
    /// # Errors
    ///
    /// Unknown codes are represented by `None`.
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::First),
            1 => Some(Self::Last),
            2 => Some(Self::Before),
            3 => Some(Self::After),
            4 => Some(Self::Impose),
            _ => None,
        }
    }

    /// Returns the Alliance code for this insertion mode.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn code(self) -> u8 {
        match self {
            Self::First => 0,
            Self::Last => 1,
            Self::Before => 2,
            Self::After => 3,
            Self::Impose => 4,
        }
    }
}

/// The visibility scope of an auxiliary BDD input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AuxiliaryMode {
    /// The auxiliary input is local to the circuit.
    Single,
    /// The auxiliary input is global.
    Global,
}

impl AuxiliaryMode {
    /// Returns an auxiliary mode for its Alliance code.
    ///
    /// # Errors
    ///
    /// Unknown codes are represented by `None`.
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Single),
            1 => Some(Self::Global),
            _ => None,
        }
    }

    /// Returns the Alliance code for this auxiliary mode.
    ///
    /// # Errors
    ///
    /// This conversion is infallible.
    pub const fn code(self) -> u8 {
        match self {
            Self::Single => 0,
            Self::Global => 1,
        }
    }
}

/// A bit enabled in the Alliance BDD system flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SystemFlag {
    /// Enables automatic variable reordering.
    ReorderOn,
    /// Requests variable reordering.
    Reorder,
    /// Enables automatic node-explosion handling.
    ExplosionOn,
    /// Requests node-explosion handling.
    Explosion,
    /// Allows variable swapping.
    SwapVariable,
    /// Suppresses warnings.
    NoWarning,
}

impl SystemFlag {
    /// Returns the Alliance bit mask for this system flag.
    ///
    /// # Errors
    ///
    /// This lookup is infallible.
    pub const fn mask(self) -> u32 {
        match self {
            Self::ReorderOn => 0x0001,
            Self::Reorder => 0x0002,
            Self::ExplosionOn => 0x0004,
            Self::Explosion => 0x0008,
            Self::SwapVariable => 0x0010,
            Self::NoWarning => 0x0020,
        }
    }
}
