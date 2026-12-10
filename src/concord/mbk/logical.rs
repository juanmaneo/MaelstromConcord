use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::util::{InternedName, namealloc, with_canonical};

mod chain;
mod edit;
mod element;
mod flatten;
mod rcn;
mod user;

pub use chain::{LogicalConnectorRef, LogicalSignalChains};
pub use element::{
    LogicalPassive, LogicalPassiveKind, LogicalPassiveParams, LogicalPassiveTerminal,
    LogicalPassiveType, LogicalTransistor, LogicalTransistorGeometry, LogicalTransistorSignals,
    LogicalTransistorTerminal, LogicalTransistorType,
};
pub use rcn::{
    LogicalRcCoupling, LogicalRcCouplingId, LogicalRcNetwork, LogicalRcNetworkId, LogicalRcNode,
    LogicalRcNodeFlags, LogicalRcNodeId, LogicalRcWire, LogicalRcWireFlags, LogicalRcWireId,
    LogicalRcWireLayer, LogicalRcWireParams,
};
pub use user::{LogicalObject, LogicalUserValue};

use user::UserData;

static NEXT_LOGICAL_DATABASE_ID: AtomicU64 = AtomicU64::new(1);

/// Default signal block size (`SIGSIZE` in `mut.h`) reported by `getsigsize`.
pub const DEFAULT_SIGNAL_SIZE: usize = 1024;

/// Alliance logical signal visibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogicalSignalType {
    /// A signal visible only within its figure.
    Internal,
    /// A signal visible at the figure boundary.
    External,
}

impl LogicalSignalType {
    /// Converts an Alliance signal type character to a Concord value.
    #[must_use]
    pub const fn from_code(code: char) -> Option<Self> {
        match code {
            'I' => Some(Self::Internal),
            'E' => Some(Self::External),
            _ => None,
        }
    }

    /// Returns the Alliance signal type character.
    #[must_use]
    pub const fn code(self) -> char {
        match self {
            Self::Internal => 'I',
            Self::External => 'E',
        }
    }
}

/// Alliance logical connector directions accepted by `addlocon`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogicalDirection {
    /// Input connector (`I`).
    Input,
    /// Output connector (`O`).
    Output,
    /// Unknown direction (`X`).
    Unknown,
    /// Bidirectional connector (`B`).
    InOut,
    /// Tristate output (`Z`).
    Tristate,
    /// Transceiver connector (`T`).
    Transceiver,
    /// Second transceiver connector code (`P`).
    Transceiver2,
    /// Third transceiver connector code (`R`).
    Transceiver3,
    /// Fourth transceiver connector code (`L`).
    Transceiver4,
}

impl LogicalDirection {
    /// Converts an Alliance direction character to a Concord value.
    #[must_use]
    pub const fn from_code(code: char) -> Option<Self> {
        match code {
            'I' => Some(Self::Input),
            'O' => Some(Self::Output),
            'X' => Some(Self::Unknown),
            'B' => Some(Self::InOut),
            'Z' => Some(Self::Tristate),
            'T' => Some(Self::Transceiver),
            'P' => Some(Self::Transceiver2),
            'R' => Some(Self::Transceiver3),
            'L' => Some(Self::Transceiver4),
            _ => None,
        }
    }

    /// Returns the Alliance direction character.
    #[must_use]
    pub const fn code(self) -> char {
        match self {
            Self::Input => 'I',
            Self::Output => 'O',
            Self::Unknown => 'X',
            Self::InOut => 'B',
            Self::Tristate => 'Z',
            Self::Transceiver => 'T',
            Self::Transceiver2 => 'P',
            Self::Transceiver3 => 'R',
            Self::Transceiver4 => 'L',
        }
    }

    /// Returns whether a connector with this direction can receive a value (`I`, `B`, `T`).
    #[must_use]
    pub const fn is_receiving(self) -> bool {
        matches!(
            self,
            Self::Input
                | Self::InOut
                | Self::Transceiver
                | Self::Transceiver2
                | Self::Transceiver3
                | Self::Transceiver4
        )
    }

    /// Returns whether a connector with this direction can drive a value (`O`, `B`, `Z`, `T`).
    #[must_use]
    pub const fn is_driving(self) -> bool {
        matches!(
            self,
            Self::Output
                | Self::InOut
                | Self::Tristate
                | Self::Transceiver
                | Self::Transceiver2
                | Self::Transceiver3
                | Self::Transceiver4
        )
    }
}

