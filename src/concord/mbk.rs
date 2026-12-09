pub const UPSTREAM_HEADERS: &[&str] = &[
    "mlu.h", "mlo.h", "mpu.h", "mph.h", "mut.h", "rcn.h", "msl.h",
];

/// Alliance MBK allocation wrappers with owned Rust storage.
pub mod allocation;

/// Safe Alliance tool-banner and cartouche rendering.
pub mod banner;

/// Owned Alliance-style child process status and acknowledgement tracking.
pub mod child_process;

/// Database-scoped MBK logical figures and netlist objects.
pub mod logical;

/// MBK name allocation and vector-name utilities.
pub mod util;

/// Safe Rust equivalents for Alliance chain and typed-chain lists.
pub mod list;

/// Owned Rust equivalents for Alliance MBK hash tables.
pub mod hash_table;

/// Typed MBK environment and runtime settings parsed from Alliance variables.
pub mod environment;

/// Owned Alliance catalog snapshots and membership queries.
pub mod catalog;

/// Alliance filter-command parsing, child processes, and library-file I/O.
pub mod process;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use self::util::{InternedName, namealloc, with_canonical};

static NEXT_PHYSICAL_DATABASE_ID: AtomicU64 = AtomicU64::new(1);

pub type PhysicalUnit = i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalTransformError {
    Overflow,
}

fn checked_linear_combination(
    terms: [PhysicalUnit; 3],
    positive: [bool; 3],
) -> Result<PhysicalUnit, PhysicalTransformError> {
    let mut result = if positive[0] {
        terms[0]
    } else {
        terms[0]
            .checked_neg()
            .ok_or(PhysicalTransformError::Overflow)?
    };
    result = if positive[1] {
        result.checked_add(terms[1])
    } else {
        result.checked_sub(terms[1])
    }
    .ok_or(PhysicalTransformError::Overflow)?;
    if positive[2] {
        result.checked_add(terms[2])
    } else {
        result.checked_sub(terms[2])
    }
    .ok_or(PhysicalTransformError::Overflow)
}

