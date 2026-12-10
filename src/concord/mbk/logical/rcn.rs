use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

use super::{
    LogicalConnectorId, LogicalDatabase, LogicalError, LogicalFigure, LogicalFigureId,
    LogicalSignalId,
};

static NEXT_LOGICAL_RC_NETWORK_GENERATION: AtomicU64 = AtomicU64::new(1);
static NEXT_LOGICAL_RC_COUPLING_GENERATION: AtomicU64 = AtomicU64::new(1);

/// Database-, figure-, signal-, and generation-scoped handle to a parasitic RC network.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalRcNetworkId {
    database: u64,
    figure_index: usize,
    signal_index: usize,
    generation: u64,
}

/// Network-scoped handle to an explicit or sparse-table parasitic node number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalRcNodeId {
    network: LogicalRcNetworkId,
    index: i64,
}

/// Network-scoped handle to a wire record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalRcWireId {
    network: LogicalRcNetworkId,
    index: usize,
}

/// Database-, figure-, and generation-scoped handle to a cross-talk capacitance record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalRcCouplingId {
    database: u64,
    figure_index: usize,
    generation: u64,
    index: usize,
}

/// Raw Alliance RCN wire-layer code (`RCN_WIRE_*` in `rcn.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalRcWireLayer(u8);

impl LogicalRcWireLayer {
    /// Unknown/unclassified layer (`RCN_WIRE_UNKNOW`).
    pub const UNKNOWN: Self = Self(0x01);
    /// Polysilicon (`RCN_WIRE_POLY`).
    pub const POLY: Self = Self(0x02);
    /// First metal (`RCN_WIRE_ALU1`).
    pub const ALU1: Self = Self(0x03);
    /// Second metal (`RCN_WIRE_ALU2`).
    pub const ALU2: Self = Self(0x04);
    /// Polysilicon contact (`RCN_WIRE_CONT_POLY`).
    pub const CONTACT_POLY: Self = Self(0x05);
    /// N-diffusion contact (`RCN_WIRE_CONT_DIF_N`).
    pub const CONTACT_DIFFUSION_N: Self = Self(0x06);
    /// P-diffusion contact (`RCN_WIRE_CONT_DIF_P`).
    pub const CONTACT_DIFFUSION_P: Self = Self(0x07);
    /// First via/contact (`RCN_WIRE_CONT_VIA`).
    pub const CONTACT_VIA: Self = Self(0x08);
    /// Second via/contact (`RCN_WIRE_CONT_VIA2`).
    pub const CONTACT_VIA2: Self = Self(0x09);
    /// Capacitance-only wire (`RCN_WIRE_CAPA`).
    pub const CAPA: Self = Self(0x10);
    /// Resistance-only wire (`RCN_WIRE_RESI`).
    pub const RESI: Self = Self(0x20);

    /// Retains any Alliance `unsigned char` layer code, including unknown codes.
    #[must_use]
    pub const fn from_code(code: u8) -> Self {
        Self(code)
    }

    /// Returns the raw Alliance layer code.
    #[must_use]
    pub const fn code(self) -> u8 {
        self.0
    }
}

/// Raw Alliance RCN wire flags (`RCN_FLAG_*` in `rcn.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalRcWireFlags(u8);

impl LogicalRcWireFlags {
    /// Traversal/processing flag (`RCN_FLAG_PASS`).
    pub const PASS: Self = Self(0x10);
    /// Wire is marked invalid (`RCN_FLAG_DEL`).
    pub const DELETED: Self = Self(0x20);

    /// Retains any Alliance `unsigned char` flag bits.
    #[must_use]
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    /// Returns the raw Alliance flag bits.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Returns whether `RCN_FLAG_DEL` is set.
    #[must_use]
    pub const fn is_deleted(self) -> bool {
        self.0 & Self::DELETED.0 != 0
    }
}

/// Raw Alliance `lonode_list.FLAG` bits (`RCN_FLAG_*` in `rcn.h`).
///
/// Node flags use a C `long`; unknown bits are retained when degree classification changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LogicalRcNodeFlags(u64);

impl LogicalRcNodeFlags {
    /// Exactly one incident wire (`RCN_FLAG_ONE`).
    pub const ONE: Self = Self(0x01);
    /// Exactly two incident wire-list entries (`RCN_FLAG_TWO`).
    pub const TWO: Self = Self(0x02);
    /// More than two incident wire-list entries (`RCN_FLAG_CROSS`).
    pub const CROSS: Self = Self(0x04);
    /// Degree-classification mask (`ONE | TWO | CROSS`).
    pub const DEGREE_MASK: Self = Self(0x07);
    /// Node has a connector association (`RCN_FLAG_LOCON`).
    pub const LOCON: Self = Self(0x08);
    /// Node was visited by a traversal (`RCN_FLAG_PASS`).
    pub const PASS: Self = Self(0x10);
    /// `RCN_FLAG_TRUE` (`ONE | TWO | CROSS | LOCON`).
    pub const TRUE: Self = Self(0x0f);

    /// Retains raw `long FLAG` bits, including bits not named in `rcn.h`.
    #[must_use]
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    /// Returns the raw node-flag bits.
    #[must_use]
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Returns whether every bit in `flags` is set.
    #[must_use]
    pub const fn contains(self, flags: Self) -> bool {
        self.0 & flags.0 == flags.0
    }

    fn set(&mut self, flags: Self) {
        self.0 |= flags.0;
    }

    fn clear(&mut self, flags: Self) {
        self.0 &= !flags.0;
    }

    fn after_wire_added(mut self) -> Self {
        match self.0 & Self::DEGREE_MASK.0 {
            degree if degree == Self::ONE.0 => {
                self.clear(Self::ONE);
                self.set(Self::TWO);
            }
            degree if degree == Self::TWO.0 => {
                self.clear(Self::TWO);
                self.set(Self::CROSS);
            }
            degree if degree == Self::CROSS.0 => {}
            _ => self.set(Self::ONE),
        }
        self
    }

    fn after_wire_removed(
        self,
        node_index: i64,
        remaining_wire_count: usize,
    ) -> Result<Self, LogicalError> {
        let degree = self.0 & Self::DEGREE_MASK.0;
        let mut next = self;
        if degree == Self::CROSS.0 && remaining_wire_count >= 2 {
            if remaining_wire_count == 2 {
                next.clear(Self::CROSS);
                next.set(Self::TWO);
            }
        } else if degree == Self::TWO.0 {
            next.clear(Self::TWO);
            next.set(Self::ONE);
        } else if degree == Self::ONE.0 {
            next.clear(Self::ONE);
        } else {
            return Err(LogicalError::InvalidRcNodeDegreeFlags {
                node_index,
                flags: self.bits(),
            });
        }
        Ok(next)
    }
}

/// Arguments stored by `addlowire` (`rcn.h:185-188`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogicalRcWireParams {
    /// Raw `LAYER` code.
    pub layer: LogicalRcWireLayer,
    /// Raw `FLAG` bits.
    pub flags: LogicalRcWireFlags,
    /// Wire resistance (`float RESI`).
    pub resistance: f32,
    /// Wire capacitance (`float CAPA`).
    pub capacitance: f32,
    /// Wire position (`long X`, `long Y`).
    pub x: i64,
    /// Wire position (`long X`, `long Y`).
    pub y: i64,
    /// Wire rectangle size (`long DX`, `long DY`).
    pub dx: i64,
    /// Wire rectangle size (`long DX`, `long DY`).
    pub dy: i64,
    /// First raw node number (`long NODE1`).
    pub node1: i64,
    /// Second raw node number (`long NODE2`).
    pub node2: i64,
}

/// Owned parasitic RC network associated with one logical signal (`lorcnet_list`).
#[derive(Debug, PartialEq)]
pub struct LogicalRcNetwork {
    id: LogicalRcNetworkId,
    /// Stored total network capacitance (`CAPA`), initialized to 0.0.
    capacitance: f32,
    /// Upstream `NBNODE`: starts at 1 and tracks the high-water node number plus one.
    node_count: i64,
    /// Explicit nodes plus materialized sparse-table entries.
    nodes: Vec<LogicalRcNode>,
    node_indexes: HashMap<i64, usize>,
    /// Explicit `addlonode` allocations in allocation order.
    node_order: Vec<i64>,
    /// Sparse indices materialized by `buildtable`; raw high node numbers never allocate a range.
    node_table: Option<HashSet<i64>>,
    /// `PWIRE` list slots; insertion prepends in Alliance traversal order.
    wires: Vec<Option<LogicalRcWire>>,
    /// `PCTC` entries in Alliance traversal order (newest first).
    couplings: Vec<LogicalRcCouplingId>,
}

impl LogicalRcNetwork {
    fn new(id: LogicalRcNetworkId) -> Self {
        Self {
            id,
            capacitance: 0.0,
            node_count: 1,
            nodes: Vec::new(),
            node_indexes: HashMap::new(),
            node_order: Vec::new(),
            node_table: None,
            wires: Vec::new(),
            couplings: Vec::new(),
        }
    }