/// Alliance logical figure load mode (`MODE` field of `lofig_list`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogicalFigureMode {
    /// The whole figure is present (`A`).
    All,
    /// Only the interface is present (`P`).
    Interface,
}

impl LogicalFigureMode {
    /// Converts an Alliance mode character to a Concord value.
    #[must_use]
    pub const fn from_code(code: char) -> Option<Self> {
        match code {
            'A' => Some(Self::All),
            'P' => Some(Self::Interface),
            _ => None,
        }
    }

    /// Returns the Alliance mode character.
    #[must_use]
    pub const fn code(self) -> char {
        match self {
            Self::All => 'A',
            Self::Interface => 'P',
        }
    }
}

/// Errors reported by logical MBK database operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogicalError {
    /// An object name is empty.
    EmptyName,
    /// A figure name is already present.
    DuplicateFigure,
    /// A signal index is zero or already present in the figure.
    DuplicateSignalIndex,
    /// A signal index is not positive.
    InvalidSignalIndex,
    /// A connector name is already present in the figure.
    DuplicateConnector,
    /// An instance name is already present in the figure.
    DuplicateInstance,
    /// An instance directly instantiates its containing figure.
    RecursiveInstance,
    /// An instance's mapping count differs from its model's connector count.
    ConnectorCountMismatch,
    /// An external model connector has no corresponding instance terminal during flattening.
    ConnectorMismatch,
    /// A scalar connector name or vector radical has already been used.
    DuplicateConnectorRadical,
    /// A vector connector suffix contains characters other than ASCII digits.
    InvalidConnectorVectorIndex,
    /// A vector index cannot be represented as a signed 32-bit integer.
    ConnectorVectorIndexOverflow,
    /// A vector radical reappears after its contiguous group has ended.
    NonContiguousConnectorVector,
    /// Vector indices do not follow a constant step of exactly one.
    InvalidConnectorVectorOrder,
    /// A figure handle is foreign or stale.
    InvalidFigure,
    /// A signal handle is foreign or stale.
    InvalidSignal,
    /// A connector handle is foreign or stale.
    InvalidConnector,
    /// An instance handle is foreign or stale.
    InvalidInstance,
    /// A signal type character is not supported by the logical API.
    InvalidSignalType,
    /// A connector direction character is not supported by `addlocon`.
    InvalidDirection,
    /// A transistor handle is foreign or stale.
    InvalidTransistor,
    /// A capacitor, resistor, or inductor handle is foreign or stale.
    InvalidPassive,
    /// A capacitor, resistor, or inductor type is not valid for its kind.
    InvalidPassiveType,
    /// A logical signal already owns a parasitic RC network.
    DuplicateRcNetwork,
    /// A parasitic network handle is foreign or stale.
    InvalidRcNetwork,
    /// A per-signal parasitic node table already exists.
    RcNodeTableAlreadyBuilt,
    /// A per-signal parasitic node table does not exist.
    RcNodeTableNotBuilt,
    /// The next parasitic node index cannot be represented.
    RcNodeIndexOverflow,
    /// A sparse-table node index is negative.
    InvalidRcNodeIndex,
    /// A parasitic node handle is foreign or stale.
    InvalidRcNode,
    /// A built RCN node's degree flags or remaining adjacency cannot support wire removal.
    InvalidRcNodeDegreeFlags { node_index: i64, flags: u64 },
    /// A wire to remove has no matching adjacency entry in its built node table.
    RcWireNotInNodeTable { node_index: i64 },
    /// A parasitic wire handle is foreign or stale.
    InvalidRcWire,
    /// A parasitic coupling handle is foreign or stale.
    InvalidRcCoupling,
    /// A signal block size is zero.
    InvalidSignalSize,
    /// The signal block size cannot change once the figure has had a signal.
    SignalBlocksAllocated,
    /// A figure mode character is not `A` or `P`.
    InvalidMode,
}

