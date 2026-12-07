//! Owned Foehn engine, DAG configuration, and direct-propagation behavior.

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;

use regex::Regex;

use crate::maelstrom::database::{
    CellId, DataBase, DatabaseError, InstanceId, NetDirection, NetId,
};

/// A database object that can seed or appear in a direct-propagation ordering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DagObject {
    /// A Hurricane net.
    Net(NetId),
    /// A Hurricane instance.
    Instance(InstanceId),
}

/// Errors returned by DAG configuration and propagation operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoehnError {
    /// The supplied regex is not valid in Rust's regex syntax.
    InvalidRegex { pattern: String, message: String },
    /// A database query failed while validating or traversing the graph.
    Database(DatabaseError),
    /// Starts in one DAG must belong to the same cell.
    DifferentCells,
    /// The computed depth exceeded the supported signed 32-bit range.
    DepthOverflow,
}

impl fmt::Display for FoehnError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRegex { pattern, message } => {
                write!(
                    formatter,
                    "invalid regular expression {pattern:?}: {message}"
                )
            }
            Self::Database(error) => write!(formatter, "database operation failed: {error:?}"),
            Self::DifferentCells => formatter.write_str("DAG starts belong to different cells"),
            Self::DepthOverflow => formatter.write_str("DAG depth overflowed i32"),
        }
    }
}

impl Error for FoehnError {}

impl From<DatabaseError> for FoehnError {
    fn from(error: DatabaseError) -> Self {
        Self::Database(error)
    }
}

/// One labeled direct-propagation configuration and its computed order.
///
/// The order and depth properties are owned by this value rather than attached to shared
/// Hurricane objects. Consequently, running or resetting one DAG does not mutate another DAG.
#[derive(Debug, Clone)]
pub struct Dag {
    label: String,
    dff_re_text: String,
    ignored_net_re_text: String,
    ignored_master_net_re_text: String,
    dff_re: Regex,
    ignored_net_re: Regex,
    ignored_master_net_re: Regex,
    inputs: Vec<NetId>,
    reached_instances: Vec<InstanceId>,
    cell: Option<CellId>,
    order: Vec<DagObject>,
    depths: HashMap<DagObject, i32>,
    properties: HashSet<DagObject>,
    drivers: HashMap<NetId, InstanceId>,
}

impl PartialEq for Dag {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
            && self.dff_re_text == other.dff_re_text
            && self.ignored_net_re_text == other.ignored_net_re_text
            && self.ignored_master_net_re_text == other.ignored_master_net_re_text
            && self.inputs == other.inputs
            && self.reached_instances == other.reached_instances
            && self.cell == other.cell
            && self.order == other.order
            && self.depths == other.depths
            && self.properties == other.properties
            && self.drivers == other.drivers
    }
}

impl Eq for Dag {}