    /// Returns this network's handle.
    #[must_use]
    pub const fn get_id(&self) -> LogicalRcNetworkId {
        self.id
    }

    /// Returns the signal that owns this network.
    #[must_use]
    pub const fn get_signal(&self) -> LogicalSignalId {
        LogicalSignalId {
            database: self.id.database,
            figure_index: self.id.figure_index,
            index: self.id.signal_index,
        }
    }

    /// Returns the stored network capacitance (`getcapa`); this does not calculate it.
    #[must_use]
    pub const fn get_capacitance(&self) -> f32 {
        self.capacitance
    }

    /// Returns explicitly allocated node handles in allocation order.
    #[must_use]
    pub fn get_node_ids(&self) -> Vec<LogicalRcNodeId> {
        self.node_order
            .iter()
            .map(|index| self.node_handle(*index))
            .collect()
    }

    /// Returns stored wire handles in Alliance `PWIRE` traversal order (newest first).
    /// Records marked `RCN_FLAG_DEL` remain included until physically removed.
    #[must_use]
    pub fn get_wire_ids(&self) -> Vec<LogicalRcWireId> {
        self.wires
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(index, wire)| wire.as_ref().map(|_| self.wire_handle(index)))
            .collect()
    }

    /// Returns `PCTC` coupling handles in Alliance traversal order (newest first).
    /// Duplicate records appear separately; self-couplings appear once.
    #[must_use]
    pub fn get_coupling_ids(&self) -> &[LogicalRcCouplingId] {
        &self.couplings
    }

    /// Returns `NBNODE`, including the reserved initial node and implicit wire endpoints.
    #[must_use]
    pub const fn get_node_count(&self) -> i64 {
        self.node_count
    }

    /// Returns the number of stored wire records, including `RCN_FLAG_DEL` records.
    #[must_use]
    pub fn get_wire_count(&self) -> usize {
        self.wires.iter().filter(|wire| wire.is_some()).count()
    }

    /// Returns whether a sparse node table is currently built for this network.
    #[must_use]
    pub const fn has_node_table(&self) -> bool {
        self.node_table.is_some()
    }

    fn ensure_node_record(&mut self, index: i64) -> usize {
        if let Some(slot) = self.node_indexes.get(&index) {
            return *slot;
        }
        let slot = self.nodes.len();
        self.nodes.push(LogicalRcNode {
            index,
            explicit: false,
            flags: LogicalRcNodeFlags::default(),
            connector: None,
            connectors: Vec::new(),
            wires: Vec::new(),
            couplings: Vec::new(),
        });
        self.node_indexes.insert(index, slot);
        slot
    }

    fn ensure_table_node(&mut self, index: i64) -> usize {
        let slot = self.ensure_node_record(index);
        if let Some(node_table) = &mut self.node_table {
            node_table.insert(index);
        }
        slot
    }

    fn allocate_node_record(&mut self, index: i64) -> usize {
        let slot = self.ensure_node_record(index);
        if !self.nodes[slot].explicit {
            self.nodes[slot].explicit = true;
            self.node_order.push(index);
        }
        if let Some(node_table) = &mut self.node_table {
            node_table.insert(index);
        }
        slot
    }

    const fn node_handle(&self, index: i64) -> LogicalRcNodeId {
        LogicalRcNodeId {
            network: self.id,
            index,
        }
    }

    const fn wire_handle(&self, index: usize) -> LogicalRcWireId {
        LogicalRcWireId {
            network: self.id,
            index,
        }
    }

    fn prepare_wire_removal(
        &self,
        wire_id: LogicalRcWireId,
        endpoints: [i64; 2],
    ) -> Result<Option<HashMap<i64, LogicalRcNodeFlags>>, LogicalError> {
        let Some(node_table) = &self.node_table else {
            return Ok(None);
        };
        let mut states: HashMap<i64, (LogicalRcNodeFlags, usize, usize)> = HashMap::new();
        for node_index in endpoints {
            let slot = node_table
                .contains(&node_index)
                .then(|| self.node_indexes.get(&node_index).copied())
                .flatten()
                .ok_or(LogicalError::RcWireNotInNodeTable { node_index })?;
            let node = &self.nodes[slot];
            let state = states.entry(node_index).or_insert_with(|| {
                (
                    node.flags,
                    node.wires.len(),
                    node.wires
                        .iter()
                        .filter(|adjacent_wire| **adjacent_wire == wire_id)
                        .count(),
                )
            });
            if state.2 == 0 {
                return Err(LogicalError::RcWireNotInNodeTable { node_index });
            }
            state.1 -= 1;
            state.2 -= 1;
        }
        // C removes both entries before either switch; shared endpoints see the final list twice.
        for node_index in endpoints {
            if let Some(state) = states.get_mut(&node_index) {
                state.0 = state.0.after_wire_removed(node_index, state.1)?;
            }
        }
        Ok(Some(
            states
                .into_iter()
                .map(|(node_index, (flags, _, _))| (node_index, flags))
                .collect(),
        ))
    }

    fn apply_wire_removal(
        &mut self,
        wire_id: LogicalRcWireId,
        endpoints: [i64; 2],
        next_flags: Option<HashMap<i64, LogicalRcNodeFlags>>,
    ) {
        let Some(next_flags) = next_flags else {
            return;
        };
        for node_index in endpoints {
            let slot = self.node_table.as_ref().and_then(|node_table| {
                node_table
                    .contains(&node_index)
                    .then(|| self.node_indexes.get(&node_index).copied())
                    .flatten()
            });
            if let Some(slot) = slot
                && let Some(position) = self.nodes[slot]
                    .wires
                    .iter()
                    .position(|adjacent_wire| *adjacent_wire == wire_id)
            {
                self.nodes[slot].wires.remove(position);
            }
        }
        for (node_index, flags) in next_flags {
            if let Some(slot) = self.node_indexes.get(&node_index).copied() {
                self.nodes[slot].flags = flags;
            }
        }
    }
}

/// Explicit node-number allocation or sparse node-table entry.
#[derive(Debug, PartialEq, Eq)]
pub struct LogicalRcNode {
    index: i64,
    explicit: bool,
    flags: LogicalRcNodeFlags,
    /// The legacy `addlonode`/primary connector association survives table free.
    connector: Option<LogicalConnectorId>,
    /// The reciprocal `RCN_LOCON` table list, rebuilt/freed with the sparse table.
    connectors: Vec<LogicalConnectorId>,
    wires: Vec<LogicalRcWireId>,
    couplings: Vec<LogicalRcCouplingId>,
}

impl LogicalRcNode {
    /// Returns this node record's raw Alliance node number.
    #[must_use]
    pub const fn get_index(&self) -> i64 {
        self.index
    }

    /// Returns this node's raw Alliance `FLAG` bits.
    #[must_use]
    pub const fn get_flags(&self) -> LogicalRcNodeFlags {
        self.flags
    }

    /// Returns the primary connector association, if any.
    #[must_use]
    pub const fn get_connector(&self) -> Option<LogicalConnectorId> {
        self.connector
    }

    /// Returns this node's `RCN_LOCON` table list in linked-list traversal order.
    ///
    /// The list is empty when no table is built or after its table is freed. Table construction
    /// prepends one entry for every connector `PNODE` occurrence; later `setloconnode` calls only
    /// prepend a connector that is not already present.
    #[must_use]
    pub fn get_connectors(&self) -> &[LogicalConnectorId] {
        &self.connectors
    }

    /// Returns wire IDs in this node's `WIRELIST` traversal order.
    #[must_use]
    pub fn get_wire_ids(&self) -> &[LogicalRcWireId] {
        &self.wires
    }

    /// Returns coupling IDs in this node's `CTCLIST` traversal order.
    #[must_use]
    pub fn get_coupling_ids(&self) -> &[LogicalRcCouplingId] {
        &self.couplings
    }
}

/// Owned wire record from `lowire_list`.
#[derive(Debug, PartialEq)]
pub struct LogicalRcWire {
    params: LogicalRcWireParams,
}

impl LogicalRcWire {
    /// Returns the two raw node numbers in their stored order.
    #[must_use]
    pub const fn get_nodes(&self) -> [i64; 2] {
        [self.params.node1, self.params.node2]
    }

    /// Returns the raw layer code.
    #[must_use]
    pub const fn get_layer(&self) -> LogicalRcWireLayer {
        self.params.layer
    }

    /// Returns the raw wire flags.
    #[must_use]
    pub const fn get_flags(&self) -> LogicalRcWireFlags {
        self.params.flags
    }

    /// Returns wire resistance (`RESI`).
    #[must_use]
    pub const fn get_resistance(&self) -> f32 {
        self.params.resistance
    }

    /// Returns wire capacitance (`CAPA`).
    #[must_use]
    pub const fn get_capacitance(&self) -> f32 {
        self.params.capacitance
    }

    /// Returns the `X` position.
    #[must_use]
    pub const fn get_x(&self) -> i64 {
        self.params.x
    }

