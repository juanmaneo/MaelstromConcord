/// Header files installed by the upstream Alliance `rds` package.
pub const UPSTREAM_HEADERS: &[&str] = &["rds.h", "rfm.h", "rtl.h", "rwi.h", "rpr.h", "rut.h"];

/// Number of technology and user layers in the RDS layer table.
pub const ALL_LAYER_COUNT: u8 = 72;
/// Number of rectangle flags reserved for the RDS equivalence list.
pub const EQUI_FLAG: i64 = 0x0002_0000;
/// Number of rectangle flags reserved for the end of an equivalence list.
pub const END_EQUI_FLAG: i64 = 0x0004_0000;
/// Number of rectangle flags indicating a deleted rectangle.
pub const DELETED_FLAG: i64 = 0x0008_0000;
/// Number of rectangle flags indicating a figure-owned rectangle.
pub const FIGURE_RECTANGLE_FLAG: i64 = 0x0000_8000;

/// The fixed index of a layer in Alliance's RDS layer table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RdsLayer {
    /// N-well.
    NWell,
    /// P-well.
    PWell,
    /// N implant.
    NImplant,
    /// P implant.
    PImplant,
    /// Active region.
    Active,
    /// N diffusion.
    NDiffusion,
    /// P diffusion.
    PDiffusion,
    /// N tie.
    NTie,
    /// P tie.
    PTie,
    /// Polysilicon.
    Poly,
    /// Gate.
    Gate,
    /// Vertical polysilicon.
    VPoly,
    /// Transistor polysilicon.
    TPoly,
    /// Second polysilicon layer.
    Poly2,
    /// Contact.
    Contact,
    /// Transistor second polysilicon layer.
    TPoly2,
    /// Transistor contact.
    TContact,
    /// Second contact.
    Contact2,
    /// Metal 1.
    Alu1,
    /// Vertical metal 1.
    VAlu1,
    /// Transistor metal 1.
    TAlu1,
    /// Via 1.
    Via1,
    /// Turn via 1.
    TVia1,
    /// Metal 2.
    Alu2,
    /// Vertical metal 2.
    VAlu2,
    /// Transistor metal 2.
    TAlu2,
    /// Via 2.
    Via2,
    /// Turn via 2.
    TVia2,
    /// Metal 3.
    Alu3,
    /// Vertical metal 3.
    VAlu3,
    /// Transistor metal 3.
    TAlu3,
    /// Via 3.
    Via3,
    /// Turn via 3.
    TVia3,
    /// Metal 4.
    Alu4,
    /// Vertical metal 4.
    VAlu4,
    /// Transistor metal 4.
    TAlu4,
    /// Via 4.
    Via4,
    /// Turn via 4.
    TVia4,
    /// Metal 5.
    Alu5,
    /// Vertical metal 5.
    VAlu5,
    /// Transistor metal 5.
    TAlu5,
    /// Via 5.
    Via5,
    /// Turn via 5.
    TVia5,
    /// Metal 6.
    Alu6,
    /// Vertical metal 6.
    VAlu6,
    /// Transistor metal 6.
    TAlu6,
    /// Via 6.
    Via6,
    /// Turn via 6.
    TVia6,
    /// Metal 7.
    Alu7,
    /// Vertical metal 7.
    VAlu7,
    /// Transistor metal 7.
    TAlu7,
    /// Via 7.
    Via7,
    /// Turn via 7.
    TVia7,
    /// Metal 8.
    Alu8,
    /// Vertical metal 8.
    VAlu8,
    /// Transistor metal 8.
    TAlu8,
    /// Via 8.
    Via8,
    /// Turn via 8.
    TVia8,
    /// Metal 9.
    Alu9,
    /// Capacitor plate.
    Capacitor,
    /// Reference layer.
    Reference,
    /// User layer zero.
    User0,
    /// User layer one.
    User1,
    /// User layer two.
    User2,
    /// User layer three.
    User3,
    /// User layer four.
    User4,
    /// User layer five.
    User5,
    /// User layer six.
    User6,
    /// User layer seven.
    User7,
    /// User layer eight.
    User8,
    /// User layer nine.
    User9,
    /// Abutment box layer.
    AbutmentBox,
}