fn checked_point_combination(
    x_terms: [PhysicalUnit; 3],
    x_positive: [bool; 3],
    y_terms: [PhysicalUnit; 3],
    y_positive: [bool; 3],
) -> Result<(PhysicalUnit, PhysicalUnit), PhysicalTransformError> {
    let x = checked_linear_combination(x_terms, x_positive)?;
    let y = checked_linear_combination(y_terms, y_positive)?;
    Ok((x, y))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicalFigureId {
    database: u64,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicalInstanceId {
    database: u64,
    figure_index: usize,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicalReferenceId {
    database: u64,
    figure_index: usize,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicalViaId {
    database: u64,
    figure_index: usize,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicalSegmentId {
    database: u64,
    figure_index: usize,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicalConnectorId {
    database: u64,
    figure_index: usize,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalFigureMode {
    All,
    Peripheral,
}

impl PhysicalFigureMode {
    pub const fn from_code(code: char) -> Self {
        if code == 'A' {
            Self::All
        } else {
            Self::Peripheral
        }
    }

    pub const fn code(self) -> char {
        match self {
            Self::All => 'A',
            Self::Peripheral => 'P',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalTransformation {
    Identity,
    Rotate90CounterClockwise,
    Rotate180,
    Rotate90Clockwise,
    MirrorX,
    MirrorXRotate90CounterClockwise,
    MirrorY,
    MirrorYRotate90CounterClockwise,
}

impl PhysicalTransformation {
    pub fn xy_flat(
        self,
        x: PhysicalUnit,
        y: PhysicalUnit,
        xins: PhysicalUnit,
        yins: PhysicalUnit,
        abutment_box: AbutmentBox,
    ) -> Result<(PhysicalUnit, PhysicalUnit), PhysicalTransformError> {
        let (x_terms, x_positive, y_terms, y_positive) = match self {
            Self::Identity => (
                [xins, x, abutment_box.x1],
                [true, true, false],
                [yins, y, abutment_box.y1],
                [true, true, false],
            ),
            Self::MirrorX => (
                [xins, x, abutment_box.x2],
                [true, false, true],
                [yins, y, abutment_box.y1],
                [true, true, false],
            ),
            Self::MirrorY => (
                [xins, x, abutment_box.x1],
                [true, true, false],
                [yins, y, abutment_box.y2],
                [true, false, true],
            ),
            Self::Rotate180 => (
                [xins, x, abutment_box.x2],
                [true, false, true],
                [yins, y, abutment_box.y2],
                [true, false, true],
            ),
            Self::Rotate90CounterClockwise => (
                [xins, y, abutment_box.y2],
                [true, false, true],
                [yins, x, abutment_box.x1],
                [true, true, false],
            ),
            Self::Rotate90Clockwise => (
                [xins, y, abutment_box.y1],
                [true, true, false],
                [yins, x, abutment_box.x2],
                [true, false, true],
            ),
            Self::MirrorXRotate90CounterClockwise => (
                [xins, y, abutment_box.y2],
                [true, false, true],
                [yins, x, abutment_box.x2],
                [true, false, true],
            ),
            Self::MirrorYRotate90CounterClockwise => (
                [xins, y, abutment_box.y1],
                [true, true, false],
                [yins, x, abutment_box.x1],
                [true, true, false],
            ),
        };
        checked_point_combination(x_terms, x_positive, y_terms, y_positive)
    }

    pub fn inv_xy_flat(
        self,
        xout: PhysicalUnit,
        yout: PhysicalUnit,
        xins: PhysicalUnit,
        yins: PhysicalUnit,
        abutment_box: AbutmentBox,
    ) -> Result<(PhysicalUnit, PhysicalUnit), PhysicalTransformError> {
        let (x_terms, x_positive, y_terms, y_positive) = match self {
            Self::Identity => (
                [xout, xins, abutment_box.x1],
                [true, false, true],
                [yout, yins, abutment_box.y1],
                [true, false, true],
            ),
            Self::MirrorX => (
                [xout, xins, abutment_box.x2],
                [false, true, true],
                [yout, yins, abutment_box.y1],
                [true, false, true],
            ),
            Self::MirrorY => (
                [xout, xins, abutment_box.x1],
                [true, false, true],
                [yout, yins, abutment_box.y2],
                [false, true, true],
            ),
            Self::Rotate180 => (
                [xout, xins, abutment_box.x2],
                [false, true, true],
                [yout, yins, abutment_box.y2],
                [false, true, true],
            ),
            Self::Rotate90CounterClockwise => (
                [yout, yins, abutment_box.x1],
                [true, false, true],
                [xout, xins, abutment_box.y2],
                [false, true, true],
            ),
            Self::Rotate90Clockwise => (
                [yout, yins, abutment_box.x2],
                [false, true, true],
                [xout, xins, abutment_box.y1],
                [true, false, true],
            ),
            Self::MirrorXRotate90CounterClockwise => (
                [yout, yins, abutment_box.x2],
                [false, true, true],
                [xout, xins, abutment_box.y2],
                [false, true, true],
            ),
            Self::MirrorYRotate90CounterClockwise => (
                [yout, yins, abutment_box.x1],
                [true, false, true],
                [xout, xins, abutment_box.y1],
                [true, false, true],
            ),
        };
        checked_point_combination(x_terms, x_positive, y_terms, y_positive)
    }

    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Identity),
            1 => Some(Self::Rotate90CounterClockwise),
            2 => Some(Self::Rotate180),
            3 => Some(Self::Rotate90Clockwise),
            4 => Some(Self::MirrorX),
            5 => Some(Self::MirrorXRotate90CounterClockwise),
            6 => Some(Self::MirrorY),
            7 => Some(Self::MirrorYRotate90CounterClockwise),
            _ => None,
        }
    }

    pub const fn code(self) -> u8 {
        match self {
            Self::Identity => 0,
            Self::Rotate90CounterClockwise => 1,
            Self::Rotate180 => 2,
            Self::Rotate90Clockwise => 3,
            Self::MirrorX => 4,
            Self::MirrorXRotate90CounterClockwise => 5,
            Self::MirrorY => 6,
            Self::MirrorYRotate90CounterClockwise => 7,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalConnectorOrientation {
    North,
    East,
    South,
    West,
}

impl PhysicalConnectorOrientation {
    pub const fn from_code(code: char) -> Option<Self> {
        match code {
            'N' => Some(Self::North),
            'E' => Some(Self::East),
            'S' => Some(Self::South),
            'W' => Some(Self::West),
            _ => None,
        }
    }

    pub const fn code(self) -> char {
        match self {
            Self::North => 'N',
            Self::East => 'E',
            Self::South => 'S',
            Self::West => 'W',
        }
    }
}

/// Alliance's `mph.h` physical layer codes, including symbolic and connector layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PhysicalLayer {
    NWell,
    PWell,
    NTie,
    PTie,
    NDif,
    PDif,
    NTrans,
    PTrans,
    NTransFast,
    PTransFast,
    NTransHvio,
    PTransHvio,
    Poly,
    Poly2,
    Alu1,
    Alu2,
    Alu3,
    Alu4,
    Alu5,
    Alu6,
    Alu7,
    Alu8,
    Alu9,
    TPoly,
    TPoly2,
    TAlu1,
    TAlu2,
    TAlu3,
    TAlu4,
    TAlu5,
    TAlu6,
    TAlu7,
    TAlu8,
    TAlu9,
    CAlu1,
    CAlu2,
    CAlu3,
    CAlu4,
    CAlu5,
    CAlu6,
    CAlu7,
    CAlu8,
    CAlu9,
}

impl PhysicalLayer {
    pub const LAST_LAYER: Self = Self::CAlu9;

    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::NWell),
            1 => Some(Self::PWell),
            2 => Some(Self::NTie),
            3 => Some(Self::PTie),
            4 => Some(Self::NDif),
            5 => Some(Self::PDif),
            6 => Some(Self::NTrans),
            7 => Some(Self::PTrans),
            8 => Some(Self::NTransFast),
            9 => Some(Self::PTransFast),
            10 => Some(Self::NTransHvio),
            11 => Some(Self::PTransHvio),
            12 => Some(Self::Poly),
            13 => Some(Self::Poly2),
            14 => Some(Self::Alu1),
            15 => Some(Self::Alu2),
            16 => Some(Self::Alu3),
            17 => Some(Self::Alu4),
            18 => Some(Self::Alu5),
            19 => Some(Self::Alu6),
            20 => Some(Self::Alu7),
            21 => Some(Self::Alu8),
            22 => Some(Self::Alu9),
            23 => Some(Self::TPoly),
            24 => Some(Self::TPoly2),
            25 => Some(Self::TAlu1),
            26 => Some(Self::TAlu2),
            27 => Some(Self::TAlu3),
            28 => Some(Self::TAlu4),
            29 => Some(Self::TAlu5),
            30 => Some(Self::TAlu6),
            31 => Some(Self::TAlu7),
            32 => Some(Self::TAlu8),
            33 => Some(Self::TAlu9),
            34 => Some(Self::CAlu1),
            35 => Some(Self::CAlu2),
            36 => Some(Self::CAlu3),
            37 => Some(Self::CAlu4),
            38 => Some(Self::CAlu5),
            39 => Some(Self::CAlu6),
            40 => Some(Self::CAlu7),
            41 => Some(Self::CAlu8),
            42 => Some(Self::CAlu9),
            _ => None,
        }
    }

    pub const fn code(self) -> u8 {
        self as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalSegmentDirection {
    Left,
    Up,
    Right,
    Down,
}

impl PhysicalSegmentDirection {
    pub const fn from_code(code: char) -> Option<Self> {
        match code {
            'L' => Some(Self::Left),
            'U' => Some(Self::Up),
            'R' => Some(Self::Right),
            'D' => Some(Self::Down),
            _ => None,
        }
    }

    pub const fn code(self) -> char {
        match self {
            Self::Left => 'L',
            Self::Up => 'U',
            Self::Right => 'R',
            Self::Down => 'D',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalViaType {
    Poly,
    DiffusionN,
    DiffusionP,
    BodyN,
    BodyP,
    Via,
    Via2,
    Via3,
    Via4,
    Via5,
    Via6,
    Via7,
    Via8,
    Poly2,
    TransistorFloodFillN,
    TransistorFloodFillP,
    TurnVia1,
    TurnVia2,
    TurnVia3,
    TurnVia4,
    TurnVia5,
    TurnVia6,
    TurnVia7,
    TurnVia8,
    TurnVia9,
}

impl PhysicalViaType {
    pub const LAST_CONTACT: Self = Self::TurnVia9;

    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Poly),
            1 => Some(Self::DiffusionN),
            2 => Some(Self::DiffusionP),
            3 => Some(Self::BodyN),
            4 => Some(Self::BodyP),
            5 => Some(Self::Via),
            6 => Some(Self::Via2),
            7 => Some(Self::Via3),
            8 => Some(Self::Via4),
            9 => Some(Self::Via5),
            10 => Some(Self::Via6),
            11 => Some(Self::Via7),
            12 => Some(Self::Via8),
            13 => Some(Self::Poly2),
            14 => Some(Self::TransistorFloodFillN),
            15 => Some(Self::TransistorFloodFillP),
            16 => Some(Self::TurnVia1),
            17 => Some(Self::TurnVia2),
            18 => Some(Self::TurnVia3),
            19 => Some(Self::TurnVia4),
            20 => Some(Self::TurnVia5),
            21 => Some(Self::TurnVia6),
            22 => Some(Self::TurnVia7),
            23 => Some(Self::TurnVia8),
            24 => Some(Self::TurnVia9),
            _ => None,
        }
    }

    pub const fn code(self) -> u8 {
        match self {
            Self::Poly => 0,
            Self::DiffusionN => 1,
            Self::DiffusionP => 2,
            Self::BodyN => 3,
            Self::BodyP => 4,
            Self::Via => 5,
            Self::Via2 => 6,
            Self::Via3 => 7,
            Self::Via4 => 8,
            Self::Via5 => 9,
            Self::Via6 => 10,
            Self::Via7 => 11,
            Self::Via8 => 12,
            Self::Poly2 => 13,
            Self::TransistorFloodFillN => 14,
            Self::TransistorFloodFillP => 15,
            Self::TurnVia1 => 16,
            Self::TurnVia2 => 17,
            Self::TurnVia3 => 18,
            Self::TurnVia4 => 19,
            Self::TurnVia5 => 20,
            Self::TurnVia6 => 21,
            Self::TurnVia7 => 22,
            Self::TurnVia8 => 23,
            Self::TurnVia9 => 24,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AbutmentBox {
    x1: PhysicalUnit,
    y1: PhysicalUnit,
    x2: PhysicalUnit,
    y2: PhysicalUnit,
}

impl AbutmentBox {
    pub const fn new(
        x1: PhysicalUnit,
        y1: PhysicalUnit,
        x2: PhysicalUnit,
        y2: PhysicalUnit,
    ) -> Self {
        Self { x1, y1, x2, y2 }
    }

    pub const fn get_x1(&self) -> PhysicalUnit {
        self.x1
    }

    pub const fn get_y1(&self) -> PhysicalUnit {
        self.y1
    }

    pub const fn get_x2(&self) -> PhysicalUnit {
        self.x2
    }

    pub const fn get_y2(&self) -> PhysicalUnit {
        self.y2
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalConnector {
    name: InternedName,
    index: usize,
    orientation: PhysicalConnectorOrientation,
    x: PhysicalUnit,
    y: PhysicalUnit,
    layer: u8,
    width: PhysicalUnit,
}

impl PhysicalConnector {
    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub const fn get_index(&self) -> usize {
        self.index
    }

    pub const fn get_orientation(&self) -> PhysicalConnectorOrientation {
        self.orientation
    }

    pub const fn get_x(&self) -> PhysicalUnit {
        self.x
    }

    pub const fn get_y(&self) -> PhysicalUnit {
        self.y
    }

    pub const fn get_layer(&self) -> u8 {
        self.layer
    }

    pub const fn get_width(&self) -> PhysicalUnit {
        self.width
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalSegment {
    layer: u8,
    width: PhysicalUnit,
    name: Option<InternedName>,
    direction: PhysicalSegmentDirection,
    x1: PhysicalUnit,
    y1: PhysicalUnit,
    x2: PhysicalUnit,
    y2: PhysicalUnit,
}

impl PhysicalSegment {
    pub const fn get_layer(&self) -> u8 {
        self.layer
    }

    pub const fn get_width(&self) -> PhysicalUnit {
        self.width
    }

    pub fn get_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub const fn get_direction(&self) -> PhysicalSegmentDirection {
        self.direction
    }

    pub const fn get_x1(&self) -> PhysicalUnit {
        self.x1
    }

    pub const fn get_y1(&self) -> PhysicalUnit {
        self.y1
    }

    pub const fn get_x2(&self) -> PhysicalUnit {
        self.x2
    }

    pub const fn get_y2(&self) -> PhysicalUnit {
        self.y2
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalFigure {
    name: InternedName,
    mode: PhysicalFigureMode,
    abutment_box: AbutmentBox,
    instances: Vec<Option<PhysicalInstance>>,
    instance_names: HashMap<InternedName, usize>,
    references: Vec<Option<PhysicalReference>>,
    vias: Vec<Option<PhysicalVia>>,
    segments: Vec<Option<PhysicalSegment>>,
    connectors: Vec<Option<PhysicalConnector>>,
}

impl PhysicalFigure {
    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub const fn get_mode(&self) -> PhysicalFigureMode {
        self.mode
    }

    pub const fn get_abutment_box(&self) -> AbutmentBox {
        self.abutment_box
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalInstance {
    model_name: InternedName,
    name: InternedName,
    transformation: PhysicalTransformation,
    x: PhysicalUnit,
    y: PhysicalUnit,
}

impl PhysicalInstance {
    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_model_name(&self) -> &str {
        &self.model_name
    }

    pub const fn get_transformation(&self) -> PhysicalTransformation {
        self.transformation
    }

    pub const fn get_x(&self) -> PhysicalUnit {
        self.x
    }

    pub const fn get_y(&self) -> PhysicalUnit {
        self.y
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalReference {
    type_name: InternedName,
    name: InternedName,
    x: PhysicalUnit,
    y: PhysicalUnit,
}

impl PhysicalReference {
    pub fn get_type_name(&self) -> &str {
        &self.type_name
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub const fn get_x(&self) -> PhysicalUnit {
        self.x
    }

    pub const fn get_y(&self) -> PhysicalUnit {
        self.y
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalVia {
    via_type: PhysicalViaType,
    name: Option<InternedName>,
    x: PhysicalUnit,
    y: PhysicalUnit,
    dx: PhysicalUnit,
    dy: PhysicalUnit,
}

impl PhysicalVia {
    pub const fn get_type(&self) -> PhysicalViaType {
        self.via_type
    }

    pub fn get_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub const fn get_x(&self) -> PhysicalUnit {
        self.x
    }

    pub const fn get_y(&self) -> PhysicalUnit {
        self.y
    }

    pub const fn get_dx(&self) -> PhysicalUnit {
        self.dx
    }

    pub const fn get_dy(&self) -> PhysicalUnit {
        self.dy
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalError {
    EmptyName,
    DuplicateFigure,
    DuplicateInstance,
    RecursiveInstance,
    InvalidFigure,
    InvalidInstance,
    InvalidReference,
    InvalidVia,
    InvalidLayer,
    MissingConnectorName,
    InvalidSegmentGeometry,
    InvalidSegment,
    InvalidConnector,
}

#[derive(Debug)]
pub struct PhysicalDatabase {
    id: u64,
    figures: Vec<Option<PhysicalFigure>>,
    figure_names: HashMap<InternedName, usize>,
}

impl Default for PhysicalDatabase {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicalDatabase {
    pub fn new() -> Self {
        Self {
            id: NEXT_PHYSICAL_DATABASE_ID.fetch_add(1, Ordering::Relaxed),
            figures: Vec::new(),
            figure_names: HashMap::new(),
        }
    }

    pub fn create_figure(
        &mut self,
        name: impl AsRef<str>,
    ) -> Result<PhysicalFigureId, PhysicalError> {
        let name = name.as_ref();
        if name.is_empty() {
            return Err(PhysicalError::EmptyName);
        }
        let name = namealloc(name);
        if self.figure_names.contains_key(&name) {
            return Err(PhysicalError::DuplicateFigure);
        }

        let index = self.figures.len();
        self.figures.push(Some(PhysicalFigure {
            name: Arc::clone(&name),
            mode: PhysicalFigureMode::All,
            abutment_box: AbutmentBox::default(),
            instances: Vec::new(),
            instance_names: HashMap::new(),
            references: Vec::new(),
            vias: Vec::new(),
            segments: Vec::new(),
            connectors: Vec::new(),
        }));
        self.figure_names.insert(name, index);
        Ok(PhysicalFigureId {
            database: self.id,
            index,
        })
    }

    pub fn create_instance(
        &mut self,
        figure_id: PhysicalFigureId,
        model_name: impl AsRef<str>,
        name: impl AsRef<str>,
        transformation: PhysicalTransformation,
        x: PhysicalUnit,
        y: PhysicalUnit,
    ) -> Result<PhysicalInstanceId, PhysicalError> {
        let model_name = namealloc(model_name.as_ref());
        let name = namealloc(name.as_ref());
        let figure = self.get_figure_mut(figure_id)?;
        if figure.name == model_name {
            return Err(PhysicalError::RecursiveInstance);
        }
        if figure.instance_names.contains_key(&name) {
            return Err(PhysicalError::DuplicateInstance);
        }

        let index = figure.instances.len();
        figure.instances.push(Some(PhysicalInstance {
            model_name,
            name: Arc::clone(&name),
            transformation,
            x,
            y,
        }));
        figure.instance_names.insert(name, index);
        Ok(PhysicalInstanceId {
            database: self.id,
            figure_index: figure_id.index,
            index,
        })
    }

    pub fn get_instance_by_name(
        &self,
        figure_id: PhysicalFigureId,
        name: &str,
    ) -> Result<Option<PhysicalInstanceId>, PhysicalError> {
        let figure = self.get_figure(figure_id)?;
        Ok(
            with_canonical(name, |name| figure.instance_names.get(name).copied()).map(|index| {
                PhysicalInstanceId {
                    database: self.id,
                    figure_index: figure_id.index,
                    index,
                }
            }),
        )
    }

    pub fn get_instance(&self, id: PhysicalInstanceId) -> Result<&PhysicalInstance, PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidInstance);
        }
        self.figures
            .get(id.figure_index)
            .and_then(Option::as_ref)
            .and_then(|figure| figure.instances.get(id.index))
            .and_then(Option::as_ref)
            .ok_or(PhysicalError::InvalidInstance)
    }

    pub fn delete_instance(
        &mut self,
        figure_id: PhysicalFigureId,
        name: &str,
    ) -> Result<bool, PhysicalError> {
        let figure = self.get_figure_mut(figure_id)?;
        if let Some(index) = with_canonical(name, |name| figure.instance_names.remove(name)) {
            figure.instances[index] = None;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "The constructor mirrors the upstream physical connector fields and preserves its existing public API."
    )]
    pub fn create_connector(
        &mut self,
        figure_id: PhysicalFigureId,
        name: impl AsRef<str>,
        orientation: PhysicalConnectorOrientation,
        x: PhysicalUnit,
        y: PhysicalUnit,
        layer: u8,
        width: PhysicalUnit,
    ) -> Result<PhysicalConnectorId, PhysicalError> {
        if layer > 42 {
            return Err(PhysicalError::InvalidLayer);
        }

        let name = namealloc(name.as_ref());
        let figure = self.get_figure_mut(figure_id)?;
        let index = figure.connectors.len();
        figure.connectors.push(Some(PhysicalConnector {
            name: Arc::clone(&name),
            index: 0,
            orientation,
            x,
            y,
            layer,
            width,
        }));
        Self::reindex_connectors(figure, &name);
        Ok(PhysicalConnectorId {
            database: self.id,
            figure_index: figure_id.index,
            index,
        })
    }

    pub fn get_connector_by_name_index(
        &self,
        figure_id: PhysicalFigureId,
        name: &str,
        connector_index: usize,
    ) -> Result<Option<PhysicalConnectorId>, PhysicalError> {
        let figure = self.get_figure(figure_id)?;
        Ok(with_canonical(name, |name| {
            figure
                .connectors
                .iter()
                .enumerate()
                .find_map(|(index, connector)| {
                    connector
                        .as_ref()
                        .filter(|connector| {
                            connector.name.as_ref() == name && connector.index == connector_index
                        })
                        .map(|_| PhysicalConnectorId {
                            database: self.id,
                            figure_index: figure_id.index,
                            index,
                        })
                })
        }))
    }

    pub fn get_connector(
        &self,
        id: PhysicalConnectorId,
    ) -> Result<&PhysicalConnector, PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidConnector);
        }
        self.figures
            .get(id.figure_index)
            .and_then(Option::as_ref)
            .and_then(|figure| figure.connectors.get(id.index))
            .and_then(Option::as_ref)
            .ok_or(PhysicalError::InvalidConnector)
    }

    pub fn delete_connector(&mut self, id: PhysicalConnectorId) -> Result<(), PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidConnector);
        }
        let figure = self
            .figures
            .get_mut(id.figure_index)
            .and_then(Option::as_mut)
            .ok_or(PhysicalError::InvalidConnector)?;
        let connector = figure
            .connectors
            .get_mut(id.index)
            .and_then(Option::take)
            .ok_or(PhysicalError::InvalidConnector)?;
        Self::reindex_connectors(figure, &connector.name);
        Ok(())
    }

    fn reindex_connectors(figure: &mut PhysicalFigure, name: &str) {
        let mut connector_indices: Vec<usize> = figure
            .connectors
            .iter()
            .enumerate()
            .filter_map(|(index, connector)| {
                connector
                    .as_ref()
                    .filter(|connector| connector.name.as_ref() == name)
                    .map(|_| index)
            })
            .collect();
        connector_indices.sort_by_key(|index| {
            let connector = figure.connectors[*index]
                .as_ref()
                .expect("connector selected by the preceding filter");
            (
                connector.y,
                connector.x,
                connector.layer,
                connector.orientation.code(),
                std::cmp::Reverse(*index),
            )
        });
        for (index, connector_index) in connector_indices.into_iter().enumerate() {
            figure.connectors[connector_index]
                .as_mut()
                .expect("connector selected by the preceding filter")
                .index = index;
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "The constructor mirrors the upstream physical segment fields and preserves its existing public API."
    )]
    pub fn create_segment(
        &mut self,
        figure_id: PhysicalFigureId,
        layer: u8,
        width: PhysicalUnit,
        x1: PhysicalUnit,
        y1: PhysicalUnit,
        x2: PhysicalUnit,
        y2: PhysicalUnit,
        name: Option<&str>,
    ) -> Result<PhysicalSegmentId, PhysicalError> {
        if layer > 42 {
            return Err(PhysicalError::InvalidLayer);
        }
        if (34..=42).contains(&layer)
            && name.is_none_or(|segment_name| segment_name.is_empty() || segment_name == "*")
        {
            return Err(PhysicalError::MissingConnectorName);
        }

        let (direction, x1, y1, x2, y2) = if y1 == y2 {
            if x1 < x2 {
                (PhysicalSegmentDirection::Right, x1, y1, x2, y2)
            } else {
                (PhysicalSegmentDirection::Left, x2, y2, x1, y1)
            }
        } else if x1 == x2 {
            if y1 < y2 {
                (PhysicalSegmentDirection::Up, x1, y1, x2, y2)
            } else {
                (PhysicalSegmentDirection::Down, x2, y2, x1, y1)
            }
        } else {
            return Err(PhysicalError::InvalidSegmentGeometry);
        };

        let name = name.map(namealloc);
        let figure = self.get_figure_mut(figure_id)?;
        let index = figure.segments.len();
        figure.segments.push(Some(PhysicalSegment {
            layer,
            width,
            name,
            direction,
            x1,
            y1,
            x2,
            y2,
        }));
        Ok(PhysicalSegmentId {
            database: self.id,
            figure_index: figure_id.index,
            index,
        })
    }

    pub fn get_segment(&self, id: PhysicalSegmentId) -> Result<&PhysicalSegment, PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidSegment);
        }
        self.figures
            .get(id.figure_index)
            .and_then(Option::as_ref)
            .and_then(|figure| figure.segments.get(id.index))
            .and_then(Option::as_ref)
            .ok_or(PhysicalError::InvalidSegment)
    }

    pub fn delete_segment(&mut self, id: PhysicalSegmentId) -> Result<(), PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidSegment);
        }
        self.figures
            .get_mut(id.figure_index)
            .and_then(Option::as_mut)
            .and_then(|figure| figure.segments.get_mut(id.index))
            .and_then(Option::take)
            .ok_or(PhysicalError::InvalidSegment)?;
        Ok(())
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "The constructor mirrors the upstream physical via fields and preserves its existing public API."
    )]
    pub fn create_via(
        &mut self,
        figure_id: PhysicalFigureId,
        via_type: PhysicalViaType,
        x: PhysicalUnit,
        y: PhysicalUnit,
        dx: PhysicalUnit,
        dy: PhysicalUnit,
        name: Option<&str>,
    ) -> Result<PhysicalViaId, PhysicalError> {
        let name = name.map(namealloc);
        let figure = self.get_figure_mut(figure_id)?;
        let index = figure.vias.len();
        figure.vias.push(Some(PhysicalVia {
            via_type,
            name,
            x,
            y,
            dx,
            dy,
        }));
        Ok(PhysicalViaId {
            database: self.id,
            figure_index: figure_id.index,
            index,
        })
    }

    pub fn get_via(&self, id: PhysicalViaId) -> Result<&PhysicalVia, PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidVia);
        }
        self.figures
            .get(id.figure_index)
            .and_then(Option::as_ref)
            .and_then(|figure| figure.vias.get(id.index))
            .and_then(Option::as_ref)
            .ok_or(PhysicalError::InvalidVia)
    }

    pub fn delete_via(&mut self, id: PhysicalViaId) -> Result<(), PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidVia);
        }
        self.figures
            .get_mut(id.figure_index)
            .and_then(Option::as_mut)
            .and_then(|figure| figure.vias.get_mut(id.index))
            .and_then(Option::take)
            .ok_or(PhysicalError::InvalidVia)?;
        Ok(())
    }

    pub fn create_reference(
        &mut self,
        figure_id: PhysicalFigureId,
        type_name: impl AsRef<str>,
        name: impl AsRef<str>,
        x: PhysicalUnit,
        y: PhysicalUnit,
    ) -> Result<PhysicalReferenceId, PhysicalError> {
        let name = namealloc(name.as_ref());
        let type_name = namealloc(type_name.as_ref());
        let figure = self.get_figure_mut(figure_id)?;
        let index = figure.references.len();
        figure.references.push(Some(PhysicalReference {
            type_name,
            name,
            x,
            y,
        }));
        Ok(PhysicalReferenceId {
            database: self.id,
            figure_index: figure_id.index,
            index,
        })
    }

    pub fn get_reference_by_name(
        &self,
        figure_id: PhysicalFigureId,
        name: &str,
    ) -> Result<Option<PhysicalReferenceId>, PhysicalError> {
        let figure = self.get_figure(figure_id)?;
        Ok(with_canonical(name, |name| {
            figure
                .references
                .iter()
                .enumerate()
                .rev()
                .find_map(|(index, reference)| {
                    reference
                        .as_ref()
                        .filter(|reference| reference.name.as_ref() == name)
                        .map(|_| PhysicalReferenceId {
                            database: self.id,
                            figure_index: figure_id.index,
                            index,
                        })
                })
        }))
    }

    pub fn get_reference(
        &self,
        id: PhysicalReferenceId,
    ) -> Result<&PhysicalReference, PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidReference);
        }
        self.figures
            .get(id.figure_index)
            .and_then(Option::as_ref)
            .and_then(|figure| figure.references.get(id.index))
            .and_then(Option::as_ref)
            .ok_or(PhysicalError::InvalidReference)
    }

    pub fn delete_reference(&mut self, id: PhysicalReferenceId) -> Result<(), PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidReference);
        }
        self.figures
            .get_mut(id.figure_index)
            .and_then(Option::as_mut)
            .and_then(|figure| figure.references.get_mut(id.index))
            .and_then(Option::take)
            .ok_or(PhysicalError::InvalidReference)?;
        Ok(())
    }

    pub fn get_figure_by_name(&self, name: &str) -> Option<PhysicalFigureId> {
        with_canonical(name, |name| self.figure_names.get(name).copied()).map(|index| {
            PhysicalFigureId {
                database: self.id,
                index,
            }
        })
    }

    pub fn get_figure(&self, id: PhysicalFigureId) -> Result<&PhysicalFigure, PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidFigure);
        }
        self.figures
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(PhysicalError::InvalidFigure)
    }

    pub fn get_figures(&self) -> Vec<PhysicalFigureId> {
        self.figures
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(index, figure)| {
                figure.as_ref().map(|_| PhysicalFigureId {
                    database: self.id,
                    index,
                })
            })
            .collect()
    }

    pub fn set_abutment_box(
        &mut self,
        id: PhysicalFigureId,
        abutment_box: AbutmentBox,
    ) -> Result<(), PhysicalError> {
        self.get_figure_mut(id)?.abutment_box = abutment_box;
        Ok(())
    }

    pub fn set_figure_mode(
        &mut self,
        id: PhysicalFigureId,
        mode: PhysicalFigureMode,
    ) -> Result<(), PhysicalError> {
        self.get_figure_mut(id)?.mode = mode;
        Ok(())
    }

    pub fn delete_figure(&mut self, id: PhysicalFigureId) -> Result<(), PhysicalError> {
        let name = Arc::clone(&self.get_figure(id)?.name);
        self.figures[id.index] = None;
        self.figure_names.remove(&name);
        Ok(())
    }

    fn get_figure_mut(
        &mut self,
        id: PhysicalFigureId,
    ) -> Result<&mut PhysicalFigure, PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidFigure);
        }
        self.figures
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(PhysicalError::InvalidFigure)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AbutmentBox, PhysicalConnectorId, PhysicalDatabase, PhysicalError, PhysicalFigureMode,
        PhysicalLayer, PhysicalReferenceId, PhysicalSegmentDirection, PhysicalSegmentId,
        PhysicalTransformError, PhysicalTransformation, PhysicalViaId, PhysicalViaType,
    };

    #[test]
    fn creates_physical_figures_with_concord_defaults_and_lookup() {
        let mut database = PhysicalDatabase::new();
        assert!(database.get_figures().is_empty());

        let figure_id = database.create_figure("alu").unwrap();
        let figure = database.get_figure(figure_id).unwrap();
        assert_eq!(figure.get_name(), "alu");
        assert_eq!(figure.get_mode(), PhysicalFigureMode::All);
        assert_eq!(figure.get_mode().code(), 'A');
        assert_eq!(figure.get_abutment_box(), AbutmentBox::new(0, 0, 0, 0));
        assert_eq!(database.get_figure_by_name("alu"), Some(figure_id));
        assert_eq!(database.get_figure_by_name("missing"), None);
        assert_eq!(database.get_figures(), vec![figure_id]);
    }

    #[test]
    fn figure_enumeration_matches_concord_head_insertion_order() {
        let mut database = PhysicalDatabase::default();
        let first = database.create_figure("first").unwrap();
        let second = database.create_figure("second").unwrap();
        let third = database.create_figure("third").unwrap();

        assert_eq!(database.get_figures(), vec![third, second, first]);
    }

    #[test]
    fn rejects_empty_and_duplicate_names_without_mutating_figures() {
        let mut database = PhysicalDatabase::new();
        assert_eq!(database.create_figure(""), Err(PhysicalError::EmptyName));

        let first = database.create_figure("cell").unwrap();
        assert_eq!(
            database.create_figure("cell"),
            Err(PhysicalError::DuplicateFigure)
        );
        assert_eq!(database.get_figures(), vec![first]);
        assert_eq!(database.get_figure_by_name("cell"), Some(first));
    }

    #[test]
    fn updates_abutment_coordinates_without_normalizing_them() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("core").unwrap();
        let abutment = AbutmentBox::new(40, 30, -20, -10);

        database.set_abutment_box(figure, abutment).unwrap();
        assert_eq!(
            database.get_figure(figure).unwrap().get_abutment_box(),
            abutment
        );
        assert_eq!(abutment.get_x1(), 40);
        assert_eq!(abutment.get_y1(), 30);
        assert_eq!(abutment.get_x2(), -20);
        assert_eq!(abutment.get_y2(), -10);
        assert_eq!(
            database.set_abutment_box(figure, AbutmentBox::default()),
            Ok(())
        );
        assert_eq!(
            database.get_figure(figure).unwrap().get_abutment_box(),
            AbutmentBox::default()
        );
    }

    #[test]
    fn deleting_a_figure_invalidates_its_handle_and_releases_its_name() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("temporary").unwrap();

        assert_eq!(database.delete_figure(figure), Ok(()));
        assert_eq!(
            database.get_figure(figure),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            database.set_abutment_box(figure, AbutmentBox::default()),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            database.delete_figure(figure),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(database.get_figure_by_name("temporary"), None);
        assert!(database.get_figures().is_empty());

        let replacement = database.create_figure("temporary").unwrap();
        assert_ne!(replacement, figure);
    }

    #[test]
    fn rejects_handles_owned_by_another_database() {
        let mut first_database = PhysicalDatabase::new();
        let figure = first_database.create_figure("cell").unwrap();
        let mut second_database = PhysicalDatabase::new();
        let second_figure = second_database.create_figure("cell").unwrap();

        assert_eq!(
            second_database.get_figure(figure),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database.delete_figure(figure),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database.set_abutment_box(figure, AbutmentBox::default()),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database
                .get_figure(second_figure)
                .unwrap()
                .get_name(),
            "cell"
        );
        assert_eq!(
            first_database.get_figure(figure).unwrap().get_name(),
            "cell"
        );
    }

    #[test]
    fn figure_mode_can_be_updated_and_rejects_stale_handles() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("mode").unwrap();

        database
            .set_figure_mode(figure, PhysicalFigureMode::Peripheral)
            .unwrap();
        assert_eq!(
            database.get_figure(figure).unwrap().get_mode(),
            PhysicalFigureMode::Peripheral
        );
        database
            .set_figure_mode(figure, PhysicalFigureMode::All)
            .unwrap();
        assert_eq!(
            database.get_figure(figure).unwrap().get_mode(),
            PhysicalFigureMode::All
        );

        database.delete_figure(figure).unwrap();
        assert_eq!(
            database.set_figure_mode(figure, PhysicalFigureMode::All),
            Err(PhysicalError::InvalidFigure)
        );
    }

    #[test]
    fn physical_figure_modes_map_to_concord_mode_codes() {
        assert_eq!(PhysicalFigureMode::All.code(), 'A');
        assert_eq!(PhysicalFigureMode::Peripheral.code(), 'P');
        assert_eq!(PhysicalFigureMode::from_code('A'), PhysicalFigureMode::All);
        assert_eq!(
            PhysicalFigureMode::from_code('P'),
            PhysicalFigureMode::Peripheral
        );
        assert_eq!(
            PhysicalFigureMode::from_code('X'),
            PhysicalFigureMode::Peripheral
        );
    }

    #[test]
    fn creates_and_looks_up_physical_instances_with_their_transform_and_position() {
        let mut database = PhysicalDatabase::new();
        let top = database.create_figure("top").unwrap();
        let other = database.create_figure("other").unwrap();

        let instance = database
            .create_instance(
                top,
                "nand2",
                "u0",
                PhysicalTransformation::Rotate90CounterClockwise,
                120,
                -40,
            )
            .unwrap();
        let value = database.get_instance(instance).unwrap();
        assert_eq!(value.get_name(), "u0");
        assert_eq!(value.get_model_name(), "nand2");
        assert_eq!(
            value.get_transformation(),
            PhysicalTransformation::Rotate90CounterClockwise
        );
        assert_eq!(value.get_x(), 120);
        assert_eq!(value.get_y(), -40);
        assert_eq!(database.get_instance_by_name(top, "u0"), Ok(Some(instance)));
        assert_eq!(database.get_instance_by_name(top, "missing"), Ok(None));

        let other_instance = database
            .create_instance(other, "nand2", "u0", PhysicalTransformation::Identity, 0, 0)
            .unwrap();
        assert_ne!(other_instance, instance);
        assert_eq!(
            database.get_instance_by_name(other, "u0"),
            Ok(Some(other_instance))
        );
    }

    #[test]
    fn rejects_duplicate_and_recursive_physical_instances_without_mutation() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("top").unwrap();
        let instance = database
            .create_instance(
                figure,
                "nand2",
                "u0",
                PhysicalTransformation::Identity,
                0,
                0,
            )
            .unwrap();

        assert_eq!(
            database.create_instance(
                figure,
                "nor2",
                "u0",
                PhysicalTransformation::Rotate180,
                5,
                6,
            ),
            Err(PhysicalError::DuplicateInstance)
        );
        assert_eq!(
            database.create_instance(
                figure,
                "top",
                "recursive",
                PhysicalTransformation::Identity,
                0,
                0,
            ),
            Err(PhysicalError::RecursiveInstance)
        );
        assert_eq!(
            database.get_instance_by_name(figure, "u0"),
            Ok(Some(instance))
        );
        assert_eq!(database.get_instance_by_name(figure, "recursive"), Ok(None));
    }

    #[test]
    fn deletes_physical_instances_and_releases_names() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("top").unwrap();
        let instance = database
            .create_instance(
                figure,
                "nand2",
                "u0",
                PhysicalTransformation::Identity,
                0,
                0,
            )
            .unwrap();

        assert_eq!(database.delete_instance(figure, "missing"), Ok(false));
        assert_eq!(database.delete_instance(figure, "u0"), Ok(true));
        assert_eq!(
            database.get_instance(instance),
            Err(PhysicalError::InvalidInstance)
        );
        assert_eq!(database.get_instance_by_name(figure, "u0"), Ok(None));

        let replacement = database
            .create_instance(figure, "nor2", "u0", PhysicalTransformation::Identity, 1, 2)
            .unwrap();
        assert_ne!(replacement, instance);
    }

    #[test]
    fn physical_layers_round_trip_all_alliance_codes() {
        let layers = [
            PhysicalLayer::NWell,
            PhysicalLayer::PWell,
            PhysicalLayer::NTie,
            PhysicalLayer::PTie,
            PhysicalLayer::NDif,
            PhysicalLayer::PDif,
            PhysicalLayer::NTrans,
            PhysicalLayer::PTrans,
            PhysicalLayer::NTransFast,
            PhysicalLayer::PTransFast,
            PhysicalLayer::NTransHvio,
            PhysicalLayer::PTransHvio,
            PhysicalLayer::Poly,
            PhysicalLayer::Poly2,
            PhysicalLayer::Alu1,
            PhysicalLayer::Alu2,
            PhysicalLayer::Alu3,
            PhysicalLayer::Alu4,
            PhysicalLayer::Alu5,
            PhysicalLayer::Alu6,
            PhysicalLayer::Alu7,
            PhysicalLayer::Alu8,
            PhysicalLayer::Alu9,
            PhysicalLayer::TPoly,
            PhysicalLayer::TPoly2,
            PhysicalLayer::TAlu1,
            PhysicalLayer::TAlu2,
            PhysicalLayer::TAlu3,
            PhysicalLayer::TAlu4,
            PhysicalLayer::TAlu5,
            PhysicalLayer::TAlu6,
            PhysicalLayer::TAlu7,
            PhysicalLayer::TAlu8,
            PhysicalLayer::TAlu9,
            PhysicalLayer::CAlu1,
            PhysicalLayer::CAlu2,
            PhysicalLayer::CAlu3,
            PhysicalLayer::CAlu4,
            PhysicalLayer::CAlu5,
            PhysicalLayer::CAlu6,
            PhysicalLayer::CAlu7,
            PhysicalLayer::CAlu8,
            PhysicalLayer::CAlu9,
        ];

        for (code, layer) in layers.into_iter().enumerate() {
            let code = u8::try_from(code).unwrap();
            assert_eq!(layer.code(), code);
            assert_eq!(PhysicalLayer::from_code(code), Some(layer));
        }
        assert_eq!(PhysicalLayer::from_code(43), None);
        assert_eq!(PhysicalLayer::from_code(u8::MAX), None);
        assert_eq!(PhysicalLayer::LAST_LAYER.code(), 42);
    }

    #[test]
    fn physical_segment_directions_round_trip_all_alliance_codes() {
        for (direction, code) in [
            (PhysicalSegmentDirection::Left, 'L'),
            (PhysicalSegmentDirection::Up, 'U'),
            (PhysicalSegmentDirection::Right, 'R'),
            (PhysicalSegmentDirection::Down, 'D'),
        ] {
            assert_eq!(direction.code(), code);
            assert_eq!(PhysicalSegmentDirection::from_code(code), Some(direction));
        }
        assert_eq!(PhysicalSegmentDirection::from_code('?'), None);
    }

    #[test]
    fn physical_transformations_round_trip_all_alliance_codes() {
        let transformations = [
            (PhysicalTransformation::Identity, 0),
            (PhysicalTransformation::Rotate90CounterClockwise, 1),
            (PhysicalTransformation::Rotate180, 2),
            (PhysicalTransformation::Rotate90Clockwise, 3),
            (PhysicalTransformation::MirrorX, 4),
            (PhysicalTransformation::MirrorXRotate90CounterClockwise, 5),
            (PhysicalTransformation::MirrorY, 6),
            (PhysicalTransformation::MirrorYRotate90CounterClockwise, 7),
        ];
        for (transformation, code) in transformations {
            assert_eq!(transformation.code(), code);
            assert_eq!(
                PhysicalTransformation::from_code(code),
                Some(transformation)
            );
        }
        assert_eq!(PhysicalTransformation::from_code(8), None);
    }

    #[test]
    fn physical_coordinate_flattening_matches_upstream_formulas_and_round_trips() {
        let abutment_box = AbutmentBox::new(10, 20, 70, 90);
        let transformations = [
            (PhysicalTransformation::Identity, (123, -26)),
            (PhysicalTransformation::Rotate90CounterClockwise, (146, -27)),
            (PhysicalTransformation::Rotate180, (137, -4)),
            (PhysicalTransformation::Rotate90Clockwise, (124, -13)),
            (PhysicalTransformation::MirrorX, (137, -26)),
            (
                PhysicalTransformation::MirrorXRotate90CounterClockwise,
                (146, -13),
            ),
            (PhysicalTransformation::MirrorY, (123, -4)),
            (
                PhysicalTransformation::MirrorYRotate90CounterClockwise,
                (124, -27),
            ),
        ];

        for (transformation, expected) in transformations {
            assert_eq!(
                transformation.xy_flat(33, 44, 100, -50, abutment_box),
                Ok(expected)
            );
            assert_eq!(
                transformation.inv_xy_flat(expected.0, expected.1, 100, -50, abutment_box),
                Ok((33, 44))
            );
        }
        assert_eq!(
            PhysicalTransformation::Identity.xy_flat(
                i64::MAX,
                0,
                0,
                0,
                AbutmentBox::new(-1, 0, 0, 0)
            ),
            Err(PhysicalTransformError::Overflow)
        );
        assert_eq!(
            PhysicalTransformation::Identity.xy_flat(1, 0, i64::MAX, 0, AbutmentBox::default()),
            Err(PhysicalTransformError::Overflow)
        );
        assert_eq!(
            PhysicalTransformation::Identity.xy_flat(0, 1, 0, i64::MAX, AbutmentBox::default()),
            Err(PhysicalTransformError::Overflow)
        );
        assert_eq!(
            PhysicalTransformation::MirrorX.inv_xy_flat(i64::MIN, 0, 0, 0, AbutmentBox::default()),
            Err(PhysicalTransformError::Overflow)
        );
    }

    #[test]
    fn physical_instance_handles_are_scoped_to_their_figure_and_database() {
        let mut first_database = PhysicalDatabase::new();
        let first_figure = first_database.create_figure("first").unwrap();
        let first_instance = first_database
            .create_instance(
                first_figure,
                "model",
                "instance",
                PhysicalTransformation::Identity,
                0,
                0,
            )
            .unwrap();
        let mut second_database = PhysicalDatabase::new();
        let second_figure = second_database.create_figure("second").unwrap();

        assert_eq!(
            second_database.create_instance(
                first_figure,
                "model",
                "foreign",
                PhysicalTransformation::Identity,
                0,
                0,
            ),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database.get_instance(first_instance),
            Err(PhysicalError::InvalidInstance)
        );
        assert_eq!(
            first_database.get_instance_by_name(second_figure, "instance"),
            Err(PhysicalError::InvalidFigure)
        );

        let fabricated_figure = super::PhysicalFigureId {
            database: first_database.id,
            index: 99,
        };
        assert_eq!(
            first_database.get_instance_by_name(fabricated_figure, "instance"),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            first_database.delete_instance(fabricated_figure, "instance"),
            Err(PhysicalError::InvalidFigure)
        );

        let stale_figure = first_database.get_figure_by_name("first").unwrap();
        first_database.delete_figure(stale_figure).unwrap();
        assert_eq!(
            first_database.get_instance_by_name(stale_figure, "instance"),
            Err(PhysicalError::InvalidFigure)
        );
    }

    #[test]
    fn physical_references_preserve_metadata_and_upstream_head_lookup_order() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("top").unwrap();
        let other_figure = database.create_figure("other").unwrap();
        let first = database
            .create_reference(figure, "macro", "origin", 10, -15)
            .unwrap();
        assert_eq!(
            database.get_reference_by_name(figure, "origin"),
            Ok(Some(first))
        );

        let newest = database
            .create_reference(figure, "label", "origin", 30, 40)
            .unwrap();
        let reference = database.get_reference(newest).unwrap();
        assert_eq!(reference.get_type_name(), "label");
        assert_eq!(reference.get_name(), "origin");
        assert_eq!(reference.get_x(), 30);
        assert_eq!(reference.get_y(), 40);
        assert_eq!(
            database.get_reference_by_name(figure, "origin"),
            Ok(Some(newest))
        );
        assert_eq!(database.get_reference_by_name(figure, "missing"), Ok(None));

        let other = database
            .create_reference(other_figure, "macro", "origin", 0, 0)
            .unwrap();
        assert_ne!(other, newest);
        assert_eq!(
            database.get_reference_by_name(other_figure, "origin"),
            Ok(Some(other))
        );

        assert_eq!(database.delete_reference(newest), Ok(()));
        assert_eq!(
            database.get_reference(newest),
            Err(PhysicalError::InvalidReference)
        );
        assert_eq!(
            database.get_reference_by_name(figure, "origin"),
            Ok(Some(first))
        );
        assert_eq!(
            database.delete_reference(newest),
            Err(PhysicalError::InvalidReference)
        );
        assert_eq!(database.delete_reference(first), Ok(()));
        assert_eq!(database.get_reference_by_name(figure, "origin"), Ok(None));
    }

    #[test]
    fn physical_reference_handles_reject_foreign_fabricated_and_stale_ids() {
        let mut first_database = PhysicalDatabase::new();
        let first_figure = first_database.create_figure("first").unwrap();
        let reference = first_database
            .create_reference(first_figure, "macro", "ref", 1, 2)
            .unwrap();
        let mut second_database = PhysicalDatabase::new();
        let second_figure = second_database.create_figure("second").unwrap();

        assert_eq!(
            second_database.create_reference(first_figure, "macro", "foreign", 0, 0),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database.get_reference(reference),
            Err(PhysicalError::InvalidReference)
        );
        assert_eq!(
            second_database.delete_reference(reference),
            Err(PhysicalError::InvalidReference)
        );
        assert_eq!(
            first_database.get_reference_by_name(second_figure, "ref"),
            Err(PhysicalError::InvalidFigure)
        );
        let fabricated_figure = super::PhysicalFigureId {
            database: first_database.id,
            index: 99,
        };
        assert_eq!(
            first_database.get_reference_by_name(fabricated_figure, "ref"),
            Err(PhysicalError::InvalidFigure)
        );

        let fabricated_reference = PhysicalReferenceId {
            database: first_database.id,
            figure_index: first_figure.index,
            index: 99,
        };
        assert_eq!(
            first_database.get_reference(fabricated_reference),
            Err(PhysicalError::InvalidReference)
        );
        assert_eq!(
            first_database.delete_reference(fabricated_reference),
            Err(PhysicalError::InvalidReference)
        );

        first_database.delete_figure(first_figure).unwrap();
        assert_eq!(
            first_database.get_reference(reference),
            Err(PhysicalError::InvalidReference)
        );
        assert_eq!(
            first_database.delete_reference(reference),
            Err(PhysicalError::InvalidReference)
        );
    }

    #[test]
    fn physical_via_types_round_trip_all_upstream_codes() {
        let types = [
            PhysicalViaType::Poly,
            PhysicalViaType::DiffusionN,
            PhysicalViaType::DiffusionP,
            PhysicalViaType::BodyN,
            PhysicalViaType::BodyP,
            PhysicalViaType::Via,
            PhysicalViaType::Via2,
            PhysicalViaType::Via3,
            PhysicalViaType::Via4,
            PhysicalViaType::Via5,
            PhysicalViaType::Via6,
            PhysicalViaType::Via7,
            PhysicalViaType::Via8,
            PhysicalViaType::Poly2,
            PhysicalViaType::TransistorFloodFillN,
            PhysicalViaType::TransistorFloodFillP,
            PhysicalViaType::TurnVia1,
            PhysicalViaType::TurnVia2,
            PhysicalViaType::TurnVia3,
            PhysicalViaType::TurnVia4,
            PhysicalViaType::TurnVia5,
            PhysicalViaType::TurnVia6,
            PhysicalViaType::TurnVia7,
            PhysicalViaType::TurnVia8,
            PhysicalViaType::TurnVia9,
        ];
        for (code, via_type) in types.into_iter().enumerate() {
            assert_eq!(via_type.code(), code as u8);
            assert_eq!(PhysicalViaType::from_code(code as u8), Some(via_type));
        }
        assert_eq!(PhysicalViaType::from_code(25), None);
        assert_eq!(PhysicalViaType::LAST_CONTACT.code(), 24);
    }

    #[test]
    fn physical_vias_preserve_optional_names_and_signed_geometry() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("top").unwrap();
        let other_figure = database.create_figure("other").unwrap();

        let named = database
            .create_via(
                figure,
                PhysicalViaType::Via3,
                -12,
                34,
                -56,
                78,
                Some("contact"),
            )
            .unwrap();
        let via = database.get_via(named).unwrap();
        assert_eq!(via.get_type(), PhysicalViaType::Via3);
        assert_eq!(via.get_name(), Some("contact"));
        assert_eq!(via.get_x(), -12);
        assert_eq!(via.get_y(), 34);
        assert_eq!(via.get_dx(), -56);
        assert_eq!(via.get_dy(), 78);

        let unnamed = database
            .create_via(figure, PhysicalViaType::TurnVia9, 1, 2, 3, 4, None)
            .unwrap();
        assert_eq!(database.get_via(unnamed).unwrap().get_name(), None);
        let other = database
            .create_via(
                other_figure,
                PhysicalViaType::Poly,
                0,
                0,
                0,
                0,
                Some("contact"),
            )
            .unwrap();
        assert_ne!(other, named);

        assert_eq!(database.delete_via(named), Ok(()));
        assert_eq!(database.get_via(named), Err(PhysicalError::InvalidVia));
        assert_eq!(database.delete_via(named), Err(PhysicalError::InvalidVia));
        assert_eq!(
            database.get_via(unnamed).unwrap().get_type(),
            PhysicalViaType::TurnVia9
        );
    }

    #[test]
    fn physical_segments_normalize_directions_and_preserve_geometry() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("top").unwrap();

        let right = database
            .create_segment(figure, 14, -8, -4, 7, 9, 7, Some("right"))
            .unwrap();
        let right_segment = database.get_segment(right).unwrap();
        assert_eq!(
            right_segment.get_direction(),
            PhysicalSegmentDirection::Right
        );
        assert_eq!(right_segment.get_direction().code(), 'R');
        assert_eq!(right_segment.get_x1(), -4);
        assert_eq!(right_segment.get_y1(), 7);
        assert_eq!(right_segment.get_x2(), 9);
        assert_eq!(right_segment.get_y2(), 7);
        assert_eq!(right_segment.get_layer(), 14);
        assert_eq!(right_segment.get_width(), -8);
        assert_eq!(right_segment.get_name(), Some("right"));

        let left = database
            .create_segment(figure, 0, 3, 12, -2, -6, -2, None)
            .unwrap();
        let left_segment = database.get_segment(left).unwrap();
        assert_eq!(left_segment.get_direction(), PhysicalSegmentDirection::Left);
        assert_eq!(left_segment.get_direction().code(), 'L');
        assert_eq!(left_segment.get_x1(), -6);
        assert_eq!(left_segment.get_x2(), 12);
        assert_eq!(left_segment.get_y1(), -2);
        assert_eq!(left_segment.get_y2(), -2);
        assert_eq!(left_segment.get_name(), None);

        let up = database
            .create_segment(figure, 33, 4, 5, -9, 5, 11, Some("vertical"))
            .unwrap();
        let up_segment = database.get_segment(up).unwrap();
        assert_eq!(up_segment.get_direction(), PhysicalSegmentDirection::Up);
        assert_eq!(up_segment.get_direction().code(), 'U');
        assert_eq!(up_segment.get_x1(), 5);
        assert_eq!(up_segment.get_x2(), 5);
        assert_eq!(up_segment.get_y1(), -9);
        assert_eq!(up_segment.get_y2(), 11);

        let down = database
            .create_segment(figure, 13, 5, -7, 8, -7, -3, None)
            .unwrap();
        let down_segment = database.get_segment(down).unwrap();
        assert_eq!(down_segment.get_direction(), PhysicalSegmentDirection::Down);
        assert_eq!(down_segment.get_direction().code(), 'D');
        assert_eq!(down_segment.get_x1(), -7);
        assert_eq!(down_segment.get_x2(), -7);
        assert_eq!(down_segment.get_y1(), -3);
        assert_eq!(down_segment.get_y2(), 8);

        let zero_length = database
            .create_segment(figure, 0, 0, 2, 3, 2, 3, None)
            .unwrap();
        let zero_length_segment = database.get_segment(zero_length).unwrap();
        assert_eq!(
            zero_length_segment.get_direction(),
            PhysicalSegmentDirection::Left
        );
        assert_eq!(zero_length_segment.get_x1(), 2);
        assert_eq!(zero_length_segment.get_x2(), 2);
        assert_eq!(zero_length_segment.get_y1(), 3);
        assert_eq!(zero_length_segment.get_y2(), 3);
        assert_eq!(database.delete_segment(right), Ok(()));
        assert_eq!(
            database.get_segment(right),
            Err(PhysicalError::InvalidSegment)
        );
        assert_eq!(
            database.delete_segment(right),
            Err(PhysicalError::InvalidSegment)
        );
        assert_eq!(
            database.get_segment(left).unwrap().get_direction(),
            PhysicalSegmentDirection::Left
        );
    }

    #[test]
    fn physical_segment_layers_validate_connector_names_and_geometry() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("top").unwrap();

        assert!(
            database
                .create_segment(figure, 0, 1, 0, 0, 1, 0, None)
                .is_ok()
        );
        assert!(
            database
                .create_segment(figure, 33, 1, 0, 0, 1, 0, None)
                .is_ok()
        );
        for layer in 34..=42 {
            assert_eq!(
                database.create_segment(figure, layer, 1, 0, 0, 1, 0, None),
                Err(PhysicalError::MissingConnectorName)
            );
            assert_eq!(
                database.create_segment(figure, layer, 1, 0, 0, 1, 0, Some("")),
                Err(PhysicalError::MissingConnectorName)
            );
            assert_eq!(
                database.create_segment(figure, layer, 1, 0, 0, 1, 0, Some("*")),
                Err(PhysicalError::MissingConnectorName)
            );
            assert!(
                database
                    .create_segment(figure, layer, 1, 0, 0, 1, 0, Some("net"))
                    .is_ok()
            );
        }
        assert_eq!(
            database.create_segment(figure, 43, 1, 0, 0, 1, 0, None),
            Err(PhysicalError::InvalidLayer)
        );
        assert_eq!(
            database.create_segment(figure, 14, 1, 0, 0, 1, 1, None),
            Err(PhysicalError::InvalidSegmentGeometry)
        );
    }

    #[test]
    fn physical_segment_handles_reject_foreign_fabricated_and_stale_ids() {
        let mut first_database = PhysicalDatabase::new();
        let first_figure = first_database.create_figure("first").unwrap();
        let segment = first_database
            .create_segment(first_figure, 14, 1, 0, 0, 3, 0, None)
            .unwrap();
        let mut second_database = PhysicalDatabase::new();
        let second_figure = second_database.create_figure("second").unwrap();

        assert_eq!(
            second_database.create_segment(first_figure, 14, 1, 0, 0, 1, 0, None),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database.get_segment(segment),
            Err(PhysicalError::InvalidSegment)
        );
        assert_eq!(
            second_database.delete_segment(segment),
            Err(PhysicalError::InvalidSegment)
        );
        assert_eq!(
            first_database.create_segment(second_figure, 14, 1, 0, 0, 1, 0, None),
            Err(PhysicalError::InvalidFigure)
        );

        let fabricated_figure = super::PhysicalFigureId {
            database: first_database.id,
            index: 99,
        };
        assert_eq!(
            first_database.create_segment(fabricated_figure, 14, 1, 0, 0, 1, 0, None),
            Err(PhysicalError::InvalidFigure)
        );
        let fabricated_segment = PhysicalSegmentId {
            database: first_database.id,
            figure_index: first_figure.index,
            index: 99,
        };
        assert_eq!(
            first_database.get_segment(fabricated_segment),
            Err(PhysicalError::InvalidSegment)
        );
        assert_eq!(
            first_database.delete_segment(fabricated_segment),
            Err(PhysicalError::InvalidSegment)
        );

        first_database.delete_figure(first_figure).unwrap();
        assert_eq!(
            first_database.get_segment(segment),
            Err(PhysicalError::InvalidSegment)
        );
        assert_eq!(
            first_database.delete_segment(segment),
            Err(PhysicalError::InvalidSegment)
        );
    }

    #[test]
    fn physical_connector_orientations_round_trip_and_preserve_geometry() {
        let orientations = [
            (super::PhysicalConnectorOrientation::North, 'N'),
            (super::PhysicalConnectorOrientation::East, 'E'),
            (super::PhysicalConnectorOrientation::South, 'S'),
            (super::PhysicalConnectorOrientation::West, 'W'),
        ];
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("top").unwrap();

        for (index, (orientation, code)) in orientations.into_iter().enumerate() {
            assert_eq!(
                super::PhysicalConnectorOrientation::from_code(code),
                Some(orientation)
            );
            assert_eq!(orientation.code(), code);
            let id = database
                .create_connector(figure, format!("pin{index}"), orientation, -3, 7, 42, -11)
                .unwrap();
            let connector = database.get_connector(id).unwrap();
            assert_eq!(connector.get_orientation(), orientation);
            assert_eq!(connector.get_orientation().code(), code);
            assert_eq!(connector.get_name(), format!("pin{index}"));
            assert_eq!(connector.get_x(), -3);
            assert_eq!(connector.get_y(), 7);
            assert_eq!(connector.get_layer(), 42);
            assert_eq!(connector.get_width(), -11);
            assert_eq!(connector.get_index(), 0);
        }
        assert_eq!(super::PhysicalConnectorOrientation::from_code('?'), None);
        assert_eq!(
            database.create_connector(
                figure,
                "invalid-layer",
                super::PhysicalConnectorOrientation::North,
                0,
                0,
                43,
                1,
            ),
            Err(PhysicalError::InvalidLayer)
        );
    }

    #[test]
    fn physical_connector_name_indexes_follow_upstream_topological_order() {
        use super::PhysicalConnectorOrientation::{East, North, South, West};

        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("top").unwrap();
        let west = database
            .create_connector(figure, "clk", West, 4, 1, 3, 1)
            .unwrap();
        let east = database
            .create_connector(figure, "clk", East, 2, 1, 5, 1)
            .unwrap();
        let first_north = database
            .create_connector(figure, "clk", North, 4, 1, 2, 1)
            .unwrap();
        let second_north = database
            .create_connector(figure, "clk", North, 4, 1, 2, 2)
            .unwrap();
        let south = database
            .create_connector(figure, "clk", South, 4, 1, 2, 1)
            .unwrap();
        let earliest = database
            .create_connector(figure, "clk", West, -1, -1, 1, 1)
            .unwrap();
        let other_name = database
            .create_connector(figure, "data", North, 0, 0, 0, 0)
            .unwrap();

        let ordered = [earliest, east, second_north, first_north, south, west];
        for (index, id) in ordered.into_iter().enumerate() {
            assert_eq!(database.get_connector(id).unwrap().get_index(), index);
            assert_eq!(
                database.get_connector_by_name_index(figure, "clk", index),
                Ok(Some(id))
            );
        }
        assert_eq!(database.get_connector(other_name).unwrap().get_index(), 0);
        assert_eq!(
            database.get_connector_by_name_index(figure, "clk", 6),
            Ok(None)
        );

        assert_eq!(database.delete_connector(first_north), Ok(()));
        assert_eq!(
            database.get_connector(first_north),
            Err(PhysicalError::InvalidConnector)
        );
        assert_eq!(database.get_connector(second_north).unwrap().get_index(), 2);
        assert_eq!(
            database.get_connector_by_name_index(figure, "clk", 2),
            Ok(Some(second_north))
        );
        assert_eq!(
            database.get_connector_by_name_index(figure, "clk", 5),
            Ok(None)
        );
    }

    #[test]
    fn physical_connector_handles_reject_foreign_fabricated_and_stale_ids() {
        use super::PhysicalConnectorOrientation::North;

        let mut first_database = PhysicalDatabase::new();
        let first_figure = first_database.create_figure("first").unwrap();
        let connector = first_database
            .create_connector(first_figure, "pin", North, 0, 0, 0, 1)
            .unwrap();
        let mut second_database = PhysicalDatabase::new();
        let second_figure = second_database.create_figure("second").unwrap();

        assert_eq!(
            second_database.create_connector(first_figure, "pin", North, 0, 0, 0, 1),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database.get_connector(connector),
            Err(PhysicalError::InvalidConnector)
        );
        assert_eq!(
            second_database.delete_connector(connector),
            Err(PhysicalError::InvalidConnector)
        );
        assert_eq!(
            first_database.get_connector_by_name_index(second_figure, "pin", 0),
            Err(PhysicalError::InvalidFigure)
        );

        let fabricated_figure = super::PhysicalFigureId {
            database: first_database.id,
            index: 99,
        };
        assert_eq!(
            first_database.create_connector(fabricated_figure, "pin", North, 0, 0, 0, 1),
            Err(PhysicalError::InvalidFigure)
        );
        let fabricated_connector = PhysicalConnectorId {
            database: first_database.id,
            figure_index: first_figure.index,
            index: 99,
        };
        assert_eq!(
            first_database.get_connector(fabricated_connector),
            Err(PhysicalError::InvalidConnector)
        );
        assert_eq!(
            first_database.delete_connector(fabricated_connector),
            Err(PhysicalError::InvalidConnector)
        );

        first_database.delete_figure(first_figure).unwrap();
        assert_eq!(
            first_database.get_connector(connector),
            Err(PhysicalError::InvalidConnector)
        );
        assert_eq!(
            first_database.delete_connector(connector),
            Err(PhysicalError::InvalidConnector)
        );
    }

    #[test]
    fn physical_via_handles_reject_foreign_fabricated_and_stale_ids() {
        let mut first_database = PhysicalDatabase::new();
        let first_figure = first_database.create_figure("first").unwrap();
        let via = first_database
            .create_via(first_figure, PhysicalViaType::Poly, 0, 0, 0, 0, None)
            .unwrap();
        let mut second_database = PhysicalDatabase::new();
        let second_figure = second_database.create_figure("second").unwrap();

        assert_eq!(
            second_database.create_via(first_figure, PhysicalViaType::Poly, 0, 0, 0, 0, None,),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(second_database.get_via(via), Err(PhysicalError::InvalidVia));
        assert_eq!(
            second_database.delete_via(via),
            Err(PhysicalError::InvalidVia)
        );
        assert_eq!(
            first_database.create_via(second_figure, PhysicalViaType::Poly, 0, 0, 0, 0, None,),
            Err(PhysicalError::InvalidFigure)
        );

        let fabricated_figure = super::PhysicalFigureId {
            database: first_database.id,
            index: 99,
        };
        assert_eq!(
            first_database.create_via(fabricated_figure, PhysicalViaType::Poly, 0, 0, 0, 0, None,),
            Err(PhysicalError::InvalidFigure)
        );
        let fabricated_via = PhysicalViaId {
            database: first_database.id,
            figure_index: first_figure.index,
            index: 99,
        };
        assert_eq!(
            first_database.get_via(fabricated_via),
            Err(PhysicalError::InvalidVia)
        );
        assert_eq!(
            first_database.delete_via(fabricated_via),
            Err(PhysicalError::InvalidVia)
        );

        first_database.delete_figure(first_figure).unwrap();
        assert_eq!(first_database.get_via(via), Err(PhysicalError::InvalidVia));
        assert_eq!(
            first_database.delete_via(via),
            Err(PhysicalError::InvalidVia)
        );
    }

    #[test]
    fn physical_names_are_namealloc_canonical_and_lookups_ignore_ascii_case() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("Core").unwrap();
        assert_eq!(database.get_figure(figure).unwrap().get_name(), "core");
        assert_eq!(database.get_figure_by_name("CORE"), Some(figure));
        assert_eq!(
            database.create_figure("cORE"),
            Err(PhysicalError::DuplicateFigure)
        );

        let instance = database
            .create_instance(
                figure,
                "NAND2",
                "U0",
                PhysicalTransformation::Identity,
                0,
                0,
            )
            .unwrap();
        let record = database.get_instance(instance).unwrap();
        assert_eq!(record.get_name(), "u0");
        assert_eq!(record.get_model_name(), "nand2");
        assert_eq!(
            database.get_instance_by_name(figure, "u0"),
            Ok(Some(instance))
        );
        assert_eq!(
            database.get_instance_by_name(figure, "U0"),
            Ok(Some(instance))
        );
        assert_eq!(
            database.create_instance(figure, "inv", "u0", PhysicalTransformation::Identity, 0, 0),
            Err(PhysicalError::DuplicateInstance)
        );
        assert_eq!(
            database.create_instance(figure, "CORE", "u1", PhysicalTransformation::Identity, 0, 0),
            Err(PhysicalError::RecursiveInstance)
        );

        let connector = database
            .create_connector(
                figure,
                "VDD",
                super::PhysicalConnectorOrientation::North,
                0,
                0,
                3,
                1,
            )
            .unwrap();
        assert_eq!(database.get_connector(connector).unwrap().get_name(), "vdd");
        assert_eq!(
            database.get_connector_by_name_index(figure, "Vdd", 0),
            Ok(Some(connector))
        );

        let reference = database
            .create_reference(figure, "REF_REF", "Origin", 1, 2)
            .unwrap();
        let record = database.get_reference(reference).unwrap();
        assert_eq!(record.get_type_name(), "ref_ref");
        assert_eq!(record.get_name(), "origin");
        assert_eq!(
            database.get_reference_by_name(figure, "ORIGIN"),
            Ok(Some(reference))
        );

        let segment = database
            .create_segment(figure, 14, 1, 0, 0, 4, 0, Some("Net"))
            .unwrap();
        assert_eq!(
            database.get_segment(segment).unwrap().get_name(),
            Some("net")
        );
        let via = database
            .create_via(figure, PhysicalViaType::Poly, 0, 0, 1, 1, Some("Contact"))
            .unwrap();
        assert_eq!(database.get_via(via).unwrap().get_name(), Some("contact"));

        assert_eq!(database.delete_instance(figure, "U0"), Ok(true));
        assert_eq!(database.get_instance_by_name(figure, "u0"), Ok(None));
        database.delete_figure(figure).unwrap();
        assert_eq!(database.get_figure_by_name("core"), None);
        assert!(database.create_figure("CORE").is_ok());
    }

    #[test]
    fn repeated_physical_names_share_one_allocation_like_alliance_namealloc() {
        use std::sync::Arc;

        let mut database = PhysicalDatabase::new();
        let first = database.create_figure("first").unwrap();
        let second = database.create_figure("second").unwrap();

        for (figure, label) in [(first, "a"), (second, "b")] {
            for index in 0..8 {
                database
                    .create_instance(
                        figure,
                        "NAND2",
                        format!("{label}{index}"),
                        PhysicalTransformation::Identity,
                        index,
                        0,
                    )
                    .unwrap();
                database
                    .create_connector(
                        figure,
                        "VDD",
                        super::PhysicalConnectorOrientation::North,
                        index,
                        0,
                        3,
                        1,
                    )
                    .unwrap();
                database
                    .create_reference(figure, "ref_ref", "VSS", index, 0)
                    .unwrap();
                database
                    .create_segment(figure, 14, 1, 0, index, 4, index, Some("VDD"))
                    .unwrap();
                database
                    .create_via(figure, PhysicalViaType::Poly, 0, 0, 1, 1, Some("VDD"))
                    .unwrap();
            }
        }

        let anchor = super::namealloc("vdd");
        let mut model_names = 0;
        let mut connector_names = 0;
        let mut reference_names = 0;
        let mut segment_names = 0;
        let mut via_names = 0;
        for figure in database.figures.iter().flatten() {
            for instance in figure.instances.iter().flatten() {
                assert!(Arc::ptr_eq(
                    &instance.model_name,
                    &super::namealloc("nand2")
                ));
                model_names += 1;
            }
            for connector in figure.connectors.iter().flatten() {
                assert!(Arc::ptr_eq(&connector.name, &anchor));
                connector_names += 1;
            }
            for reference in figure.references.iter().flatten() {
                assert!(Arc::ptr_eq(&reference.name, &super::namealloc("vss")));
                assert!(Arc::ptr_eq(
                    &reference.type_name,
                    &super::namealloc("ref_ref")
                ));
                reference_names += 1;
            }
            for segment in figure.segments.iter().flatten() {
                assert!(Arc::ptr_eq(segment.name.as_ref().unwrap(), &anchor));
                segment_names += 1;
            }
            for via in figure.vias.iter().flatten() {
                assert!(Arc::ptr_eq(via.name.as_ref().unwrap(), &anchor));
                via_names += 1;
            }
        }
        assert_eq!(
            (
                model_names,
                connector_names,
                reference_names,
                segment_names,
                via_names
            ),
            (16, 16, 16, 16, 16)
        );
        // 16 connectors, 16 segments and 16 vias all hold the single pooled "vdd".
        assert!(Arc::strong_count(&anchor) >= 48);
    }
}