    /// Returns the `Y` position.
    #[must_use]
    pub const fn get_y(&self) -> i64 {
        self.params.y
    }

    /// Returns the `DX` rectangle size.
    #[must_use]
    pub const fn get_dx(&self) -> i64 {
        self.params.dx
    }

    /// Returns the `DY` rectangle size.
    #[must_use]
    pub const fn get_dy(&self) -> i64 {
        self.params.dy
    }

    fn connects(&self, node1: i64, node2: i64) -> bool {
        (self.params.node1 == node1 && self.params.node2 == node2)
            || (self.params.node1 == node2 && self.params.node2 == node1)
    }
}

/// Owned cross-talk capacitance record (`loctc_list`).
#[derive(Debug, PartialEq)]
pub struct LogicalRcCoupling {
    id: LogicalRcCouplingId,
    signal1: LogicalSignalId,
    node1: i64,
    signal2: LogicalSignalId,
    node2: i64,
    capacitance: f32,
}

impl LogicalRcCoupling {
    /// Returns this coupling's safe handle.
    #[must_use]
    pub const fn get_id(&self) -> LogicalRcCouplingId {
        self.id
    }

    /// Returns the endpoint signals in stored (`SIG1`, `SIG2`) order.
    #[must_use]
    pub const fn get_signals(&self) -> [LogicalSignalId; 2] {
        [self.signal1, self.signal2]
    }

    /// Returns the endpoint node numbers in stored (`NODE1`, `NODE2`) order.
    #[must_use]
    pub const fn get_nodes(&self) -> [i64; 2] {
        [self.node1, self.node2]
    }

    /// Returns this record's capacitance (`CAPA`).
    #[must_use]
    pub const fn get_capacitance(&self) -> f32 {
        self.capacitance
    }

    fn matches(
        &self,
        signal1: LogicalSignalId,
        node1: i64,
        signal2: LogicalSignalId,
        node2: i64,
    ) -> bool {
        (self.signal1 == signal1
            && self.signal2 == signal2
            && (node1 == 0 || self.node1 == node1)
            && (node2 == 0 || self.node2 == node2))
            || (self.signal1 == signal2
                && self.signal2 == signal1
                && (node1 == 0 || self.node2 == node1)
                && (node2 == 0 || self.node1 == node2))
    }
}

fn advance_node_count(current: i64, endpoint: i64) -> Result<i64, LogicalError> {
    if endpoint >= current {
        endpoint
            .checked_add(1)
            .ok_or(LogicalError::RcNodeIndexOverflow)
    } else {
        Ok(current)
    }
}

fn remove_rc_coupling_from_figure(
    figure: &mut LogicalFigure,
    id: LogicalRcCouplingId,
) -> Result<(), LogicalError> {
    if id.database != figure.id.database || id.figure_index != figure.id.index {
        return Err(LogicalError::InvalidRcCoupling);
    }
    let (signal1_index, node1, signal2_index, node2) = figure
        .rc_couplings
        .get(id.index)
        .and_then(Option::as_ref)
        .filter(|coupling| coupling.id == id)
        .map(|coupling| {
            (
                coupling.signal1.index,
                coupling.node1,
                coupling.signal2.index,
                coupling.node2,
            )
        })
        .ok_or(LogicalError::InvalidRcCoupling)?;

    for (signal_index, node_index) in [(signal1_index, node1), (signal2_index, node2)] {
        if node_index == 0 {
            continue;
        }
        if let Some(network) = figure.rc_networks.get_mut(&signal_index)
            && network
                .node_table
                .as_ref()
                .is_some_and(|node_table| node_table.contains(&node_index))
            && let Some(slot) = network.node_indexes.get(&node_index).copied()
        {
            network.nodes[slot]
                .couplings
                .retain(|coupling_id| *coupling_id != id);
        }
    }

    if let Some(network) = figure.rc_networks.get_mut(&signal1_index) {
        network.couplings.retain(|coupling_id| *coupling_id != id);
    }
    if signal2_index != signal1_index
        && let Some(network) = figure.rc_networks.get_mut(&signal2_index)
    {
        network.couplings.retain(|coupling_id| *coupling_id != id);
    }
    *figure
        .rc_couplings
        .get_mut(id.index)
        .ok_or(LogicalError::InvalidRcCoupling)? = None;
    Ok(())
}

impl LogicalDatabase {
    /// Creates the owned RCN for a signal (`addlorcnet`-style).
    ///
    /// Alliance rejects an existing `PRCN`; this owned API reports a typed error instead. New
    /// networks start with `NBNODE == 1`, as initialized by `heaprcnet`.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for a foreign or stale signal handle, or
    /// [`LogicalError::DuplicateRcNetwork`] when the signal already has a network.
    pub fn create_rc_network(
        &mut self,
        signal_id: LogicalSignalId,
    ) -> Result<LogicalRcNetworkId, LogicalError> {
        let figure_id = LogicalFigureId {
            database: signal_id.database,
            index: signal_id.figure_index,
        };
        self.check_signal_in(figure_id, signal_id)?;
        let figure = self.get_figure_mut(figure_id)?;
        if figure.rc_networks.contains_key(&signal_id.index) {
            return Err(LogicalError::DuplicateRcNetwork);
        }

        let id = LogicalRcNetworkId {
            database: signal_id.database,
            figure_index: signal_id.figure_index,
            signal_index: signal_id.index,
            generation: NEXT_LOGICAL_RC_NETWORK_GENERATION.fetch_add(1, Ordering::Relaxed),
        };
        figure
            .rc_networks
            .insert(signal_id.index, LogicalRcNetwork::new(id));
        Ok(id)
    }

    /// Returns the network handle associated with a live signal, if one exists.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for a foreign or stale signal handle.
    pub fn get_rc_network_for_signal(
        &self,
        signal_id: LogicalSignalId,
    ) -> Result<Option<LogicalRcNetworkId>, LogicalError> {
        let figure_id = LogicalFigureId {
            database: signal_id.database,
            index: signal_id.figure_index,
        };
        self.check_signal_in(figure_id, signal_id)?;
        let figure = self.get_figure(figure_id)?;
        Ok(figure
            .rc_networks
            .get(&signal_id.index)
            .map(|network| network.id))
    }

    /// Returns a network associated with a live signal.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign, stale, or detached handle.
    pub fn get_rc_network(
        &self,
        id: LogicalRcNetworkId,
    ) -> Result<&LogicalRcNetwork, LogicalError> {
        self.rc_network_ref(id)
    }

    /// Reads the stored network capacitance (`getcapa`).
    ///
    /// This returns `lorcnet_list.CAPA` as stored; it does not calculate capacitance from wires
    /// or coupling records (`rcncalccapa`).
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle.
    pub fn get_rc_network_capacitance(
        &self,
        network_id: LogicalRcNetworkId,
    ) -> Result<f32, LogicalError> {
        Ok(self.rc_network_ref(network_id)?.capacitance)
    }

    /// Sets the stored network capacitance (`setcapa`) and returns the assigned value.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle.
    pub fn set_rc_network_capacitance(
        &mut self,
        network_id: LogicalRcNetworkId,
        capacitance: f32,
    ) -> Result<f32, LogicalError> {
        let network = self.rc_network_mut(network_id)?;
        network.capacitance = capacitance;
        Ok(network.capacitance)
    }

