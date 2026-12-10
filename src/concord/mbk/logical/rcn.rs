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

/// Network-scoped handle to a node number allocated by `addlonode`.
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
    /// Nodes explicitly allocated by `addlonode`; wire endpoints need not be in this list.
    nodes: Vec<LogicalRcNode>,
    node_indexes: HashMap<i64, usize>,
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
        self.nodes
            .iter()
            .map(|node| self.node_handle(node.index))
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
}

/// Node-number reservation produced by `addlonode`.
#[derive(Debug, PartialEq, Eq)]
pub struct LogicalRcNode {
    index: i64,
    connector: Option<LogicalConnectorId>,
}

impl LogicalRcNode {
    /// Returns the allocated Alliance node number.
    #[must_use]
    pub const fn get_index(&self) -> i64 {
        self.index
    }

    /// Returns the connector optionally associated by `addlonode`.
    #[must_use]
    pub const fn get_connector(&self) -> Option<LogicalConnectorId> {
        self.connector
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
    let (signal1_index, signal2_index) = figure
        .rc_couplings
        .get(id.index)
        .and_then(Option::as_ref)
        .filter(|coupling| coupling.id == id)
        .map(|coupling| (coupling.signal1.index, coupling.signal2.index))
        .ok_or(LogicalError::InvalidRcCoupling)?;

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
    /// raw endpoint numbers advance each participating network's `NBNODE` high-water mark.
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
    /// owned IDs rather than Alliance's `USER` ptype sentinel. Node-table `CTCLIST` adjacency is
    /// not represented or updated.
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
    /// touched-list unlinking quirk. Node-table `CTCLIST` adjacency is not represented or updated.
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
    /// Endpoint node 0 is a wildcard. Signal/node endpoint pairs may be supplied in either
    /// order; duplicate records are searched in the first signal's `PCTC` traversal order.
    /// The optional node-table `CTCLIST` fast path is not modeled.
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
        for coupling_id in &network.couplings {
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
    /// Endpoint node 0 is a wildcard, and signal/node endpoint pairs may be reversed. The
    /// record is removed from each participating network's `PCTC` list.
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
        let Some(id) = self.find_rc_coupling(signal1, node1, signal2, node2)? else {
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
    /// is dropped, including records with negative `CAPA`. Alliance's `freectcsig` processes
    /// `CAPA >= 0` records and marks them `-1.0` while walking peer lists; that visitation-sentinel
    /// behavior and Alliance's `LOFIGCHAIN`/connector-`PNODE` side effects are not modeled.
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
    /// The connector must belong to the network's signal. This safely models the `PNODE`
    /// association without writing a linked `num_list` onto the connector.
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

        let network = self.rc_network_mut(network_id)?;
        let index = network.node_count;
        network.node_count = index
            .checked_add(1)
            .ok_or(LogicalError::RcNodeIndexOverflow)?;
        let slot = network.nodes.len();
        network.nodes.push(LogicalRcNode {
            index,
            connector: connector_id,
        });
        network.node_indexes.insert(index, slot);
        Ok(network.node_handle(index))
    }

    /// Looks up a node record explicitly allocated by this API.
    ///
    /// Implicit wire endpoint numbers are included in `NBNODE`, but are not returned here.
    /// Alliance `getlonode` instead reads the optional table built by `buildtable`, which is
    /// not modeled in this slice.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle.
    pub fn get_rc_node_by_index(
        &self,
        network_id: LogicalRcNetworkId,
        index: i64,
    ) -> Result<Option<LogicalRcNodeId>, LogicalError> {
        let network = self.rc_network_ref(network_id)?;
        Ok(network
            .node_indexes
            .get(&index)
            .map(|slot| network.node_handle(network.nodes[*slot].index)))
    }

    /// Returns an explicitly allocated parasitic node associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNode`] for a foreign, stale, or unallocated node handle.
    pub fn get_rc_node(&self, id: LogicalRcNodeId) -> Result<&LogicalRcNode, LogicalError> {
        let network = self
            .rc_network_ref(id.network)
            .map_err(|_| LogicalError::InvalidRcNode)?;
        network
            .node_indexes
            .get(&id.index)
            .and_then(|slot| network.nodes.get(*slot))
            .ok_or(LogicalError::InvalidRcNode)
    }

    /// Adds a complete wire record (`addlowire`).
    ///
    /// Endpoints are raw node numbers, not node handles: Alliance accepts them without prior
    /// `addlonode` calls and raises `NBNODE` to one greater than the largest endpoint that is
    /// at least the current count. Wire records are prepended, so handle enumeration follows
    /// newest-first `PWIRE` traversal.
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
        network.wires.push(Some(LogicalRcWire { params }));
        Ok(network.wire_handle(slot))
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

    /// Finds the newest live, undirected endpoint match (`getlowire`).
    ///
    /// Wires with `RCN_FLAG_DEL` are skipped, matching `getlowire`. The node-table adjacency
    /// representation is not built; this lookup scans the owned `PWIRE` order instead.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle.
    pub fn find_rc_wire(
        &self,
        network_id: LogicalRcNetworkId,
        node1: i64,
        node2: i64,
    ) -> Result<Option<LogicalRcWireId>, LogicalError> {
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
    /// owned operation physically removes the first matching record from newest-first order.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle.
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
            network.wires[slot] = None;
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