impl fmt::Display for LogicalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyName => "logical MBK names cannot be empty",
            Self::DuplicateFigure => "logical figure name already exists",
            Self::DuplicateSignalIndex => "logical signal index already exists",
            Self::InvalidSignalIndex => "logical signal index must be positive",
            Self::DuplicateConnector => "logical connector name already exists",
            Self::DuplicateInstance => "logical instance name already exists",
            Self::RecursiveInstance => "a logical figure cannot instantiate itself",
            Self::ConnectorCountMismatch => {
                "instance mapping count differs from model connector count"
            }
            Self::ConnectorMismatch => "flattened model connector has no instance terminal",
            Self::DuplicateConnectorRadical => "logical connector radical is used more than once",
            Self::InvalidConnectorVectorIndex => {
                "logical connector vector index must contain only ASCII digits"
            }
            Self::ConnectorVectorIndexOverflow => {
                "logical connector vector index exceeds the supported integer range"
            }
            Self::NonContiguousConnectorVector => {
                "logical connector vector radical is not contiguous"
            }
            Self::InvalidConnectorVectorOrder => {
                "logical connector vector indices do not follow a constant unit step"
            }
            Self::InvalidFigure => "logical figure handle is foreign or stale",
            Self::InvalidSignal => "logical signal handle is foreign or stale",
            Self::InvalidConnector => "logical connector handle is foreign or stale",
            Self::InvalidInstance => "logical instance handle is foreign or stale",
            Self::InvalidSignalType => "logical signal type is unsupported",
            Self::InvalidDirection => "logical connector direction is unsupported",
            Self::InvalidTransistor => "logical transistor handle is foreign or stale",
            Self::InvalidPassive => "logical passive element handle is foreign or stale",
            Self::InvalidPassiveType => "logical passive element type is unsupported for its kind",
            Self::DuplicateRcNetwork => "logical signal already has an RCN network",
            Self::InvalidRcNetwork => "logical RCN network handle is foreign or stale",
            Self::RcNodeTableAlreadyBuilt => "logical RCN node table is already built",
            Self::RcNodeTableNotBuilt => "logical RCN node table is not built",
            Self::RcNodeIndexOverflow => "logical RCN node index space is exhausted",
            Self::InvalidRcNodeIndex => "logical RCN node index must be nonnegative",
            Self::InvalidRcNode => "logical RCN node handle is foreign or stale",
            Self::InvalidRcNodeDegreeFlags { .. } => {
                "logical RCN node has invalid degree-classification flags"
            }
            Self::RcWireNotInNodeTable { .. } => {
                "logical RCN wire is absent from the node's built adjacency list"
            }
            Self::InvalidRcWire => "logical RCN wire handle is foreign or stale",
            Self::InvalidRcCoupling => "logical RCN coupling handle is foreign or stale",
            Self::InvalidSignalSize => "logical signal block size must be positive",
            Self::SignalBlocksAllocated => {
                "logical signal block size cannot change after signals were added"
            }
            Self::InvalidMode => "logical figure mode is unsupported",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for LogicalError {}

/// Database-scoped handle to a logical figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalFigureId {
    database: u64,
    index: usize,
}

/// Database- and figure-scoped handle to a logical signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalSignalId {
    database: u64,
    figure_index: usize,
    index: usize,
}

/// Database- and figure-scoped handle to a figure connector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalConnectorId {
    database: u64,
    figure_index: usize,
    index: usize,
}

/// Database- and figure-scoped handle to a logical instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalInstanceId {
    database: u64,
    figure_index: usize,
    index: usize,
}

/// Database- and figure-scoped handle to a logical transistor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalTransistorId {
    database: u64,
    figure_index: usize,
    index: usize,
}

/// Database- and figure-scoped handle to a capacitor, resistor, or inductor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalPassiveId {
    database: u64,
    figure_index: usize,
    index: usize,
}

/// Logical signal record from `losig_list`.
#[derive(Debug, PartialEq, Eq)]
pub struct LogicalSignal {
    index: i64,
    aliases: Vec<InternedName>,
    signal_type: LogicalSignalType,
    user: UserData,
}

impl LogicalSignal {
    /// Returns the Alliance signal index.
    #[must_use]
    pub const fn get_index(&self) -> i64 {
        self.index
    }

    /// Returns the canonical aliases attached to this signal.
    #[must_use]
    pub fn get_aliases(&self) -> &[InternedName] {
        &self.aliases
    }

    /// Returns the internal/external classification.
    #[must_use]
    pub const fn get_type(&self) -> LogicalSignalType {
        self.signal_type
    }

