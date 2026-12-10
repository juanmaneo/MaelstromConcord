use crate::concord::mbk::util::{InternedName, namealloc, vector_index};

/// Header files installed by the upstream Alliance `scl` package.
pub const UPSTREAM_HEADERS: &[&str] = &["scl.h"];

/// Minimum box width used by the upstream SCL placer.
pub const SCP_BOX_MIN_DX: i32 = 8;
/// Base vertical offset for the first connector on a box.
pub const SCP_BOX_CON_BASE_Y: i32 = 2;
/// Vertical step between connectors on a box.
pub const SCP_BOX_CON_STEP_Y: i32 = 4;
/// Horizontal offset for connectors on a box.
pub const SCP_BOX_CON_X: i32 = 0;
/// Vertical step between boxes.
pub const SCP_BOX_STEP_Y: i32 = 5;
/// Vertical step between connectors.
pub const SCP_CON_STEP_Y: i32 = 3;
/// Minimum cell width used by the upstream SCL placer.
pub const SCP_CELL_MIN_DX: i32 = 2;
/// Primary-connector horizontal spacing.
pub const SCP_PRIMARY_CON_DX: i32 = 3;
/// Primary-connector vertical spacing.
pub const SCP_PRIMARY_CON_DY: i32 = 2;
/// Connector vertical spacing.
pub const SCP_CON_DY: i32 = 2;
/// Horizontal routing step for clustered cells.
pub const SCP_CLUSTER_ROUTE_STEP_X: i32 = 2;

/// Schematic source type for a logical figure.
pub const SCH_FROM_LOFIG: u32 = 0x0001;
/// Schematic source type for a behavior figure.
pub const SCH_FROM_BEFIG: u32 = 0x0002;
/// User-property type identifier for schematic nets.
pub const SCH_NET_TYPE: u32 = 0x9000_0020;
/// User-property type identifier for schematic boxes.
pub const SCH_BOX_TYPE: u32 = 0x9000_0200;

/// Box flag indicating that it has been tagged.
pub const SCH_BOX_TAGED: std::ffi::c_long = 0x0001;
/// Box flag indicating that it has been clustered.
pub const SCH_BOX_CLUSTERED: std::ffi::c_long = 0x0002;
/// Box flag indicating that it is a cluster.
pub const SCH_BOX_CLUSTER: std::ffi::c_long = 0x0004;
/// Box flag indicating that it is a cluster net.
pub const SCH_BOX_CLUSTER_NET: std::ffi::c_long = 0x0008;
/// Box flag indicating transparency.
pub const SCH_BOX_TRANSPARENCE: std::ffi::c_long = 0x0010;
/// Box flag indicating that it has been retagged.
pub const SCH_BOX_RETAGED: std::ffi::c_long = 0x0020;
/// Box flag indicating placement.
pub const SCH_BOX_PLACED: std::ffi::c_long = 0x0040;

/// Connector type bit indicating input direction.
pub const SCH_CON_IN: u16 = 0x0001;
/// Connector type bit indicating output direction.
pub const SCH_CON_OUT: u16 = 0x0002;
/// Connector type bit indicating a vector connector.
pub const SCH_CON_VEC: u16 = 0x0004;
/// Connector type bit indicating an external connector.
pub const SCH_CON_EXTERNAL: u16 = 0x0008;
/// Connector type bit indicating an internal connector.
pub const SCH_CON_INTERNAL: u16 = 0x0010;
/// Connector type bit indicating the first vector element.
pub const SCH_CON_VEC_FIRST: u16 = 0x0020;
/// Connector type bit indicating the last vector element.
pub const SCH_CON_VEC_LAST: u16 = 0x0040;
/// Connector flag indicating that it has been tagged.
pub const SCH_CON_TAGED: std::ffi::c_long = 0x0100;
/// Connector flag indicating placement.
pub const SCH_CON_PLACED: std::ffi::c_long = 0x0200;

/// Net flag mask for the canal value.
pub const SCH_NET_CANAL: std::ffi::c_long = 0x0f;
/// Net flag indicating maximum output direction.
pub const SCH_NET_MAXDIR: std::ffi::c_long = 0x20;
/// Net flag indicating minimum output direction.
pub const SCH_NET_MINDIR: std::ffi::c_long = 0x10;

/// Root type for a connector attached to a box.
pub const SCH_ROOT_CON_BOX: u8 = 0x0001;
/// Root type for a connector attached to a figure.
pub const SCH_ROOT_CON_FIG: u8 = 0x0002;