impl RdsLayer {
    /// Returns the Alliance `RDS_LAYER_*` table index.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::NWell => 0,
            Self::PWell => 1,
            Self::NImplant => 2,
            Self::PImplant => 3,
            Self::Active => 4,
            Self::NDiffusion => 5,
            Self::PDiffusion => 6,
            Self::NTie => 7,
            Self::PTie => 8,
            Self::Poly => 9,
            Self::Gate => 10,
            Self::VPoly => 11,
            Self::TPoly => 12,
            Self::Poly2 => 13,
            Self::Contact => 14,
            Self::TPoly2 => 15,
            Self::TContact => 16,
            Self::Contact2 => 17,
            Self::Alu1 => 18,
            Self::VAlu1 => 19,
            Self::TAlu1 => 20,
            Self::Via1 => 21,
            Self::TVia1 => 22,
            Self::Alu2 => 23,
            Self::VAlu2 => 24,
            Self::TAlu2 => 25,
            Self::Via2 => 26,
            Self::TVia2 => 27,
            Self::Alu3 => 28,
            Self::VAlu3 => 29,
            Self::TAlu3 => 30,
            Self::Via3 => 31,
            Self::TVia3 => 32,
            Self::Alu4 => 33,
            Self::VAlu4 => 34,
            Self::TAlu4 => 35,
            Self::Via4 => 36,
            Self::TVia4 => 37,
            Self::Alu5 => 38,
            Self::VAlu5 => 39,
            Self::TAlu5 => 40,
            Self::Via5 => 41,
            Self::TVia5 => 42,
            Self::Alu6 => 43,
            Self::VAlu6 => 44,
            Self::TAlu6 => 45,
            Self::Via6 => 46,
            Self::TVia6 => 47,
            Self::Alu7 => 48,
            Self::VAlu7 => 49,
            Self::TAlu7 => 50,
            Self::Via7 => 51,
            Self::TVia7 => 52,
            Self::Alu8 => 53,
            Self::VAlu8 => 54,
            Self::TAlu8 => 55,
            Self::Via8 => 56,
            Self::TVia8 => 57,
            Self::Alu9 => 58,
            Self::Capacitor => 59,
            Self::Reference => 60,
            Self::User0 => 61,
            Self::User1 => 62,
            Self::User2 => 63,
            Self::User3 => 64,
            Self::User4 => 65,
            Self::User5 => 66,
            Self::User6 => 67,
            Self::User7 => 68,
            Self::User8 => 69,
            Self::User9 => 70,
            Self::AbutmentBox => 71,
        }
    }

    /// Converts an Alliance layer table index to its typed layer.
    #[must_use]
    pub const fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => Self::NWell,
            1 => Self::PWell,
            2 => Self::NImplant,
            3 => Self::PImplant,
            4 => Self::Active,
            5 => Self::NDiffusion,
            6 => Self::PDiffusion,
            7 => Self::NTie,
            8 => Self::PTie,
            9 => Self::Poly,
            10 => Self::Gate,
            11 => Self::VPoly,
            12 => Self::TPoly,
            13 => Self::Poly2,
            14 => Self::Contact,
            15 => Self::TPoly2,
            16 => Self::TContact,
            17 => Self::Contact2,
            18 => Self::Alu1,
            19 => Self::VAlu1,
            20 => Self::TAlu1,
            21 => Self::Via1,
            22 => Self::TVia1,
            23 => Self::Alu2,
            24 => Self::VAlu2,
            25 => Self::TAlu2,
            26 => Self::Via2,
            27 => Self::TVia2,
            28 => Self::Alu3,
            29 => Self::VAlu3,
            30 => Self::TAlu3,
            31 => Self::Via3,
            32 => Self::TVia3,
            33 => Self::Alu4,
            34 => Self::VAlu4,
            35 => Self::TAlu4,
            36 => Self::Via4,
            37 => Self::TVia4,
            38 => Self::Alu5,
            39 => Self::VAlu5,
            40 => Self::TAlu5,
            41 => Self::Via5,
            42 => Self::TVia5,
            43 => Self::Alu6,
            44 => Self::VAlu6,
            45 => Self::TAlu6,
            46 => Self::Via6,
            47 => Self::TVia6,
            48 => Self::Alu7,
            49 => Self::VAlu7,
            50 => Self::TAlu7,
            51 => Self::Via7,
            52 => Self::TVia7,
            53 => Self::Alu8,
            54 => Self::VAlu8,
            55 => Self::TAlu8,
            56 => Self::Via8,
            57 => Self::TVia8,
            58 => Self::Alu9,
            59 => Self::Capacitor,
            60 => Self::Reference,
            61 => Self::User0,
            62 => Self::User1,
            63 => Self::User2,
            64 => Self::User3,
            65 => Self::User4,
            66 => Self::User5,
            67 => Self::User6,
            68 => Self::User7,
            69 => Self::User8,
            70 => Self::User9,
            71 => Self::AbutmentBox,
            _ => return None,
        })
    }
}