    // `getsigname`: the alias with the fewest separators wins, the first one on ties;
    // aliases with 1000 or more separators are ignored like upstream does.
    fn display_name(&self, separator: char) -> String {
        self.aliases
            .iter()
            .map(|alias| (alias.chars().filter(|c| *c == separator).count(), alias))
            .filter(|(depth, _)| *depth < 1000)
            .min_by_key(|(depth, _)| *depth)
            .map_or_else(|| self.index.to_string(), |(_, alias)| alias.to_string())
    }
}

/// Logical figure connector record from `locon_list`.
#[derive(Debug, PartialEq, Eq)]
pub struct LogicalConnector {
    name: InternedName,
    signal: Option<LogicalSignalId>,
    direction: LogicalDirection,
    /// `PNODE`: node numbers are prepended and duplicate associations are retained.
    rc_node_indices: Vec<i64>,
    user: UserData,
}

impl LogicalConnector {
    /// Returns the canonical connector name.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Returns the attached signal, if one is present.
    #[must_use]
    pub const fn get_signal(&self) -> Option<LogicalSignalId> {
        self.signal
    }

    /// Returns this connector's direction.
    #[must_use]
    pub const fn get_direction(&self) -> LogicalDirection {
        self.direction
    }

    /// Returns this connector's RCN `PNODE` numbers in list order.
    ///
    /// Repeated node numbers are retained, matching repeated `setloconnode` calls.
    #[must_use]
    pub fn get_rc_node_indices(&self) -> &[i64] {
        &self.rc_node_indices
    }
}

/// One ordered model-connector to containing-figure signal mapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogicalInstanceTerminal {
    connector_name: InternedName,
    signal: LogicalSignalId,
    direction: LogicalDirection,
}

impl LogicalInstanceTerminal {
    /// Returns the canonical model connector name.
    #[must_use]
    pub fn get_connector_name(&self) -> &str {
        &self.connector_name
    }

    /// Returns the containing figure signal connected to this terminal.
    #[must_use]
    pub const fn get_signal(&self) -> LogicalSignalId {
        self.signal
    }

    /// Returns the direction copied from the model connector.
    #[must_use]
    pub const fn get_direction(&self) -> LogicalDirection {
        self.direction
    }
}

/// Logical instance record from `loins_list`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogicalInstance {
    name: InternedName,
    model: LogicalFigureId,
    model_name: InternedName,
    terminals: Vec<LogicalInstanceTerminal>,
    user: UserData,
}

impl LogicalInstance {
    /// Returns the canonical instance name.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Returns the model figure handle, which is stale once the model is deleted.
    #[must_use]
    pub const fn get_model(&self) -> LogicalFigureId {
        self.model
    }

    /// Returns the model figure name (`FIGNAME`), which survives deletion of the model.
    #[must_use]
    pub fn get_model_name(&self) -> &str {
        &self.model_name
    }

    /// Returns model connector mappings in Alliance linked-list traversal order.
    #[must_use]
    pub fn get_terminals(&self) -> &[LogicalInstanceTerminal] {
        &self.terminals
    }
}

/// Logical figure record containing signals, connectors, and instances.
#[derive(Debug, PartialEq)]
pub struct LogicalFigure {
    id: LogicalFigureId,
    name: InternedName,
    mode: LogicalFigureMode,
    signals: Vec<Option<LogicalSignal>>,
    signal_indexes: HashMap<i64, usize>,
    // Creation order; Alliance traversal is the reverse (newest first).
    signal_order: Vec<usize>,
    signal_blocks_allocated: bool,
    signal_size: usize,
    connectors: Vec<Option<LogicalConnector>>,
    connector_names: HashMap<InternedName, usize>,
    connector_order: Vec<usize>,
    instances: Vec<Option<LogicalInstance>>,
    instance_names: HashMap<InternedName, usize>,
    model_names: Vec<InternedName>,
    transistors: Vec<Option<LogicalTransistor>>,
    passives: Vec<Option<LogicalPassive>>,
    rc_networks: HashMap<usize, LogicalRcNetwork>,
    rc_couplings: Vec<Option<LogicalRcCoupling>>,
    user: UserData,
}

/// Live entries with their slot, newest first (Alliance prepends to its lists).
fn live_items<T>(items: &[Option<T>]) -> impl Iterator<Item = (usize, &T)> {
    items
        .iter()
        .enumerate()
        .rev()
        .filter_map(|(slot, item)| item.as_ref().map(|live| (slot, live)))
}

