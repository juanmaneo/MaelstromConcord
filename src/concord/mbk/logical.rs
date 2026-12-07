use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_LOGICAL_DATABASE_ID: AtomicU64 = AtomicU64::new(1);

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
            Self::InvalidFigure => "logical figure handle is foreign or stale",
            Self::InvalidSignal => "logical signal handle is foreign or stale",
            Self::InvalidConnector => "logical connector handle is foreign or stale",
            Self::InvalidInstance => "logical instance handle is foreign or stale",
            Self::InvalidSignalType => "logical signal type is unsupported",
            Self::InvalidDirection => "logical connector direction is unsupported",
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

/// Logical signal record from `losig_list`.
#[derive(Debug, PartialEq, Eq)]
pub struct LogicalSignal {
    index: i64,
    aliases: Vec<String>,
    signal_type: LogicalSignalType,
}

impl LogicalSignal {
    /// Returns the Alliance signal index.
    #[must_use]
    pub const fn get_index(&self) -> i64 {
        self.index
    }

    /// Returns the canonical aliases attached to this signal.
    #[must_use]
    pub fn get_aliases(&self) -> &[String] {
        &self.aliases
    }

    /// Returns the internal/external classification.
    #[must_use]
    pub const fn get_type(&self) -> LogicalSignalType {
        self.signal_type
    }
}

/// Logical figure connector record from `locon_list`.
#[derive(Debug, PartialEq, Eq)]
pub struct LogicalConnector {
    name: String,
    signal: Option<LogicalSignalId>,
    direction: LogicalDirection,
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
}

/// One ordered model-connector to containing-figure signal mapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogicalInstanceTerminal {
    connector_name: String,
    signal: LogicalSignalId,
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
}

/// Logical instance record from `loins_list`.
#[derive(Debug, PartialEq, Eq)]
pub struct LogicalInstance {
    name: String,
    model: LogicalFigureId,
    terminals: Vec<LogicalInstanceTerminal>,
}

impl LogicalInstance {
    /// Returns the canonical instance name.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Returns the model figure handle.
    #[must_use]
    pub const fn get_model(&self) -> LogicalFigureId {
        self.model
    }

    /// Returns model connector mappings in Alliance linked-list traversal order.
    #[must_use]
    pub fn get_terminals(&self) -> &[LogicalInstanceTerminal] {
        &self.terminals
    }
}

/// Logical figure record containing signals, connectors, and instances.
#[derive(Debug, PartialEq, Eq)]
pub struct LogicalFigure {
    name: String,
    signals: Vec<Option<LogicalSignal>>,
    signal_indexes: HashMap<i64, usize>,
    connectors: Vec<Option<LogicalConnector>>,
    connector_names: HashMap<String, usize>,
    instances: Vec<Option<LogicalInstance>>,
    instance_names: HashMap<String, usize>,
}

impl LogicalFigure {
    /// Returns the canonical figure name.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }
}

/// Database containing Alliance logical figures and their connected objects.
#[derive(Debug)]
pub struct LogicalDatabase {
    id: u64,
    figures: Vec<Option<LogicalFigure>>,
    figure_names: HashMap<String, usize>,
}

impl Default for LogicalDatabase {
    fn default() -> Self {
        Self::new()
    }
}