/// The eight instance symmetries supported by the RDS database.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RdsTransform {
    /// Translate without reflecting or rotating.
    Identity,
    /// Rotate by 90 degrees counter-clockwise.
    RotatePositive,
    /// Reflect across both axes.
    MirrorXY,
    /// Rotate by 90 degrees clockwise.
    RotateNegative,
    /// Reflect across the X axis.
    MirrorX,
    /// Reflect and rotate as Alliance `RDS_SY_RM`.
    MirrorRotateNegative,
    /// Reflect across the Y axis.
    MirrorY,
    /// Reflect and rotate as Alliance `RDS_SY_RP`.
    MirrorRotatePositive,
}

const SYMMETRY_COMPOSITION: [[RdsTransform; 8]; 8] = [
    [
        RdsTransform::Identity,
        RdsTransform::RotatePositive,
        RdsTransform::MirrorXY,
        RdsTransform::RotateNegative,
        RdsTransform::MirrorX,
        RdsTransform::MirrorRotateNegative,
        RdsTransform::MirrorY,
        RdsTransform::MirrorRotatePositive,
    ],
    [
        RdsTransform::RotatePositive,
        RdsTransform::MirrorXY,
        RdsTransform::RotateNegative,
        RdsTransform::Identity,
        RdsTransform::MirrorRotatePositive,
        RdsTransform::MirrorX,
        RdsTransform::MirrorRotateNegative,
        RdsTransform::MirrorY,
    ],
    [
        RdsTransform::MirrorXY,
        RdsTransform::RotateNegative,
        RdsTransform::Identity,
        RdsTransform::RotatePositive,
        RdsTransform::MirrorY,
        RdsTransform::MirrorRotatePositive,
        RdsTransform::MirrorX,
        RdsTransform::MirrorRotateNegative,
    ],
    [
        RdsTransform::RotateNegative,
        RdsTransform::Identity,
        RdsTransform::RotatePositive,
        RdsTransform::MirrorXY,
        RdsTransform::MirrorRotateNegative,
        RdsTransform::MirrorY,
        RdsTransform::MirrorRotatePositive,
        RdsTransform::MirrorX,
    ],
    [
        RdsTransform::MirrorX,
        RdsTransform::MirrorRotateNegative,
        RdsTransform::MirrorY,
        RdsTransform::MirrorRotatePositive,
        RdsTransform::Identity,
        RdsTransform::RotatePositive,
        RdsTransform::MirrorXY,
        RdsTransform::RotateNegative,
    ],
    [
        RdsTransform::MirrorRotateNegative,
        RdsTransform::MirrorY,
        RdsTransform::MirrorRotatePositive,
        RdsTransform::MirrorX,
        RdsTransform::RotateNegative,
        RdsTransform::Identity,
        RdsTransform::RotatePositive,
        RdsTransform::MirrorXY,
    ],
    [
        RdsTransform::MirrorY,
        RdsTransform::MirrorRotatePositive,
        RdsTransform::MirrorX,
        RdsTransform::MirrorRotateNegative,
        RdsTransform::MirrorXY,
        RdsTransform::RotateNegative,
        RdsTransform::Identity,
        RdsTransform::RotatePositive,
    ],
    [
        RdsTransform::MirrorRotatePositive,
        RdsTransform::MirrorX,
        RdsTransform::MirrorRotateNegative,
        RdsTransform::MirrorY,
        RdsTransform::RotatePositive,
        RdsTransform::MirrorXY,
        RdsTransform::RotateNegative,
        RdsTransform::Identity,
    ],
];