fn canonical_name(name: &str) -> Result<InternedName, LogicalError> {
    if name.is_empty() {
        return Err(LogicalError::EmptyName);
    }
    Ok(namealloc(name))
}

fn checked_figure_name(
    name: &str,
    registered: &HashMap<InternedName, usize>,
) -> Result<InternedName, LogicalError> {
    let canonical = canonical_name(name)?;
    if registered.contains_key(&canonical) {
        return Err(LogicalError::DuplicateFigure);
    }
    Ok(canonical)
}

impl LogicalFigure {
    /// Returns the canonical figure name.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Returns this figure's handle.
    #[must_use]
    pub const fn get_id(&self) -> LogicalFigureId {
        self.id
    }

    /// Returns the load mode.
    #[must_use]
    pub const fn get_mode(&self) -> LogicalFigureMode {
        self.mode
    }

    /// Returns the signal block size (`getsigsize`).
    #[must_use]
    pub const fn get_signal_size(&self) -> usize {
        self.signal_size
    }

    /// Returns the names of instantiated models, newest first (`MODELCHAIN`).
    #[must_use]
    pub fn get_model_names(&self) -> &[InternedName] {
        &self.model_names
    }

    /// Returns signal handles in Alliance traversal order (newest first).
    #[must_use]
    pub fn get_signal_ids(&self) -> Vec<LogicalSignalId> {
        self.signal_order
            .iter()
            .rev()
            .map(|slot| self.signal_handle(*slot))
            .collect()
    }

    /// Returns connector handles in Alliance traversal order (newest first unless sorted).
    #[must_use]
    pub fn get_connector_ids(&self) -> Vec<LogicalConnectorId> {
        self.connector_order
            .iter()
            .rev()
            .map(|slot| self.connector_handle(*slot))
            .collect()
    }

    /// Returns instance handles in Alliance traversal order (newest first).
    #[must_use]
    pub fn get_instance_ids(&self) -> Vec<LogicalInstanceId> {
        live_items(&self.instances)
            .map(|(slot, _)| self.instance_handle(slot))
            .collect()
    }

    /// Returns transistor handles in Alliance traversal order (newest first).
    #[must_use]
    pub fn get_transistor_ids(&self) -> Vec<LogicalTransistorId> {
        live_items(&self.transistors)
            .map(|(slot, _)| self.transistor_handle(slot))
            .collect()
    }

    /// Returns capacitor, resistor, and inductor handles of `kind`, newest first.
    #[must_use]
    pub fn get_passive_ids(&self, kind: LogicalPassiveKind) -> Vec<LogicalPassiveId> {
        live_items(&self.passives)
            .filter(|(_, passive)| passive.get_kind() == kind)
            .map(|(slot, _)| self.passive_handle(slot))
            .collect()
    }

    const fn signal_handle(&self, index: usize) -> LogicalSignalId {
        LogicalSignalId {
            database: self.id.database,
            figure_index: self.id.index,
            index,
        }
    }

    const fn connector_handle(&self, index: usize) -> LogicalConnectorId {
        LogicalConnectorId {
            database: self.id.database,
            figure_index: self.id.index,
            index,
        }
    }

    const fn instance_handle(&self, index: usize) -> LogicalInstanceId {
        LogicalInstanceId {
            database: self.id.database,
            figure_index: self.id.index,
            index,
        }
    }

    const fn transistor_handle(&self, index: usize) -> LogicalTransistorId {
        LogicalTransistorId {
            database: self.id.database,
            figure_index: self.id.index,
            index,
        }
    }

    const fn passive_handle(&self, index: usize) -> LogicalPassiveId {
        LogicalPassiveId {
            database: self.id.database,
            figure_index: self.id.index,
            index,
        }
    }
}

/// Database containing Alliance logical figures and their connected objects.
#[derive(Debug)]
pub struct LogicalDatabase {
    id: u64,
    separator: char,
    figures: Vec<Option<LogicalFigure>>,
    figure_names: HashMap<InternedName, usize>,
    model_figure_names: HashMap<InternedName, usize>,
}

impl Default for LogicalDatabase {
    fn default() -> Self {
        Self::new()
    }
}

