use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::concord::mbk::util::{InternedName, intern_name};

use super::point::Point;
use super::transformation::{Transformation, TransformationError};
use super::{HardwareBox, Unit};

mod component;
mod pad;
mod plug;
mod segment;

pub use component::{ComponentKind, HorizontalId, PadId, PlugId, SegmentId, VerticalId};
use pad::Pad;
use plug::Plug;
use segment::Segment;

static NEXT_DATABASE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LibraryId {
    database: u64,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellId {
    database: u64,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TechnologyId {
    database: u64,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BasicLayerId {
    database: u64,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NetId {
    database: u64,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ComponentId {
    database: u64,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContactId {
    database: u64,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InstanceId {
    database: u64,
    index: usize,
}

impl ContactId {
    pub const fn component_id(self) -> ComponentId {
        ComponentId {
            database: self.database,
            index: self.index,
        }
    }
}

/// Hurricane's `Net::Type` codes exposed by the Python binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NetType {
    Undefined = 0,
    Logical = 1,
    Clock = 2,
    Power = 3,
    Ground = 4,
    Blockage = 5,
    Fused = 6,
}

impl NetType {
    const ALL: [Self; 7] = [
        Self::Undefined,
        Self::Logical,
        Self::Clock,
        Self::Power,
        Self::Ground,
        Self::Blockage,
        Self::Fused,
    ];

    pub fn from_code(code: i32) -> Option<Self> {
        usize::try_from(code)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }

    pub const fn code(self) -> i32 {
        self as i32
    }

    fn from_python_set_type(code: i32) -> Self {
        match code {
            0 => Self::Undefined,
            1 => Self::Logical,
            2 => Self::Clock,
            3 => Self::Power,
            4 => Self::Ground,
            5 => Self::Blockage,
            _ => Self::Undefined,
        }
    }
}

/// Hurricane's `Net::Direction` codes exposed by the Python binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NetDirection {
    Undefined = 0,
    In = 1,
    Out = 2,
    InOut = 3,
    ConnTristate = 256,
    Tristate = 258,
    Transcv = 259,
    ConnWiredOr = 512,
    WorOut = 514,
    WorInOut = 515,
}

impl NetDirection {
    const ALL: [Self; 10] = [
        Self::Undefined,
        Self::In,
        Self::Out,
        Self::InOut,
        Self::ConnTristate,
        Self::Tristate,
        Self::Transcv,
        Self::ConnWiredOr,
        Self::WorOut,
        Self::WorInOut,
    ];

    pub fn from_code(code: i32) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|direction| direction.code() == code)
    }

    pub const fn code(self) -> i32 {
        self as i32
    }

    fn from_python_set_direction(code: i32) -> Self {
        match code {
            0 => Self::Undefined,
            1 => Self::In,
            2 => Self::Out,
            3 => Self::InOut,
            258 => Self::Tristate,
            _ => Self::Undefined,
        }
    }
}

/// Hurricane's `BasicLayer::Material`, with the codes that `BasicLayer.Material(code)` accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    NWell = 0,
    PWell = 1,
    NImplant = 2,
    PImplant = 3,
    Active = 4,
    Poly = 5,
    Cut = 6,
    Metal = 7,
    Blockage = 8,
    Info = 9,
    Other = 10,
}

impl Material {
    const ALL: [Self; 11] = [
        Self::NWell,
        Self::PWell,
        Self::NImplant,
        Self::PImplant,
        Self::Active,
        Self::Poly,
        Self::Cut,
        Self::Metal,
        Self::Blockage,
        Self::Info,
        Self::Other,
    ];

    pub fn from_code(code: i32) -> Option<Self> {
        usize::try_from(code)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }

    pub const fn code(self) -> i32 {
        self as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PlacementStatus {
    Unplaced = 0,
    Placed = 1,
    Fixed = 2,
}

impl PlacementStatus {
    pub fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Unplaced),
            1 => Some(Self::Placed),
            2 => Some(Self::Fixed),
            _ => None,
        }
    }

    pub const fn code(self) -> i32 {
        self as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DatabaseError {
    /// The context already contains a live database.
    DatabaseAlreadyExists,
    /// The context has no live database.
    NoDatabase,
    Destroyed,
    InvalidLibrary,
    InvalidCell,
    EmptyName,
    RootLibraryAlreadyExists,
    DuplicateLibrary,
    DuplicateCell,
    TechnologyAlreadyExists,
    InvalidTechnology,
    DuplicateBasicLayer,
    InvalidBasicLayer,
    BasicLayerMaskExhausted,
    DuplicateNet,
    InvalidNet,
    InvalidComponent,
    InvalidContact,
    InvalidSegment,
    InvalidHorizontal,
    InvalidVertical,
    InvalidPad,
    InvalidPlug,
    IncompatibleAnchor,
    IncompatiblePlugNet,
    IncompatibleMasterNet,
    NotExternalNet,
    PlugHasComponents,
    NetHasConnectedPlugs,
    InvalidInstance,
    DuplicateInstance,
    CyclicHierarchy,
    InvalidGeometry,
    ArithmeticOverflow,
}

struct Library {
    parent: Option<LibraryId>,
    name: InternedName,
    children: Vec<LibraryId>,
    child_names: HashMap<InternedName, LibraryId>,
    cells: Vec<CellId>,
    cell_names: HashMap<InternedName, CellId>,
}

struct Cell {
    library: LibraryId,
    name: InternedName,
    abutment_box: HardwareBox,
    is_terminal_netlist: bool,
    nets: Vec<NetId>,
    net_names: HashMap<InternedName, NetId>,
    net_aliases: HashMap<InternedName, NetId>,
    instances: Vec<InstanceId>,
    instance_names: HashMap<InternedName, InstanceId>,
}

struct Technology {
    name: InternedName,
    basic_layers: Vec<BasicLayerId>,
    basic_layer_names: HashMap<InternedName, BasicLayerId>,
    layer_aliases: HashMap<InternedName, BasicLayerId>,
}

impl Technology {
    /// Mirrors `Technology::getLayer(Name)`: real layer names win over aliases.
    fn find_layer(&self, name: &str) -> Option<BasicLayerId> {
        self.basic_layer_names
            .get(name)
            .or_else(|| self.layer_aliases.get(name))
            .copied()
    }
}

#[derive(Clone, Copy)]
enum LayerSide {
    Above,
    Below,
}

struct BasicLayer {
    technology: TechnologyId,
    name: InternedName,
    material: Material,
    mask: u64,
    minimal_size: Unit,
    minimal_spacing: Unit,
    gds2_layer: u32,
    gds2_datatype: u32,
    real_name: String,
    blockage_layer: Option<BasicLayerId>,
    is_blockage: bool,
    routing_layer: Option<BasicLayerId>,
}

struct Net {
    cell: CellId,
    name: InternedName,
    arity: u32,
    is_global: bool,
    is_external: bool,
    is_automatic: bool,
    net_type: NetType,
    direction: NetDirection,
    position: Point,
    components: Vec<ComponentId>,
}

struct Component {
    net: Option<NetId>,
    layer: Option<BasicLayerId>,
    kind: ComponentKind,
    is_external_component: bool,
}

struct Contact {
    position: Point,
    width: Unit,
    height: Unit,
}

struct Instance {
    cell: CellId,
    name: InternedName,
    master_cell: CellId,
    transformation: Transformation,
    placement_status: PlacementStatus,
    plugs: Vec<PlugId>,
}

/// An owned, safe model of Hurricane's DataBase/Library/Cell ownership hierarchy.
///
/// Unlike Hurricane's process-wide singleton, each Rust database is independent. IDs are
/// opaque, database-scoped handles, and become invalid when their objects are destroyed.
pub struct DataBase {
    id: u64,
    root_library: Option<LibraryId>,
    libraries: Vec<Option<Library>>,
    cells: Vec<Option<Cell>>,
    technology: Option<TechnologyId>,
    technologies: Vec<Option<Technology>>,
    basic_layers: Vec<Option<BasicLayer>>,
    nets: Vec<Option<Net>>,
    components: Vec<Option<Component>>,
    contacts: HashMap<usize, Contact>,
    segments: HashMap<usize, Segment>,
    pads: HashMap<usize, Pad>,
    plugs: HashMap<usize, Plug>,
    instances: Vec<Option<Instance>>,
    destroyed: bool,
}

/// An explicitly owned scope for at most one live database.
#[derive(Default)]
pub struct DataBaseContext {
    database: Option<DataBase>,
}

impl std::fmt::Debug for DataBaseContext {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DataBaseContext")
            .field("has_database", &self.get_db().is_some())
            .finish()
    }
}

impl DataBaseContext {
    /// Creates an empty database scope.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the live database in this scope, if any.
    #[must_use]
    pub fn get_db(&self) -> Option<&DataBase> {
        self.database
            .as_ref()
            .filter(|database| !database.destroyed)
    }

    /// Returns mutable access to the live database in this scope, if any.
    pub fn get_db_mut(&mut self) -> Option<&mut DataBase> {
        self.database
            .as_mut()
            .filter(|database| !database.destroyed)
    }

    /// Creates a database in this scope.
    ///
    /// # Errors
    /// Returns [`DatabaseError::DatabaseAlreadyExists`] if a live database exists.
    pub fn create(&mut self) -> Result<(), DatabaseError> {
        if self.get_db().is_some() {
            return Err(DatabaseError::DatabaseAlreadyExists);
        }
        self.database = Some(DataBase::create());
        Ok(())
    }

    /// Destroys the live database in this scope.
    ///
    /// # Errors
    /// Returns [`DatabaseError::NoDatabase`] if no live database exists, or an error
    /// from database destruction without removing the database from the scope.
    pub fn destroy(&mut self) -> Result<(), DatabaseError> {
        self.get_db_mut()
            .ok_or(DatabaseError::NoDatabase)?
            .destroy()?;
        self.database = None;
        Ok(())
    }
}

impl DataBase {
    pub fn create() -> Self {
        Self {
            id: NEXT_DATABASE_ID.fetch_add(1, Ordering::Relaxed),
            root_library: None,
            libraries: Vec::new(),
            cells: Vec::new(),
            technology: None,
            technologies: Vec::new(),
            basic_layers: Vec::new(),
            nets: Vec::new(),
            components: Vec::new(),
            contacts: HashMap::new(),
            segments: HashMap::new(),
            pads: HashMap::new(),
            plugs: HashMap::new(),
            instances: Vec::new(),
            destroyed: false,
        }
    }

    pub const fn get_root_library(&self) -> Option<LibraryId> {
        self.root_library
    }

    /// Creates a root library or a child of `parent` with the given name.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] when the database has been destroyed,
    /// [`DatabaseError::EmptyName`] when `name` is empty,
    /// [`DatabaseError::RootLibraryAlreadyExists`] when a root already exists,
    /// [`DatabaseError::InvalidLibrary`] when `parent` is stale or foreign, or
    /// [`DatabaseError::DuplicateLibrary`] when a sibling has the same name.
    pub fn create_library(
        &mut self,
        parent: Option<LibraryId>,
        name: impl AsRef<str>,
    ) -> Result<LibraryId, DatabaseError> {
        self.ensure_alive()?;
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let owned_name = intern_name(name);

        match parent {
            Some(parent_id) => self.create_child_library(parent_id, owned_name),
            None if self.root_library.is_some() => Err(DatabaseError::RootLibraryAlreadyExists),
            None => self.create_root_library(owned_name),
        }
    }

    fn create_child_library(
        &mut self,
        parent_id: LibraryId,
        name: InternedName,
    ) -> Result<LibraryId, DatabaseError> {
        let id = LibraryId {
            database: self.id,
            index: self.libraries.len(),
        };
        {
            let parent_library = self.library_mut(parent_id)?;
            if parent_library.child_names.contains_key(&name) {
                return Err(DatabaseError::DuplicateLibrary);
            }
            parent_library.children.push(id);
            parent_library.child_names.insert(Arc::clone(&name), id);
        }
        self.libraries.push(Some(Library {
            parent: Some(parent_id),
            name,
            children: Vec::new(),
            child_names: HashMap::new(),
            cells: Vec::new(),
            cell_names: HashMap::new(),
        }));
        Ok(id)
    }

    fn create_root_library(&mut self, name: InternedName) -> Result<LibraryId, DatabaseError> {
        let id = LibraryId {
            database: self.id,
            index: self.libraries.len(),
        };
        self.libraries.push(Some(Library {
            parent: None,
            name,
            children: Vec::new(),
            child_names: HashMap::new(),
            cells: Vec::new(),
            cell_names: HashMap::new(),
        }));
        self.root_library = Some(id);
        Ok(id)
    }

    pub fn create_cell(
        &mut self,
        library_id: LibraryId,
        name: impl AsRef<str>,
    ) -> Result<CellId, DatabaseError> {
        self.ensure_alive()?;
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let name = intern_name(name);
        let id = CellId {
            database: self.id,
            index: self.cells.len(),
        };
        {
            let library = self.library_mut(library_id)?;
            if library.cell_names.contains_key(&name) {
                return Err(DatabaseError::DuplicateCell);
            }
            library.cells.push(id);
            library.cell_names.insert(Arc::clone(&name), id);
        }
        self.cells.push(Some(Cell {
            library: library_id,
            name,
            abutment_box: HardwareBox::empty(),
            is_terminal_netlist: false,
            nets: Vec::new(),
            net_names: HashMap::new(),
            net_aliases: HashMap::new(),
            instances: Vec::new(),
            instance_names: HashMap::new(),
        }));
        Ok(id)
    }

    pub fn get_library(
        &self,
        parent_id: LibraryId,
        name: &str,
    ) -> Result<Option<LibraryId>, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.library(parent_id)?.child_names.get(name).copied())
    }

    pub fn get_library_name(&self, id: LibraryId) -> Result<&str, DatabaseError> {
        self.ensure_alive()?;
        Ok(&self.library(id)?.name)
    }

    pub fn get_libraries(&self, id: LibraryId) -> Result<Vec<LibraryId>, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.library(id)?.children.clone())
    }

    pub fn get_cell_in_library(
        &self,
        library_id: LibraryId,
        name: &str,
    ) -> Result<Option<CellId>, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.library(library_id)?.cell_names.get(name).copied())
    }

    pub fn get_cells(&self, library_id: LibraryId) -> Result<Vec<CellId>, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.library(library_id)?.cells.clone())
    }

    /// Searches the root library and all descendants, matching `DataBase::getCell(name)`.
    pub fn get_cell(&self, name: &str) -> Result<Option<CellId>, DatabaseError> {
        self.ensure_alive()?;
        let Some(root) = self.root_library else {
            return Ok(None);
        };
        let mut pending = vec![root];
        while let Some(library_id) = pending.pop() {
            let library = self.library(library_id)?;
            if let Some(cell_id) = library
                .cells
                .iter()
                .copied()
                .find(|id| self.cell(*id).is_ok_and(|cell| cell.name.as_ref() == name))
            {
                return Ok(Some(cell_id));
            }
            pending.extend(library.children.iter().copied());
        }
        Ok(None)
    }

    pub fn get_cell_name(&self, id: CellId) -> Result<&str, DatabaseError> {
        self.ensure_alive()?;
        Ok(&self.cell(id)?.name)
    }

    pub fn get_cell_library(&self, id: CellId) -> Result<LibraryId, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.cell(id)?.library)
    }

    pub fn is_cell_terminal_netlist(&self, id: CellId) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.cell(id)?.is_terminal_netlist)
    }

    pub fn set_cell_terminal_netlist(
        &mut self,
        id: CellId,
        is_terminal_netlist: bool,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.cell_mut(id)?.is_terminal_netlist = is_terminal_netlist;
        Ok(())
    }

    pub fn create_instance(
        &mut self,
        cell_id: CellId,
        name: impl AsRef<str>,
        master_cell_id: CellId,
    ) -> Result<InstanceId, DatabaseError> {
        self.create_instance_with(
            cell_id,
            name,
            master_cell_id,
            Transformation::default(),
            PlacementStatus::Unplaced,
        )
    }

    pub fn create_instance_with(
        &mut self,
        cell_id: CellId,
        name: impl AsRef<str>,
        master_cell_id: CellId,
        transformation: Transformation,
        placement_status: PlacementStatus,
    ) -> Result<InstanceId, DatabaseError> {
        self.ensure_alive()?;
        let instance_name = name.as_ref();
        if instance_name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let instance_name = intern_name(instance_name);
        if self
            .cell(cell_id)?
            .instance_names
            .contains_key(&instance_name)
        {
            return Err(DatabaseError::DuplicateInstance);
        }
        let master_cell = self.cell(master_cell_id)?;
        let master_nets: Vec<NetId> = master_cell
            .nets
            .iter()
            .rev()
            .filter(|net_id| {
                self.nets
                    .get(net_id.index)
                    .and_then(Option::as_ref)
                    .is_some_and(|net| net.is_external)
            })
            .copied()
            .collect();
        if self.hierarchy_cycle_from_master(cell_id, master_cell_id, master_cell)? {
            return Err(DatabaseError::CyclicHierarchy);
        }

        let id = InstanceId {
            database: self.id,
            index: self.instances.len(),
        };
        let plug_records = self.new_plug_records(id, &master_nets);
        let plug_ids = plug_records
            .iter()
            .map(|(component, _)| PlugId::wrap(*component))
            .collect();
        let target_cell = self.cell_mut(cell_id)?;
        target_cell.instances.push(id);
        target_cell
            .instance_names
            .insert(Arc::clone(&instance_name), id);
        for (component, plug) in plug_records {
            self.components.push(Some(Component {
                net: None,
                layer: None,
                kind: ComponentKind::Plug,
                is_external_component: false,
            }));
            self.plugs.insert(component.index, plug);
        }
        self.instances.push(Some(Instance {
            cell: cell_id,
            name: instance_name,
            master_cell: master_cell_id,
            transformation,
            placement_status,
            plugs: plug_ids,
        }));
        Ok(id)
    }

    pub fn get_instance(
        &self,
        cell_id: CellId,
        name: &str,
    ) -> Result<Option<InstanceId>, DatabaseError> {
        self.ensure_alive()?;
        let cell = self.cell(cell_id)?;
        let Some(id) = cell.instance_names.get(name).copied() else {
            return Ok(None);
        };
        let instance = self.instance(id)?;
        if instance.cell != cell_id || instance.name.as_ref() != name {
            return Err(DatabaseError::InvalidInstance);
        }
        Ok(Some(id))
    }

    pub fn get_instances(&self, cell_id: CellId) -> Result<Vec<InstanceId>, DatabaseError> {
        self.ensure_alive()?;
        let cell = self.cell(cell_id)?;
        for id in &cell.instances {
            if self.instance(*id)?.cell != cell_id {
                return Err(DatabaseError::InvalidInstance);
            }
        }
        Ok(cell.instances.clone())
    }

    pub fn get_instance_name(&self, id: InstanceId) -> Result<&str, DatabaseError> {
        self.ensure_alive()?;
        Ok(&self.instance(id)?.name)
    }

    pub fn get_instance_cell(&self, id: InstanceId) -> Result<CellId, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.instance(id)?.cell)
    }

    pub fn get_instance_master_cell(&self, id: InstanceId) -> Result<CellId, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.instance(id)?.master_cell)
    }

    pub fn get_instance_transformation(
        &self,
        id: InstanceId,
    ) -> Result<Transformation, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.instance(id)?.transformation)
    }

    pub fn get_instance_placement_status(
        &self,
        id: InstanceId,
    ) -> Result<PlacementStatus, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.instance(id)?.placement_status)
    }

    pub fn is_instance_unplaced(&self, id: InstanceId) -> Result<bool, DatabaseError> {
        Ok(self.get_instance_placement_status(id)? == PlacementStatus::Unplaced)
    }

    pub fn is_instance_placed(&self, id: InstanceId) -> Result<bool, DatabaseError> {
        Ok(self.get_instance_placement_status(id)? == PlacementStatus::Placed)
    }

    pub fn is_instance_fixed(&self, id: InstanceId) -> Result<bool, DatabaseError> {
        Ok(self.get_instance_placement_status(id)? == PlacementStatus::Fixed)
    }

    pub fn set_instance_name(
        &mut self,
        id: InstanceId,
        name: impl AsRef<str>,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let name = intern_name(name);
        let instance = self.instance(id)?;
        let cell_id = instance.cell;
        let old_name = instance.name.clone();
        let cell = self.cell(cell_id)?;
        if cell.instance_names.get(&old_name) != Some(&id) || !cell.instances.contains(&id) {
            return Err(DatabaseError::InvalidInstance);
        }
        if old_name == name {
            return Ok(());
        }
        if cell.instance_names.contains_key(&name) {
            return Err(DatabaseError::DuplicateInstance);
        }

        {
            let cell = self
                .cells
                .get_mut(cell_id.index)
                .and_then(Option::as_mut)
                .expect("validated instance owner remains present");
            cell.instance_names.remove(&old_name);
            cell.instance_names.insert(Arc::clone(&name), id);
        }
        self.instances
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .expect("validated instance remains present")
            .name = name;
        Ok(())
    }

    pub fn set_instance_transformation(
        &mut self,
        id: InstanceId,
        transformation: Transformation,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.instance_mut(id)?.transformation = transformation;
        Ok(())
    }

    pub fn set_instance_placement_status(
        &mut self,
        id: InstanceId,
        placement_status: PlacementStatus,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.instance_mut(id)?.placement_status = placement_status;
        Ok(())
    }

    pub fn set_instance_master_cell(
        &mut self,
        id: InstanceId,
        master_cell_id: CellId,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.cell(master_cell_id)?;
        let cell_id = self.instance(id)?.cell;
        if self.would_create_hierarchy_cycle(cell_id, master_cell_id)? {
            return Err(DatabaseError::CyclicHierarchy);
        }
        self.rebuild_instance_plugs(id, master_cell_id)
    }

    pub fn destroy_instance(&mut self, id: InstanceId) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let (cell_id, name, plug_seeds) = {
            let instance = self.instance(id)?;
            (
                instance.cell,
                instance.name.clone(),
                instance
                    .plugs
                    .iter()
                    .map(|plug_id| plug_id.component_id())
                    .collect::<Vec<_>>(),
            )
        };
        let cell = self.cell(cell_id)?;
        if cell.instance_names.get(&name) != Some(&id) || !cell.instances.contains(&id) {
            return Err(DatabaseError::InvalidInstance);
        }
        self.destroy_components(&plug_seeds);
        self.instances[id.index] = None;
        self.cell_mut(cell_id).map(|owner| {
            owner.instances.retain(|candidate| *candidate != id);
            owner.instance_names.remove(&name);
        })
    }

    pub fn get_instance_abutment_box(&self, id: InstanceId) -> Result<HardwareBox, DatabaseError> {
        self.ensure_alive()?;
        let instance = self.instance(id)?;
        let master = self.cell(instance.master_cell)?;
        instance
            .transformation
            .get_box(&master.abutment_box)
            .map_err(|TransformationError::ArithmeticOverflow| DatabaseError::ArithmeticOverflow)
    }

    pub fn get_instance_bounding_box(&self, id: InstanceId) -> Result<HardwareBox, DatabaseError> {
        self.ensure_alive()?;
        let instance = self.instance(id)?;
        let master_cell = instance.master_cell;
        let transformation = instance.transformation;
        let master_bounds = self.get_bounding_box(master_cell)?;
        transformation
            .get_box(&master_bounds)
            .map_err(|TransformationError::ArithmeticOverflow| DatabaseError::ArithmeticOverflow)
    }

    pub fn create_net(
        &mut self,
        cell_id: CellId,
        name: impl AsRef<str>,
    ) -> Result<NetId, DatabaseError> {
        self.ensure_alive()?;
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let name = intern_name(name);
        let id = NetId {
            database: self.id,
            index: self.nets.len(),
        };
        {
            let cell = self.cell_mut(cell_id)?;
            if cell.net_names.contains_key(&name) || cell.net_aliases.contains_key(&name) {
                return Err(DatabaseError::DuplicateNet);
            }
            cell.nets.push(id);
            cell.net_names.insert(name.clone(), id);
        }
        self.nets.push(Some(Net {
            cell: cell_id,
            name,
            arity: 1,
            is_global: false,
            is_external: false,
            is_automatic: false,
            net_type: NetType::Logical,
            direction: NetDirection::Undefined,
            position: Point::default(),
            components: Vec::new(),
        }));
        Ok(id)
    }

    pub fn get_net(&self, cell_id: CellId, name: &str) -> Result<Option<NetId>, DatabaseError> {
        self.ensure_alive()?;
        let cell = self.cell(cell_id)?;
        Ok(cell
            .net_names
            .get(name)
            .or_else(|| cell.net_aliases.get(name))
            .copied())
    }

    pub fn get_nets(&self, cell_id: CellId) -> Result<Vec<NetId>, DatabaseError> {
        self.ensure_alive()?;
        let mut nets = self.cell(cell_id)?.nets.clone();
        nets.reverse();
        Ok(nets)
    }

    pub fn get_external_nets(&self, cell_id: CellId) -> Result<Vec<NetId>, DatabaseError> {
        self.get_filtered_nets(cell_id, |net| net.is_external)
    }

    pub fn get_internal_nets(&self, cell_id: CellId) -> Result<Vec<NetId>, DatabaseError> {
        self.get_filtered_nets(cell_id, |net| !net.is_external)
    }

    pub fn get_global_nets(&self, cell_id: CellId) -> Result<Vec<NetId>, DatabaseError> {
        self.get_filtered_nets(cell_id, |net| net.is_global)
    }

    pub fn get_clock_nets(&self, cell_id: CellId) -> Result<Vec<NetId>, DatabaseError> {
        self.get_filtered_nets(cell_id, |net| net.net_type == NetType::Clock)
    }

    pub fn get_supply_nets(&self, cell_id: CellId) -> Result<Vec<NetId>, DatabaseError> {
        self.get_filtered_nets(cell_id, |net| {
            matches!(net.net_type, NetType::Power | NetType::Ground)
        })
    }

    pub fn get_power_nets(&self, cell_id: CellId) -> Result<Vec<NetId>, DatabaseError> {
        self.get_filtered_nets(cell_id, |net| net.net_type == NetType::Power)
    }

    pub fn get_ground_nets(&self, cell_id: CellId) -> Result<Vec<NetId>, DatabaseError> {
        self.get_filtered_nets(cell_id, |net| net.net_type == NetType::Ground)
    }

    fn get_filtered_nets(
        &self,
        cell_id: CellId,
        filter: impl Fn(&Net) -> bool,
    ) -> Result<Vec<NetId>, DatabaseError> {
        self.ensure_alive()?;
        self.cell(cell_id)
            .and_then(|cell| self.filtered_nets(cell, filter))
    }

    fn filtered_nets(
        &self,
        cell: &Cell,
        filter: impl Fn(&Net) -> bool,
    ) -> Result<Vec<NetId>, DatabaseError> {
        let mut filtered = Vec::new();
        for net_id in cell.nets.iter().rev() {
            if filter(self.net(*net_id)?) {
                filtered.push(*net_id);
            }
        }
        Ok(filtered)
    }

    pub fn get_net_name(&self, id: NetId) -> Result<&str, DatabaseError> {
        self.ensure_alive()?;
        Ok(&self.net(id)?.name)
    }

    pub fn get_net_aliases(&self, id: NetId) -> Result<Vec<String>, DatabaseError> {
        self.ensure_alive()?;
        let net = self.net(id)?;
        let cell = self.cell(net.cell)?;
        let mut aliases: Vec<_> = cell
            .net_aliases
            .iter()
            .filter(|(_, alias_net)| **alias_net == id)
            .map(|(name, _)| name.to_string())
            .collect();
        aliases.sort();
        Ok(aliases)
    }

    pub fn has_net_alias(&self, id: NetId, name: &str) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        let net = self.net(id)?;
        if net.name.as_ref() == name {
            return Ok(true);
        }
        Ok(self.cell(net.cell)?.net_aliases.get(name) == Some(&id))
    }

    /// Returns the union of all component bounding boxes on a net, or an empty box when it has
    /// no components.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidNet`],
    /// [`DatabaseError::InvalidComponent`] for a corrupt component link, or
    /// [`DatabaseError::ArithmeticOverflow`].
    pub fn get_net_bounding_box(&self, id: NetId) -> Result<HardwareBox, DatabaseError> {
        self.ensure_alive()?;
        let mut bounding_box = HardwareBox::empty();
        for component_id in &self.net(id)?.components {
            let component_box = self.component_bounding_box(*component_id)?;
            if bounding_box.is_empty() {
                bounding_box = component_box;
            } else {
                bounding_box = bounding_box.get_union(&component_box);
            }
        }
        Ok(bounding_box)
    }

    /// Returns a net's components in insertion order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidNet`].
    pub fn get_net_components(&self, id: NetId) -> Result<Vec<ComponentId>, DatabaseError> {
        self.ensure_alive()?;
        self.net(id).map(|net| net.components.clone())
    }

    /// Returns the components an external net exposes, in net insertion order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], or [`DatabaseError::InvalidNet`] for a stale or
    /// foreign net, and [`DatabaseError::NotExternalNet`] when the net is internal.
    pub fn get_net_external_components(
        &self,
        id: NetId,
    ) -> Result<Vec<ComponentId>, DatabaseError> {
        self.ensure_alive()?;
        let net = self.net(id)?;
        if !net.is_external {
            return Err(DatabaseError::NotExternalNet);
        }
        net.components
            .iter()
            .map(|&component_id| {
                self.component(component_id)
                    .map(|component| (component_id, component.is_external_component))
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|flagged| {
                flagged
                    .into_iter()
                    .filter(|(_, is_external)| *is_external)
                    .map(|(component_id, _)| component_id)
                    .collect()
            })
    }

    /// Returns whether a component is marked external on a net that is itself external
    /// (`NetExternalComponents::isExternal`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], or [`DatabaseError::InvalidComponent`] for a stale,
    /// foreign, or net-detached component (upstream dereferences a null net for the latter).
    pub fn is_external_component(&self, id: ComponentId) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        let component = self.component(id)?;
        let net_id = component.net.ok_or(DatabaseError::InvalidComponent)?;
        Ok(self.net(net_id)?.is_external && component.is_external_component)
    }

    /// Marks or unmarks a component as one of its net's external components.
    ///
    /// Clearing the mark always succeeds, even for a component detached from every net.
    /// Components that move to another net or are destroyed leave their former net's external
    /// components.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], or [`DatabaseError::InvalidComponent`] for a stale
    /// or foreign component. Marking also returns [`DatabaseError::InvalidComponent`] for a
    /// component not attached to a net, and [`DatabaseError::NotExternalNet`] when the component's
    /// net is internal.
    pub fn set_external_component(
        &mut self,
        id: ComponentId,
        is_external_component: bool,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        if is_external_component {
            let is_external_net = self
                .component(id)?
                .net
                .ok_or(DatabaseError::InvalidComponent)
                .and_then(|net_id| self.net(net_id))?
                .is_external;
            if !is_external_net {
                return Err(DatabaseError::NotExternalNet);
            }
        }
        self.component_mut(id)?.is_external_component = is_external_component;
        Ok(())
    }

    pub fn create_contact(
        &mut self,
        net_id: NetId,
        layer_id: BasicLayerId,
        x: Unit,
        y: Unit,
        width: Unit,
        height: Unit,
    ) -> Result<ContactId, DatabaseError> {
        let id = self.add_component(
            net_id,
            layer_id,
            ComponentKind::Contact,
            width >= 0 && height >= 0,
        )?;
        self.contacts.insert(
            id.index,
            Contact {
                position: Point::new(x, y),
                width,
                height,
            },
        );
        Ok(ContactId {
            database: id.database,
            index: id.index,
        })
    }

    pub fn get_contact_position(&self, id: ContactId) -> Result<Point, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.contact(id)?.position)
    }

    pub fn get_contact_width(&self, id: ContactId) -> Result<Unit, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.contact(id)?.width)
    }

    pub fn get_contact_height(&self, id: ContactId) -> Result<Unit, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.contact(id)?.height)
    }

    pub fn set_contact_position(
        &mut self,
        id: ContactId,
        position: Point,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.contact_mut(id)?.position = position;
        Ok(())
    }

    pub fn set_contact_sizes(
        &mut self,
        id: ContactId,
        width: Unit,
        height: Unit,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        if width < 0 || height < 0 {
            return Err(DatabaseError::InvalidGeometry);
        }
        let contact = self.contact_mut(id)?;
        contact.width = width;
        contact.height = height;
        Ok(())
    }

    pub fn destroy_contact(&mut self, id: ContactId) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.destroy_component_tree(id.component_id())
    }

    pub fn is_net_deep(&self, id: NetId) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        self.net(id)?;
        Ok(false)
    }

    pub fn set_net_name(&mut self, id: NetId, name: impl AsRef<str>) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let name = intern_name(name);
        if id.database != self.id {
            return Err(DatabaseError::InvalidNet);
        }

        let (cells, nets) = (&mut self.cells, &mut self.nets);
        let net = nets
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidNet)?;
        let cell_id = net.cell;
        if cell_id.database != self.id {
            return Err(DatabaseError::InvalidCell);
        }
        let cell = cells
            .get_mut(cell_id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidCell)?;
        if net.name == name {
            return Ok(());
        }
        let swap_alias = cell.net_aliases.get(&name) == Some(&id);
        if !swap_alias
            && (cell.net_names.contains_key(&name) || cell.net_aliases.contains_key(&name))
        {
            return Err(DatabaseError::DuplicateNet);
        }
        if swap_alias {
            cell.net_aliases.remove(&name);
        }
        cell.net_names.remove(&net.name);
        cell.net_names.insert(name.clone(), id);
        if swap_alias {
            cell.net_aliases.insert(net.name.clone(), id);
        }
        net.name = name;
        Ok(())
    }

    pub fn add_net_alias(
        &mut self,
        id: NetId,
        name: impl AsRef<str>,
    ) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        let name = intern_name(name.as_ref());
        let (cell_id, current_name) = {
            let net = self.net(id)?;
            (net.cell, net.name.clone())
        };
        let cell = self.cell_mut(cell_id)?;
        if current_name == name || cell.net_aliases.get(&name) == Some(&id) {
            return Ok(true);
        }
        if cell.net_names.contains_key(&name) || cell.net_aliases.contains_key(&name) {
            return Ok(false);
        }
        cell.net_aliases.insert(name, id);
        Ok(true)
    }

    pub fn remove_net_alias(&mut self, id: NetId, name: &str) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        let cell_id = self.net(id)?.cell;
        let cell = self.cell_mut(cell_id)?;
        if cell.net_aliases.get(name) == Some(&id) {
            cell.net_aliases.remove(name);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn get_net_cell(&self, id: NetId) -> Result<CellId, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.net(id)?.cell)
    }

    pub fn get_net_arity(&self, id: NetId) -> Result<u32, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.net(id)?.arity)
    }

    pub fn set_net_arity(&mut self, id: NetId, arity: u32) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.net_mut(id)?.arity = arity;
        Ok(())
    }

    pub fn is_net_global(&self, id: NetId) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.net(id)?.is_global)
    }

    pub fn set_net_global(&mut self, id: NetId, is_global: bool) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.net_mut(id)?.is_global = is_global;
        Ok(())
    }

    pub fn is_net_external(&self, id: NetId) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.net(id)?.is_external)
    }

    pub fn set_net_external(&mut self, id: NetId, is_external: bool) -> Result<(), DatabaseError> {
        self.set_net_external_with_plugs(id, is_external)
    }

    pub fn is_net_automatic(&self, id: NetId) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.net(id)?.is_automatic)
    }

    pub fn set_net_automatic(
        &mut self,
        id: NetId,
        is_automatic: bool,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.net_mut(id)?.is_automatic = is_automatic;
        Ok(())
    }

    pub fn get_net_type(&self, id: NetId) -> Result<NetType, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.net(id)?.net_type)
    }

    pub fn set_net_type(&mut self, id: NetId, code: i32) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.net_mut(id)?.net_type = NetType::from_python_set_type(code);
        Ok(())
    }

    pub fn get_net_position(&self, id: NetId) -> Result<Point, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.net(id)?.position)
    }

    pub fn get_net_x(&self, id: NetId) -> Result<Unit, DatabaseError> {
        Ok(self.get_net_position(id)?.get_x())
    }

    pub fn get_net_y(&self, id: NetId) -> Result<Unit, DatabaseError> {
        Ok(self.get_net_position(id)?.get_y())
    }

    pub fn set_net_position(&mut self, id: NetId, position: Point) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.net_mut(id)?.position = position;
        Ok(())
    }

    pub fn get_net_direction(&self, id: NetId) -> Result<NetDirection, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.net(id)?.direction)
    }

    pub fn set_net_direction(&mut self, id: NetId, code: i32) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.net_mut(id)?.direction = NetDirection::from_python_set_direction(code);
        Ok(())
    }

    pub fn is_net_logical(&self, id: NetId) -> Result<bool, DatabaseError> {
        Ok(self.get_net_type(id)? == NetType::Logical)
    }

    pub fn is_net_clock(&self, id: NetId) -> Result<bool, DatabaseError> {
        Ok(self.get_net_type(id)? == NetType::Clock)
    }

    pub fn is_net_power(&self, id: NetId) -> Result<bool, DatabaseError> {
        Ok(self.get_net_type(id)? == NetType::Power)
    }

    pub fn is_net_ground(&self, id: NetId) -> Result<bool, DatabaseError> {
        Ok(self.get_net_type(id)? == NetType::Ground)
    }

    pub fn is_net_blockage(&self, id: NetId) -> Result<bool, DatabaseError> {
        Ok(self.get_net_type(id)? == NetType::Blockage)
    }

    pub fn is_net_fused(&self, id: NetId) -> Result<bool, DatabaseError> {
        Ok(self.get_net_type(id)? == NetType::Fused)
    }

    pub fn is_net_supply(&self, id: NetId) -> Result<bool, DatabaseError> {
        let net_type = self.get_net_type(id)?;
        Ok(matches!(net_type, NetType::Power | NetType::Ground))
    }

    pub fn set_cell_name(
        &mut self,
        id: CellId,
        name: impl AsRef<str>,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let name = intern_name(name);
        if id.database != self.id {
            return Err(DatabaseError::InvalidCell);
        }

        let (libraries, cells) = (&mut self.libraries, &mut self.cells);
        let cell = cells
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidCell)?;
        let library_id = cell.library;
        if library_id.database != self.id {
            return Err(DatabaseError::InvalidLibrary);
        }
        let library = libraries
            .get_mut(library_id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidLibrary)?;

        if cell.name != name {
            if library.cell_names.contains_key(&name) {
                return Err(DatabaseError::DuplicateCell);
            }
            library.cell_names.remove(&cell.name);
            library.cell_names.insert(Arc::clone(&name), id);
            cell.name = name;
        }
        Ok(())
    }

    pub fn get_abutment_box(&self, id: CellId) -> Result<HardwareBox, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.cell(id)?.abutment_box)
    }

    pub fn get_bounding_box(&self, id: CellId) -> Result<HardwareBox, DatabaseError> {
        self.ensure_alive()?;
        let cell = self.cell(id)?;
        let mut bounds = cell.abutment_box;
        let nets = cell.nets.clone();
        let instances = cell.instances.clone();

        for net_id in nets {
            let net = self.net(net_id)?;
            if net.cell != id {
                return Err(DatabaseError::InvalidNet);
            }
            for component_id in &net.components {
                let component = self.component(*component_id)?;
                if component.net != Some(net_id) {
                    return Err(DatabaseError::InvalidComponent);
                }
                bounds.merge_box(&self.component_bounding_box(*component_id)?);
            }
        }
        for instance_id in instances {
            let instance = self.instance(instance_id)?;
            if instance.cell != id {
                return Err(DatabaseError::InvalidInstance);
            }
            bounds.merge_box(&self.get_instance_bounding_box(instance_id)?);
        }
        Ok(bounds)
    }

    pub fn set_abutment_box(
        &mut self,
        id: CellId,
        abutment_box: HardwareBox,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.cell_mut(id)?.abutment_box = abutment_box;
        Ok(())
    }

    pub fn destroy_cell(&mut self, id: CellId) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let (library_id, name, nets, owned_instances) = {
            let cell = self.cell(id)?;
            (
                cell.library,
                cell.name.clone(),
                cell.nets.clone(),
                cell.instances.clone(),
            )
        };
        let mut instances_to_destroy = owned_instances;
        for (index, instance) in self.instances.iter().enumerate() {
            if instance
                .as_ref()
                .is_some_and(|instance| instance.master_cell == id)
            {
                let instance_id = InstanceId {
                    database: self.id,
                    index,
                };
                if !instances_to_destroy.contains(&instance_id) {
                    instances_to_destroy.push(instance_id);
                }
            }
        }
        for instance_id in instances_to_destroy {
            self.destroy_instance(instance_id)?;
        }
        for net_id in nets {
            self.destroy_net(net_id)?;
        }
        let library = self.library_mut(library_id)?;
        library.cells.retain(|candidate| *candidate != id);
        library.cell_names.remove(&name);
        self.cells[id.index] = None;
        Ok(())
    }

    pub fn destroy_net(&mut self, id: NetId) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let (cell_id, name, component_seeds) = self.net_destruction_seeds(id)?;
        let owner_cell = self.cell(cell_id)?;
        if owner_cell.net_names.get(&name) != Some(&id) || !owner_cell.nets.contains(&id) {
            return Err(DatabaseError::InvalidNet);
        }
        for component in self.components.iter_mut().flatten() {
            if component.net == Some(id) && component.kind == ComponentKind::Plug {
                component.net = None;
            }
        }
        self.destroy_components(&component_seeds);

        let cell = self.cell_mut(cell_id)?;
        cell.nets.retain(|candidate| *candidate != id);
        cell.net_names.remove(&name);
        cell.net_aliases.retain(|_, alias_net| *alias_net != id);
        self.nets[id.index] = None;
        Ok(())
    }

    fn net_destruction_seeds(
        &self,
        id: NetId,
    ) -> Result<(CellId, InternedName, Vec<ComponentId>), DatabaseError> {
        self.net(id).and_then(|net| {
            net.components
                .iter()
                .map(|component_id| {
                    self.component(*component_id)
                        .map(|component| (*component_id, component.kind))
                })
                .collect::<Result<Vec<_>, _>>()
                .and_then(|members| {
                    self.master_plug_components(id).map(|master_plugs| {
                        let mut seeds: Vec<ComponentId> = members
                            .into_iter()
                            .filter(|(_, kind)| *kind != ComponentKind::Plug)
                            .map(|(component_id, _)| component_id)
                            .collect();
                        seeds.extend(master_plugs);
                        (net.cell, net.name.clone(), seeds)
                    })
                })
        })
    }

    pub fn destroy_library(&mut self, id: LibraryId) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let (parent, name, children, cells) = {
            let library = self.library(id)?;
            (
                library.parent,
                library.name.clone(),
                library.children.clone(),
                library.cells.clone(),
            )
        };

        for cell_id in cells {
            self.destroy_cell(cell_id)?;
        }
        for child_id in children {
            self.destroy_library(child_id)?;
        }

        if let Some(parent_id) = parent {
            let parent = self.library_mut(parent_id)?;
            parent.children.retain(|candidate| *candidate != id);
            parent.child_names.remove(&name);
        } else {
            self.root_library = None;
        }
        self.libraries[id.index] = None;
        Ok(())
    }

    /// Creates the database's single technology. Hurricane allows only one per database.
    pub fn create_technology(
        &mut self,
        name: impl AsRef<str>,
    ) -> Result<TechnologyId, DatabaseError> {
        self.ensure_alive()?;
        if self.technology.is_some() {
            return Err(DatabaseError::TechnologyAlreadyExists);
        }
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let name = intern_name(name);
        let id = TechnologyId {
            database: self.id,
            index: self.technologies.len(),
        };
        self.technologies.push(Some(Technology {
            name,
            basic_layers: Vec::new(),
            basic_layer_names: HashMap::new(),
            layer_aliases: HashMap::new(),
        }));
        self.technology = Some(id);
        Ok(id)
    }

    pub fn get_technology(&self) -> Result<Option<TechnologyId>, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.technology)
    }

    pub fn get_technology_name(&self, id: TechnologyId) -> Result<&str, DatabaseError> {
        self.ensure_alive()?;
        Ok(&self.technology(id)?.name)
    }

    /// Returns the database owning `id`, mirroring `Technology::getDataBase()`.
    ///
    /// Upstream returns the stored `_dataBase` pointer, which is never null for a live
    /// technology; Rust validates the handle and returns this database.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidTechnology`] if the technology handle is stale or foreign.
    pub fn get_technology_database(&self, id: TechnologyId) -> Result<&Self, DatabaseError> {
        self.ensure_alive()?;
        self.technology(id)?;
        Ok(self)
    }

    pub fn set_technology_name(
        &mut self,
        id: TechnologyId,
        name: impl AsRef<str>,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let technology = self.technology_mut(id)?;
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        technology.name = intern_name(name);
        Ok(())
    }

    pub fn destroy_technology(&mut self, id: TechnologyId) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let basic_layers = self.technology(id)?.basic_layers.clone();
        for layer_id in basic_layers {
            self.basic_layers[layer_id.index] = None;
        }
        self.technologies[id.index] = None;
        self.technology = None;
        Ok(())
    }

    pub fn create_basic_layer(
        &mut self,
        technology_id: TechnologyId,
        name: impl AsRef<str>,
        material: Material,
        minimal_size: Unit,
        minimal_spacing: Unit,
    ) -> Result<BasicLayerId, DatabaseError> {
        self.ensure_alive()?;
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let name = intern_name(name);
        let (mask, mask_index) = {
            let technology = self.technology(technology_id)?;
            if technology.find_layer(&name).is_some() {
                return Err(DatabaseError::DuplicateBasicLayer);
            }

            let mut used_mask = 0_u64;
            for layer_id in &technology.basic_layers {
                used_mask |= self.basic_layer(*layer_id)?.mask;
            }
            let mask_index = (!used_mask).trailing_zeros();
            let mask = 1_u64
                .checked_shl(mask_index)
                .ok_or(DatabaseError::BasicLayerMaskExhausted)?;
            (mask, mask_index as usize)
        };
        let id = BasicLayerId {
            database: self.id,
            index: self.basic_layers.len(),
        };
        {
            let technology = self.technology_mut(technology_id)?;
            technology.basic_layers.insert(mask_index, id);
            technology.basic_layer_names.insert(Arc::clone(&name), id);
        }
        self.basic_layers.push(Some(BasicLayer {
            technology: technology_id,
            name,
            material,
            mask,
            minimal_size,
            minimal_spacing,
            gds2_layer: 0,
            gds2_datatype: 0,
            real_name: "<not associated>".to_owned(),
            blockage_layer: None,
            is_blockage: false,
            routing_layer: None,
        }));
        Ok(id)
    }

    /// Returns the basic layer named `name`, resolving layer aliases added with
    /// [`DataBase::add_layer_alias`] after real layer names.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidTechnology`] if the technology handle is stale or foreign.
    pub fn get_basic_layer(
        &self,
        technology_id: TechnologyId,
        name: &str,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.technology(technology_id)?.find_layer(name))
    }

    /// Ports `Technology::getLayer(Name)`: resolves a real layer name first, then a layer alias.
    ///
    /// Only basic layers are modeled, so the result equals [`DataBase::get_basic_layer`]. The
    /// return type is expected to widen to a layer-kind handle once other layer types are ported.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidTechnology`] if the technology handle is stale or foreign.
    pub fn get_layer(
        &self,
        technology_id: TechnologyId,
        name: &str,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.get_basic_layer(technology_id, name)
    }

    /// Ports `Technology::addLayerAlias(reference, alias)`.
    ///
    /// Returns `Ok(true)` when `alias` now resolves to the layer that `reference` (a layer name or
    /// an existing alias) resolves to. Returns `Ok(false)`, leaving the technology unchanged, when
    /// `alias` already names a layer or alias, or when `reference` resolves to nothing; upstream
    /// reports these two cases only on `cerr`. Aliases are dropped with their target layer.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidTechnology`] if the technology handle is stale or foreign.
    pub fn add_layer_alias(
        &mut self,
        technology_id: TechnologyId,
        reference: &str,
        alias: &str,
    ) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        let technology = self.technology_mut(technology_id)?;
        if technology.find_layer(alias).is_some() {
            return Ok(false);
        }
        let Some(target) = technology.find_layer(reference) else {
            return Ok(false);
        };
        technology.layer_aliases.insert(intern_name(alias), target);
        Ok(true)
    }

    /// Returns this technology's basic layers in ascending layer-mask order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidTechnology`] if the technology handle is stale or foreign.
    pub fn get_basic_layers(
        &self,
        technology_id: TechnologyId,
    ) -> Result<Vec<BasicLayerId>, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.technology(technology_id)?.basic_layers.clone())
    }

    /// Returns the basic layers whose assigned `u64` masks intersect `mask`.
    ///
    /// Filtering preserves ascending layer-mask order. The `u64` argument represents Hurricane's
    /// 64-bit `Layer::Mask`; a zero mask returns no layers.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidTechnology`] if the technology handle is stale or foreign.
    pub fn get_basic_layers_by_mask(
        &self,
        technology_id: TechnologyId,
        mask: u64,
    ) -> Result<Vec<BasicLayerId>, DatabaseError> {
        self.ensure_alive()?;
        let technology = self.technology(technology_id)?;
        let mut matching_layers = Vec::new();
        for layer_id in &technology.basic_layers {
            if (self.basic_layer(*layer_id)?.mask & mask) != 0 {
                matching_layers.push(*layer_id);
            }
        }
        Ok(matching_layers)
    }

    /// Returns the zero-based metal layer in ascending mask order, if present.
    ///
    /// Only basic layers are represented; symbolic and other layer types are not modeled.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] for a destroyed database,
    /// [`DatabaseError::InvalidTechnology`] for a stale or foreign technology, or
    /// [`DatabaseError::InvalidBasicLayer`] for an inconsistent layer handle.
    pub fn get_nth_metal(
        &self,
        technology_id: TechnologyId,
        index: u32,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.nth_layer_by_material(technology_id, index, Material::Metal)
    }

    /// Returns the zero-based cut layer in ascending mask order, if present.
    ///
    /// Only basic layers are represented; symbolic and other layer types are not modeled.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] for a destroyed database,
    /// [`DatabaseError::InvalidTechnology`] for a stale or foreign technology, or
    /// [`DatabaseError::InvalidBasicLayer`] for an inconsistent layer handle.
    pub fn get_nth_cut(
        &self,
        technology_id: TechnologyId,
        index: u32,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.nth_layer_by_material(technology_id, index, Material::Cut)
    }

    fn nth_layer_by_material(
        &self,
        technology_id: TechnologyId,
        index: u32,
        material: Material,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.ensure_alive()?;
        let technology = self.technology(technology_id)?;
        let mut matching_index = 0_u32;
        for layer_id in &technology.basic_layers {
            if self.basic_layer(*layer_id)?.material == material {
                if matching_index == index {
                    return Ok(Some(*layer_id));
                }
                matching_index += 1;
            }
        }
        Ok(None)
    }

    /// Returns the nearest metal layer above `layer_id` in mask order, if any.
    ///
    /// Mirrors `Technology::getMetalAbove` for basic layers.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] for a destroyed database,
    /// [`DatabaseError::InvalidTechnology`] for a stale or foreign technology, or
    /// [`DatabaseError::InvalidBasicLayer`] for a stale layer or one outside `technology_id`.
    pub fn get_metal_above(
        &self,
        technology_id: TechnologyId,
        layer_id: BasicLayerId,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.adjacent_layer(technology_id, layer_id, Material::Metal, LayerSide::Above)
    }

    /// Returns the nearest metal layer below `layer_id` in mask order, if any.
    ///
    /// Mirrors `Technology::getMetalBelow`, including its loop bound: the lowest-mask layer of
    /// the technology is never returned.
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_metal_above`].
    pub fn get_metal_below(
        &self,
        technology_id: TechnologyId,
        layer_id: BasicLayerId,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.adjacent_layer(technology_id, layer_id, Material::Metal, LayerSide::Below)
    }

    /// Returns the nearest cut layer above `layer_id` in mask order, if any.
    ///
    /// Mirrors `Technology::getCutAbove` for basic layers.
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_metal_above`].
    pub fn get_cut_above(
        &self,
        technology_id: TechnologyId,
        layer_id: BasicLayerId,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.adjacent_layer(technology_id, layer_id, Material::Cut, LayerSide::Above)
    }

    /// Returns the nearest cut layer below `layer_id` in mask order, if any.
    ///
    /// Mirrors `Technology::getCutBelow`, including its loop bound: the lowest-mask layer of the
    /// technology is never returned.
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_metal_above`].
    pub fn get_cut_below(
        &self,
        technology_id: TechnologyId,
        layer_id: BasicLayerId,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.adjacent_layer(technology_id, layer_id, Material::Cut, LayerSide::Below)
    }

    /// Ports `Technology::getViaBetween(metal1, metal2)` for basic layers.
    ///
    /// Returns `layer1` when both arguments are the same layer. Otherwise upstream looks up the
    /// layer whose mask is the union of both masks and the cut below the upper one. Composite
    /// masks belong to non-basic layer types, which are not modeled; each basic layer here owns a
    /// single mask bit, so distinct layers return `None`.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed,
    /// [`DatabaseError::InvalidTechnology`] if the technology handle is stale or foreign, or
    /// [`DatabaseError::InvalidBasicLayer`] if either layer handle is stale, foreign, or outside
    /// `technology_id`.
    pub fn get_via_between(
        &self,
        technology_id: TechnologyId,
        layer1: BasicLayerId,
        layer2: BasicLayerId,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.ensure_alive()?;
        let layers = &self.technology(technology_id)?.basic_layers;
        for layer_id in [layer1, layer2] {
            if !layers.contains(&layer_id) {
                return Err(DatabaseError::InvalidBasicLayer);
            }
        }
        if layer1 == layer2 {
            return Ok(Some(layer1));
        }
        Ok(None)
    }

    fn adjacent_layer(
        &self,
        technology_id: TechnologyId,
        layer_id: BasicLayerId,
        material: Material,
        side: LayerSide,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.ensure_alive()?;
        let layers = &self.technology(technology_id)?.basic_layers;
        let position = layers
            .iter()
            .position(|candidate| *candidate == layer_id)
            .ok_or(DatabaseError::InvalidBasicLayer)?;
        // `basic_layers` is kept in ascending mask order, like upstream's mask multimap.
        // Upstream's downward loop stops at `begin()` without examining it.
        let candidates: Vec<&BasicLayerId> = match side {
            LayerSide::Above => layers.iter().skip(position + 1).collect(),
            LayerSide::Below => layers.iter().take(position).skip(1).rev().collect(),
        };
        for candidate in candidates {
            if self.basic_layer(*candidate)?.material == material {
                return Ok(Some(*candidate));
            }
        }
        Ok(None)
    }

    /// Reports whether a basic layer is metal in the given technology.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed,
    /// [`DatabaseError::InvalidTechnology`] if the technology handle is stale or foreign, or
    /// [`DatabaseError::InvalidBasicLayer`] if the layer handle is stale or foreign.
    pub fn is_metal(
        &self,
        technology_id: TechnologyId,
        layer_id: BasicLayerId,
    ) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        self.technology(technology_id)?;
        let layer = self.basic_layer(layer_id)?;
        Ok(layer.material == Material::Metal)
    }

    pub fn get_basic_layer_name(&self, id: BasicLayerId) -> Result<&str, DatabaseError> {
        self.ensure_alive()?;
        Ok(&self.basic_layer(id)?.name)
    }

    pub fn get_basic_layer_technology(
        &self,
        id: BasicLayerId,
    ) -> Result<TechnologyId, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.basic_layer(id)?.technology)
    }

    pub fn get_basic_layer_material(&self, id: BasicLayerId) -> Result<Material, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.basic_layer(id)?.material)
    }

    /// Returns this basic layer's associated blockage layer.
    ///
    /// An unset association is returned as `None`. The stored target is checked for liveness and
    /// ownership by the same technology.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed,
    /// [`DatabaseError::InvalidTechnology`] if the source layer's technology is invalid, or
    /// [`DatabaseError::InvalidBasicLayer`] if the source or associated layer is stale, foreign,
    /// or not owned by the source layer's technology.
    pub fn get_basic_layer_blockage_layer(
        &self,
        id: BasicLayerId,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.ensure_alive()?;
        let blockage_layer_id = self.basic_layer(id)?.blockage_layer;
        self.validate_basic_layer_link(id, blockage_layer_id)
    }

    /// Returns whether the layer has been marked as a blockage.
    ///
    /// # Errors
    /// Returns [`DatabaseError::Destroyed`] for a destroyed database or
    /// [`DatabaseError::InvalidBasicLayer`] for a stale or foreign layer.
    pub fn is_basic_layer_blockage(&self, id: BasicLayerId) -> Result<bool, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.basic_layer(id)?.is_blockage)
    }

    /// Returns the recorded routing layer, if present and still valid.
    ///
    /// # Errors
    /// Returns [`DatabaseError::Destroyed`] for a destroyed database,
    /// [`DatabaseError::InvalidTechnology`] for an invalid technology, or
    /// [`DatabaseError::InvalidBasicLayer`] for an invalid layer or association.
    pub fn get_basic_layer_routing_layer(
        &self,
        id: BasicLayerId,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.ensure_alive()?;
        let routing_layer_id = self.basic_layer(id)?.routing_layer;
        self.validate_basic_layer_link(id, routing_layer_id)
    }

    fn validate_basic_layer_link(
        &self,
        id: BasicLayerId,
        link: Option<BasicLayerId>,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        let technology_id = self.basic_layer(id)?.technology;
        let technology = self.technology(technology_id)?;
        if !technology.basic_layers.contains(&id) {
            return Err(DatabaseError::InvalidBasicLayer);
        }
        if let Some(linked_id) = link {
            let linked = self.basic_layer(linked_id)?;
            if linked.technology != technology_id || !technology.basic_layers.contains(&linked_id) {
                return Err(DatabaseError::InvalidBasicLayer);
            }
        }
        Ok(link)
    }

    /// Associates a blockage layer with this basic layer (Hurricane `setBlockageLayer`).
    ///
    /// The target must be a live layer owned by the same technology. As in Hurricane, setting the
    /// association also marks the target as a blockage layer and records this layer as its routing
    /// layer. The active Python binding takes a `BasicLayer` argument; this Rust API therefore does
    /// not use `None` to clear the association.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed,
    /// [`DatabaseError::InvalidTechnology`] if the source layer's technology is invalid, or
    /// [`DatabaseError::InvalidBasicLayer`] if either handle is stale, foreign, or not owned by the
    /// same technology.
    pub fn set_basic_layer_blockage_layer(
        &mut self,
        id: BasicLayerId,
        blockage_layer_id: BasicLayerId,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let technology_id = self.basic_layer(id)?.technology;
        let blockage_technology_id = self.basic_layer(blockage_layer_id)?.technology;
        if technology_id != blockage_technology_id {
            return Err(DatabaseError::InvalidBasicLayer);
        }
        let belongs_to_technology = {
            let technology = self.technology(technology_id)?;
            technology.basic_layers.contains(&id)
                && technology.basic_layers.contains(&blockage_layer_id)
        };
        if !belongs_to_technology {
            return Err(DatabaseError::InvalidBasicLayer);
        }

        self.basic_layer_mut(id)?.blockage_layer = Some(blockage_layer_id);
        let blockage_layer = self.basic_layer_mut(blockage_layer_id)?;
        blockage_layer.is_blockage = true;
        blockage_layer.routing_layer = Some(id);
        Ok(())
    }

    pub fn get_basic_layer_minimal_size(&self, id: BasicLayerId) -> Result<Unit, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.basic_layer(id)?.minimal_size)
    }

    pub fn get_basic_layer_minimal_spacing(&self, id: BasicLayerId) -> Result<Unit, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.basic_layer(id)?.minimal_spacing)
    }

    /// Returns the GDSII layer number associated with a basic layer.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidBasicLayer`] if the layer handle is stale or foreign.
    pub fn get_basic_layer_gds2_layer(&self, id: BasicLayerId) -> Result<u32, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.basic_layer(id)?.gds2_layer)
    }

    /// Sets the GDSII layer number associated with a basic layer.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidBasicLayer`] if the layer handle is stale or foreign.
    pub fn set_basic_layer_gds2_layer(
        &mut self,
        id: BasicLayerId,
        gds2_layer: u32,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.basic_layer_mut(id)?.gds2_layer = gds2_layer;
        Ok(())
    }

    /// Returns the GDSII datatype associated with a basic layer.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidBasicLayer`] if the layer handle is stale or foreign.
    pub fn get_basic_layer_gds2_datatype(&self, id: BasicLayerId) -> Result<u32, DatabaseError> {
        self.ensure_alive()?;
        Ok(self.basic_layer(id)?.gds2_datatype)
    }

    /// Sets the GDSII datatype associated with a basic layer.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidBasicLayer`] if the layer handle is stale or foreign.
    pub fn set_basic_layer_gds2_datatype(
        &mut self,
        id: BasicLayerId,
        gds2_datatype: u32,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.basic_layer_mut(id)?.gds2_datatype = gds2_datatype;
        Ok(())
    }

    /// Returns the external GDSII name associated with a basic layer.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidBasicLayer`] if the layer handle is stale or foreign.
    pub fn get_basic_layer_real_name(&self, id: BasicLayerId) -> Result<&str, DatabaseError> {
        self.ensure_alive()?;
        Ok(&self.basic_layer(id)?.real_name)
    }

    /// Sets the external GDSII name associated with a basic layer.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] if the database was destroyed or
    /// [`DatabaseError::InvalidBasicLayer`] if the layer handle is stale or foreign.
    pub fn set_basic_layer_real_name(
        &mut self,
        id: BasicLayerId,
        real_name: &str,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        self.basic_layer_mut(id)?.real_name = real_name.to_owned();
        Ok(())
    }

    pub fn set_basic_layer_name(
        &mut self,
        id: BasicLayerId,
        name: impl AsRef<str>,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let name = name.as_ref();
        if name.is_empty() {
            return Err(DatabaseError::EmptyName);
        }
        let name = intern_name(name);
        if id.database != self.id {
            return Err(DatabaseError::InvalidBasicLayer);
        }

        let (technologies, basic_layers) = (&mut self.technologies, &mut self.basic_layers);
        let layer = basic_layers
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidBasicLayer)?;
        if layer.name == name {
            return Ok(());
        }
        let technology_id = layer.technology;
        if technology_id.database != self.id {
            return Err(DatabaseError::InvalidTechnology);
        }
        let technology = technologies
            .get_mut(technology_id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidTechnology)?;
        if technology.find_layer(&name).is_some() {
            return Err(DatabaseError::DuplicateBasicLayer);
        }
        technology.basic_layer_names.remove(&layer.name);
        technology.basic_layer_names.insert(Arc::clone(&name), id);
        layer.name = name;
        Ok(())
    }

    pub fn destroy_basic_layer(&mut self, id: BasicLayerId) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let (technology_id, name) = {
            let layer = self.basic_layer(id)?;
            (layer.technology, layer.name.clone())
        };
        let technology = self.technology_mut(technology_id)?;
        technology.basic_layers.retain(|candidate| *candidate != id);
        technology.basic_layer_names.remove(&name);
        technology.layer_aliases.retain(|_, target| *target != id);
        self.basic_layers[id.index] = None;
        Ok(())
    }

    /// Removes all libraries and cells while keeping the database reusable. The technology is
    /// not part of the library hierarchy, so it survives.
    pub fn clear(&mut self) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        if let Some(root_id) = self.root_library {
            self.destroy_library(root_id)?;
        }
        Ok(())
    }

    /// Destroys the hierarchy and technology, and invalidates all subsequent database operations.
    pub fn destroy(&mut self) -> Result<(), DatabaseError> {
        self.clear()?;
        self.technology = None;
        self.technologies.clear();
        self.basic_layers.clear();
        self.destroyed = true;
        Ok(())
    }

    fn ensure_alive(&self) -> Result<(), DatabaseError> {
        if self.destroyed {
            Err(DatabaseError::Destroyed)
        } else {
            Ok(())
        }
    }

    fn library(&self, id: LibraryId) -> Result<&Library, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidLibrary);
        }
        self.libraries
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(DatabaseError::InvalidLibrary)
    }

    fn library_mut(&mut self, id: LibraryId) -> Result<&mut Library, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidLibrary);
        }
        self.libraries
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidLibrary)
    }

    fn cell(&self, id: CellId) -> Result<&Cell, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidCell);
        }
        self.cells
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(DatabaseError::InvalidCell)
    }

    fn cell_mut(&mut self, id: CellId) -> Result<&mut Cell, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidCell);
        }
        self.cells
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidCell)
    }

    fn instance(&self, id: InstanceId) -> Result<&Instance, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidInstance);
        }
        self.instances
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(DatabaseError::InvalidInstance)
    }

    fn instance_mut(&mut self, id: InstanceId) -> Result<&mut Instance, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidInstance);
        }
        self.instances
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidInstance)
    }

    fn would_create_hierarchy_cycle(
        &self,
        cell_id: CellId,
        master_cell_id: CellId,
    ) -> Result<bool, DatabaseError> {
        self.cell(cell_id)?;
        let master_cell = self.cell(master_cell_id)?;
        self.hierarchy_cycle_from_master(cell_id, master_cell_id, master_cell)
    }

    fn hierarchy_cycle_from_master(
        &self,
        cell_id: CellId,
        master_cell_id: CellId,
        master_cell: &Cell,
    ) -> Result<bool, DatabaseError> {
        let mut pending = vec![(master_cell_id, master_cell)];
        let mut visited = HashSet::new();
        while let Some((current, current_cell)) = pending.pop() {
            if current == cell_id {
                return Ok(true);
            }
            if !visited.insert(current) {
                continue;
            }
            for instance_id in &current_cell.instances {
                let instance = self.instance(*instance_id)?;
                if instance.cell != current {
                    return Err(DatabaseError::InvalidInstance);
                }
                let next_master_cell = self.cell(instance.master_cell)?;
                pending.push((instance.master_cell, next_master_cell));
            }
        }
        Ok(false)
    }

    fn net(&self, id: NetId) -> Result<&Net, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidNet);
        }
        self.nets
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(DatabaseError::InvalidNet)
    }

    fn net_mut(&mut self, id: NetId) -> Result<&mut Net, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidNet);
        }
        self.nets
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidNet)
    }

    fn component(&self, id: ComponentId) -> Result<&Component, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidComponent);
        }
        self.components
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(DatabaseError::InvalidComponent)
    }

    fn component_mut(&mut self, id: ComponentId) -> Result<&mut Component, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidComponent);
        }
        self.components
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidComponent)
    }

    fn basic_layer(&self, id: BasicLayerId) -> Result<&BasicLayer, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidBasicLayer);
        }
        self.basic_layers
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(DatabaseError::InvalidBasicLayer)
    }

    fn basic_layer_mut(&mut self, id: BasicLayerId) -> Result<&mut BasicLayer, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidBasicLayer);
        }
        self.basic_layers
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidBasicLayer)
    }

    fn technology(&self, id: TechnologyId) -> Result<&Technology, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidTechnology);
        }
        self.technologies
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(DatabaseError::InvalidTechnology)
    }

    fn technology_mut(&mut self, id: TechnologyId) -> Result<&mut Technology, DatabaseError> {
        if id.database != self.id {
            return Err(DatabaseError::InvalidTechnology);
        }
        self.technologies
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidTechnology)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{
        BasicLayerId, CellId, ComponentId, ContactId, DataBase, DatabaseError, InstanceId,
        LibraryId, Material, NetDirection, NetId, NetType, PlacementStatus, TechnologyId,
        intern_name,
    };
    use crate::maelstrom::{
        HardwareBox, Unit,
        point::Point,
        transformation::{Orientation, Transformation},
    };

    #[test]
    fn creates_root_nested_libraries_and_cells_with_oracle_lookups() {
        let mut database = DataBase::create();
        assert_eq!(database.get_root_library(), None);
        assert_eq!(database.get_cell("top"), Ok(None));

        let root = database.create_library(None, "root").unwrap();
        let work = database.create_library(Some(root), "work").unwrap();
        let cell = database.create_cell(work, "top").unwrap();

        assert_eq!(database.get_root_library(), Some(root));
        assert_eq!(database.get_library_name(root), Ok("root"));
        assert_eq!(database.get_library(root, "work"), Ok(Some(work)));
        assert_eq!(database.get_library(root, "missing"), Ok(None));
        assert_eq!(database.get_libraries(root), Ok(vec![work]));
        assert_eq!(database.get_cell_in_library(work, "top"), Ok(Some(cell)));
        assert_eq!(database.get_cell_in_library(work, "missing"), Ok(None));
        assert_eq!(database.get_cells(work), Ok(vec![cell]));
        assert_eq!(database.get_cell("top"), Ok(Some(cell)));
        assert_eq!(database.get_cell_name(cell), Ok("top"));
        assert_eq!(database.get_cell_library(cell), Ok(work));
        assert!(database.get_abutment_box(cell).unwrap().is_empty());
        assert!(database.get_bounding_box(cell).unwrap().is_empty());

        let abutment = HardwareBox::new(1, 2, 30, 40);
        assert_eq!(database.set_abutment_box(cell, abutment), Ok(()));
        assert_eq!(database.get_abutment_box(cell), Ok(abutment));
        assert_eq!(database.get_bounding_box(cell), Ok(abutment));
    }

    #[test]
    fn repeated_net_names_share_one_interned_allocation() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let mut power_nets = Vec::new();
        for index in 0..64 {
            let cell = database.create_cell(root, format!("cell{index}")).unwrap();
            power_nets.push(database.create_net(cell, "VDD").unwrap());
        }
        let shared = Arc::clone(&database.net(power_nets[0]).unwrap().name);
        for net in &power_nets {
            assert!(Arc::ptr_eq(&shared, &database.net(*net).unwrap().name));
        }
    }

    #[test]
    fn repeated_cell_instance_library_and_layer_names_share_interned_allocations() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let first = database.create_library(Some(root), "work").unwrap();
        let second = database.create_library(Some(first), "work").unwrap();
        let technology = database.create_technology("tech").unwrap();
        let other = database.create_technology("tech");
        assert_eq!(other, Err(DatabaseError::TechnologyAlreadyExists));

        let leaf_in_first = database.create_cell(first, "leaf").unwrap();
        let leaf_in_second = database.create_cell(second, "leaf").unwrap();
        assert!(Arc::ptr_eq(
            &database.cell(leaf_in_first).unwrap().name,
            &database.cell(leaf_in_second).unwrap().name,
        ));
        assert!(Arc::ptr_eq(
            &database.library(first).unwrap().name,
            &database.library(second).unwrap().name,
        ));

        let mut instance_names = Vec::new();
        for index in 0..16 {
            let top = database.create_cell(first, format!("top{index}")).unwrap();
            let instance = database.create_instance(top, "u0", leaf_in_first).unwrap();
            instance_names.push(Arc::clone(&database.instance(instance).unwrap().name));
        }
        for name in &instance_names {
            assert!(Arc::ptr_eq(&instance_names[0], name));
        }

        let mut layer_names = Vec::new();
        for index in 0..4 {
            let layer = database
                .create_basic_layer(technology, format!("layer{index}"), Material::Metal, 1, 1)
                .unwrap();
            layer_names.push(Arc::clone(&database.basic_layer(layer).unwrap().name));
        }
        assert!(Arc::ptr_eq(&layer_names[0], &intern_name("layer0")));

        assert_eq!(database.set_cell_name(leaf_in_second, "renamed"), Ok(()));
        assert_eq!(database.set_cell_name(leaf_in_second, "leaf"), Ok(()));
        assert!(Arc::ptr_eq(
            &database.cell(leaf_in_first).unwrap().name,
            &database.cell(leaf_in_second).unwrap().name,
        ));
    }

    #[test]
    fn renames_cells_and_reindexes_all_lookups() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let work = database.create_library(Some(root), "work").unwrap();
        let cell = database.create_cell(work, "before").unwrap();

        assert_eq!(database.set_cell_name(cell, "after"), Ok(()));
        assert_eq!(database.get_cell_name(cell), Ok("after"));
        assert_eq!(database.get_cell_in_library(work, "before"), Ok(None));
        assert_eq!(database.get_cell_in_library(work, "after"), Ok(Some(cell)));
        assert_eq!(database.get_cell("before"), Ok(None));
        assert_eq!(database.get_cell("after"), Ok(Some(cell)));

        assert_eq!(database.set_cell_name(cell, "after"), Ok(()));
        assert_eq!(database.get_cell_in_library(work, "after"), Ok(Some(cell)));
        assert_eq!(database.get_cells(work), Ok(vec![cell]));
    }

    #[test]
    fn rejects_empty_and_duplicate_cell_renames_without_mutating_names() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let work = database.create_library(Some(root), "work").unwrap();
        let original = database.create_cell(work, "original").unwrap();
        let occupied = database.create_cell(work, "occupied").unwrap();

        assert_eq!(
            database.set_cell_name(original, ""),
            Err(DatabaseError::EmptyName)
        );
        assert_eq!(
            database.set_cell_name(original, "occupied"),
            Err(DatabaseError::DuplicateCell)
        );
        assert_eq!(database.get_cell_name(original), Ok("original"));
        assert_eq!(database.get_cell_name(occupied), Ok("occupied"));
        assert_eq!(
            database.get_cell_in_library(work, "original"),
            Ok(Some(original))
        );
        assert_eq!(
            database.get_cell_in_library(work, "occupied"),
            Ok(Some(occupied))
        );
        assert_eq!(database.get_cells(work), Ok(vec![original, occupied]));
    }

    #[test]
    fn rejects_empty_and_duplicate_names_without_corrupting_the_hierarchy() {
        let mut database = DataBase::create();
        assert_eq!(
            database.create_library(None, ""),
            Err(DatabaseError::EmptyName)
        );
        let root = database.create_library(None, "root").unwrap();
        assert_eq!(
            database.create_library(None, "another"),
            Err(DatabaseError::RootLibraryAlreadyExists)
        );
        assert_eq!(
            database.create_library(Some(root), ""),
            Err(DatabaseError::EmptyName)
        );
        let work = database.create_library(Some(root), "work").unwrap();
        assert_eq!(
            database.create_library(Some(root), "work"),
            Err(DatabaseError::DuplicateLibrary)
        );
        assert_eq!(
            database.create_cell(work, ""),
            Err(DatabaseError::EmptyName)
        );
        let cell = database.create_cell(work, "top").unwrap();
        assert_eq!(
            database.create_cell(work, "top"),
            Err(DatabaseError::DuplicateCell)
        );
        assert_eq!(database.get_cell_in_library(work, "top"), Ok(Some(cell)));
        assert_eq!(database.get_library(root, "work"), Ok(Some(work)));
    }

    #[test]
    fn rejects_foreign_stale_and_fabricated_handles() {
        let mut first = DataBase::create();
        let mut second = DataBase::create();
        let first_root = first.create_library(None, "root").unwrap();
        let second_root = second.create_library(None, "root").unwrap();
        let first_cell = first.create_cell(first_root, "cell").unwrap();
        let second_cell = second.create_cell(second_root, "cell").unwrap();

        assert_eq!(
            first.library_mut(second_root).err(),
            Some(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            first.set_abutment_box(second_cell, crate::maelstrom::HardwareBox::empty()),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.set_cell_name(second_cell, "renamed"),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.is_cell_terminal_netlist(second_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.set_cell_terminal_netlist(second_cell, true),
            Err(DatabaseError::InvalidCell)
        );
        let fabricated_cell = CellId {
            database: first_root.database,
            index: 99,
        };
        assert_eq!(
            first.set_cell_name(fabricated_cell, "renamed"),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.is_cell_terminal_netlist(fabricated_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.set_cell_terminal_netlist(fabricated_cell, true),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.get_library_name(second_root),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            first.get_library(second_root, "child"),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            first.get_libraries(second_root),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            first.get_cell_in_library(second_root, "cell"),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            first.get_cells(second_root),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            first.get_cell_library(second_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.get_abutment_box(second_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.destroy_library(second_root),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            first.get_cell_name(CellId {
                database: first_root.database,
                index: 99
            }),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            second.get_cell_name(first_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.get_library_name(LibraryId {
                database: first_root.database,
                index: 99
            }),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            first.create_library(Some(second_root), "foreign"),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            first.create_cell(second_root, "foreign"),
            Err(DatabaseError::InvalidLibrary)
        );

        first.destroy_cell(first_cell).unwrap();
        assert_eq!(
            first.get_cell_name(first_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.destroy_cell(first_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(first.get_cells(first_root), Ok(Vec::new()));
    }

    #[test]
    fn corrupted_root_and_ownership_links_return_errors_instead_of_panicking() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "cell").unwrap();
        let invalid_library = LibraryId {
            database: database.id,
            index: 99,
        };

        database.root_library = Some(invalid_library);
        assert_eq!(
            database.get_cell("missing"),
            Err(DatabaseError::InvalidLibrary)
        );
        database.root_library = Some(root);
        database.cells[cell.index].as_mut().unwrap().library = invalid_library;
        assert_eq!(
            database.set_cell_name(cell, "renamed"),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            database.destroy_cell(cell),
            Err(DatabaseError::InvalidLibrary)
        );

        database.cells[cell.index].as_mut().unwrap().library = LibraryId {
            database: database.id.wrapping_add(1),
            index: root.index,
        };
        assert_eq!(
            database.set_cell_name(cell, "renamed"),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(database.get_cell_name(cell), Ok("cell"));
    }

    #[test]
    fn corrupted_child_collections_and_parent_links_fail_safely() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let invalid_library = LibraryId {
            database: database.id,
            index: 99,
        };
        let invalid_cell = CellId {
            database: database.id,
            index: 99,
        };

        database.libraries[root.index]
            .as_mut()
            .unwrap()
            .cells
            .push(invalid_cell);
        assert_eq!(
            database.destroy_library(root),
            Err(DatabaseError::InvalidCell)
        );

        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        database.libraries[root.index]
            .as_mut()
            .unwrap()
            .children
            .push(invalid_library);
        assert_eq!(
            database.destroy_library(root),
            Err(DatabaseError::InvalidLibrary)
        );

        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let child = database.create_library(Some(root), "child").unwrap();
        database.libraries[child.index].as_mut().unwrap().parent = Some(invalid_library);
        assert_eq!(
            database.destroy_library(child),
            Err(DatabaseError::InvalidLibrary)
        );

        let mut database = DataBase::create();
        database.root_library = Some(invalid_library);
        assert_eq!(database.clear(), Err(DatabaseError::InvalidLibrary));
    }

    #[test]
    fn recursive_destruction_and_clear_invalidate_descendant_handles() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let work = database.create_library(Some(root), "work").unwrap();
        let leaf = database.create_library(Some(work), "leaf").unwrap();
        let root_cell = database.create_cell(root, "root-cell").unwrap();
        let leaf_cell = database.create_cell(leaf, "leaf-cell").unwrap();
        assert_eq!(database.get_cell("leaf-cell"), Ok(Some(leaf_cell)));

        database.destroy_library(work).unwrap();
        assert_eq!(database.get_library(root, "work"), Ok(None));
        assert_eq!(
            database.get_library_name(work),
            Err(DatabaseError::InvalidLibrary)
        );
        assert_eq!(
            database.get_cell_name(leaf_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(database.get_cell("leaf-cell"), Ok(None));
        assert_eq!(database.get_cell_name(root_cell), Ok("root-cell"));

        database.clear().unwrap();
        assert_eq!(database.get_root_library(), None);
        assert_eq!(
            database.get_cell_name(root_cell),
            Err(DatabaseError::InvalidCell)
        );
        database.clear().unwrap();
        let new_root = database.create_library(None, "new-root").unwrap();
        assert_eq!(database.get_root_library(), Some(new_root));

        database.destroy_library(new_root).unwrap();
        assert_eq!(database.get_root_library(), None);
    }

    #[test]
    fn destroy_invalidates_database_operations() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();

        database.destroy().unwrap();
        assert_eq!(database.get_root_library(), None);
        assert_eq!(database.get_cell("top"), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.create_library(None, "root"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.create_cell(root, "new"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_library(root, "child"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_library_name(root),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.get_libraries(root), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.get_cell_in_library(root, "top"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.get_cells(root), Err(DatabaseError::Destroyed));
        assert_eq!(database.get_cell_name(cell), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.is_cell_terminal_netlist(cell),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_external_nets(cell),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.get_clock_nets(cell), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.get_supply_nets(cell),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.get_power_nets(cell), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.get_ground_nets(cell),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.set_cell_terminal_netlist(cell, true),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.set_cell_name(cell, "renamed"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_cell_library(cell),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_abutment_box(cell),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_bounding_box(cell),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.set_abutment_box(cell, HardwareBox::empty()),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.destroy_cell(cell), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.add_net_alias(net, "alias"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.remove_net_alias(net, "alias"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.destroy_library(root),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.clear(), Err(DatabaseError::Destroyed));
        assert_eq!(database.destroy(), Err(DatabaseError::Destroyed));
    }

    #[test]
    fn handles_use_signed_hurricane_units_without_narrowing() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "large").unwrap();
        let box_ = HardwareBox::new(Unit::MIN, Unit::MIN, Unit::MAX, Unit::MAX);
        database.set_abutment_box(cell, box_).unwrap();
        assert_eq!(database.get_abutment_box(cell), Ok(box_));
    }

    #[test]
    fn creates_renames_and_destroys_technology() {
        let mut database = DataBase::create();
        assert_eq!(database.get_technology(), Ok(None));

        let technology = database.create_technology("tech").unwrap();
        assert_eq!(database.get_technology(), Ok(Some(technology)));
        assert_eq!(database.get_technology_name(technology), Ok("tech"));

        assert_eq!(database.set_technology_name(technology, "renamed"), Ok(()));
        assert_eq!(database.get_technology_name(technology), Ok("renamed"));
        assert_eq!(database.set_technology_name(technology, "renamed"), Ok(()));
        assert_eq!(database.get_technology_name(technology), Ok("renamed"));

        assert_eq!(database.destroy_technology(technology), Ok(()));
        assert_eq!(database.get_technology(), Ok(None));
        assert_eq!(
            database.get_technology_name(technology),
            Err(DatabaseError::InvalidTechnology)
        );

        let recreated = database.create_technology("tech").unwrap();
        assert_ne!(recreated, technology);
        assert_eq!(
            database.get_technology_name(technology),
            Err(DatabaseError::InvalidTechnology)
        );
        assert_eq!(database.get_technology_name(recreated), Ok("tech"));
    }

    #[test]
    fn rejects_duplicate_and_empty_technology_names_without_mutating() {
        let mut database = DataBase::create();
        assert_eq!(
            database.create_technology(""),
            Err(DatabaseError::EmptyName)
        );
        assert_eq!(database.get_technology(), Ok(None));

        let technology = database.create_technology("tech").unwrap();
        assert_eq!(
            database.create_technology("other"),
            Err(DatabaseError::TechnologyAlreadyExists)
        );
        assert_eq!(
            database.create_technology(""),
            Err(DatabaseError::TechnologyAlreadyExists)
        );
        assert_eq!(
            database.set_technology_name(technology, ""),
            Err(DatabaseError::EmptyName)
        );
        assert_eq!(database.get_technology(), Ok(Some(technology)));
        assert_eq!(database.get_technology_name(technology), Ok("tech"));
    }

    #[test]
    fn rejects_foreign_stale_and_fabricated_technology_handles() {
        let mut first = DataBase::create();
        let mut second = DataBase::create();
        let foreign = second.create_technology("foreign").unwrap();
        let technology = first.create_technology("tech").unwrap();
        let fabricated = TechnologyId {
            database: technology.database,
            index: 99,
        };

        for handle in [foreign, fabricated] {
            assert_eq!(
                first.get_technology_name(handle),
                Err(DatabaseError::InvalidTechnology)
            );
            assert_eq!(
                first.set_technology_name(handle, "renamed"),
                Err(DatabaseError::InvalidTechnology)
            );
            assert_eq!(
                first.destroy_technology(handle),
                Err(DatabaseError::InvalidTechnology)
            );
        }
        assert_eq!(first.get_technology_name(technology), Ok("tech"));
    }

    #[test]
    fn clear_keeps_technology_and_destroy_invalidates_it() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        database.create_cell(root, "top").unwrap();
        let technology = database.create_technology("tech").unwrap();

        database.clear().unwrap();
        assert_eq!(database.get_technology(), Ok(Some(technology)));
        assert_eq!(database.get_technology_name(technology), Ok("tech"));

        database.destroy().unwrap();
        assert_eq!(database.get_technology(), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.get_technology_name(technology),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.set_technology_name(technology, "renamed"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.destroy_technology(technology),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.create_technology("new"),
            Err(DatabaseError::Destroyed)
        );
    }

    #[test]
    fn creates_renames_and_destroys_basic_layers() {
        let mut database = DataBase::create();
        let technology = database.create_technology("tech").unwrap();
        assert_eq!(database.get_basic_layer(technology, "metal1"), Ok(None));

        let metal = database
            .create_basic_layer(technology, "metal1", Material::Metal, 3, 4)
            .unwrap();
        assert_eq!(
            database.get_basic_layer(technology, "metal1"),
            Ok(Some(metal))
        );
        assert_eq!(database.get_basic_layer(technology, "missing"), Ok(None));
        assert_eq!(database.get_basic_layer_name(metal), Ok("metal1"));
        assert_eq!(database.get_basic_layer_technology(metal), Ok(technology));
        assert_eq!(
            database.get_basic_layer_material(metal),
            Ok(Material::Metal)
        );
        assert_eq!(database.get_basic_layer_minimal_size(metal), Ok(3));
        assert_eq!(database.get_basic_layer_minimal_spacing(metal), Ok(4));

        assert_eq!(database.set_basic_layer_name(metal, "metal2"), Ok(()));
        assert_eq!(database.get_basic_layer(technology, "metal1"), Ok(None));
        assert_eq!(
            database.get_basic_layer(technology, "metal2"),
            Ok(Some(metal))
        );
        assert_eq!(database.get_basic_layer_name(metal), Ok("metal2"));
        assert_eq!(database.set_basic_layer_name(metal, "metal2"), Ok(()));

        assert_eq!(database.destroy_basic_layer(metal), Ok(()));
        assert_eq!(database.get_basic_layer(technology, "metal2"), Ok(None));
        assert_eq!(
            database.get_basic_layer_name(metal),
            Err(DatabaseError::InvalidBasicLayer)
        );

        let recreated = database
            .create_basic_layer(technology, "metal2", Material::Metal, 0, 0)
            .unwrap();
        assert_ne!(recreated, metal);
        assert_eq!(
            database.get_basic_layer(technology, "metal2"),
            Ok(Some(recreated))
        );
    }

    #[test]
    fn material_codes_round_trip_and_reject_out_of_range_values() {
        for (index, material) in Material::ALL.into_iter().enumerate() {
            let code = i32::try_from(index).unwrap();
            assert_eq!(material.code(), code);
            assert_eq!(Material::from_code(code), Some(material));
        }
        for code in [-1, 11, i32::MIN, i32::MAX] {
            assert_eq!(Material::from_code(code), None);
        }
    }

    #[test]
    fn rejects_empty_and_duplicate_basic_layer_names_without_mutating() {
        let mut database = DataBase::create();
        let technology = database.create_technology("tech").unwrap();
        assert_eq!(
            database.create_basic_layer(technology, "", Material::Poly, 0, 0),
            Err(DatabaseError::EmptyName)
        );
        assert_eq!(database.get_basic_layer(technology, ""), Ok(None));

        let metal = database
            .create_basic_layer(technology, "metal", Material::Metal, 0, 0)
            .unwrap();
        let poly = database
            .create_basic_layer(technology, "poly", Material::Poly, 0, 0)
            .unwrap();
        assert_eq!(
            database.create_basic_layer(technology, "metal", Material::Cut, 0, 0),
            Err(DatabaseError::DuplicateBasicLayer)
        );
        assert_eq!(
            database.set_basic_layer_name(poly, "metal"),
            Err(DatabaseError::DuplicateBasicLayer)
        );
        assert_eq!(
            database.set_basic_layer_name(poly, ""),
            Err(DatabaseError::EmptyName)
        );
        assert_eq!(
            database.get_basic_layer(technology, "metal"),
            Ok(Some(metal))
        );
        assert_eq!(database.get_basic_layer(technology, "poly"), Ok(Some(poly)));
        assert_eq!(database.get_basic_layer_name(poly), Ok("poly"));
        assert_eq!(database.get_basic_layer_material(poly), Ok(Material::Poly));
    }

    #[test]
    fn rejects_basic_layers_on_invalid_technologies() {
        let mut first = DataBase::create();
        let mut second = DataBase::create();
        let foreign = second.create_technology("foreign").unwrap();
        let technology = first.create_technology("tech").unwrap();
        let fabricated = TechnologyId {
            database: technology.database,
            index: 99,
        };

        for handle in [foreign, fabricated] {
            assert_eq!(
                first.create_basic_layer(handle, "metal", Material::Metal, 0, 0),
                Err(DatabaseError::InvalidTechnology)
            );
            assert_eq!(
                first.get_basic_layer(handle, "metal"),
                Err(DatabaseError::InvalidTechnology)
            );
        }
        assert_eq!(first.get_basic_layer(technology, "metal"), Ok(None));
    }

    #[test]
    fn rejects_foreign_stale_and_fabricated_basic_layer_handles() {
        let mut first = DataBase::create();
        let mut second = DataBase::create();
        let second_technology = second.create_technology("tech").unwrap();
        let foreign = second
            .create_basic_layer(second_technology, "metal", Material::Metal, 0, 0)
            .unwrap();
        let technology = first.create_technology("tech").unwrap();
        let stale = first
            .create_basic_layer(technology, "stale", Material::Metal, 0, 0)
            .unwrap();
        first.destroy_basic_layer(stale).unwrap();
        let fabricated = BasicLayerId {
            database: stale.database,
            index: 99,
        };

        for handle in [foreign, stale, fabricated] {
            assert_eq!(
                first.get_basic_layer_name(handle),
                Err(DatabaseError::InvalidBasicLayer)
            );
            assert_eq!(
                first.get_basic_layer_technology(handle),
                Err(DatabaseError::InvalidBasicLayer)
            );
            assert_eq!(
                first.get_basic_layer_material(handle),
                Err(DatabaseError::InvalidBasicLayer)
            );
            assert_eq!(
                first.get_basic_layer_minimal_size(handle),
                Err(DatabaseError::InvalidBasicLayer)
            );
            assert_eq!(
                first.get_basic_layer_minimal_spacing(handle),
                Err(DatabaseError::InvalidBasicLayer)
            );
            assert_eq!(
                first.set_basic_layer_name(handle, "renamed"),
                Err(DatabaseError::InvalidBasicLayer)
            );
            assert_eq!(
                first.destroy_basic_layer(handle),
                Err(DatabaseError::InvalidBasicLayer)
            );
        }
        assert_eq!(
            first.get_basic_layer(second_technology, "metal"),
            Err(DatabaseError::InvalidTechnology)
        );
        assert_eq!(first.get_basic_layer(technology, "stale"), Ok(None));
    }

    #[test]
    fn destroying_technology_invalidates_its_basic_layers() {
        let mut database = DataBase::create();
        let technology = database.create_technology("tech").unwrap();
        let metal = database
            .create_basic_layer(technology, "metal", Material::Metal, 0, 0)
            .unwrap();

        assert_eq!(database.destroy_technology(technology), Ok(()));
        assert_eq!(
            database.get_basic_layer_name(metal),
            Err(DatabaseError::InvalidBasicLayer)
        );
        assert_eq!(
            database.set_basic_layer_name(metal, "renamed"),
            Err(DatabaseError::InvalidBasicLayer)
        );

        let recreated = database.create_technology("tech").unwrap();
        let metal = database
            .create_basic_layer(recreated, "metal", Material::Metal, 0, 0)
            .unwrap();
        assert_eq!(
            database.get_basic_layer(recreated, "metal"),
            Ok(Some(metal))
        );
    }

    #[test]
    fn destroy_invalidates_basic_layers_and_technologies() {
        let mut database = DataBase::create();
        let technology = database.create_technology("tech").unwrap();
        let metal = database
            .create_basic_layer(technology, "metal", Material::Metal, 0, 0)
            .unwrap();

        database.destroy().unwrap();
        assert_eq!(
            database.get_basic_layer(technology, "metal"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_basic_layer_name(metal),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_basic_layer_technology(metal),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_basic_layer_material(metal),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_basic_layer_minimal_size(metal),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_basic_layer_minimal_spacing(metal),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.set_basic_layer_name(metal, "renamed"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.destroy_basic_layer(metal),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.create_basic_layer(technology, "new", Material::Metal, 0, 0),
            Err(DatabaseError::Destroyed)
        );
    }

    #[test]
    fn corrupted_basic_layer_technology_links_return_errors() {
        let mut database = DataBase::create();
        let technology = database.create_technology("tech").unwrap();
        let metal = database
            .create_basic_layer(technology, "metal", Material::Metal, 0, 0)
            .unwrap();
        let foreign_technology = TechnologyId {
            database: database.id.wrapping_add(1),
            index: technology.index,
        };
        let fabricated_technology = TechnologyId {
            database: database.id,
            index: 99,
        };

        for corrupted in [foreign_technology, fabricated_technology] {
            database.basic_layers[metal.index]
                .as_mut()
                .unwrap()
                .technology = corrupted;
            assert_eq!(
                database.set_basic_layer_name(metal, "renamed"),
                Err(DatabaseError::InvalidTechnology)
            );
            assert_eq!(
                database.destroy_basic_layer(metal),
                Err(DatabaseError::InvalidTechnology)
            );
            assert_eq!(database.get_basic_layer_name(metal), Ok("metal"));
        }
    }

    #[test]
    fn creates_reads_updates_and_destroys_nets() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let other_cell = database.create_cell(root, "other").unwrap();

        assert_eq!(database.get_net(cell, "signal"), Ok(None));
        assert_eq!(database.get_nets(cell), Ok(Vec::new()));
        assert_eq!(database.create_net(cell, ""), Err(DatabaseError::EmptyName));

        let signal = database.create_net(cell, "signal").unwrap();
        assert_eq!(database.get_net(cell, "signal"), Ok(Some(signal)));
        assert_eq!(database.get_net(cell, "missing"), Ok(None));
        assert_eq!(database.get_nets(cell), Ok(vec![signal]));
        assert_eq!(database.get_net_name(signal), Ok("signal"));
        assert_eq!(database.get_net_cell(signal), Ok(cell));
        assert_eq!(database.get_net_arity(signal), Ok(1));
        assert_eq!(database.set_net_arity(signal, 3), Ok(()));
        assert_eq!(database.get_net_arity(signal), Ok(3));
        assert_eq!(database.set_net_arity(signal, 1), Ok(()));
        assert_eq!(database.is_net_global(signal), Ok(false));
        assert_eq!(database.is_net_external(signal), Ok(false));
        assert_eq!(database.is_net_automatic(signal), Ok(false));
        assert_eq!(database.get_net_type(signal), Ok(NetType::Logical));
        assert_eq!(
            database.get_net_direction(signal),
            Ok(NetDirection::Undefined)
        );
        assert_eq!(database.get_net_position(signal), Ok(Point::default()));
        assert_eq!(database.get_net_x(signal), Ok(0));
        assert_eq!(database.get_net_y(signal), Ok(0));
        assert_eq!(database.is_net_logical(signal), Ok(true));
        assert_eq!(database.is_net_clock(signal), Ok(false));
        assert_eq!(database.is_net_power(signal), Ok(false));
        assert_eq!(database.is_net_ground(signal), Ok(false));
        assert_eq!(database.is_net_blockage(signal), Ok(false));
        assert_eq!(database.is_net_fused(signal), Ok(false));
        assert_eq!(database.is_net_supply(signal), Ok(false));
        assert_eq!(database.set_net_global(signal, true), Ok(()));
        assert_eq!(database.is_net_global(signal), Ok(true));
        assert_eq!(database.set_net_global(signal, false), Ok(()));
        assert_eq!(database.is_net_global(signal), Ok(false));

        assert_eq!(
            database.create_net(cell, "signal"),
            Err(DatabaseError::DuplicateNet)
        );
        let other_signal = database.create_net(other_cell, "signal").unwrap();
        assert_ne!(signal, other_signal);

        assert_eq!(database.destroy_net(signal), Ok(()));
        assert_eq!(database.get_net(cell, "signal"), Ok(None));
        assert_eq!(database.get_nets(cell), Ok(Vec::new()));
        assert_eq!(
            database.get_net_name(signal),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(database.destroy_net(signal), Err(DatabaseError::InvalidNet));

        let recreated = database.create_net(cell, "signal").unwrap();
        assert_ne!(recreated, signal);
        assert_eq!(database.get_nets(cell), Ok(vec![recreated]));
    }

    #[test]
    fn net_metadata_queries_propagate_invalid_and_destroyed_errors() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();
        let invalid = NetId {
            database: database.id,
            index: 99,
        };

        assert_eq!(
            database.get_net_aliases(invalid),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.has_net_alias(invalid, "signal"),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.get_net_bounding_box(invalid),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.is_net_deep(invalid),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.get_net_arity(invalid),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.set_net_arity(invalid, 2),
            Err(DatabaseError::InvalidNet)
        );

        database.nets[net.index].as_mut().unwrap().cell = CellId {
            database: database.id,
            index: 99,
        };
        assert_eq!(
            database.get_net_aliases(net),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.has_net_alias(net, "different"),
            Err(DatabaseError::InvalidCell)
        );
        database.nets[net.index].as_mut().unwrap().cell = cell;

        database.destroy().unwrap();
        assert_eq!(database.get_net_aliases(net), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.has_net_alias(net, "signal"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_net_bounding_box(net),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.is_net_deep(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.get_net_arity(net), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.set_net_arity(net, 2),
            Err(DatabaseError::Destroyed)
        );
    }

    #[test]
    fn renames_nets_and_reindexes_cell_lookups() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let other_cell = database.create_cell(root, "other").unwrap();
        let first = database.create_net(cell, "first").unwrap();
        let second = database.create_net(cell, "second").unwrap();
        let other = database.create_net(other_cell, "first").unwrap();

        assert_eq!(database.set_net_name(first, "renamed"), Ok(()));
        assert_eq!(database.get_net_name(first), Ok("renamed"));
        assert_eq!(database.get_net(cell, "first"), Ok(None));
        assert_eq!(database.get_net(cell, "renamed"), Ok(Some(first)));
        assert_eq!(database.get_nets(cell), Ok(vec![second, first]));
        assert_eq!(database.set_net_name(first, "renamed"), Ok(()));
        assert_eq!(database.get_net_name(other), Ok("first"));

        assert_eq!(
            database.set_net_name(first, "second"),
            Err(DatabaseError::DuplicateNet)
        );
        assert_eq!(database.get_net_name(first), Ok("renamed"));
        assert_eq!(database.get_net(cell, "renamed"), Ok(Some(first)));
        assert_eq!(database.get_net(cell, "second"), Ok(Some(second)));
        assert_eq!(
            database.set_net_name(first, ""),
            Err(DatabaseError::EmptyName)
        );
        assert_eq!(database.get_net_name(first), Ok("renamed"));
    }

    #[test]
    fn net_aliases_match_hurricane_lookup_and_rename_behavior() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();
        let other = database.create_net(cell, "other").unwrap();

        assert_eq!(database.add_net_alias(net, "signal"), Ok(true));
        assert_eq!(database.add_net_alias(net, "port"), Ok(true));
        assert_eq!(database.add_net_alias(net, "port"), Ok(true));
        assert_eq!(database.get_net_aliases(net), Ok(vec!["port".to_owned()]));
        assert_eq!(database.has_net_alias(net, "signal"), Ok(true));
        assert_eq!(database.has_net_alias(net, "port"), Ok(true));
        assert_eq!(database.has_net_alias(net, "missing"), Ok(false));
        assert_eq!(database.get_net(cell, "port"), Ok(Some(net)));
        assert_eq!(
            database.create_net(cell, "port"),
            Err(DatabaseError::DuplicateNet)
        );
        assert_eq!(database.add_net_alias(other, "port"), Ok(false));
        assert_eq!(database.add_net_alias(net, "other"), Ok(false));
        assert_eq!(database.add_net_alias(other, "occupied-alias"), Ok(true));
        assert_eq!(database.add_net_alias(net, "occupied-alias"), Ok(false));
        assert_eq!(
            database.set_net_name(net, "occupied-alias"),
            Err(DatabaseError::DuplicateNet)
        );

        assert_eq!(database.set_net_name(net, "port"), Ok(()));
        assert_eq!(database.get_net_name(net), Ok("port"));
        assert_eq!(database.get_net_aliases(net), Ok(vec!["signal".to_owned()]));
        assert_eq!(database.get_net(cell, "signal"), Ok(Some(net)));
        assert_eq!(database.get_net(cell, "port"), Ok(Some(net)));
        assert_eq!(database.remove_net_alias(net, "signal"), Ok(true));
        assert_eq!(database.get_net(cell, "signal"), Ok(None));
        assert_eq!(database.remove_net_alias(net, "signal"), Ok(false));
        assert_eq!(database.remove_net_alias(net, "port"), Ok(false));
        assert_eq!(database.remove_net_alias(net, "missing"), Ok(false));

        assert_eq!(database.add_net_alias(net, "legacy"), Ok(true));
        assert_eq!(database.get_net_aliases(net), Ok(vec!["legacy".to_owned()]));
        assert_eq!(database.destroy_net(net), Ok(()));
        assert_eq!(database.get_net(cell, "legacy"), Ok(None));
        assert_eq!(database.get_net(cell, "port"), Ok(None));
        assert_eq!(database.get_net_name(other), Ok("other"));
    }

    #[test]
    fn filtered_net_collections_match_hurricane_filters_and_order() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let empty_cell = database.create_cell(root, "empty").unwrap();

        assert_eq!(database.get_external_nets(empty_cell), Ok(Vec::new()));
        assert_eq!(database.get_internal_nets(empty_cell), Ok(Vec::new()));
        assert_eq!(database.get_global_nets(empty_cell), Ok(Vec::new()));
        assert_eq!(database.get_clock_nets(empty_cell), Ok(Vec::new()));
        assert_eq!(database.get_supply_nets(empty_cell), Ok(Vec::new()));
        assert_eq!(database.get_power_nets(empty_cell), Ok(Vec::new()));
        assert_eq!(database.get_ground_nets(empty_cell), Ok(Vec::new()));

        let logical = database.create_net(cell, "logical").unwrap();
        let clock = database.create_net(cell, "clock").unwrap();
        let power = database.create_net(cell, "power").unwrap();
        let ground = database.create_net(cell, "ground").unwrap();
        let external = database.create_net(cell, "external").unwrap();
        let external_ground = database.create_net(cell, "external-ground").unwrap();
        database.set_net_type(clock, 2).unwrap();
        database.set_net_global(clock, true).unwrap();
        database.set_net_type(power, 3).unwrap();
        database.set_net_type(ground, 4).unwrap();
        database.set_net_external(external, true).unwrap();
        database.set_net_type(external_ground, 4).unwrap();
        database.set_net_external(external_ground, true).unwrap();

        assert_eq!(
            database.get_nets(cell),
            Ok(vec![
                external_ground,
                external,
                ground,
                power,
                clock,
                logical
            ])
        );
        assert_eq!(
            database.get_external_nets(cell),
            Ok(vec![external_ground, external])
        );
        assert_eq!(
            database.get_internal_nets(cell),
            Ok(vec![ground, power, clock, logical])
        );
        assert_eq!(database.get_global_nets(cell), Ok(vec![clock]));
        assert_eq!(database.get_clock_nets(cell), Ok(vec![clock]));
        assert_eq!(
            database.get_supply_nets(cell),
            Ok(vec![external_ground, ground, power])
        );
        assert_eq!(database.get_power_nets(cell), Ok(vec![power]));
        assert_eq!(
            database.get_ground_nets(cell),
            Ok(vec![external_ground, ground])
        );
    }

    #[test]
    fn filtered_net_collections_reject_corrupted_net_handles() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        database.cells[cell.index]
            .as_mut()
            .unwrap()
            .nets
            .push(NetId {
                database: database.id,
                index: 99,
            });

        assert_eq!(
            database.get_external_nets(cell),
            Err(DatabaseError::InvalidNet)
        );
    }

    #[test]
    fn net_geometry_and_depth_scaffold_match_empty_component_model() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();

        assert!(database.get_net_bounding_box(net).unwrap().is_empty());
        assert_eq!(database.is_net_deep(net), Ok(false));
    }

    #[test]
    fn net_components_scaffold_contact_ownership_geometry_and_bounding_boxes() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();
        let other_net = database.create_net(cell, "other").unwrap();
        let technology = database.create_technology("tech").unwrap();
        let layer = database
            .create_basic_layer(technology, "metal1", Material::Metal, 1, 1)
            .unwrap();

        assert_eq!(database.get_net_components(net), Ok(Vec::new()));
        assert_eq!(database.get_contacts(net), Ok(Vec::new()));
        let first = database.create_contact(net, layer, 10, 20, 8, 4).unwrap();
        let second = database.create_contact(net, layer, -2, 4, 2, 6).unwrap();
        assert_eq!(database.get_contacts(other_net), Ok(Vec::new()));
        assert_eq!(database.get_contacts(net), Ok(vec![first, second]));
        assert_eq!(
            database.get_net_components(net),
            Ok(vec![first.component_id(), second.component_id()])
        );
        assert_eq!(
            database.get_component_net(first.component_id()),
            Ok(Some(net))
        );
        assert_eq!(
            database.get_component_layer(first.component_id()),
            Ok(Some(layer))
        );
        assert_eq!(database.get_contact_position(first), Ok(Point::new(10, 20)));
        assert_eq!(database.get_contact_width(first), Ok(8));
        assert_eq!(database.get_contact_height(first), Ok(4));
        assert_eq!(
            database.get_component_bounding_box(first.component_id()),
            Ok(HardwareBox::new(6, 18, 14, 22))
        );
        assert_eq!(
            database.get_net_bounding_box(net),
            Ok(HardwareBox::new(-3, 1, 14, 22))
        );
        assert!(database.get_net_bounding_box(other_net).unwrap().is_empty());

        database
            .set_contact_position(first, Point::new(0, -10))
            .unwrap();
        database.set_contact_sizes(first, 6, 8).unwrap();
        assert_eq!(database.get_contact_position(first), Ok(Point::new(0, -10)));
        assert_eq!(database.get_contact_width(first), Ok(6));
        assert_eq!(database.get_contact_height(first), Ok(8));
        assert_eq!(
            database.get_component_bounding_box(first.component_id()),
            Ok(HardwareBox::new(-3, -14, 3, -6))
        );
        assert_eq!(
            database.get_net_bounding_box(net),
            Ok(HardwareBox::new(-3, -14, 3, 7))
        );

        assert_eq!(database.destroy_contact(first), Ok(()));
        assert_eq!(database.get_contacts(net), Ok(vec![second]));
        assert_eq!(
            database.get_net_components(net),
            Ok(vec![second.component_id()])
        );
        assert_eq!(
            database.get_contact_position(first),
            Err(DatabaseError::InvalidContact)
        );
        assert_eq!(database.destroy_net(net), Ok(()));
        assert_eq!(
            database.get_contact_position(second),
            Err(DatabaseError::InvalidContact)
        );
    }

    #[test]
    fn contacts_reject_invalid_handles_geometry_and_overflow_atomically() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();
        let technology = database.create_technology("tech").unwrap();
        let layer = database
            .create_basic_layer(technology, "metal1", Material::Metal, 1, 1)
            .unwrap();
        let contact = database.create_contact(net, layer, 1, 2, 4, 6).unwrap();

        let mut other_database = DataBase::create();
        let other_root = other_database.create_library(None, "other-root").unwrap();
        let other_cell = other_database.create_cell(other_root, "other-top").unwrap();
        let other_net = other_database.create_net(other_cell, "other-net").unwrap();
        let other_technology = other_database.create_technology("other-tech").unwrap();
        let other_layer = other_database
            .create_basic_layer(other_technology, "other-metal", Material::Metal, 1, 1)
            .unwrap();
        let other_contact = other_database
            .create_contact(other_net, other_layer, 3, 4, 2, 2)
            .unwrap();

        assert_eq!(
            database.create_contact(other_net, layer, 0, 0, 1, 1),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.create_contact(
                NetId {
                    database: database.id,
                    index: usize::MAX,
                },
                layer,
                0,
                0,
                1,
                1,
            ),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.create_contact(net, other_layer, 0, 0, 1, 1),
            Err(DatabaseError::InvalidBasicLayer)
        );
        assert_eq!(
            database.create_contact(
                net,
                BasicLayerId {
                    database: database.id,
                    index: usize::MAX,
                },
                0,
                0,
                1,
                1,
            ),
            Err(DatabaseError::InvalidBasicLayer)
        );
        assert_eq!(
            database.create_contact(net, layer, 0, 0, -1, 1),
            Err(DatabaseError::InvalidGeometry)
        );
        assert_eq!(
            database.create_contact(net, layer, 0, 0, 1, -1),
            Err(DatabaseError::InvalidGeometry)
        );

        let fabricated_contact = ContactId {
            database: database.id,
            index: usize::MAX,
        };
        let fabricated_component = ComponentId {
            database: database.id,
            index: usize::MAX,
        };
        assert_eq!(
            database.get_contact_position(fabricated_contact),
            Err(DatabaseError::InvalidContact)
        );
        assert_eq!(
            database.get_component_net(fabricated_component),
            Err(DatabaseError::InvalidComponent)
        );
        assert_eq!(
            database.get_component_layer(fabricated_component),
            Err(DatabaseError::InvalidComponent)
        );
        assert_eq!(
            database.get_contact_height(fabricated_contact),
            Err(DatabaseError::InvalidContact)
        );
        assert_eq!(
            database.get_contact_position(other_contact),
            Err(DatabaseError::InvalidContact)
        );
        assert_eq!(
            database.get_component_net(other_contact.component_id()),
            Err(DatabaseError::InvalidComponent)
        );
        assert_eq!(
            other_database.set_contact_position(contact, Point::new(0, 0)),
            Err(DatabaseError::InvalidContact)
        );
        assert_eq!(
            database.get_contacts(other_net),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.set_contact_sizes(contact, -2, 8),
            Err(DatabaseError::InvalidGeometry)
        );
        assert_eq!(database.get_contact_width(contact), Ok(4));
        assert_eq!(database.get_contact_height(contact), Ok(6));

        database
            .set_contact_position(contact, Point::new(i64::MAX, 0))
            .unwrap();
        assert_eq!(
            database.get_component_bounding_box(contact.component_id()),
            Err(DatabaseError::ArithmeticOverflow)
        );
        assert_eq!(
            database.get_net_bounding_box(net),
            Err(DatabaseError::ArithmeticOverflow)
        );
        assert_eq!(
            database.get_net_components(NetId {
                database: database.id,
                index: usize::MAX,
            }),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.get_component_bounding_box(fabricated_component),
            Err(DatabaseError::InvalidComponent)
        );
        assert_eq!(
            database.get_contact_width(fabricated_contact),
            Err(DatabaseError::InvalidContact)
        );
        assert_eq!(
            database.set_contact_sizes(fabricated_contact, 2, 2),
            Err(DatabaseError::InvalidContact)
        );
        assert_eq!(
            database.destroy_contact(fabricated_contact),
            Err(DatabaseError::InvalidComponent)
        );

        other_database.destroy().unwrap();
        assert_eq!(
            other_database.get_contact_position(contact),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.get_net_components(other_net),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.get_contacts(other_net),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.create_contact(other_net, other_layer, 0, 0, 1, 1),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.get_component_net(other_contact.component_id()),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.get_component_layer(other_contact.component_id()),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.get_component_bounding_box(other_contact.component_id()),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.get_contact_width(other_contact),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.get_contact_height(other_contact),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.set_contact_position(other_contact, Point::new(0, 0)),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.set_contact_sizes(other_contact, 1, 1),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            other_database.destroy_contact(other_contact),
            Err(DatabaseError::Destroyed)
        );
    }

    #[test]
    fn destroying_a_net_invalidates_all_owned_component_handles() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();
        let technology = database.create_technology("tech").unwrap();
        let layer = database
            .create_basic_layer(technology, "metal1", Material::Metal, 1, 1)
            .unwrap();
        let contact = database.create_contact(net, layer, 1, 2, 4, 6).unwrap();
        assert_eq!(database.destroy_net(net), Ok(()));
        assert_eq!(
            database.get_component_net(contact.component_id()),
            Err(DatabaseError::InvalidComponent)
        );
        assert_eq!(
            database.get_contact_position(contact),
            Err(DatabaseError::InvalidContact)
        );
    }

    #[test]
    fn net_type_codes_and_classification_match_hurricane() {
        for (code, net_type) in NetType::ALL.into_iter().enumerate() {
            let code = i32::try_from(code).unwrap();
            assert_eq!(NetType::from_code(code), Some(net_type));
            assert_eq!(net_type.code(), code);
        }
        for code in [-1, 7, i32::MIN, i32::MAX] {
            assert_eq!(NetType::from_code(code), None);
        }

        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();
        for (code, expected) in [
            (0, NetType::Undefined),
            (1, NetType::Logical),
            (2, NetType::Clock),
            (3, NetType::Power),
            (4, NetType::Ground),
            (5, NetType::Blockage),
            (6, NetType::Undefined),
            (-1, NetType::Undefined),
            (7, NetType::Undefined),
        ] {
            assert_eq!(database.set_net_type(net, code), Ok(()));
            assert_eq!(database.get_net_type(net), Ok(expected));
            assert_eq!(
                database.is_net_logical(net),
                Ok(expected == NetType::Logical)
            );
            assert_eq!(database.is_net_clock(net), Ok(expected == NetType::Clock));
            assert_eq!(database.is_net_power(net), Ok(expected == NetType::Power));
            assert_eq!(database.is_net_ground(net), Ok(expected == NetType::Ground));
            assert_eq!(
                database.is_net_blockage(net),
                Ok(expected == NetType::Blockage)
            );
            assert_eq!(database.is_net_fused(net), Ok(false));
            assert_eq!(
                database.is_net_supply(net),
                Ok(matches!(expected, NetType::Power | NetType::Ground))
            );
        }
    }

    #[test]
    fn net_external_and_automatic_flags_match_hurricane_transitions() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();

        assert_eq!(
            database.set_net_position(net, Point::new(-123, 456)),
            Ok(())
        );
        assert_eq!(database.get_net_position(net), Ok(Point::new(-123, 456)));
        assert_eq!(database.get_net_x(net), Ok(-123));
        assert_eq!(database.get_net_y(net), Ok(456));
        assert_eq!(database.set_net_direction(net, 2), Ok(()));
        assert_eq!(database.set_net_external(net, false), Ok(()));
        assert_eq!(database.get_net_direction(net), Ok(NetDirection::Out));
        assert_eq!(database.set_net_external(net, true), Ok(()));
        assert_eq!(database.is_net_external(net), Ok(true));
        assert_eq!(database.get_net_direction(net), Ok(NetDirection::Out));
        assert_eq!(database.get_net_position(net), Ok(Point::default()));
        assert_eq!(database.set_net_position(net, Point::new(7, -8)), Ok(()));
        assert_eq!(database.set_net_external(net, true), Ok(()));
        assert_eq!(database.get_net_position(net), Ok(Point::new(7, -8)));
        assert_eq!(database.set_net_direction(net, 1), Ok(()));
        assert_eq!(database.set_net_external(net, true), Ok(()));
        assert_eq!(database.get_net_direction(net), Ok(NetDirection::In));
        assert_eq!(database.set_net_external(net, false), Ok(()));
        assert_eq!(database.is_net_external(net), Ok(false));
        assert_eq!(database.get_net_position(net), Ok(Point::new(7, -8)));
        assert_eq!(database.get_net_direction(net), Ok(NetDirection::Undefined));
        assert_eq!(database.set_net_direction(net, 2), Ok(()));
        assert_eq!(database.set_net_external(net, false), Ok(()));
        assert_eq!(database.get_net_direction(net), Ok(NetDirection::Out));

        assert_eq!(database.set_net_automatic(net, true), Ok(()));
        assert_eq!(database.is_net_automatic(net), Ok(true));
        assert_eq!(database.set_net_automatic(net, false), Ok(()));
        assert_eq!(database.is_net_automatic(net), Ok(false));
    }

    #[test]
    fn net_direction_codes_and_python_setter_match_hurricane() {
        let directions = [
            NetDirection::Undefined,
            NetDirection::In,
            NetDirection::Out,
            NetDirection::InOut,
            NetDirection::ConnTristate,
            NetDirection::Tristate,
            NetDirection::Transcv,
            NetDirection::ConnWiredOr,
            NetDirection::WorOut,
            NetDirection::WorInOut,
        ];
        for direction in directions {
            assert_eq!(NetDirection::from_code(direction.code()), Some(direction));
        }
        for code in [-1, 4, 255, 257, 260, 513, 516, i32::MIN, i32::MAX] {
            assert_eq!(NetDirection::from_code(code), None);
        }

        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();
        for (code, expected) in [
            (0, NetDirection::Undefined),
            (1, NetDirection::In),
            (2, NetDirection::Out),
            (3, NetDirection::InOut),
            (258, NetDirection::Tristate),
            (256, NetDirection::Undefined),
            (259, NetDirection::Undefined),
            (512, NetDirection::Undefined),
            (514, NetDirection::Undefined),
            (515, NetDirection::Undefined),
            (-1, NetDirection::Undefined),
        ] {
            assert_eq!(database.set_net_direction(net, code), Ok(()));
            assert_eq!(database.get_net_direction(net), Ok(expected));
        }
    }

    #[test]
    fn terminal_netlist_flag_matches_hurricane_cell_state() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();

        assert_eq!(database.is_cell_terminal_netlist(cell), Ok(false));
        assert_eq!(database.set_cell_terminal_netlist(cell, true), Ok(()));
        assert_eq!(database.is_cell_terminal_netlist(cell), Ok(true));
        assert_eq!(database.set_cell_terminal_netlist(cell, true), Ok(()));
        assert_eq!(database.is_cell_terminal_netlist(cell), Ok(true));
        assert_eq!(database.set_cell_terminal_netlist(cell, false), Ok(()));
        assert_eq!(database.is_cell_terminal_netlist(cell), Ok(false));
    }

    #[test]
    fn rejects_invalid_net_and_cell_handles() {
        let mut first = DataBase::create();
        let mut second = DataBase::create();
        let first_root = first.create_library(None, "first").unwrap();
        let second_root = second.create_library(None, "second").unwrap();
        let first_cell = first.create_cell(first_root, "top").unwrap();
        let second_cell = second.create_cell(second_root, "top").unwrap();
        let foreign = second.create_net(second_cell, "foreign").unwrap();
        let stale = first.create_net(first_cell, "stale").unwrap();
        first.destroy_net(stale).unwrap();
        let fabricated = NetId {
            database: first.id,
            index: 99,
        };

        assert_eq!(
            first.create_net(second_cell, "bad"),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.get_net(second_cell, "foreign"),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(first.get_nets(second_cell), Err(DatabaseError::InvalidCell));
        assert_eq!(
            first.get_external_nets(second_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.get_clock_nets(second_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.get_supply_nets(second_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.get_power_nets(second_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            first.get_ground_nets(second_cell),
            Err(DatabaseError::InvalidCell)
        );
        for id in [foreign, stale, fabricated] {
            assert_eq!(
                first.add_net_alias(id, "alias"),
                Err(DatabaseError::InvalidNet)
            );
            assert_eq!(
                first.remove_net_alias(id, "alias"),
                Err(DatabaseError::InvalidNet)
            );
            assert_eq!(first.get_net_name(id), Err(DatabaseError::InvalidNet));
            assert_eq!(
                first.set_net_name(id, "renamed"),
                Err(DatabaseError::InvalidNet)
            );
            assert_eq!(first.get_net_cell(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.is_net_global(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.is_net_external(id), Err(DatabaseError::InvalidNet));
            assert_eq!(
                first.set_net_external(id, true),
                Err(DatabaseError::InvalidNet)
            );
            assert_eq!(first.is_net_automatic(id), Err(DatabaseError::InvalidNet));
            assert_eq!(
                first.set_net_automatic(id, true),
                Err(DatabaseError::InvalidNet)
            );
            assert_eq!(first.get_net_type(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.get_net_position(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.get_net_x(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.get_net_y(id), Err(DatabaseError::InvalidNet));
            assert_eq!(
                first.set_net_position(id, Point::default()),
                Err(DatabaseError::InvalidNet)
            );
            assert_eq!(first.get_net_direction(id), Err(DatabaseError::InvalidNet));
            assert_eq!(
                first.set_net_direction(id, 1),
                Err(DatabaseError::InvalidNet)
            );
            assert_eq!(first.is_net_logical(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.is_net_clock(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.is_net_power(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.is_net_ground(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.is_net_blockage(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.is_net_fused(id), Err(DatabaseError::InvalidNet));
            assert_eq!(first.is_net_supply(id), Err(DatabaseError::InvalidNet));
            assert_eq!(
                first.set_net_global(id, true),
                Err(DatabaseError::InvalidNet)
            );
            assert_eq!(first.set_net_type(id, 2), Err(DatabaseError::InvalidNet));
            assert_eq!(first.destroy_net(id), Err(DatabaseError::InvalidNet));
        }
        assert_eq!(first.get_nets(first_cell), Ok(Vec::new()));
    }

    #[test]
    fn corrupted_net_ownership_links_fail_safely() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();
        let invalid_cell = CellId {
            database: database.id,
            index: 99,
        };
        database.nets[net.index].as_mut().unwrap().cell = invalid_cell;
        assert_eq!(
            database.set_net_name(net, "renamed"),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.add_net_alias(net, "alias"),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.remove_net_alias(net, "alias"),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(database.destroy_net(net), Err(DatabaseError::InvalidCell));
        assert_eq!(database.get_net_name(net), Ok("signal"));
        database.nets[net.index].as_mut().unwrap().cell = CellId {
            database: database.id.wrapping_add(1),
            index: cell.index,
        };
        assert_eq!(
            database.set_net_name(net, "renamed"),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(database.get_net_name(net), Ok("signal"));

        let mut other = DataBase::create();
        let root = other.create_library(None, "root").unwrap();
        let cell = other.create_cell(root, "top").unwrap();
        let database_id = other.id;
        other.cell_mut(cell).unwrap().nets.push(NetId {
            database: database_id,
            index: 99,
        });
        assert_eq!(other.destroy_cell(cell), Err(DatabaseError::InvalidNet));
        assert_eq!(other.get_cell_name(cell), Ok("top"));
    }

    #[test]
    fn destroying_cells_and_databases_invalidates_owned_nets() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let cell = database.create_cell(root, "top").unwrap();
        let net = database.create_net(cell, "signal").unwrap();

        assert_eq!(database.destroy_cell(cell), Ok(()));
        assert_eq!(database.get_net_name(net), Err(DatabaseError::InvalidNet));
        assert_eq!(database.destroy_net(net), Err(DatabaseError::InvalidNet));

        let cell = database.create_cell(root, "next").unwrap();
        let net = database.create_net(cell, "signal").unwrap();
        database.destroy().unwrap();
        assert_eq!(
            database.create_net(cell, "new"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_net(cell, "signal"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.get_nets(cell), Err(DatabaseError::Destroyed));
        assert_eq!(database.get_net_name(net), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.set_net_name(net, "renamed"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.get_net_cell(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.is_net_global(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.is_net_external(net), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.set_net_external(net, true),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.is_net_automatic(net),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.set_net_automatic(net, true),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.get_net_type(net), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.get_net_position(net),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.get_net_x(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.get_net_y(net), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.set_net_position(net, Point::default()),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.get_net_direction(net),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            database.set_net_direction(net, 1),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.is_net_logical(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.is_net_clock(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.is_net_power(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.is_net_ground(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.is_net_blockage(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.is_net_fused(net), Err(DatabaseError::Destroyed));
        assert_eq!(database.is_net_supply(net), Err(DatabaseError::Destroyed));
        assert_eq!(
            database.set_net_global(net, true),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(database.set_net_type(net, 2), Err(DatabaseError::Destroyed));
        assert_eq!(database.destroy_net(net), Err(DatabaseError::Destroyed));
    }

    #[test]
    fn instances_create_lookup_rename_and_track_placement() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let owner = database.create_cell(root, "top").unwrap();
        let master = database.create_cell(root, "leaf").unwrap();
        let first = database.create_instance(owner, "u0", master).unwrap();
        let fixed = database
            .create_instance_with(
                owner,
                "u1",
                master,
                Transformation::new(5, -7, Orientation::R1),
                PlacementStatus::Fixed,
            )
            .unwrap();

        assert_eq!(database.get_instances(owner), Ok(vec![first, fixed]));
        assert_eq!(database.get_instance(owner, "u0"), Ok(Some(first)));
        assert_eq!(database.get_instance(owner, "missing"), Ok(None));
        assert_eq!(database.get_instance_name(first), Ok("u0"));
        assert_eq!(database.get_instance_cell(first), Ok(owner));
        assert_eq!(database.get_instance_master_cell(first), Ok(master));
        assert_eq!(
            database.get_instance_transformation(first),
            Ok(Transformation::default())
        );
        assert_eq!(
            database.get_instance_placement_status(first),
            Ok(PlacementStatus::Unplaced)
        );
        assert!(database.is_instance_unplaced(first).unwrap());
        assert!(!database.is_instance_placed(first).unwrap());
        assert!(!database.is_instance_fixed(first).unwrap());
        assert_eq!(
            database.get_instance_transformation(fixed),
            Ok(Transformation::new(5, -7, Orientation::R1))
        );
        assert_eq!(
            database.get_instance_placement_status(fixed),
            Ok(PlacementStatus::Fixed)
        );
        assert!(!database.is_instance_unplaced(fixed).unwrap());
        assert!(!database.is_instance_placed(fixed).unwrap());
        assert!(database.is_instance_fixed(fixed).unwrap());

        database
            .set_instance_placement_status(first, PlacementStatus::Placed)
            .unwrap();
        assert_eq!(
            database.get_instance_placement_status(first),
            Ok(PlacementStatus::Placed)
        );
        assert!(!database.is_instance_unplaced(first).unwrap());
        assert!(database.is_instance_placed(first).unwrap());
        assert!(!database.is_instance_fixed(first).unwrap());
        database
            .set_instance_transformation(first, Transformation::new(-3, 9, Orientation::My))
            .unwrap();
        assert_eq!(
            database.get_instance_transformation(first),
            Ok(Transformation::new(-3, 9, Orientation::My))
        );

        database.set_instance_name(first, "renamed").unwrap();
        assert_eq!(database.set_instance_name(first, "renamed"), Ok(()));
        assert_eq!(database.get_instance_name(first), Ok("renamed"));
        assert_eq!(database.get_instance(owner, "u0"), Ok(None));
        assert_eq!(database.get_instance(owner, "renamed"), Ok(Some(first)));
        assert_eq!(
            database.create_instance(owner, "", master),
            Err(DatabaseError::EmptyName)
        );
        assert_eq!(
            database.create_instance(owner, "u1", master),
            Err(DatabaseError::DuplicateInstance)
        );
        assert_eq!(
            database.set_instance_name(first, "u1"),
            Err(DatabaseError::DuplicateInstance)
        );
        assert_eq!(
            database.set_instance_name(first, ""),
            Err(DatabaseError::EmptyName)
        );
        assert_eq!(database.get_instance_name(first), Ok("renamed"));
    }

    #[test]
    fn instance_bounds_and_cell_bounds_transform_master_geometry() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let master = database.create_cell(root, "master").unwrap();
        let owner = database.create_cell(root, "owner").unwrap();
        let net = database.create_net(master, "shape").unwrap();
        let technology = database.create_technology("tech").unwrap();
        let layer = database
            .create_basic_layer(technology, "metal1", Material::Metal, 1, 1)
            .unwrap();
        database
            .set_abutment_box(master, HardwareBox::new(1, 2, 10, 20))
            .unwrap();
        database.create_contact(net, layer, -20, 30, 4, 6).unwrap();
        database
            .set_abutment_box(owner, HardwareBox::new(-100, -100, -90, -90))
            .unwrap();
        let instance = database
            .create_instance_with(
                owner,
                "u_master",
                master,
                Transformation::new(50, 100, Orientation::R1),
                PlacementStatus::Placed,
            )
            .unwrap();

        assert_eq!(
            database.get_bounding_box(master),
            Ok(HardwareBox::new(-22, 2, 10, 33))
        );
        assert_eq!(
            database.get_instance_abutment_box(instance),
            Ok(HardwareBox::new(30, 101, 48, 110))
        );
        assert_eq!(
            database.get_instance_bounding_box(instance),
            Ok(HardwareBox::new(17, 78, 48, 110))
        );
        assert_eq!(
            database.get_bounding_box(owner),
            Ok(HardwareBox::new(-100, -100, 48, 110))
        );

        let top = database.create_cell(root, "top").unwrap();
        database.create_instance(top, "u_owner", owner).unwrap();
        assert_eq!(
            database.get_bounding_box(top),
            Ok(HardwareBox::new(-100, -100, 48, 110))
        );

        let overflow_master = database.create_cell(root, "overflow-master").unwrap();
        let overflow_owner = database.create_cell(root, "overflow-owner").unwrap();
        database
            .set_abutment_box(
                overflow_master,
                HardwareBox::new(Unit::MAX, 0, Unit::MAX, 1),
            )
            .unwrap();
        let overflow = database
            .create_instance_with(
                overflow_owner,
                "u_overflow",
                overflow_master,
                Transformation::new(1, 0, Orientation::Id),
                PlacementStatus::Unplaced,
            )
            .unwrap();
        assert_eq!(
            database.get_instance_abutment_box(overflow),
            Err(DatabaseError::ArithmeticOverflow)
        );
        assert_eq!(
            database.get_instance_bounding_box(overflow),
            Err(DatabaseError::ArithmeticOverflow)
        );
        assert_eq!(
            database.get_bounding_box(overflow_owner),
            Err(DatabaseError::ArithmeticOverflow)
        );
    }

    #[test]
    fn instance_api_errors_cover_invalid_handles_and_corrupt_records() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let owner = database.create_cell(root, "owner").unwrap();
        let master = database.create_cell(root, "master").unwrap();
        let instance = database.create_instance(owner, "u", master).unwrap();
        let stale_cell = CellId {
            database: database.id,
            index: 99,
        };
        let stale_instance = InstanceId {
            database: database.id,
            index: 99,
        };

        assert_eq!(
            database.create_instance_with(
                stale_cell,
                "bad-owner",
                master,
                Transformation::default(),
                PlacementStatus::Unplaced,
            ),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.create_instance_with(
                owner,
                "bad-master",
                stale_cell,
                Transformation::default(),
                PlacementStatus::Unplaced,
            ),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.get_instance(stale_cell, "u"),
            Err(DatabaseError::InvalidCell)
        );
        database
            .cell_mut(owner)
            .unwrap()
            .instance_names
            .insert(intern_name("stale"), stale_instance);
        assert_eq!(
            database.get_instance(owner, "stale"),
            Err(DatabaseError::InvalidInstance)
        );
        database
            .cell_mut(owner)
            .unwrap()
            .instance_names
            .remove("stale");
        database
            .cell_mut(owner)
            .unwrap()
            .instances
            .push(stale_instance);
        assert_eq!(
            database.get_instances(owner),
            Err(DatabaseError::InvalidInstance)
        );
        database.cell_mut(owner).unwrap().instances.pop();

        assert_eq!(
            database.get_instance_cell(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.get_instance_master_cell(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.get_instance_transformation(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.get_instance_placement_status(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.is_instance_unplaced(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.is_instance_placed(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.is_instance_fixed(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.set_instance_name(stale_instance, "stale"),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.set_instance_transformation(stale_instance, Transformation::default()),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.set_instance_placement_status(stale_instance, PlacementStatus::Placed),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.set_instance_master_cell(stale_instance, master),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.set_instance_master_cell(instance, stale_cell),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.destroy_instance(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.get_instance_abutment_box(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.get_instance_bounding_box(stale_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.get_bounding_box(stale_cell),
            Err(DatabaseError::InvalidCell)
        );

        let bad_owner = database.create_cell(root, "bad-owner-link").unwrap();
        let bad_owner_instance = database.create_instance(bad_owner, "u", master).unwrap();
        database.instance_mut(bad_owner_instance).unwrap().cell = stale_cell;
        assert_eq!(
            database.set_instance_name(bad_owner_instance, "renamed"),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.destroy_instance(bad_owner_instance),
            Err(DatabaseError::InvalidCell)
        );
        database.instance_mut(bad_owner_instance).unwrap().cell = bad_owner;

        let bad_master_owner = database.create_cell(root, "bad-master-owner").unwrap();
        let bad_master_instance = database
            .create_instance(owner, "bad-master", master)
            .unwrap();
        database
            .instance_mut(bad_master_instance)
            .unwrap()
            .master_cell = stale_cell;
        assert_eq!(
            database.get_instance_abutment_box(bad_master_instance),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.get_instance_bounding_box(bad_master_instance),
            Err(DatabaseError::InvalidCell)
        );
        database
            .instance_mut(bad_master_instance)
            .unwrap()
            .master_cell = master;

        let stale_net = NetId {
            database: database.id,
            index: 99,
        };
        let broken_net_cell = database.create_cell(root, "broken-net").unwrap();
        let nested_instance = database
            .create_instance(bad_master_owner, "u_broken_net", broken_net_cell)
            .unwrap();
        database
            .cell_mut(broken_net_cell)
            .unwrap()
            .nets
            .push(stale_net);
        assert_eq!(
            database.get_bounding_box(broken_net_cell),
            Err(DatabaseError::InvalidNet)
        );
        assert_eq!(
            database.get_instance_bounding_box(nested_instance),
            Err(DatabaseError::InvalidNet)
        );

        let bad_components_cell = database.create_cell(root, "bad-components").unwrap();
        let bad_components_net = database.create_net(bad_components_cell, "n").unwrap();
        let stale_component = ComponentId {
            database: database.id,
            index: 99,
        };
        database
            .net_mut(bad_components_net)
            .unwrap()
            .components
            .push(stale_component);
        assert_eq!(
            database.get_bounding_box(bad_components_cell),
            Err(DatabaseError::InvalidComponent)
        );
        database
            .net_mut(bad_components_net)
            .unwrap()
            .components
            .clear();

        let technology = database.create_technology("tech").unwrap();
        let layer = database
            .create_basic_layer(technology, "metal1", Material::Metal, 1, 1)
            .unwrap();
        let overflow_net = database
            .create_net(bad_components_cell, "overflow")
            .unwrap();
        database
            .create_contact(overflow_net, layer, Unit::MAX, 0, 4, 4)
            .unwrap();
        assert_eq!(
            database.get_bounding_box(bad_components_cell),
            Err(DatabaseError::ArithmeticOverflow)
        );

        let stale_instance_cell = database.create_cell(root, "stale-instance").unwrap();
        database
            .cell_mut(stale_instance_cell)
            .unwrap()
            .instances
            .push(stale_instance);
        assert_eq!(
            database.get_bounding_box(stale_instance_cell),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.destroy_cell(stale_instance_cell),
            Err(DatabaseError::InvalidInstance)
        );
        database
            .cell_mut(stale_instance_cell)
            .unwrap()
            .instances
            .clear();

        assert_eq!(
            database.would_create_hierarchy_cycle(stale_cell, master),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.would_create_hierarchy_cycle(owner, stale_cell),
            Err(DatabaseError::InvalidCell)
        );
        let diamond = database.create_cell(root, "diamond").unwrap();
        let left = database.create_cell(root, "left").unwrap();
        let right = database.create_cell(root, "right").unwrap();
        let shared = database.create_cell(root, "shared").unwrap();
        let outside = database.create_cell(root, "outside").unwrap();
        database.create_instance(left, "shared", shared).unwrap();
        database.create_instance(right, "shared", shared).unwrap();
        database.create_instance(diamond, "left", left).unwrap();
        database.create_instance(diamond, "right", right).unwrap();
        assert_eq!(
            database.would_create_hierarchy_cycle(outside, diamond),
            Ok(false)
        );

        let bad_hierarchy = database.create_cell(root, "bad-hierarchy").unwrap();
        let bad_hierarchy_instance = database
            .create_instance(bad_hierarchy, "u", master)
            .unwrap();
        database
            .cell_mut(bad_hierarchy)
            .unwrap()
            .instances
            .push(stale_instance);
        assert_eq!(
            database.set_instance_master_cell(instance, bad_hierarchy),
            Err(DatabaseError::InvalidInstance)
        );
        database.cell_mut(bad_hierarchy).unwrap().instances.pop();
        database
            .instance_mut(bad_hierarchy_instance)
            .unwrap()
            .master_cell = stale_cell;
        assert_eq!(
            database.set_instance_master_cell(instance, bad_hierarchy),
            Err(DatabaseError::InvalidCell)
        );
        database
            .instance_mut(bad_hierarchy_instance)
            .unwrap()
            .master_cell = master;

        let misplaced = database.create_cell(root, "misplaced").unwrap();
        database
            .cell_mut(misplaced)
            .unwrap()
            .instances
            .push(bad_hierarchy_instance);
        assert_eq!(
            database.would_create_hierarchy_cycle(outside, misplaced),
            Err(DatabaseError::InvalidInstance)
        );

        let mut destroyed = DataBase::create();
        let destroyed_root = destroyed.create_library(None, "root").unwrap();
        let destroyed_owner = destroyed.create_cell(destroyed_root, "owner").unwrap();
        let destroyed_master = destroyed.create_cell(destroyed_root, "master").unwrap();
        let destroyed_instance = destroyed
            .create_instance(destroyed_owner, "u", destroyed_master)
            .unwrap();
        destroyed.destroy().unwrap();
        assert_eq!(
            destroyed.create_instance_with(
                destroyed_owner,
                "u2",
                destroyed_master,
                Transformation::default(),
                PlacementStatus::Unplaced,
            ),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.get_instance(destroyed_owner, "u"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.get_instances(destroyed_owner),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.get_instance_cell(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.get_instance_master_cell(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.get_instance_transformation(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.get_instance_placement_status(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.is_instance_unplaced(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.is_instance_placed(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.is_instance_fixed(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.set_instance_name(destroyed_instance, "renamed"),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.set_instance_transformation(destroyed_instance, Transformation::default()),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.set_instance_placement_status(destroyed_instance, PlacementStatus::Placed),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.set_instance_master_cell(destroyed_instance, destroyed_master),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.destroy_instance(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.get_instance_abutment_box(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.get_instance_bounding_box(destroyed_instance),
            Err(DatabaseError::Destroyed)
        );
        assert_eq!(
            destroyed.get_bounding_box(destroyed_owner),
            Err(DatabaseError::Destroyed)
        );
    }

    #[test]
    fn instances_reject_cycles_and_invalid_handles_without_mutation() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let a = database.create_cell(root, "a").unwrap();
        let b = database.create_cell(root, "b").unwrap();
        let c = database.create_cell(root, "c").unwrap();
        let spare = database.create_cell(root, "spare").unwrap();
        let a_to_b = database.create_instance(a, "b", b).unwrap();
        database.create_instance(b, "c", c).unwrap();
        let c_to_spare = database.create_instance(c, "spare", spare).unwrap();

        assert_eq!(
            database.create_instance(a, "self", a),
            Err(DatabaseError::CyclicHierarchy)
        );
        assert_eq!(
            database.create_instance(c, "cycle", a),
            Err(DatabaseError::CyclicHierarchy)
        );
        assert_eq!(
            database.set_instance_master_cell(c_to_spare, a),
            Err(DatabaseError::CyclicHierarchy)
        );
        assert_eq!(database.get_instance_master_cell(c_to_spare), Ok(spare));
        database.set_instance_master_cell(a_to_b, spare).unwrap();
        assert_eq!(database.get_instance_master_cell(a_to_b), Ok(spare));

        let mut other = DataBase::create();
        let other_root = other.create_library(None, "other").unwrap();
        let foreign_cell = other.create_cell(other_root, "foreign").unwrap();
        let foreign_instance = other.create_instance(foreign_cell, "u", foreign_cell);
        assert_eq!(foreign_instance, Err(DatabaseError::CyclicHierarchy));
        let foreign_master = other.create_cell(other_root, "foreign-master").unwrap();
        let foreign_instance = other
            .create_instance(foreign_cell, "u", foreign_master)
            .unwrap();
        assert_eq!(
            database.get_instance_name(foreign_instance),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.set_instance_transformation(foreign_instance, Transformation::default()),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            other.create_instance(foreign_cell, "bad-master", spare),
            Err(DatabaseError::InvalidCell)
        );
        assert_eq!(
            database.get_instances(foreign_cell),
            Err(DatabaseError::InvalidCell)
        );

        let fabricated = InstanceId {
            database: root.database,
            index: 99,
        };
        assert_eq!(
            database.get_instance_name(fabricated),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.set_instance_transformation(fabricated, Transformation::default()),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.destroy_instance(fabricated),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(database.get_instances(a), Ok(vec![a_to_b]));
    }

    #[test]
    fn instance_status_codes_and_corrupt_ownership_links_are_checked() {
        for (code, status) in [
            (0, PlacementStatus::Unplaced),
            (1, PlacementStatus::Placed),
            (2, PlacementStatus::Fixed),
        ] {
            assert_eq!(PlacementStatus::from_code(code), Some(status));
            assert_eq!(status.code(), code);
        }
        assert_eq!(PlacementStatus::from_code(-1), None);
        assert_eq!(PlacementStatus::from_code(3), None);

        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let owner = database.create_cell(root, "owner").unwrap();
        let misplaced_owner = database.create_cell(root, "misplaced-owner").unwrap();
        let master = database.create_cell(root, "master").unwrap();
        let instance = database.create_instance(owner, "u", master).unwrap();

        database
            .cell_mut(misplaced_owner)
            .unwrap()
            .instance_names
            .insert(intern_name("alias"), instance);
        assert_eq!(
            database.get_instance(misplaced_owner, "alias"),
            Err(DatabaseError::InvalidInstance)
        );
        database
            .cell_mut(misplaced_owner)
            .unwrap()
            .instance_names
            .remove("alias");
        database
            .cell_mut(misplaced_owner)
            .unwrap()
            .instances
            .push(instance);
        assert_eq!(
            database.get_instances(misplaced_owner),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.get_bounding_box(misplaced_owner),
            Err(DatabaseError::InvalidInstance)
        );
        database
            .cell_mut(misplaced_owner)
            .unwrap()
            .instances
            .clear();

        database.cell_mut(owner).unwrap().instances.clear();
        assert_eq!(
            database.set_instance_name(instance, "renamed"),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(
            database.destroy_instance(instance),
            Err(DatabaseError::InvalidInstance)
        );
        database.cell_mut(owner).unwrap().instances.push(instance);

        let net = database.create_net(owner, "signal").unwrap();
        let other_net = database.create_net(misplaced_owner, "other").unwrap();
        let technology = database.create_technology("tech").unwrap();
        let layer = database
            .create_basic_layer(technology, "metal1", Material::Metal, 1, 1)
            .unwrap();
        let contact = database.create_contact(net, layer, 0, 0, 2, 2).unwrap();
        let original_cell = database.net_mut(net).unwrap().cell;
        database.net_mut(net).unwrap().cell = misplaced_owner;
        assert_eq!(
            database.get_bounding_box(owner),
            Err(DatabaseError::InvalidNet)
        );
        database.net_mut(net).unwrap().cell = original_cell;
        let component_index = contact.component_id().index;
        let original_net = database.components[component_index].as_ref().unwrap().net;
        database.components[component_index].as_mut().unwrap().net = Some(other_net);
        assert_eq!(
            database.get_bounding_box(owner),
            Err(DatabaseError::InvalidComponent)
        );
        database.components[component_index].as_mut().unwrap().net = original_net;
        assert_eq!(
            database.get_bounding_box(owner),
            Ok(HardwareBox::new(-1, -1, 1, 1))
        );

        let mut other = DataBase::create();
        let other_root = other.create_library(None, "other").unwrap();
        let foreign_owner = other.create_cell(other_root, "foreign-owner").unwrap();
        let foreign_master = other.create_cell(other_root, "foreign-master").unwrap();
        let foreign = other
            .create_instance(foreign_owner, "u", foreign_master)
            .unwrap();
        assert!(matches!(
            database.instance(foreign),
            Err(DatabaseError::InvalidInstance)
        ));
        assert!(matches!(
            database.instance_mut(foreign),
            Err(DatabaseError::InvalidInstance)
        ));

        let cycle_root = database.create_cell(root, "cycle-root").unwrap();
        let cycle_child = database.create_cell(root, "cycle-child").unwrap();
        let cycle_owner = database.create_cell(root, "cycle-owner").unwrap();
        database
            .create_instance(cycle_root, "child", cycle_child)
            .unwrap();
        let child_to_root = database
            .create_instance(cycle_child, "root", master)
            .unwrap();
        database.instance_mut(child_to_root).unwrap().master_cell = cycle_root;
        assert!(
            database
                .create_instance(cycle_owner, "independent", cycle_root)
                .is_ok()
        );

        let bad_owner = database.create_cell(root, "bad-owner").unwrap();
        let bad_master = database.create_cell(root, "bad-master").unwrap();
        let misplaced_instance = database
            .create_instance(bad_owner, "misplaced", master)
            .unwrap();
        database
            .cell_mut(bad_master)
            .unwrap()
            .instances
            .push(misplaced_instance);
        assert_eq!(
            database.create_instance(cycle_owner, "corrupt", bad_master),
            Err(DatabaseError::InvalidInstance)
        );
    }

    #[test]
    fn destroying_cells_and_instances_invalidates_owned_and_master_references() {
        let mut database = DataBase::create();
        let root = database.create_library(None, "root").unwrap();
        let master = database.create_cell(root, "master").unwrap();
        let owner = database.create_cell(root, "owner").unwrap();
        let top = database.create_cell(root, "top").unwrap();
        let owned_by_owner = database.create_instance(owner, "u_master", master).unwrap();
        let owned_by_top = database.create_instance(top, "u_owner", owner).unwrap();
        let disposable = database
            .create_instance(top, "u_disposable", master)
            .unwrap();

        database.destroy_instance(disposable).unwrap();
        assert_eq!(
            database.get_instance_name(disposable),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(database.get_instances(top), Ok(vec![owned_by_top]));

        database
            .cell_mut(master)
            .unwrap()
            .instances
            .push(owned_by_owner);
        database.destroy_cell(master).unwrap();
        assert_eq!(
            database.get_instance_name(owned_by_owner),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(database.get_instance_name(owned_by_top), Ok("u_owner"));
        assert_eq!(database.get_instances(owner), Ok(Vec::new()));

        database.destroy_cell(owner).unwrap();
        assert_eq!(
            database.get_instance_name(owned_by_top),
            Err(DatabaseError::InvalidInstance)
        );
        assert_eq!(database.get_instances(top), Ok(Vec::new()));

        let reusable = database.create_cell(root, "reusable").unwrap();
        let leaf = database.create_cell(root, "leaf").unwrap();
        let instance = database.create_instance(reusable, "u_leaf", leaf).unwrap();
        database.destroy().unwrap();
        assert_eq!(
            database.get_instance_name(instance),
            Err(DatabaseError::Destroyed)
        );
    }
}
