/// Header files installed by the upstream Alliance `bvl` package.
pub const UPSTREAM_HEADERS: &[&str] = &["bvl.h"];

/// Enable parser progress messages, matching Alliance's `BVL_TRACE` flag.
pub const BVL_TRACE: u32 = 0x0000_0001;

/// Keep internal signals, matching Alliance's `BVL_KEEPAUX` flag.
pub const BVL_KEEPAUX: u32 = 0x0000_0002;

/// Check for empty architectures, matching Alliance's `BVL_CHECKEMPTY` flag.
pub const BVL_CHECKEMPTY: u32 = 0x0000_0004;

/// A plain BVL object-name record corresponding to upstream `bvl_name`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectName {
    /// Identifier for the object.
    pub name: String,
    /// Left vector index.
    pub left: i16,
    /// Right vector index.
    pub right: i16,
    /// Raw C flag byte: `S` for scalar or `A` for array.
    pub flag: u8,
}

/// A plain value-and-flag record corresponding to upstream `g_type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeValue {
    /// Stored platform C `long` value.
    pub value: std::ffi::c_long,
    /// Raw C flag byte.
    pub flag: u8,
}

/// Returns the BVL revision string returned by upstream `bvl_getvers`.
#[must_use]
pub const fn revision() -> &'static str {
    "v114"
}

/// Inserts newlines at spaces following each 60-byte segment, as `bvl_printabl` does.
///
/// The input is changed in place; spaces that do not occur after a segment boundary are preserved.
pub fn wrap_expression(expression: &mut String) {
    let mut cursor = 0;

    while expression.len() - cursor > 60 {
        cursor += 60;
        if let Some(offset) = expression.as_bytes()[cursor..]
            .iter()
            .position(|byte| *byte == b' ')
        {
            let space = cursor + offset;
            expression.replace_range(space..space + 1, "\n");
            cursor = space;
        }
    }
}