impl LogicalDatabase {
    /// Creates an empty logical database using Alliance's default `.` separator.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: NEXT_LOGICAL_DATABASE_ID.fetch_add(1, Ordering::Relaxed),
            separator: '.',
            figures: Vec::new(),
            figure_names: HashMap::new(),
            model_figure_names: HashMap::new(),
        }
    }

    /// Returns the concatenation separator (`SEPAR`) used by name helpers.
    #[must_use]
    pub const fn get_separator(&self) -> char {
        self.separator
    }

    /// Changes the concatenation separator (`SEPAR`).
    pub const fn set_separator(&mut self, separator: char) {
        self.separator = separator;
    }

    fn push_figure(&mut self, canonical: InternedName) -> LogicalFigureId {
        let id = LogicalFigureId {
            database: self.id,
            index: self.figures.len(),
        };
        self.figures.push(Some(LogicalFigure {
            id,
            name: canonical,
            mode: LogicalFigureMode::All,
            signals: Vec::new(),
            signal_indexes: HashMap::new(),
            signal_order: Vec::new(),
            signal_blocks_allocated: false,
            signal_size: DEFAULT_SIGNAL_SIZE,
            connectors: Vec::new(),
            connector_names: HashMap::new(),
            connector_order: Vec::new(),
            instances: Vec::new(),
            instance_names: HashMap::new(),
            model_names: Vec::new(),
            transistors: Vec::new(),
            passives: Vec::new(),
            rc_networks: HashMap::new(),
            rc_couplings: Vec::new(),
            user: UserData::new(),
        }));
        id
    }

    /// Adds a named logical figure.
    ///
    /// # Errors
    /// Returns [`LogicalError::EmptyName`] or [`LogicalError::DuplicateFigure`].
    pub fn create_figure(&mut self, name: &str) -> Result<LogicalFigureId, LogicalError> {
        let canonical = checked_figure_name(name, &self.figure_names)?;
        let id = self.push_figure(Arc::clone(&canonical));
        self.figure_names.insert(canonical, id.index);
        Ok(id)
    }

    /// Looks up a logical figure by case-insensitive name.
    #[must_use]
    pub fn get_figure_by_name(&self, name: &str) -> Option<LogicalFigureId> {
        with_canonical(name, |canonical| self.figure_names.get(canonical)).map(|index| {
            LogicalFigureId {
                database: self.id,
                index: *index,
            }
        })
    }

    /// Returns the figure associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle.
    pub fn get_figure(&self, id: LogicalFigureId) -> Result<&LogicalFigure, LogicalError> {
        if id.database != self.id {
            return Err(LogicalError::InvalidFigure);
        }
        self.figures
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(LogicalError::InvalidFigure)
    }

    /// Deletes a figure by name and invalidates its handles.
    ///
    /// Instances of the figure keep its name, so they survive the deletion.
    #[must_use]
    pub fn delete_figure(&mut self, name: &str) -> bool {
        with_canonical(name, |canonical| self.figure_names.remove(canonical))
            .and_then(|index| self.figures.get_mut(index))
            .map(Option::take)
            .is_some()
    }

    /// Adds a signal with its Alliance index and zero or more alias names.
    ///
    /// # Errors
    /// Returns an error for an invalid figure, empty alias, nonpositive or repeated index,
    /// or unsupported signal type.
    pub fn create_signal(
        &mut self,
        figure_id: LogicalFigureId,
        index: i64,
        aliases: &[&str],
        signal_type: LogicalSignalType,
    ) -> Result<LogicalSignalId, LogicalError> {
        if index <= 0 {
            return Err(LogicalError::InvalidSignalIndex);
        }
        let figure_mut = self.get_figure_mut(figure_id)?;
        if figure_mut.signal_indexes.contains_key(&index) {
            return Err(LogicalError::DuplicateSignalIndex);
        }
        if aliases.iter().any(|alias| alias.is_empty()) {
            return Err(LogicalError::EmptyName);
        }
        let names = aliases
            .iter()
            .map(|alias| namealloc(alias))
            .collect::<Vec<_>>();
        let slot = figure_mut.signals.len();
        figure_mut.signals.push(Some(LogicalSignal {
            index,
            aliases: names,
            signal_type,
            user: UserData::new(),
        }));
        figure_mut.signal_indexes.insert(index, slot);
        figure_mut.signal_order.push(slot);
        figure_mut.signal_blocks_allocated = true;
        Ok(figure_mut.signal_handle(slot))
    }

    /// Returns a logical signal associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for a foreign, stale, or malformed handle.
    pub fn get_signal(&self, id: LogicalSignalId) -> Result<&LogicalSignal, LogicalError> {
        self.element_ref(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidSignal,
            |figure| &figure.signals,
        )
    }

    /// Looks up a signal by its Alliance index within a figure.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale figure handle.
    pub fn get_signal_by_index(
        &self,
        figure_id: LogicalFigureId,
        index: i64,
    ) -> Result<Option<LogicalSignalId>, LogicalError> {
        let figure = self.get_figure(figure_id)?;
        Ok(figure
            .signal_indexes
            .get(&index)
            .map(|slot| figure.signal_handle(*slot)))
    }

    /// Adds a figure-level connector and its optional signal association.
    ///
    /// # Errors
    /// Returns an error for an invalid figure/signal, empty name, duplicate connector,
    /// or unsupported direction.
    pub fn create_connector(
        &mut self,
        figure_id: LogicalFigureId,
        name: &str,
        signal: Option<LogicalSignalId>,
        direction: LogicalDirection,
    ) -> Result<LogicalConnectorId, LogicalError> {
        if name.is_empty() {
            return Err(LogicalError::EmptyName);
        }
        let canonical = namealloc(name);
        if let Some(signal_id) = signal {
            self.check_signal_in(figure_id, signal_id)?;
        }
        let figure_mut = self.get_figure_mut(figure_id)?;
        if figure_mut.connector_names.contains_key(&canonical) {
            return Err(LogicalError::DuplicateConnector);
        }
        let slot = figure_mut.connectors.len();
        figure_mut.connectors.push(Some(LogicalConnector {
            name: Arc::clone(&canonical),
            signal,
            direction,
            rc_node_indices: Vec::new(),
            user: UserData::new(),
        }));
        figure_mut.connector_names.insert(canonical, slot);
        figure_mut.connector_order.push(slot);
        Ok(figure_mut.connector_handle(slot))
    }

    /// Returns a figure connector associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidConnector`] for a foreign or stale handle.
    pub fn get_connector(&self, id: LogicalConnectorId) -> Result<&LogicalConnector, LogicalError> {
        self.element_ref(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidConnector,
            |figure| &figure.connectors,
        )
    }

    /// Looks up a figure connector by case-insensitive name.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale figure handle.
    pub fn get_connector_by_name(
        &self,
        figure_id: LogicalFigureId,
        name: &str,
    ) -> Result<Option<LogicalConnectorId>, LogicalError> {
        let figure = self.get_figure(figure_id)?;
        Ok(
            with_canonical(name, |canonical| figure.connector_names.get(canonical))
                .map(|slot| figure.connector_handle(*slot)),
        )
    }

    /// Adds an instance, pairing supplied signals with the model's connectors.
    ///
    /// Alliance prepends figure connectors to its linked list, so the signal slice is
    /// paired with model connectors in reverse creation order (or the sorted order after
    /// `sort_connectors`). The model name is added to the figure's model list when absent.
    ///
    /// # Errors
    /// Returns an error for an invalid figure/signal, empty or repeated instance name,
    /// self-instantiation (compared by name, as Alliance does), or connector-count mismatch.
    pub fn create_instance(
        &mut self,
        figure_id: LogicalFigureId,
        model_id: LogicalFigureId,
        name: &str,
        signals: &[LogicalSignalId],
    ) -> Result<LogicalInstanceId, LogicalError> {
        if name.is_empty() {
            return Err(LogicalError::EmptyName);
        }
        let canonical = namealloc(name);
        let model = self.get_figure(model_id)?;
        let model_name = Arc::clone(&model.name);
        let model_connectors = model
            .connector_order
            .iter()
            .rev()
            .filter_map(|slot| model.connectors.get(*slot).and_then(Option::as_ref))
            .map(|connector| (Arc::clone(&connector.name), connector.direction))
            .collect::<Vec<_>>();
        let figure_mut = self.get_figure_mut(figure_id)?;
        if figure_mut.name == model_name {
            return Err(LogicalError::RecursiveInstance);
        }
        if signals.len() != model_connectors.len() {
            return Err(LogicalError::ConnectorCountMismatch);
        }
        figure_mut.check_signals(signals.iter().copied())?;
        if canonical.as_ref() != "*" && figure_mut.instance_names.contains_key(&canonical) {
            return Err(LogicalError::DuplicateInstance);
        }
        let terminals = model_connectors
            .into_iter()
            .zip(signals.iter())
            .map(
                |((connector_name, direction), signal_id)| LogicalInstanceTerminal {
                    connector_name,
                    signal: *signal_id,
                    direction,
                },
            )
            .collect::<Vec<_>>();
        if !figure_mut.model_names.contains(&model_name) {
            figure_mut.model_names.insert(0, Arc::clone(&model_name));
        }
        let slot = figure_mut.instances.len();
        figure_mut.instances.push(Some(LogicalInstance {
            name: Arc::clone(&canonical),
            model: model_id,
            model_name,
            terminals,
            user: UserData::new(),
        }));
        figure_mut.instance_names.insert(canonical, slot);
        Ok(figure_mut.instance_handle(slot))
    }

    /// Looks up an instance by name within a figure.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale figure handle.
    pub fn get_instance_by_name(
        &self,
        figure_id: LogicalFigureId,
        name: &str,
    ) -> Result<Option<LogicalInstanceId>, LogicalError> {
        let figure = self.get_figure(figure_id)?;
        Ok(
            with_canonical(name, |canonical| figure.instance_names.get(canonical))
                .map(|slot| figure.instance_handle(*slot)),
        )
    }

    /// Returns an instance associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidInstance`] for a foreign or stale handle.
    pub fn get_instance(&self, id: LogicalInstanceId) -> Result<&LogicalInstance, LogicalError> {
        self.element_ref(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidInstance,
            |figure| &figure.instances,
        )
    }

    fn element_ref<T>(
        &self,
        database: u64,
        figure_index: usize,
        index: usize,
        error: LogicalError,
        pick: fn(&LogicalFigure) -> &[Option<T>],
    ) -> Result<&T, LogicalError> {
        if database != self.id {
            return Err(error);
        }
        self.figures
            .get(figure_index)
            .and_then(Option::as_ref)
            .map(pick)
            .and_then(|items| items.get(index))
            .and_then(Option::as_ref)
            .ok_or(error)
    }

    fn element_mut<T>(
        &mut self,
        database: u64,
        figure_index: usize,
        index: usize,
        error: LogicalError,
        pick: fn(&mut LogicalFigure) -> &mut [Option<T>],
    ) -> Result<&mut T, LogicalError> {
        let figure = self.figure_for_mut(database, figure_index, error)?;
        pick(figure)
            .get_mut(index)
            .and_then(Option::as_mut)
            .ok_or(error)
    }

    fn get_figure_mut(&mut self, id: LogicalFigureId) -> Result<&mut LogicalFigure, LogicalError> {
        self.figure_for_mut(id.database, id.index, LogicalError::InvalidFigure)
    }

    fn figure_for_mut(
        &mut self,
        database: u64,
        index: usize,
        error: LogicalError,
    ) -> Result<&mut LogicalFigure, LogicalError> {
        if database != self.id {
            return Err(error);
        }
        self.figures
            .get_mut(index)
            .and_then(Option::as_mut)
            .ok_or(error)
    }

    fn check_signal_in(
        &self,
        figure_id: LogicalFigureId,
        signal_id: LogicalSignalId,
    ) -> Result<(), LogicalError> {
        self.get_signal(signal_id)?;
        if signal_id.figure_index == figure_id.index {
            Ok(())
        } else {
            Err(LogicalError::InvalidSignal)
        }
    }
}

/// Converts an Alliance signal type character to a checked enum.
///
/// # Errors
/// Returns [`LogicalError::InvalidSignalType`] for an unknown code.
pub fn try_signal_type(code: char) -> Result<LogicalSignalType, LogicalError> {
    LogicalSignalType::from_code(code).ok_or(LogicalError::InvalidSignalType)
}

/// Converts an Alliance connector direction character to a checked enum.
///
/// # Errors
/// Returns [`LogicalError::InvalidDirection`] for an unknown code.
pub fn try_direction(code: char) -> Result<LogicalDirection, LogicalError> {
    LogicalDirection::from_code(code).ok_or(LogicalError::InvalidDirection)
}

/// Converts an Alliance figure mode character to a checked enum.
///
/// # Errors
/// Returns [`LogicalError::InvalidMode`] for an unknown code.
pub fn try_figure_mode(code: char) -> Result<LogicalFigureMode, LogicalError> {
    LogicalFigureMode::from_code(code).ok_or(LogicalError::InvalidMode)
}