/// Source-type code for a logical signal.
pub const SCH_SOURCE_LOSIG: u8 = 1;
/// Source-type code for a logical instance.
pub const SCH_SOURCE_LOINS: u8 = 2;
/// Source-type code for a logical connector.
pub const SCH_SOURCE_LOCON: u8 = 3;
/// Source-type code for a logical figure.
pub const SCH_SOURCE_LOFIG: u8 = 4;
/// Source-type code for a logical transistor.
pub const SCH_SOURCE_LOTRS: u8 = 5;
/// Source-type code for a behavior port.
pub const SCH_SOURCE_BEPOR: u8 = 6;
/// Source-type code for a behavior auxiliary signal.
pub const SCH_SOURCE_BEAUX: u8 = 7;
/// Source-type code for a behavior register.
pub const SCH_SOURCE_BEREG: u8 = 8;
/// Source-type code for a behavior bus.
pub const SCH_SOURCE_BEBUX: u8 = 9;
/// Source-type code for a behavior bus signal.
pub const SCH_SOURCE_BEBUS: u8 = 10;
/// Source-type code for a behavior output.
pub const SCH_SOURCE_BEOUT: u8 = 11;
/// Source-type code for a behavior figure.
pub const SCH_SOURCE_BEFIG: u8 = 12;

/// Owned wrapper for a schematic box record's C `long` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SchBoxFlags {
    bits: std::ffi::c_long,
}

impl SchBoxFlags {
    /// Creates a box flag word with no bits set.
    #[must_use]
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Wraps a raw box flag word without changing its bits.
    #[must_use]
    pub const fn from_bits(bits: std::ffi::c_long) -> Self {
        Self { bits }
    }

    /// Returns the underlying C `long` box flag word.
    #[must_use]
    pub const fn bits(self) -> std::ffi::c_long {
        self.bits
    }

    /// Tests the tagged-box flag.
    #[must_use]
    pub const fn is_tagged(self) -> bool {
        self.bits & SCH_BOX_TAGED != 0
    }

    /// Sets the tagged-box flag.
    pub fn set_tagged(&mut self) {
        self.bits |= SCH_BOX_TAGED;
    }

    /// Clears the tagged-box flag.
    pub fn clear_tagged(&mut self) {
        self.bits &= !SCH_BOX_TAGED;
    }

    /// Tests the clustered-box flag.
    #[must_use]
    pub const fn is_clustered(self) -> bool {
        self.bits & SCH_BOX_CLUSTERED != 0
    }

    /// Sets the clustered-box flag.
    pub fn set_clustered(&mut self) {
        self.bits |= SCH_BOX_CLUSTERED;
    }

    /// Clears the clustered-box flag.
    pub fn clear_clustered(&mut self) {
        self.bits &= !SCH_BOX_CLUSTERED;
    }

    /// Tests the cluster flag.
    #[must_use]
    pub const fn is_cluster(self) -> bool {
        self.bits & SCH_BOX_CLUSTER != 0
    }

    /// Sets the cluster flag.
    pub fn set_cluster(&mut self) {
        self.bits |= SCH_BOX_CLUSTER;
    }

    /// Clears the cluster flag.
    pub fn clear_cluster(&mut self) {
        self.bits &= !SCH_BOX_CLUSTER;
    }

    /// Tests the cluster-net flag.
    #[must_use]
    pub const fn is_cluster_net(self) -> bool {
        self.bits & SCH_BOX_CLUSTER_NET != 0
    }

    /// Sets the cluster-net flag.
    pub fn set_cluster_net(&mut self) {
        self.bits |= SCH_BOX_CLUSTER_NET;
    }

    /// Clears the cluster-net flag.
    pub fn clear_cluster_net(&mut self) {
        self.bits &= !SCH_BOX_CLUSTER_NET;
    }

    /// Tests the transparency flag.
    #[must_use]
    pub const fn is_transparent(self) -> bool {
        self.bits & SCH_BOX_TRANSPARENCE != 0
    }

    /// Sets the transparency flag.
    pub fn set_transparent(&mut self) {
        self.bits |= SCH_BOX_TRANSPARENCE;
    }

    /// Clears the transparency flag.
    pub fn clear_transparent(&mut self) {
        self.bits &= !SCH_BOX_TRANSPARENCE;
    }

    /// Tests the retagged-box flag.
    #[must_use]
    pub const fn is_retagged(self) -> bool {
        self.bits & SCH_BOX_RETAGED != 0
    }