impl LogicalDatabase {
    /// Creates an empty logical database.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: NEXT_LOGICAL_DATABASE_ID.fetch_add(1, Ordering::Relaxed),
            figures: Vec::new(),
            figure_names: HashMap::new(),
        }
    }

    /// Adds a named logical figure.
    ///
    /// # Errors
    /// Returns [`LogicalError::EmptyName`] or [`LogicalError::DuplicateFigure`].
    pub fn create_figure(&mut self, name: &str) -> Result<LogicalFigureId, LogicalError> {
        let canonical = name.to_ascii_lowercase();
        if canonical.is_empty() {
            return Err(LogicalError::EmptyName);
        }
        if self.figure_names.contains_key(&canonical) {
            return Err(LogicalError::DuplicateFigure);
        }
        let index = self.figures.len();
        self.figures.push(Some(LogicalFigure {
            name: canonical.clone(),
            signals: Vec::new(),
            signal_indexes: HashMap::new(),
            connectors: Vec::new(),
            connector_names: HashMap::new(),
            instances: Vec::new(),
            instance_names: HashMap::new(),
        }));
        self.figure_names.insert(canonical, index);
        Ok(LogicalFigureId {
            database: self.id,
            index,
        })
    }

    /// Looks up a logical figure by case-insensitive name.
    #[must_use]
    pub fn get_figure_by_name(&self, name: &str) -> Option<LogicalFigureId> {
        self.figure_names
            .get(&name.to_ascii_lowercase())
            .map(|index| LogicalFigureId {
                database: self.id,
                index: *index,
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
    #[must_use]
    pub fn delete_figure(&mut self, name: &str) -> bool {
        let canonical = name.to_ascii_lowercase();
        match self.figure_names.remove(&canonical) {
            Some(index) => {
                self.figures[index] = None;
                true
            }
            None => false,
        }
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
        let existing_figure = self.get_figure(figure_id)?;
        if existing_figure.signal_indexes.contains_key(&index) {
            return Err(LogicalError::DuplicateSignalIndex);
        }
        if aliases.iter().any(|alias| alias.is_empty()) {
            return Err(LogicalError::EmptyName);
        }
        let names = aliases
            .iter()
            .map(|alias| alias.to_ascii_lowercase())
            .collect::<Vec<_>>();
        let figure_mut = self.get_figure_mut(figure_id)?;
        let slot = figure_mut.signals.len();
        figure_mut.signals.push(Some(LogicalSignal {
            index,
            aliases: names,
            signal_type,
        }));
        figure_mut.signal_indexes.insert(index, slot);
        Ok(LogicalSignalId {
            database: self.id,
            figure_index: figure_id.index,
            index: slot,
        })
    }

    /// Returns a logical signal associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for a foreign, stale, or malformed handle.
    pub fn get_signal(&self, id: LogicalSignalId) -> Result<&LogicalSignal, LogicalError> {
        if id.database != self.id {
            return Err(LogicalError::InvalidSignal);
        }
        self.figures
            .get(id.figure_index)
            .and_then(Option::as_ref)
            .and_then(|figure| figure.signals.get(id.index))
            .and_then(Option::as_ref)
            .ok_or(LogicalError::InvalidSignal)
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
            .map(|slot| LogicalSignalId {
                database: self.id,
                figure_index: figure_id.index,
                index: *slot,
            }))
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
        let canonical = name.to_ascii_lowercase();
        let existing_figure = self.get_figure(figure_id)?;
        if existing_figure.connector_names.contains_key(&canonical) {
            return Err(LogicalError::DuplicateConnector);
        }
        if let Some(signal_id) = signal {
            self.get_signal(signal_id)?;
            if signal_id.figure_index != figure_id.index {
                return Err(LogicalError::InvalidSignal);
            }
        }
        let figure_mut = self.get_figure_mut(figure_id)?;
        let slot = figure_mut.connectors.len();
        figure_mut.connectors.push(Some(LogicalConnector {
            name: canonical.clone(),
            signal,
            direction,
        }));
        figure_mut.connector_names.insert(canonical, slot);
        Ok(LogicalConnectorId {
            database: self.id,
            figure_index: figure_id.index,
            index: slot,
        })
    }

    /// Returns a figure connector associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidConnector`] for a foreign or stale handle.
    pub fn get_connector(&self, id: LogicalConnectorId) -> Result<&LogicalConnector, LogicalError> {
        if id.database != self.id {
            return Err(LogicalError::InvalidConnector);
        }
        self.figures
            .get(id.figure_index)
            .and_then(Option::as_ref)
            .and_then(|figure| figure.connectors.get(id.index))
            .and_then(Option::as_ref)
            .ok_or(LogicalError::InvalidConnector)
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
        Ok(figure
            .connector_names
            .get(&name.to_ascii_lowercase())
            .map(|slot| LogicalConnectorId {
                database: self.id,
                figure_index: figure_id.index,
                index: *slot,
            }))
    }

    /// Adds an instance, pairing supplied signals with the model's connectors.
    ///
    /// Alliance prepends figure connectors to its linked list, so the signal slice is
    /// paired with model connectors in reverse creation order.
    ///
    /// # Errors
    /// Returns an error for an invalid figure/signal, empty or repeated instance name,
    /// self-instantiation, or connector-count mismatch.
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
        let canonical = name.to_ascii_lowercase();
        let existing_figure = self.get_figure(figure_id)?;
        if canonical != "*" && existing_figure.instance_names.contains_key(&canonical) {
            return Err(LogicalError::DuplicateInstance);
        }
        let model = self.get_figure(model_id)?;
        if figure_id == model_id {
            return Err(LogicalError::RecursiveInstance);
        }
        let model_connector_count = model
            .connectors
            .iter()
            .filter(|connector| connector.is_some())
            .count();
        if signals.len() != model_connector_count {
            return Err(LogicalError::ConnectorCountMismatch);
        }
        for signal_id in signals {
            self.get_signal(*signal_id)?;
            if signal_id.figure_index != figure_id.index {
                return Err(LogicalError::InvalidSignal);
            }
        }
        let terminals = model
            .connectors
            .iter()
            .rev()
            .flatten()
            .zip(signals.iter())
            .map(|(connector, signal_id)| LogicalInstanceTerminal {
                connector_name: connector.name.clone(),
                signal: *signal_id,
            })
            .collect::<Vec<_>>();
        let figure_mut = self.get_figure_mut(figure_id)?;
        let slot = figure_mut.instances.len();
        figure_mut.instances.push(Some(LogicalInstance {
            name: canonical.clone(),
            model: model_id,
            terminals,
        }));
        figure_mut.instance_names.insert(canonical, slot);
        Ok(LogicalInstanceId {
            database: self.id,
            figure_index: figure_id.index,
            index: slot,
        })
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
        Ok(figure
            .instance_names
            .get(&name.to_ascii_lowercase())
            .map(|slot| LogicalInstanceId {
                database: self.id,
                figure_index: figure_id.index,
                index: *slot,
            }))
    }

    /// Returns an instance associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidInstance`] for a foreign or stale handle.
    pub fn get_instance(&self, id: LogicalInstanceId) -> Result<&LogicalInstance, LogicalError> {
        if id.database != self.id {
            return Err(LogicalError::InvalidInstance);
        }
        self.figures
            .get(id.figure_index)
            .and_then(Option::as_ref)
            .and_then(|figure| figure.instances.get(id.index))
            .and_then(Option::as_ref)
            .ok_or(LogicalError::InvalidInstance)
    }

    fn get_figure_mut(&mut self, id: LogicalFigureId) -> Result<&mut LogicalFigure, LogicalError> {
        if id.database != self.id {
            return Err(LogicalError::InvalidFigure);
        }
        self.figures
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(LogicalError::InvalidFigure)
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