impl RdsTransform {
    /// Returns the Alliance `RDS_*` transformation code.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Identity => 0,
            Self::RotatePositive => 1,
            Self::MirrorXY => 2,
            Self::RotateNegative => 3,
            Self::MirrorX => 4,
            Self::MirrorRotateNegative => 5,
            Self::MirrorY => 6,
            Self::MirrorRotatePositive => 7,
        }
    }

    /// Converts an Alliance transformation code to its typed symmetry.
    #[must_use]
    pub const fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => Self::Identity,
            1 => Self::RotatePositive,
            2 => Self::MirrorXY,
            3 => Self::RotateNegative,
            4 => Self::MirrorX,
            5 => Self::MirrorRotateNegative,
            6 => Self::MirrorY,
            7 => Self::MirrorRotatePositive,
            _ => return None,
        })
    }

    /// Applies this transform and then `next`, matching Alliance's symmetry table.
    #[must_use]
    pub fn then(self, next: Self) -> Self {
        SYMMETRY_COMPOSITION[usize::from(self.code())][usize::from(next.code())]
    }

    /// Applies this symmetry to a rectangle relative to an instance origin.
    ///
    /// # Errors
    /// Returns [`RdsError::CoordinateOverflow`] if a transformed coordinate
    /// cannot be represented by the signed RDS coordinate type.
    pub fn apply(
        self,
        rectangle: RdsRectangle,
        origin_x: i64,
        origin_y: i64,
    ) -> Result<RdsRectangle, RdsError> {
        let x = rectangle.x;
        let y = rectangle.y;
        let dx = rectangle.width;
        let dy = rectangle.height;
        let (new_x, new_y, new_width, new_height) = match self {
            Self::Identity => (x.checked_add(origin_x), y.checked_add(origin_y), dx, dy),
            Self::MirrorX => (
                origin_x
                    .checked_sub(x)
                    .and_then(|value| value.checked_sub(dx)),
                y.checked_add(origin_y),
                dx,
                dy,
            ),
            Self::MirrorY => (
                x.checked_add(origin_x),
                origin_y
                    .checked_sub(y)
                    .and_then(|value| value.checked_sub(dy)),
                dx,
                dy,
            ),
            Self::MirrorXY => (
                origin_x
                    .checked_sub(x)
                    .and_then(|value| value.checked_sub(dx)),
                origin_y
                    .checked_sub(y)
                    .and_then(|value| value.checked_sub(dy)),
                dx,
                dy,
            ),
            Self::RotatePositive => (
                origin_x
                    .checked_sub(y)
                    .and_then(|value| value.checked_sub(dy)),
                origin_y.checked_add(x),
                dy,
                dx,
            ),
            Self::RotateNegative => (
                origin_x.checked_add(y),
                origin_y
                    .checked_sub(x)
                    .and_then(|value| value.checked_sub(dx)),
                dy,
                dx,
            ),
            Self::MirrorRotatePositive => {
                (origin_x.checked_add(y), origin_y.checked_add(x), dy, dx)
            }
            Self::MirrorRotateNegative => (
                origin_x
                    .checked_sub(y)
                    .and_then(|value| value.checked_sub(dy)),
                origin_y
                    .checked_sub(x)
                    .and_then(|value| value.checked_sub(dx)),
                dy,
                dx,
            ),
        };
        let transformed_x = new_x.ok_or(RdsError::CoordinateOverflow)?;
        let transformed_y = new_y.ok_or(RdsError::CoordinateOverflow)?;
        Ok(RdsRectangle {
            x: transformed_x,
            y: transformed_y,
            width: new_width,
            height: new_height,
            layer: rectangle.layer,
            flags: rectangle.flags,
            name: rectangle.name,
        })
    }
}

/// Errors from checked RDS geometry and configuration operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RdsError {
    /// An operation exceeded the signed 64-bit coordinate range.
    CoordinateOverflow,
    /// A physical grid must be strictly positive.
    InvalidPhysicalGrid,
}

impl std::fmt::Display for RdsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CoordinateOverflow => formatter.write_str("RDS coordinate arithmetic overflowed"),
            Self::InvalidPhysicalGrid => formatter.write_str("RDS physical grid must be positive"),
        }
    }
}

impl std::error::Error for RdsError {}

/// An RDS rectangle's signed origin, extents, layer, flags, and optional name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RdsRectangle {
    x: i64,
    y: i64,
    width: i64,
    height: i64,
    layer: RdsLayer,
    flags: i64,
    name: Option<String>,
}

impl RdsRectangle {
    /// Creates an unflagged rectangle, preserving signed dimensions verbatim.
    #[must_use]
    pub fn new(
        layer: RdsLayer,
        x: i64,
        y: i64,
        width: i64,
        height: i64,
        name: Option<&str>,
    ) -> Self {
        Self {
            x,
            y,
            width,
            height,
            layer,
            flags: 0,
            name: name.map(str::to_owned),
        }
    }