    /// Sets the retagged-box flag.
    pub fn set_retagged(&mut self) {
        self.bits |= SCH_BOX_RETAGED;
    }

    /// Clears the retagged-box flag.
    pub fn clear_retagged(&mut self) {
        self.bits &= !SCH_BOX_RETAGED;
    }

    /// Tests the placed-box flag.
    #[must_use]
    pub const fn is_placed(self) -> bool {
        self.bits & SCH_BOX_PLACED != 0
    }

    /// Sets the placed-box flag.
    pub fn set_placed(&mut self) {
        self.bits |= SCH_BOX_PLACED;
    }

    /// Clears the placed-box flag.
    pub fn clear_placed(&mut self) {
        self.bits &= !SCH_BOX_PLACED;
    }
}

/// Owned wrapper for a schematic connector record's C `unsigned short` type bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SchConnectorType {
    bits: u16,
}

impl SchConnectorType {
    /// Creates connector type bits with no flags set.
    #[must_use]
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Wraps raw connector type bits without changing their values.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self { bits }
    }

    /// Returns the underlying C `unsigned short` connector type bits.
    #[must_use]
    pub const fn bits(self) -> u16 {
        self.bits
    }

    /// Tests the input connector bit.
    #[must_use]
    pub const fn is_input(self) -> bool {
        self.bits & SCH_CON_IN != 0
    }

    /// Sets the input connector bit.
    pub fn set_input(&mut self) {
        self.bits |= SCH_CON_IN;
    }

    /// Clears the input connector bit.
    pub fn clear_input(&mut self) {
        self.bits &= !SCH_CON_IN;
    }

    /// Tests the output connector bit.
    #[must_use]
    pub const fn is_output(self) -> bool {
        self.bits & SCH_CON_OUT != 0
    }

    /// Sets the output connector bit.
    pub fn set_output(&mut self) {
        self.bits |= SCH_CON_OUT;
    }

    /// Clears the output connector bit.
    pub fn clear_output(&mut self) {
        self.bits &= !SCH_CON_OUT;
    }

    /// Tests the vector connector bit.
    #[must_use]
    pub const fn is_vector(self) -> bool {
        self.bits & SCH_CON_VEC != 0
    }

    /// Sets the vector connector bit.
    pub fn set_vector(&mut self) {
        self.bits |= SCH_CON_VEC;
    }

    /// Clears the vector connector bit.
    pub fn clear_vector(&mut self) {
        self.bits &= !SCH_CON_VEC;
    }

    /// Tests the external connector bit.
    #[must_use]
    pub const fn is_external(self) -> bool {
        self.bits & SCH_CON_EXTERNAL != 0
    }

    /// Sets the external connector bit.
    pub fn set_external(&mut self) {
        self.bits |= SCH_CON_EXTERNAL;
    }

    /// Clears the external connector bit.
    pub fn clear_external(&mut self) {
        self.bits &= !SCH_CON_EXTERNAL;
    }

    /// Tests the internal connector bit.
    #[must_use]
    pub const fn is_internal(self) -> bool {
        self.bits & SCH_CON_INTERNAL != 0
    }

    /// Sets the internal connector bit.
    pub fn set_internal(&mut self) {
        self.bits |= SCH_CON_INTERNAL;
    }

    /// Clears the internal connector bit.
    pub fn clear_internal(&mut self) {
        self.bits &= !SCH_CON_INTERNAL;
    }

    /// Tests the first-element connector bit.
    #[must_use]
    pub const fn is_vector_first(self) -> bool {
        self.bits & SCH_CON_VEC_FIRST != 0
    }

    /// Sets the first-element connector bit.
    pub fn set_vector_first(&mut self) {
        self.bits |= SCH_CON_VEC_FIRST;
    }

    /// Clears the first-element connector bit.
    pub fn clear_vector_first(&mut self) {
        self.bits &= !SCH_CON_VEC_FIRST;
    }

    /// Tests the last-element connector bit.
    #[must_use]
    pub const fn is_vector_last(self) -> bool {
        self.bits & SCH_CON_VEC_LAST != 0
    }

    /// Sets the last-element connector bit.
    pub fn set_vector_last(&mut self) {
        self.bits |= SCH_CON_VEC_LAST;
    }

    /// Clears the last-element connector bit.
    pub fn clear_vector_last(&mut self) {
        self.bits &= !SCH_CON_VEC_LAST;
    }
}

/// Owned wrapper for a schematic connector record's C `long` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SchConnectorFlags {
    bits: std::ffi::c_long,
}