    /// Adds a cross-talk capacitance record (`addloctc`).
    ///
    /// Both signals must have networks in the same figure. Duplicate records are retained,
    /// each participant's `PCTC` list is prepended, and a self-coupling is listed once. The
    /// raw endpoint numbers advance each participating network's `NBNODE` high-water mark; built
    /// tables also receive nonzero endpoint `CTCLIST` entries.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for foreign, stale, or cross-figure signals,
    /// [`LogicalError::InvalidRcNetwork`] if either signal has no network, or
    /// [`LogicalError::RcNodeIndexOverflow`] if a node number cannot be represented by the
    /// network high-water mark.
    pub fn create_rc_coupling(
        &mut self,
        signal1: LogicalSignalId,
        node1: i64,
        signal2: LogicalSignalId,
        node2: i64,
        capacitance: f32,
    ) -> Result<LogicalRcCouplingId, LogicalError> {
        let figure_id = self.check_rc_signal_pair(signal1, signal2)?;
        let (node_count1, node_count2) = {
            let figure = self.get_figure(figure_id)?;
            let network1 = figure
                .rc_networks
                .get(&signal1.index)
                .ok_or(LogicalError::InvalidRcNetwork)?;
            let network2 = figure
                .rc_networks
                .get(&signal2.index)
                .ok_or(LogicalError::InvalidRcNetwork)?;
            if signal1.index == signal2.index {
                let node_count =
                    advance_node_count(advance_node_count(network1.node_count, node1)?, node2)?;
                (node_count, node_count)
            } else {
                (
                    advance_node_count(network1.node_count, node1)?,
                    advance_node_count(network2.node_count, node2)?,
                )
            }
        };

        let figure = self.get_figure_mut(figure_id)?;
        let id = LogicalRcCouplingId {
            database: signal1.database,
            figure_index: signal1.figure_index,
            generation: NEXT_LOGICAL_RC_COUPLING_GENERATION.fetch_add(1, Ordering::Relaxed),
            index: figure.rc_couplings.len(),
        };
        let coupling = LogicalRcCoupling {
            id,
            signal1,
            node1,
            signal2,
            node2,
            capacitance,
        };

        if signal1.index == signal2.index {
            let network = figure
                .rc_networks
                .get_mut(&signal1.index)
                .ok_or(LogicalError::InvalidRcNetwork)?;
            network.node_count = node_count1;
            network.couplings.insert(0, id);
        } else {
            let network1 = figure
                .rc_networks
                .get_mut(&signal1.index)
                .ok_or(LogicalError::InvalidRcNetwork)?;
            network1.node_count = node_count1;
            network1.couplings.insert(0, id);
            let network2 = figure
                .rc_networks
                .get_mut(&signal2.index)
                .ok_or(LogicalError::InvalidRcNetwork)?;
            network2.node_count = node_count2;
            network2.couplings.insert(0, id);
        }
        figure.rc_couplings.push(Some(coupling));
        if node1 != 0
            && let Some(network) = figure.rc_networks.get_mut(&signal1.index)
            && network.node_table.is_some()
        {
            let slot = network.ensure_table_node(node1);
            network.nodes[slot].couplings.insert(0, id);
        }
        if node2 != 0
            && let Some(network) = figure.rc_networks.get_mut(&signal2.index)
            && network.node_table.is_some()
        {
            let slot = network.ensure_table_node(node2);
            network.nodes[slot].couplings.insert(0, id);
        }
        Ok(id)
    }

    /// Returns a coupling record associated with a safe handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcCoupling`] for a foreign, stale, or deleted handle.
    pub fn get_rc_coupling(
        &self,
        id: LogicalRcCouplingId,
    ) -> Result<&LogicalRcCoupling, LogicalError> {
        let figure_id = LogicalFigureId {
            database: id.database,
            index: id.figure_index,
        };
        self.get_figure(figure_id)
            .map_err(|_| LogicalError::InvalidRcCoupling)?
            .rc_couplings
            .get(id.index)
            .and_then(Option::as_ref)
            .filter(|coupling| coupling.id == id)
            .ok_or(LogicalError::InvalidRcCoupling)
    }

    /// Returns all coupling IDs in `getallctc`'s result-chain order.
    ///
    /// Alliance visits `LOSIG` newest first and each `PCTC` newest first, then prepends each
    /// first-seen record to its result chain. This returns that reverse-discovery order and
    /// deduplicates a shared record without collapsing distinct duplicate records. No coupling
    /// or user-ptype state is changed.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale figure, or
    /// [`LogicalError::InvalidRcCoupling`] if a `PCTC` entry has a stale handle.
    pub fn get_all_rc_coupling_ids(
        &self,
        figure_id: LogicalFigureId,
    ) -> Result<Vec<LogicalRcCouplingId>, LogicalError> {
        let figure = self.get_figure(figure_id)?;
        let mut seen = HashSet::new();
        let mut coupling_ids = Vec::new();

        for signal_index in figure.signal_order.iter().rev() {
            if let Some(network) = figure.rc_networks.get(signal_index) {
                for coupling_id in &network.couplings {
                    let _coupling = figure
                        .rc_couplings
                        .get(coupling_id.index)
                        .and_then(Option::as_ref)
                        .filter(|coupling| coupling.id == *coupling_id)
                        .ok_or(LogicalError::InvalidRcCoupling)?;
                    if seen.insert(*coupling_id) {
                        coupling_ids.push(*coupling_id);
                    }
                }
            }
        }

        coupling_ids.reverse();
        Ok(coupling_ids)
    }

    /// Frees nonnegative coupling records from every network (`freectclist(ptfig, NULL)`).
    ///
    /// Signals without RCN networks are ignored. Records are detached from both endpoint
    /// networks, and only `CAPA >= 0.0` records (including zero) are removed; other negative and
    /// NaN capacitances remain. In particular, Rust does not reinterpret a pre-existing `-1.0`
    /// value as Alliance's temporary visitation marker, so such a record remains linked even
    /// though Oracle may unlink it when another eligible record shares an endpoint. This uses
    /// owned IDs rather than Alliance's `USER` ptype sentinel; any built node-table `CTCLIST`
    /// entries are removed with their coupling records.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale figure, or
    /// [`LogicalError::InvalidRcCoupling`] if a `PCTC` entry has a stale handle.
    pub fn free_all_rc_couplings(
        &mut self,
        figure_id: LogicalFigureId,
    ) -> Result<(), LogicalError> {
        let signals = {
            let figure = self.get_figure(figure_id)?;
            figure
                .signal_order
                .iter()
                .filter_map(|signal_index| {
                    figure
                        .rc_networks
                        .get(signal_index)
                        .map(LogicalRcNetwork::get_signal)
                })
                .collect::<Vec<_>>()
        };
        self.free_rc_couplings_for_signals(figure_id, &signals)
    }

    /// Frees nonnegative couplings found on selected signals (`freectcsig`-style).
    ///
    /// Signals are examined in input order and their `PCTC` lists newest first. Duplicate signal
    /// inputs are harmless. Each selected record is removed from every participant network, even
    /// when its peer was not selected. Signals without networks are ignored; `CAPA >= 0.0`
    /// (including zero) is removed while other negative and NaN capacitances remain. Unlike
    /// Alliance's temporary `-1.0` marker and `RCN_REPORTED` ptypes, this does not mutate stored
    /// values or user data; a pre-existing `-1.0` coupling is therefore retained, unlike Oracle's
    /// touched-list unlinking quirk. Built node-table `CTCLIST` entries are removed with records.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale figure,
    /// [`LogicalError::InvalidSignal`] for a foreign, stale, or cross-figure signal, or
    /// [`LogicalError::InvalidRcCoupling`] if a selected `PCTC` entry has a stale handle.
    pub fn free_rc_couplings_for_signals(
        &mut self,
        figure_id: LogicalFigureId,
        signal_ids: &[LogicalSignalId],
    ) -> Result<(), LogicalError> {
        self.get_figure(figure_id)?;
        for signal_id in signal_ids {
            self.check_signal_in(figure_id, *signal_id)?;
        }

        let coupling_ids = {
            let figure = self.get_figure(figure_id)?;
            let mut seen_signals = HashSet::new();
            let mut seen_couplings = HashSet::new();
            let mut coupling_ids = Vec::new();

            for signal_id in signal_ids {
                if !seen_signals.insert(signal_id.index) {
                    continue;
                }
                let Some(network) = figure.rc_networks.get(&signal_id.index) else {
                    continue;
                };
                for coupling_id in &network.couplings {
                    let coupling = figure
                        .rc_couplings
                        .get(coupling_id.index)
                        .and_then(Option::as_ref)
                        .filter(|coupling| coupling.id == *coupling_id)
                        .ok_or(LogicalError::InvalidRcCoupling)?;
                    if coupling.capacitance >= 0.0 && seen_couplings.insert(*coupling_id) {
                        coupling_ids.push(*coupling_id);
                    }
                }
            }

            coupling_ids.reverse();
            coupling_ids
        };

        let figure = self.get_figure_mut(figure_id)?;
        for coupling_id in coupling_ids {
            remove_rc_coupling_from_figure(figure, coupling_id)?;
        }
        Ok(())
    }

    /// Finds the newest matching cross-talk record (`getloctc`).
    ///
    /// Signal/node endpoint pairs may be supplied in either order. Without a table, this scans
    /// the first signal's `PCTC` list newest-first, where node 0 is a wildcard. With a built table,
    /// Alliance always searches the first node's `CTCLIST`, including node 0; node-0 couplings are
    /// not linked into that list, so a first-node query of 0 returns `None`. Build-time `CTCLIST`
    /// order can be oldest-first because table construction prepends while scanning `PCTC`.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for foreign, stale, or cross-figure signals,
    /// [`LogicalError::InvalidRcNetwork`] if either signal has no network, or
    /// [`LogicalError::InvalidRcCoupling`] if a stored `PCTC` reference is stale.
    pub fn find_rc_coupling(
        &self,
        signal1: LogicalSignalId,
        node1: i64,
        signal2: LogicalSignalId,
        node2: i64,
    ) -> Result<Option<LogicalRcCouplingId>, LogicalError> {
        let figure_id = self.check_rc_signal_pair(signal1, signal2)?;
        let figure = self.get_figure(figure_id)?;
        let network = figure
            .rc_networks
            .get(&signal1.index)
            .ok_or(LogicalError::InvalidRcNetwork)?;
        let coupling_ids = if let Some(node_table) = &network.node_table {
            if !node_table.contains(&node1) {
                return Ok(None);
            }
            let Some(slot) = network.node_indexes.get(&node1) else {
                return Ok(None);
            };
            &network.nodes[*slot].couplings
        } else {
            &network.couplings
        };
        for coupling_id in coupling_ids {
            let coupling = figure
                .rc_couplings
                .get(coupling_id.index)
                .and_then(Option::as_ref)
                .filter(|coupling| coupling.id == *coupling_id)
                .ok_or(LogicalError::InvalidRcCoupling)?;
            if coupling.matches(signal1, node1, signal2, node2) {
                return Ok(Some(*coupling_id));
            }
        }
        Ok(None)
    }