impl Dag {
    fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            dff_re_text: String::from("^sff.*"),
            ignored_net_re_text: String::from("^ck.*"),
            ignored_master_net_re_text: String::from("^$"),
            dff_re: Regex::new("^sff.*").expect("Foehn's default DFF regex is valid"),
            ignored_net_re: Regex::new("^ck.*").expect("Foehn's default net regex is valid"),
            ignored_master_net_re: Regex::new("^$")
                .expect("Foehn's default master-net regex is valid"),
            inputs: Vec::new(),
            reached_instances: Vec::new(),
            cell: None,
            order: Vec::new(),
            depths: HashMap::new(),
            properties: HashSet::new(),
            drivers: HashMap::new(),
        }
    }

    /// Returns the DAG label (`Dag::getLabel`).
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Configures the sequential-cell master-name pattern (`Dag::setDffRe`).
    pub fn set_dff_re(&mut self, pattern: impl Into<String>) -> Result<(), FoehnError> {
        self.dff_re_text = pattern.into();
        self.dff_re = compile_pattern(&self.dff_re_text)?;
        Ok(())
    }

    /// Configures the ignored connected-net pattern (`Dag::setIgnoredNetRe`).
    pub fn set_ignored_net_re(&mut self, pattern: impl Into<String>) -> Result<(), FoehnError> {
        self.ignored_net_re_text = pattern.into();
        self.ignored_net_re = compile_pattern(&self.ignored_net_re_text)?;
        Ok(())
    }

    /// Configures the ignored master-cell-port pattern (`Dag::setIgnoredMasterNetRe`).
    pub fn set_ignored_master_net_re(
        &mut self,
        pattern: impl Into<String>,
    ) -> Result<(), FoehnError> {
        self.ignored_master_net_re_text = pattern.into();
        self.ignored_master_net_re = compile_pattern(&self.ignored_master_net_re_text)?;
        Ok(())
    }

    /// Returns the configured sequential-cell master-name pattern.
    #[must_use]
    pub fn dff_re(&self) -> &str {
        &self.dff_re_text
    }

    /// Returns the configured ignored connected-net pattern.
    #[must_use]
    pub fn ignored_net_re(&self) -> &str {
        &self.ignored_net_re_text
    }

    /// Returns the configured ignored master-cell-port pattern.
    #[must_use]
    pub fn ignored_master_net_re(&self) -> &str {
        &self.ignored_master_net_re_text
    }

    /// Adds an instance or net to the propagation starts (`Dag::addDStart`).
    ///
    /// Starts are queued until the next propagation call. Duplicate starts are preserved.
    pub fn add_d_start(&mut self, object: DagObject) {
        self.depths.insert(object, 0);
        self.properties.insert(object);
        match object {
            DagObject::Net(net) => self.inputs.push(net),
            DagObject::Instance(instance) => self.reached_instances.push(instance),
        }
    }

    /// Removes all propagation starts and computed state.
    pub fn clear_d_starts(&mut self) {
        self.inputs.clear();
        self.reached_instances.clear();
        self.cell = None;
        self.order.clear();
        self.depths.clear();
        self.properties.clear();
        self.drivers.clear();
    }

    /// Computes the reachable direct-propagation ordering (`Dag::dpropagate`).
    ///
    /// Reaches queued starts and extends the existing direct-propagation order.
    ///
    /// Pending starts are consumed, and future calls only process newly queued starts and objects
    /// reached by them. Unconnected or ignored plugs do not block an instance. Sequential
    /// instances are boundaries; the final connected output plug is appended even when its net is
    /// ignored, in which case traversal stops at that net.
    pub fn dpropagate(&mut self, database: &DataBase) -> Result<&[DagObject], FoehnError> {
        let mut call_cell = self.cell;
        for net in &self.inputs {
            ensure_same_cell(&mut call_cell, database.get_net_cell(*net)?)?;
        }
        for instance in &self.reached_instances {
            ensure_same_cell(&mut call_cell, database.get_instance_cell(*instance)?)?;
        }
        let Some(cell) = call_cell else {
            return Ok(&self.order);
        };

        let mut cursor = self.order.len();
        for net in self.inputs.drain(..) {
            self.depths.insert(DagObject::Net(net), 0);
            self.properties.insert(DagObject::Net(net));
            self.order.push(DagObject::Net(net));
        }
        let reached = std::mem::take(&mut self.reached_instances);
        for instance in reached {
            self.depths.insert(DagObject::Instance(instance), 0);
            self.properties.insert(DagObject::Instance(instance));
            self.append_instance(database, instance)?;
        }
        self.cell = Some(cell);

        loop {
            while cursor < self.order.len() {
                let object = self.order[cursor];
                cursor += 1;
                let DagObject::Net(net) = object else {
                    continue;
                };
                if self.ignored_net_re.is_match(database.get_net_name(net)?) {
                    continue;
                }
                for plug in database.get_plugs(net)? {
                    let master_net = database.get_plug_master_net(plug)?;
                    if has_output(database.get_net_direction(master_net)?) {
                        continue;
                    }
                    let instance = database.get_plug_instance(plug)?;
                    let candidate = DagObject::Instance(instance);
                    if self.properties.contains(&candidate)
                        || self.is_sequential(database, instance)?
                    {
                        continue;
                    }
                    let Some(input_depth) = self.reached_input_depth(database, instance)? else {
                        continue;
                    };
                    let depth = input_depth
                        .checked_add(1)
                        .ok_or(FoehnError::DepthOverflow)?;
                    self.depths.insert(candidate, depth);
                    self.properties.insert(candidate);
                    self.reached_instances.push(instance);
                }
            }

            if self.reached_instances.is_empty() {
                break;
            }
            let reached = std::mem::take(&mut self.reached_instances);
            for instance in reached {
                self.append_instance(database, instance)?;
            }
        }
        Ok(&self.order)
    }

    fn append_instance(
        &mut self,
        database: &DataBase,
        instance: InstanceId,
    ) -> Result<(), FoehnError> {
        self.order.push(DagObject::Instance(instance));
        let instance_depth = self.depths[&DagObject::Instance(instance)];
        let mut output_net = None;
        for plug in database.get_instance_plugs(instance)? {
            let master_net = database.get_plug_master_net(plug)?;
            if has_output(database.get_net_direction(master_net)?) {
                output_net = database.get_plug_net(plug)?;
            }
        }
        if let Some(net) = output_net {
            self.depths.insert(DagObject::Net(net), instance_depth);
            self.properties.insert(DagObject::Net(net));
            self.drivers.insert(net, instance);
            self.order.push(DagObject::Net(net));
        }
        Ok(())
    }

    /// Resets depth values for the currently ordered objects (`Dag::resetDepths`).
    ///
    /// The ordered object list and discovered net drivers are retained, matching the upstream
    /// separation between an order and its attached depth properties.
    pub fn reset_depths(&mut self) {
        for object in &self.order {
            self.depths.remove(object);
        }
    }

    /// Returns the propagated ordering (`Dag::getDOrder`).
    #[must_use]
    pub fn get_d_order(&self) -> &[DagObject] {
        &self.order
    }

    /// Returns the current computed depth for an object, or `None` if it has no depth.
    #[must_use]
    pub fn depth(&self, object: DagObject) -> Option<i32> {
        self.depths.get(&object).copied()
    }

    /// Returns the reached driver recorded for a net, if one exists.
    #[must_use]
    pub fn driver(&self, net: NetId) -> Option<InstanceId> {
        self.drivers.get(&net).copied()
    }

    fn is_sequential(&self, database: &DataBase, instance: InstanceId) -> Result<bool, FoehnError> {
        let master_cell = database.get_instance_master_cell(instance)?;
        Ok(self.dff_re.is_match(database.get_cell_name(master_cell)?))
    }

    fn reached_input_depth(
        &self,
        database: &DataBase,
        instance: InstanceId,
    ) -> Result<Option<i32>, FoehnError> {
        let mut max_depth = None;
        for plug in database.get_instance_plugs(instance)? {
            let Some(net) = database.get_plug_net(plug)? else {
                continue;
            };
            if self.ignored_net_re.is_match(database.get_net_name(net)?) {
                continue;
            }
            let master_net = database.get_plug_master_net(plug)?;
            if self
                .ignored_master_net_re
                .is_match(database.get_net_name(master_net)?)
            {
                continue;
            }
            if !has_input(database.get_net_direction(master_net)?) {
                continue;
            }
            let object = DagObject::Net(net);
            if !self.properties.contains(&object) {
                return Ok(None);
            }
            let depth = self.depths.get(&object).copied().unwrap_or(-1);
            max_depth = Some(max_depth.map_or(depth, |current: i32| current.max(depth)));
        }
        Ok(Some(max_depth.unwrap_or(0)))
    }
}