impl SchConnectorFlags {
    /// Creates connector flags with no bits set.
    #[must_use]
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Wraps raw connector flags without changing their bits.
    #[must_use]
    pub const fn from_bits(bits: std::ffi::c_long) -> Self {
        Self { bits }
    }

    /// Returns the underlying C `long` connector flags.
    #[must_use]
    pub const fn bits(self) -> std::ffi::c_long {
        self.bits
    }

    /// Tests the tagged-connector flag.
    #[must_use]
    pub const fn is_tagged(self) -> bool {
        self.bits & SCH_CON_TAGED != 0
    }

    /// Sets the tagged-connector flag.
    pub fn set_tagged(&mut self) {
        self.bits |= SCH_CON_TAGED;
    }

    /// Clears the tagged-connector flag.
    pub fn clear_tagged(&mut self) {
        self.bits &= !SCH_CON_TAGED;
    }

    /// Tests the placed-connector flag.
    #[must_use]
    pub const fn is_placed(self) -> bool {
        self.bits & SCH_CON_PLACED != 0
    }

    /// Sets the placed-connector flag.
    pub fn set_placed(&mut self) {
        self.bits |= SCH_CON_PLACED;
    }

    /// Clears the placed-connector flag.
    pub fn clear_placed(&mut self) {
        self.bits &= !SCH_CON_PLACED;
    }
}

/// Owned wrapper for a schematic net record's C `long` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SchNetFlags {
    bits: std::ffi::c_long,
}

impl SchNetFlags {
    /// Creates net flags with no bits set.
    #[must_use]
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Wraps raw net flags without changing their bits.
    #[must_use]
    pub const fn from_bits(bits: std::ffi::c_long) -> Self {
        Self { bits }
    }

    /// Returns the underlying C `long` net flags.
    #[must_use]
    pub const fn bits(self) -> std::ffi::c_long {
        self.bits
    }

    /// Returns whether any canal bits are set.
    #[must_use]
    pub const fn has_canal(self) -> bool {
        self.bits & SCH_NET_CANAL != 0
    }

    /// Returns the net direction flags, excluding all other net bits.
    #[must_use]
    pub const fn direction_type(self) -> std::ffi::c_long {
        self.bits & (SCH_NET_MAXDIR | SCH_NET_MINDIR)
    }

    /// Sets the maximum-output direction bit.
    pub fn set_max_output(&mut self) {
        self.bits |= SCH_NET_MAXDIR;
    }

    /// Sets the minimum-output direction bit.
    pub fn set_min_output(&mut self) {
        self.bits |= SCH_NET_MINDIR;
    }

    /// Sets all canal bits, matching the upstream macro's bitwise OR operation.
    pub fn set_canal(&mut self) {
        self.bits |= SCH_NET_CANAL;
    }

    /// Clears all canal bits.
    pub fn clear_canal(&mut self) {
        self.bits &= !SCH_NET_CANAL;
    }

    /// Clears both output direction bits.
    pub fn clear_direction(&mut self) {
        self.bits &= !(SCH_NET_MINDIR | SCH_NET_MAXDIR);
    }
}

/// Error returned when a vector name's index cannot be represented as an Alliance `int`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VectorNameError {
    /// The index after the first space exceeds the `i32` range; C `atoi` leaves this undefined.
    IndexOutOfRange {
        /// The complete vector name that was rejected.
        vector: String,
    },
}

impl std::fmt::Display for VectorNameError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IndexOutOfRange { vector } => {
                write!(
                    formatter,
                    "vector index in {vector:?} is outside the C int range"
                )
            }
        }
    }
}

impl std::error::Error for VectorNameError {}

/// Splits a `radical index` vector name as Alliance's `getschvectorname` does.
///
/// Returns `Ok(None)` when the name has no space, matching the C function's null result.
/// The radical is interned with `namealloc`; the index follows `atoi` semantics as in
/// [`vector_index`].
///
/// # Errors
///
/// Returns [`VectorNameError::IndexOutOfRange`] when the index does not fit in `i32`.
pub fn get_vector_name(vector: &str) -> Result<Option<(InternedName, i32)>, VectorNameError> {
    let Some((radical, _)) = vector.split_once(' ') else {
        return Ok(None);
    };
    let index = vector_index(vector).ok_or_else(|| VectorNameError::IndexOutOfRange {
        vector: vector.to_owned(),
    })?;
    Ok(Some((namealloc(radical), index)))
}