    /// Deletes the newest matching cross-talk record (`delloctc`); returns `false` if absent.
    ///
    /// Selection always follows the first signal's `PCTC` list newest-first, regardless of whether
    /// a node table is built. Endpoint node 0 is a wildcard, and signal/node endpoint pairs may be
    /// reversed. The record is removed from each participating network's `PCTC` list.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for foreign, stale, or cross-figure signals,
    /// [`LogicalError::InvalidRcNetwork`] if either signal has no network, or
    /// [`LogicalError::InvalidRcCoupling`] if a stored `PCTC` reference is stale.
    pub fn delete_rc_coupling(
        &mut self,
        signal1: LogicalSignalId,
        node1: i64,
        signal2: LogicalSignalId,
        node2: i64,
    ) -> Result<bool, LogicalError> {
        let figure_id = self.check_rc_signal_pair(signal1, signal2)?;
        let id = {
            let figure = self.get_figure(figure_id)?;
            let network = figure
                .rc_networks
                .get(&signal1.index)
                .ok_or(LogicalError::InvalidRcNetwork)?;
            let mut matching_id = None;
            for coupling_id in &network.couplings {
                let coupling = figure
                    .rc_couplings
                    .get(coupling_id.index)
                    .and_then(Option::as_ref)
                    .filter(|coupling| coupling.id == *coupling_id)
                    .ok_or(LogicalError::InvalidRcCoupling)?;
                if coupling.matches(signal1, node1, signal2, node2) {
                    matching_id = Some(*coupling_id);
                    break;
                }
            }
            matching_id
        };
        let Some(id) = id else {
            return Ok(false);
        };
        let figure_id = LogicalFigureId {
            database: id.database,
            index: id.figure_index,
        };
        let figure = self
            .get_figure_mut(figure_id)
            .map_err(|_| LogicalError::InvalidRcCoupling)?;
        remove_rc_coupling_from_figure(figure, id)?;
        Ok(true)
    }

    /// Recalculates stored capacitance from wires followed by `PCTC` couplings (`rcncalccapa`).
    ///
    /// Each list is traversed newest first, matching Alliance's prepended `PWIRE` and `PCTC`
    /// chains. The accumulated value uses sequential `f32` additions and is stored in `CAPA`.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle, or
    /// [`LogicalError::InvalidRcCoupling`] if the network contains a stale coupling reference.
    pub fn recalculate_rc_network_capacitance(
        &mut self,
        network_id: LogicalRcNetworkId,
    ) -> Result<f32, LogicalError> {
        let figure_id = LogicalFigureId {
            database: network_id.database,
            index: network_id.figure_index,
        };
        let figure = self
            .get_figure_mut(figure_id)
            .map_err(|_| LogicalError::InvalidRcNetwork)?;
        if figure
            .signals
            .get(network_id.signal_index)
            .and_then(Option::as_ref)
            .is_none()
        {
            return Err(LogicalError::InvalidRcNetwork);
        }

        let (rc_networks, rc_couplings) = (&mut figure.rc_networks, &figure.rc_couplings);
        let network = rc_networks
            .get_mut(&network_id.signal_index)
            .filter(|network| network.id == network_id)
            .ok_or(LogicalError::InvalidRcNetwork)?;
        let mut capacitance = 0.0_f32;
        for wire in network.wires.iter().rev().flatten() {
            capacitance += wire.params.capacitance;
        }
        for coupling_id in &network.couplings {
            let coupling = rc_couplings
                .get(coupling_id.index)
                .and_then(Option::as_ref)
                .filter(|coupling| coupling.id == *coupling_id)
                .ok_or(LogicalError::InvalidRcCoupling)?;
            capacitance += coupling.capacitance;
        }
        network.capacitance = capacitance;
        Ok(network.capacitance)
    }

    /// Frees a network (`freelorcnet`-style).
    ///
    /// Every owned coupling is removed from this network and any peer network before its graph
    /// is dropped, including records with negative `CAPA`, and any built peer-table `CTCLIST`
    /// references are removed. Alliance's `freectcsig` processes `CAPA >= 0` records and marks
    /// them `-1.0` while walking peer lists; that visitation-sentinel behavior is not modeled.
    /// Connector `PNODE` values attached to this signal are cleared. Table construction derives
    /// owned figure connectors directly instead of requiring C `LOFIGCHAIN`.
    /// A previously freed or superseded generation is an invalid handle. Deleting the owning
    /// signal also frees this network and its couplings before invalidating the signal handle.
    /// Deleting the figure drops any remaining network.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle, or
    /// [`LogicalError::InvalidRcCoupling`] if a stored `PCTC` reference is stale.
    pub fn free_rc_network(&mut self, id: LogicalRcNetworkId) -> Result<(), LogicalError> {
        let figure_id = LogicalFigureId {
            database: id.database,
            index: id.figure_index,
        };
        let figure = self
            .get_figure_mut(figure_id)
            .map_err(|_| LogicalError::InvalidRcNetwork)?;
        let coupling_ids = figure
            .rc_networks
            .get(&id.signal_index)
            .filter(|network| network.id == id)
            .map(|network| network.couplings.clone())
            .ok_or(LogicalError::InvalidRcNetwork)?;
        for coupling_id in coupling_ids {
            remove_rc_coupling_from_figure(figure, coupling_id)?;
        }
        let signal_id = LogicalSignalId {
            database: id.database,
            figure_index: id.figure_index,
            index: id.signal_index,
        };
        for connector in figure.connectors.iter_mut().flatten() {
            if connector.signal == Some(signal_id) {
                connector.rc_node_indices.clear();
            }
        }
        figure.rc_networks.remove(&id.signal_index);
        Ok(())
    }

    /// Allocates the next node number (`addlonode` with a null connector).
    ///
    /// `NBNODE` starts at 1 and increments for each allocation. Wire endpoints can advance
    /// that high-water count without creating explicit node records.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle, or
    /// [`LogicalError::RcNodeIndexOverflow`] if the next number cannot be represented.
    pub fn create_rc_node(
        &mut self,
        network_id: LogicalRcNetworkId,
    ) -> Result<LogicalRcNodeId, LogicalError> {
        self.create_rc_node_with_connector(network_id, None)
    }

    /// Allocates the next node number and associates it with a connector (`addlonode`).
    ///
    /// The connector must belong to the network's signal. This records its `PNODE` number and
    /// keeps the reciprocal connector association on the node.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle,
    /// [`LogicalError::InvalidConnector`] for a stale, foreign, or differently connected
    /// connector, or [`LogicalError::RcNodeIndexOverflow`] if the next number cannot be
    /// represented.
    pub fn create_rc_node_for_connector(
        &mut self,
        network_id: LogicalRcNetworkId,
        connector_id: LogicalConnectorId,
    ) -> Result<LogicalRcNodeId, LogicalError> {
        self.create_rc_node_with_connector(network_id, Some(connector_id))
    }

    fn create_rc_node_with_connector(
        &mut self,
        network_id: LogicalRcNetworkId,
        connector_id: Option<LogicalConnectorId>,
    ) -> Result<LogicalRcNodeId, LogicalError> {
        let signal_id = self.rc_network_ref(network_id)?.get_signal();
        if let Some(connector_id) = connector_id
            && self.get_connector(connector_id)?.get_signal() != Some(signal_id)
        {
            return Err(LogicalError::InvalidConnector);
        }

        let index = {
            let network = self.rc_network_mut(network_id)?;
            let index = network.node_count;
            let next = index
                .checked_add(1)
                .ok_or(LogicalError::RcNodeIndexOverflow)?;
            network.node_count = next;
            network.allocate_node_record(index);
            index
        };
        if let Some(connector_id) = connector_id {
            self.set_rc_connector_node(connector_id, index)?;
        }
        Ok(LogicalRcNodeId {
            network: network_id,
            index,
        })
    }