fn compile_pattern(pattern: &str) -> Result<Regex, FoehnError> {
    Regex::new(pattern).map_err(|error| FoehnError::InvalidRegex {
        pattern: pattern.to_owned(),
        message: error.to_string(),
    })
}

fn ensure_same_cell(cell: &mut Option<CellId>, candidate: CellId) -> Result<(), FoehnError> {
    if cell.is_some_and(|cell| cell != candidate) {
        return Err(FoehnError::DifferentCells);
    }
    *cell = Some(candidate);
    Ok(())
}

fn has_input(direction: NetDirection) -> bool {
    direction.code() & 1 != 0
}

fn has_output(direction: NetDirection) -> bool {
    direction.code() & 2 != 0
}

/// Database-scoped owner of labeled Foehn DAGs.
///
/// This replaces Coriolis' per-`Cell` `ToolEngine` attachment with an explicitly owned value.
/// Per-cell singleton attachment, destruction, and viewer integration are not included.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FoehnEngine {
    dags: Vec<Dag>,
}

impl FoehnEngine {
    /// Creates an empty engine.
    #[must_use]
    pub const fn new() -> Self {
        Self { dags: Vec::new() }
    }

    /// Returns the first DAG with `label`, matching `FoehnEngine::getDag`.
    ///
    /// Duplicate labels are permitted by `new_dag`; lookup returns the earliest one.
    #[must_use]
    pub fn get_dag(&self, label: &str) -> Option<&Dag> {
        self.dags.iter().find(|dag| dag.label == label)
    }

    /// Creates and stores a DAG (`FoehnEngine::newDag`).
    pub fn new_dag(&mut self, label: impl Into<String>) -> &mut Dag {
        self.dags.push(Dag::new(label));
        let index = self.dags.len() - 1;
        &mut self.dags[index]
    }

    /// Removes all DAGs (`FoehnEngine::clear`).
    pub fn clear(&mut self) {
        self.dags.clear();
    }

    /// Returns the number of DAGs currently owned by the engine.
    #[must_use]
    pub fn dag_count(&self) -> usize {
        self.dags.len()
    }
}