    /// Returns the X coordinate of the lower-left origin.
    #[must_use]
    pub const fn x(&self) -> i64 {
        self.x
    }
    /// Returns the Y coordinate of the lower-left origin.
    #[must_use]
    pub const fn y(&self) -> i64 {
        self.y
    }
    /// Returns the signed width stored by RDS.
    #[must_use]
    pub const fn width(&self) -> i64 {
        self.width
    }
    /// Returns the signed height stored by RDS.
    #[must_use]
    pub const fn height(&self) -> i64 {
        self.height
    }
    /// Returns this rectangle's technology layer.
    #[must_use]
    pub const fn layer(&self) -> RdsLayer {
        self.layer
    }
    /// Returns the optional rectangle name.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    /// Returns the complete Alliance-compatible rectangle flags word.
    #[must_use]
    pub const fn flags(&self) -> i64 {
        self.flags
    }

    /// Returns whether this rectangle is marked as an equivalence member.
    #[must_use]
    pub const fn is_equivalence(&self) -> bool {
        self.flags & EQUI_FLAG != 0
    }
    /// Marks or clears the equivalence-member flag.
    pub fn set_equivalence(&mut self, enabled: bool) {
        self.update_flag(EQUI_FLAG, enabled);
    }
    /// Returns whether this rectangle marks the end of an equivalence list.
    #[must_use]
    pub const fn is_end_equivalence(&self) -> bool {
        self.flags & END_EQUI_FLAG != 0
    }
    /// Marks or clears the end-of-equivalence-list flag.
    pub fn set_end_equivalence(&mut self, enabled: bool) {
        self.update_flag(END_EQUI_FLAG, enabled);
    }
    /// Returns whether this rectangle has been marked deleted.
    #[must_use]
    pub const fn is_deleted(&self) -> bool {
        self.flags & DELETED_FLAG != 0
    }
    /// Marks or clears the deleted flag.
    pub fn set_deleted(&mut self, enabled: bool) {
        self.update_flag(DELETED_FLAG, enabled);
    }
    /// Returns whether this rectangle belongs directly to a figure.
    #[must_use]
    pub const fn is_figure_rectangle(&self) -> bool {
        self.flags & FIGURE_RECTANGLE_FLAG != 0
    }
    /// Marks or clears the direct-figure-rectangle flag.
    pub fn set_figure_rectangle(&mut self, enabled: bool) {
        self.update_flag(FIGURE_RECTANGLE_FLAG, enabled);
    }

    fn update_flag(&mut self, mask: i64, enabled: bool) {
        if enabled {
            self.flags |= mask;
        } else {
            self.flags &= !mask;
        }
    }
}

/// A validated physical-grid size used by the RFM rounding macros.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RdsGrid(i64);

impl RdsGrid {
    /// Creates a physical grid with a strictly positive number of coordinate units.
    ///
    /// # Errors
    /// Returns [`RdsError::InvalidPhysicalGrid`] for zero or negative grid sizes.
    pub const fn new(units: i64) -> Result<Self, RdsError> {
        if units > 0 {
            Ok(Self(units))
        } else {
            Err(RdsError::InvalidPhysicalGrid)
        }
    }

    /// Returns this physical grid's size in coordinate units.
    #[must_use]
    pub const fn units(self) -> i64 {
        self.0
    }

    /// Returns whether a coordinate is aligned to this grid.
    #[must_use]
    pub const fn is_aligned(self, coordinate: i64) -> bool {
        coordinate % self.0 == 0
    }

    /// Applies the upstream `RfmRoundHigh` rounding rule.
    ///
    /// # Errors
    /// Returns [`RdsError::CoordinateOverflow`] if intermediate or final arithmetic overflows.
    pub fn round_high(self, coordinate: i64) -> Result<i64, RdsError> {
        let rounded = if coordinate >= 0 {
            coordinate
                .checked_add(self.0 >> 1)
                .ok_or(RdsError::CoordinateOverflow)?
                / self.0
        } else {
            coordinate / self.0
        };
        rounded
            .checked_mul(self.0)
            .ok_or(RdsError::CoordinateOverflow)
    }

    /// Applies the upstream `RfmRoundLow` rounding rule.
    ///
    /// # Errors
    /// Returns [`RdsError::CoordinateOverflow`] if intermediate or final arithmetic overflows.
    pub fn round_low(self, coordinate: i64) -> Result<i64, RdsError> {
        let rounded = if coordinate >= 0 {
            coordinate / self.0
        } else {
            coordinate
                .checked_sub(self.0 >> 1)
                .ok_or(RdsError::CoordinateOverflow)?
                / self.0
        };
        rounded
            .checked_mul(self.0)
            .ok_or(RdsError::CoordinateOverflow)
    }
}