    /// Associates a figure connector with a raw node number (`setloconnode`).
    ///
    /// The connector's `PNODE` list retains duplicate calls. With a table already built, the
    /// reciprocal connector list is kept unique for this call; table construction itself preserves
    /// every `PNODE` occurrence. Without a table, `PNODE` remains authoritative; an explicit node
    /// keeps the legacy primary connector association exposed by `get_connector`.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidConnector`] for a foreign, stale, or unattached connector,
    /// [`LogicalError::InvalidSignal`] if its signal is stale, [`LogicalError::InvalidRcNetwork`]
    /// if the signal has no network, or [`LogicalError::RcNodeIndexOverflow`] if updating
    /// `NBNODE` would overflow.
    pub fn set_rc_connector_node(
        &mut self,
        connector_id: LogicalConnectorId,
        node_index: i64,
    ) -> Result<(), LogicalError> {
        let signal_id = self
            .get_connector(connector_id)?
            .get_signal()
            .ok_or(LogicalError::InvalidConnector)?;
        let network_id = self
            .get_rc_network_for_signal(signal_id)?
            .ok_or(LogicalError::InvalidRcNetwork)?;
        let node_count =
            advance_node_count(self.rc_network_ref(network_id)?.node_count, node_index)?;
        let figure_id = LogicalFigureId {
            database: connector_id.database,
            index: connector_id.figure_index,
        };
        let figure = self.get_figure_mut(figure_id)?;
        let connector = figure
            .connectors
            .get_mut(connector_id.index)
            .and_then(Option::as_mut)
            .ok_or(LogicalError::InvalidConnector)?;
        let network = figure
            .rc_networks
            .get_mut(&signal_id.index)
            .filter(|network| network.id == network_id)
            .ok_or(LogicalError::InvalidRcNetwork)?;
        network.node_count = node_count;
        let table_built = network.node_table.is_some();
        let slot = if table_built {
            Some(network.ensure_table_node(node_index))
        } else {
            network.node_indexes.get(&node_index).copied()
        };
        if let Some(slot) = slot {
            let node = &mut network.nodes[slot];
            if node.connector.is_none() {
                node.connector = Some(connector_id);
            }
            if table_built {
                if !node.connectors.contains(&connector_id) {
                    node.connectors.insert(0, connector_id);
                }
                node.flags.set(LogicalRcNodeFlags::LOCON);
            }
        }
        connector.rc_node_indices.insert(0, node_index);
        Ok(())
    }

    /// Removes every matching `PNODE` number (`delloconnode`).
    ///
    /// Returns `true` if at least one number was removed. The reciprocal node connector list is
    /// cleaned as well when that node is represented by an explicit record or built table.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidConnector`] for a foreign, stale, or unattached connector,
    /// [`LogicalError::InvalidSignal`] if its signal is stale, or
    /// [`LogicalError::InvalidRcNetwork`] if the signal has no network.
    pub fn delete_rc_connector_node(
        &mut self,
        connector_id: LogicalConnectorId,
        node_index: i64,
    ) -> Result<bool, LogicalError> {
        let signal_id = self
            .get_connector(connector_id)?
            .get_signal()
            .ok_or(LogicalError::InvalidConnector)?;
        let network_id = self
            .get_rc_network_for_signal(signal_id)?
            .ok_or(LogicalError::InvalidRcNetwork)?;
        let figure_id = LogicalFigureId {
            database: connector_id.database,
            index: connector_id.figure_index,
        };
        let figure = self.get_figure_mut(figure_id)?;
        let removed = {
            let connector = figure
                .connectors
                .get_mut(connector_id.index)
                .and_then(Option::as_mut)
                .ok_or(LogicalError::InvalidConnector)?;
            let old_len = connector.rc_node_indices.len();
            connector
                .rc_node_indices
                .retain(|associated_index| *associated_index != node_index);
            connector.rc_node_indices.len() != old_len
        };
        let replacement_connector = figure.connector_order.iter().find_map(|slot| {
            let connector = figure.connectors.get(*slot)?.as_ref()?;
            (connector.signal == Some(signal_id) && connector.rc_node_indices.contains(&node_index))
                .then(|| figure.connector_handle(*slot))
        });
        let network = figure
            .rc_networks
            .get_mut(&signal_id.index)
            .filter(|network| network.id == network_id)
            .ok_or(LogicalError::InvalidRcNetwork)?;
        let table_built = network.node_table.is_some();
        if let Some(slot) = network.node_indexes.get(&node_index).copied() {
            let node = &mut network.nodes[slot];
            node.connectors
                .retain(|associated_connector| *associated_connector != connector_id);
            if table_built {
                if node.connectors.is_empty() {
                    node.flags.clear(LogicalRcNodeFlags::LOCON);
                } else {
                    node.flags.set(LogicalRcNodeFlags::LOCON);
                }
            }
            if node.connector == Some(connector_id) {
                node.connector = node.connectors.first().copied().or(replacement_connector);
            }
        }
        Ok(removed)
    }

    /// Builds the signal's sparse node table (`buildtable`).
    ///
    /// Only explicit nodes, connector associations, non-deleted wire endpoints, nonzero coupling
    /// endpoints, node 0, and the current `NBNODE` boundary are materialized. Non-deleted wires
    /// update each endpoint's `ONE`/`TWO`/`CROSS` flags in `PWIRE` traversal order; a self-loop
    /// applies the transition twice. Like upstream `givelonode(NBNODE)`, each successful build
    /// advances `NBNODE` by one; overflow is checked before any table state is changed. This
    /// intentionally avoids Alliance's dense allocation
    /// for large raw node numbers, so an unmaterialized hole returns `None` from
    /// [`Self::get_rc_node_by_index`]. Instead of requiring C `LOFIGCHAIN`, connectors are derived
    /// from this Rust figure's owned connectors attached to the signal.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for a foreign or stale signal,
    /// [`LogicalError::InvalidRcNetwork`] if it has no network, or
    /// [`LogicalError::RcNodeTableAlreadyBuilt`] if the table already exists. A stale coupling
    /// reference in the network returns [`LogicalError::InvalidRcCoupling`].
    pub fn build_rc_node_table(&mut self, signal_id: LogicalSignalId) -> Result<(), LogicalError> {
        let figure_id = LogicalFigureId {
            database: signal_id.database,
            index: signal_id.figure_index,
        };
        self.check_signal_in(figure_id, signal_id)?;
        let (node_count, next_node_count, explicit_indices, connector_links, wires, couplings) = {
            let figure = self.get_figure(figure_id)?;
            let network = figure
                .rc_networks
                .get(&signal_id.index)
                .ok_or(LogicalError::InvalidRcNetwork)?;
            if network.node_table.is_some() {
                return Err(LogicalError::RcNodeTableAlreadyBuilt);
            }
            let node_count = network.node_count;
            let next_node_count = node_count
                .checked_add(1)
                .ok_or(LogicalError::RcNodeIndexOverflow)?;
            let connector_links = figure
                .connector_order
                .iter()
                .filter_map(|slot| {
                    let connector = figure.connectors.get(*slot)?.as_ref()?;
                    (connector.signal == Some(signal_id)).then(|| {
                        (
                            figure.connector_handle(*slot),
                            connector.rc_node_indices.clone(),
                        )
                    })
                })
                .collect::<Vec<_>>();
            let wires = network
                .wires
                .iter()
                .enumerate()
                .rev()
                .filter_map(|(slot, wire)| {
                    wire.as_ref()
                        .filter(|wire| !wire.params.flags.is_deleted())
                        .map(|wire| (network.wire_handle(slot), wire.params))
                })
                .collect::<Vec<_>>();
            let couplings = network
                .couplings
                .iter()
                .map(|coupling_id| {
                    let coupling = figure
                        .rc_couplings
                        .get(coupling_id.index)
                        .and_then(Option::as_ref)
                        .filter(|coupling| coupling.id == *coupling_id)
                        .ok_or(LogicalError::InvalidRcCoupling)?;
                    Ok((
                        *coupling_id,
                        coupling.signal1,
                        coupling.node1,
                        coupling.signal2,
                        coupling.node2,
                    ))
                })
                .collect::<Result<Vec<_>, LogicalError>>()?;
            (
                node_count,
                next_node_count,
                network.node_order.clone(),
                connector_links,
                wires,
                couplings,
            )
        };

        let mut table_indices = HashSet::new();
        table_indices.insert(0);
        table_indices.insert(node_count);
        table_indices.extend(explicit_indices);
        for (_, node_indices) in &connector_links {
            table_indices.extend(node_indices.iter().copied());
        }
        for (_, params) in &wires {
            table_indices.insert(params.node1);
            table_indices.insert(params.node2);
        }
        for (_, coupling_signal1, node1, coupling_signal2, node2) in &couplings {
            if *coupling_signal1 == signal_id && *node1 != 0 {
                table_indices.insert(*node1);
            }
            if *coupling_signal2 == signal_id && *node2 != 0 {
                table_indices.insert(*node2);
            }
        }

        let figure = self.get_figure_mut(figure_id)?;
        let network = figure
            .rc_networks
            .get_mut(&signal_id.index)
            .ok_or(LogicalError::InvalidRcNetwork)?;
        if network.node_table.is_some() {
            return Err(LogicalError::RcNodeTableAlreadyBuilt);
        }
        network.node_table = Some(HashSet::new());
        for index in table_indices {
            network.ensure_table_node(index);
        }
        for node in &mut network.nodes {
            node.flags = LogicalRcNodeFlags::default();
            node.connectors.clear();
            node.wires.clear();
            node.couplings.clear();
            if node.connector.is_some_and(|primary| {
                !connector_links.iter().any(|(connector_id, node_indices)| {
                    *connector_id == primary && node_indices.contains(&node.index)
                })
            }) {
                node.connector = None;
            }
        }
        for (connector_id, node_indices) in &connector_links {
            for node_index in node_indices {
                let slot = network.ensure_table_node(*node_index);
                let node = &mut network.nodes[slot];
                if node.connector.is_none() {
                    node.connector = Some(*connector_id);
                }
                node.connectors.insert(0, *connector_id);
                node.flags.set(LogicalRcNodeFlags::LOCON);
            }
        }
        for (wire_id, params) in wires {
            for node_index in [params.node1, params.node2] {
                let slot = network.ensure_table_node(node_index);
                let node = &mut network.nodes[slot];
                node.wires.insert(0, wire_id);
                node.flags = node.flags.after_wire_added();
            }
        }
        for (coupling_id, coupling_signal1, node1, coupling_signal2, node2) in couplings {
            if coupling_signal1 == signal_id && node1 != 0 {
                let slot = network.ensure_table_node(node1);
                network.nodes[slot].couplings.insert(0, coupling_id);
            }
            if coupling_signal2 == signal_id && node2 != 0 {
                let slot = network.ensure_table_node(node2);
                network.nodes[slot].couplings.insert(0, coupling_id);
            }
        }
        network.node_count = next_node_count;
        Ok(())
    }

    /// Frees a built sparse node table (`freetable`).
    ///
    /// Explicit node allocations and connector `PNODE` values survive; table-only nodes,
    /// reciprocal `RCN_LOCON` lists, node flags, and wire/coupling adjacency are dropped. Building
    /// the table again reconstructs these links and classifications.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for a foreign or stale signal,
    /// [`LogicalError::InvalidRcNetwork`] if it has no network, or
    /// [`LogicalError::RcNodeTableNotBuilt`] if no table exists.
    pub fn free_rc_node_table(&mut self, signal_id: LogicalSignalId) -> Result<(), LogicalError> {
        let figure_id = LogicalFigureId {
            database: signal_id.database,
            index: signal_id.figure_index,
        };
        self.check_signal_in(figure_id, signal_id)?;
        let figure = self.get_figure_mut(figure_id)?;
        let network = figure
            .rc_networks
            .get_mut(&signal_id.index)
            .ok_or(LogicalError::InvalidRcNetwork)?;
        if network.node_table.take().is_none() {
            return Err(LogicalError::RcNodeTableNotBuilt);
        }
        for node in &mut network.nodes {
            node.flags = LogicalRcNodeFlags::default();
            node.connectors.clear();
            node.wires.clear();
            node.couplings.clear();
        }
        network.nodes.retain(|node| node.explicit);
        network.node_indexes.clear();
        for (slot, node) in network.nodes.iter().enumerate() {
            network.node_indexes.insert(node.index, slot);
        }
        Ok(())
    }

    /// Looks up an explicit node or a node materialized by a built sparse table.
    ///
    /// Without a table, only explicit `addlonode` records are visible. With a table, this returns
    /// only materialized indices; a hole below `NBNODE` may be absent to avoid dense allocation.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle.
    pub fn get_rc_node_by_index(
        &self,
        network_id: LogicalRcNetworkId,
        index: i64,
    ) -> Result<Option<LogicalRcNodeId>, LogicalError> {
        let network = self.rc_network_ref(network_id)?;
        let Some(slot) = network.node_indexes.get(&index).copied() else {
            return Ok(None);
        };
        let node = &network.nodes[slot];
        let visible = network
            .node_table
            .as_ref()
            .map_or(node.explicit, |node_table| node_table.contains(&index));
        Ok(visible.then(|| network.node_handle(index)))
    }

    /// Materializes one node in a built sparse table (`givelonode`).
    ///
    /// This allocates only the requested sparse entry and raises `NBNODE` to `index + 1` when
    /// needed. Node indices must be nonnegative, and the network must already have a table.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle,
    /// [`LogicalError::RcNodeTableNotBuilt`] if the table is absent,
    /// [`LogicalError::InvalidRcNodeIndex`] for a negative index, or
    /// [`LogicalError::RcNodeIndexOverflow`] if `index + 1` cannot be represented.
    pub fn give_rc_node_by_index(
        &mut self,
        network_id: LogicalRcNetworkId,
        index: i64,
    ) -> Result<LogicalRcNodeId, LogicalError> {
        let network = self.rc_network_mut(network_id)?;
        if network.node_table.is_none() {
            return Err(LogicalError::RcNodeTableNotBuilt);
        }
        if index < 0 {
            return Err(LogicalError::InvalidRcNodeIndex);
        }
        let node_count = advance_node_count(network.node_count, index)?;
        network.node_count = node_count;
        network.ensure_table_node(index);
        Ok(network.node_handle(index))
    }

    /// Returns a node record associated with an explicit or sparse-table node handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNode`] for a foreign, stale, or unmaterialized node handle.
    pub fn get_rc_node(&self, id: LogicalRcNodeId) -> Result<&LogicalRcNode, LogicalError> {
        let network = self
            .rc_network_ref(id.network)
            .map_err(|_| LogicalError::InvalidRcNode)?;
        let node = network
            .node_indexes
            .get(&id.index)
            .and_then(|slot| network.nodes.get(*slot))
            .filter(|node| {
                node.explicit
                    || network
                        .node_table
                        .as_ref()
                        .is_some_and(|node_table| node_table.contains(&id.index))
            })
            .ok_or(LogicalError::InvalidRcNode)?;
        Ok(node)
    }

    /// Adds a complete wire record (`addlowire`).
    ///
    /// Endpoints are raw node numbers, not node handles: Alliance accepts them without prior
    /// `addlonode` calls and raises `NBNODE` to one greater than the largest endpoint that is
    /// at least the current count. Wire records are prepended, so handle enumeration follows
    /// newest-first `PWIRE` traversal. A built table receives both endpoint `WIRELIST` entries
    /// and applies `ONE`/`TWO`/`CROSS` transitions for each endpoint; like `addlowire`, this also
    /// links and classifies a newly added record carrying `RCN_FLAG_DEL`.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle, or
    /// [`LogicalError::RcNodeIndexOverflow`] when an endpoint would overflow `NBNODE`.
    pub fn create_rc_wire(
        &mut self,
        network_id: LogicalRcNetworkId,
        params: LogicalRcWireParams,
    ) -> Result<LogicalRcWireId, LogicalError> {
        let network = self.rc_network_mut(network_id)?;
        let mut node_count = network.node_count;
        for endpoint in [params.node1, params.node2] {
            if endpoint >= node_count {
                node_count = endpoint
                    .checked_add(1)
                    .ok_or(LogicalError::RcNodeIndexOverflow)?;
            }
        }
        network.node_count = node_count;

        let slot = network.wires.len();
        let wire_id = network.wire_handle(slot);
        network.wires.push(Some(LogicalRcWire { params }));
        if network.node_table.is_some() {
            for node_index in [params.node1, params.node2] {
                let node_slot = network.ensure_table_node(node_index);
                let node = &mut network.nodes[node_slot];
                node.wires.insert(0, wire_id);
                node.flags = node.flags.after_wire_added();
            }
        }
        Ok(wire_id)
    }

    /// Returns a wire record associated with a safe handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcWire`] for a foreign or stale wire handle.
    pub fn get_rc_wire(&self, id: LogicalRcWireId) -> Result<&LogicalRcWire, LogicalError> {
        self.rc_network_ref(id.network)
            .map_err(|_| LogicalError::InvalidRcWire)?
            .wires
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(LogicalError::InvalidRcWire)
    }

    /// Marks a wire deleted without removing its `PWIRE` record (`setdellowire`).
    ///
    /// With a built table, one adjacency is removed per endpoint before either source degree
    /// transition runs. There is no `DEL` guard: a newly added deleted-marked wire still has
    /// adjacency, but a second mark fails in C's `delchain` before the switches. Rust returns
    /// [`LogicalError::RcWireNotInNodeTable`] instead. Without a table, repeated marks are harmless.
    /// Unlike [`Self::delete_rc_wire`], this preserves the wire handle and its stored fields.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcWire`] for a foreign or stale wire handle,
    /// [`LogicalError::RcWireNotInNodeTable`] for missing adjacency, or
    /// [`LogicalError::InvalidRcNodeDegreeFlags`] for an invalid degree state or a `CROSS` node
    /// whose remaining list is too short for C's unchecked dereference. Errors leave Rust state
    /// unchanged, rather than reproducing C's partial mutation, fatal exit, or null dereference.
    pub fn mark_rc_wire_deleted(&mut self, wire_id: LogicalRcWireId) -> Result<(), LogicalError> {
        let network = self
            .rc_network_mut(wire_id.network)
            .map_err(|_| LogicalError::InvalidRcWire)?;
        let endpoints = network
            .wires
            .get(wire_id.index)
            .and_then(Option::as_ref)
            .map(|wire| wire.get_nodes())
            .ok_or(LogicalError::InvalidRcWire)?;
        let next_flags = network.prepare_wire_removal(wire_id, endpoints)?;
        let wire = network
            .wires
            .get_mut(wire_id.index)
            .and_then(Option::as_mut)
            .ok_or(LogicalError::InvalidRcWire)?;
        wire.params.flags = LogicalRcWireFlags::from_bits(
            wire.params.flags.bits() | LogicalRcWireFlags::DELETED.bits(),
        );
        network.apply_wire_removal(wire_id, endpoints, next_flags);
        Ok(())
    }

    /// Adds to a wire's capacitance (`addcapawire`).
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcWire`] for a foreign or stale wire handle.
    pub fn add_rc_wire_capacitance(
        &mut self,
        wire_id: LogicalRcWireId,
        capacitance: f32,
    ) -> Result<(), LogicalError> {
        self.rc_wire_mut(wire_id)?.params.capacitance += capacitance;
        Ok(())
    }

    /// Replaces a wire's capacitance (`setcapawire`).
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcWire`] for a foreign or stale wire handle.
    pub fn set_rc_wire_capacitance(
        &mut self,
        wire_id: LogicalRcWireId,
        capacitance: f32,
    ) -> Result<(), LogicalError> {
        self.rc_wire_mut(wire_id)?.params.capacitance = capacitance;
        Ok(())
    }

    /// Adds to a wire's resistance (`addresiwire`).
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcWire`] for a foreign or stale wire handle.
    pub fn add_rc_wire_resistance(
        &mut self,
        wire_id: LogicalRcWireId,
        resistance: f32,
    ) -> Result<(), LogicalError> {
        self.rc_wire_mut(wire_id)?.params.resistance += resistance;
        Ok(())
    }

    /// Replaces a wire's resistance (`setresiwire`).
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcWire`] for a foreign or stale wire handle.
    pub fn set_rc_wire_resistance(
        &mut self,
        wire_id: LogicalRcWireId,
        resistance: f32,
    ) -> Result<(), LogicalError> {
        self.rc_wire_mut(wire_id)?.params.resistance = resistance;
        Ok(())
    }

    /// Combines a wire's resistance in parallel (`addpararesiwire`).
    ///
    /// Alliance stores 0.0 if either resistance compares equal to zero; otherwise it stores
    /// `1 / (1 / current + 1 / added)` using `float` arithmetic.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcWire`] for a foreign or stale wire handle.
    pub fn add_parallel_rc_wire_resistance(
        &mut self,
        wire_id: LogicalRcWireId,
        resistance: f32,
    ) -> Result<(), LogicalError> {
        let wire = self.rc_wire_mut(wire_id)?;
        let current = wire.params.resistance;
        wire.params.resistance = if current == 0.0 || resistance == 0.0 {
            0.0
        } else {
            1.0_f32 / (1.0_f32 / current + 1.0_f32 / resistance)
        };
        Ok(())
    }

    /// Finds the first live, undirected endpoint match in Alliance lookup order (`getlowire`).
    ///
    /// Wires with `RCN_FLAG_DEL` are skipped. Without a table this scans newest-first `PWIRE`.
    /// With a built table this calls `givelonode` for the first endpoint before searching its
    /// `WIRELIST`, materializing a sparse entry and possibly advancing `NBNODE`. Entries present
    /// at build time can be oldest-first because `buildtable` prepends while scanning newest-first
    /// `PWIRE`.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle,
    /// [`LogicalError::InvalidRcNodeIndex`] for a negative first endpoint in table mode, or
    /// [`LogicalError::RcNodeIndexOverflow`] when materializing that endpoint would overflow.
    pub fn find_rc_wire(
        &mut self,
        network_id: LogicalRcNetworkId,
        node1: i64,
        node2: i64,
    ) -> Result<Option<LogicalRcWireId>, LogicalError> {
        let table_built = self.rc_network_ref(network_id)?.node_table.is_some();
        if table_built {
            let node_id = self.give_rc_node_by_index(network_id, node1)?;
            let network = self.rc_network_ref(network_id)?;
            let slot = network
                .node_indexes
                .get(&node_id.index)
                .copied()
                .ok_or(LogicalError::InvalidRcNode)?;
            return Ok(network.nodes[slot].wires.iter().copied().find(|wire_id| {
                network
                    .wires
                    .get(wire_id.index)
                    .and_then(Option::as_ref)
                    .is_some_and(|wire| {
                        !wire.params.flags.is_deleted() && wire.connects(node1, node2)
                    })
            }));
        }
        let network = self.rc_network_ref(network_id)?;
        Ok(network
            .wires
            .iter()
            .enumerate()
            .rev()
            .find_map(|(slot, wire)| {
                wire.as_ref()
                    .filter(|wire| !wire.params.flags.is_deleted() && wire.connects(node1, node2))
                    .map(|_| network.wire_handle(slot))
            }))
    }

    /// Deletes the newest undirected endpoint match (`dellowire`); returns `false` if absent.
    ///
    /// Unlike `getlowire`, Alliance `dellowire` does not skip `RCN_FLAG_DEL` records. This
    /// operation physically removes the first matching record from newest-first order and, with a
    /// built table, removes one adjacency per endpoint before applying the source degree
    /// transitions. Invalid degree state returns a typed error before Rust mutates the record.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle,
    /// [`LogicalError::RcWireNotInNodeTable`] for missing adjacency, or
    /// [`LogicalError::InvalidRcNodeDegreeFlags`] if a built node's degree state is invalid or
    /// its remaining `CROSS` list is too short for C's unchecked dereference.
    pub fn delete_rc_wire(
        &mut self,
        network_id: LogicalRcNetworkId,
        node1: i64,
        node2: i64,
    ) -> Result<bool, LogicalError> {
        let network = self.rc_network_mut(network_id)?;
        let slot = network
            .wires
            .iter()
            .enumerate()
            .rev()
            .find_map(|(slot, wire)| {
                wire.as_ref()
                    .is_some_and(|wire| wire.connects(node1, node2))
                    .then_some(slot)
            });
        if let Some(slot) = slot {
            if network.wires.get(slot).and_then(Option::as_ref).is_none() {
                return Ok(false);
            }
            let wire_id = network.wire_handle(slot);
            let endpoints = [node1, node2];
            let next_flags = network.prepare_wire_removal(wire_id, endpoints)?;
            network.wires[slot] = None;
            network.apply_wire_removal(wire_id, endpoints, next_flags);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn check_rc_signal_pair(
        &self,
        signal1: LogicalSignalId,
        signal2: LogicalSignalId,
    ) -> Result<LogicalFigureId, LogicalError> {
        if signal1.database != signal2.database || signal1.figure_index != signal2.figure_index {
            return Err(LogicalError::InvalidSignal);
        }
        let figure_id = LogicalFigureId {
            database: signal1.database,
            index: signal1.figure_index,
        };
        self.check_signal_in(figure_id, signal1)?;
        self.check_signal_in(figure_id, signal2)?;
        let figure = self.get_figure(figure_id)?;
        if !figure.rc_networks.contains_key(&signal1.index)
            || !figure.rc_networks.contains_key(&signal2.index)
        {
            return Err(LogicalError::InvalidRcNetwork);
        }
        Ok(figure_id)
    }

    fn rc_wire_mut(&mut self, id: LogicalRcWireId) -> Result<&mut LogicalRcWire, LogicalError> {
        let network = self
            .rc_network_mut(id.network)
            .map_err(|_| LogicalError::InvalidRcWire)?;
        network
            .wires
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(LogicalError::InvalidRcWire)
    }

    fn rc_network_ref(&self, id: LogicalRcNetworkId) -> Result<&LogicalRcNetwork, LogicalError> {
        let figure_id = LogicalFigureId {
            database: id.database,
            index: id.figure_index,
        };
        let figure = self
            .get_figure(figure_id)
            .map_err(|_| LogicalError::InvalidRcNetwork)?;
        if figure
            .signals
            .get(id.signal_index)
            .and_then(Option::as_ref)
            .is_none()
        {
            return Err(LogicalError::InvalidRcNetwork);
        }
        figure
            .rc_networks
            .get(&id.signal_index)
            .filter(|network| network.id == id)
            .ok_or(LogicalError::InvalidRcNetwork)
    }

    fn rc_network_mut(
        &mut self,
        id: LogicalRcNetworkId,
    ) -> Result<&mut LogicalRcNetwork, LogicalError> {
        let figure_id = LogicalFigureId {
            database: id.database,
            index: id.figure_index,
        };
        let figure = self
            .get_figure_mut(figure_id)
            .map_err(|_| LogicalError::InvalidRcNetwork)?;
        if figure
            .signals
            .get(id.signal_index)
            .and_then(Option::as_ref)
            .is_none()
        {
            return Err(LogicalError::InvalidRcNetwork);
        }
        figure
            .rc_networks
            .get_mut(&id.signal_index)
            .filter(|network| network.id == id)
            .ok_or(LogicalError::InvalidRcNetwork)
    }
}
