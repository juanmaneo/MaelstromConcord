use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{LogicalConnectorId, LogicalDatabase, LogicalError, LogicalFigureId, LogicalSignalId};

static NEXT_LOGICAL_RC_NETWORK_GENERATION: AtomicU64 = AtomicU64::new(1);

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

    /// Frees a network (`freelorcnet`-style).
    ///
    /// The owned graph is dropped without Alliance's `LOFIGCHAIN`/connector-`PNODE` side
    /// effects. A previously freed or superseded generation is an invalid handle. The network
    /// ID can still release the figure-owned sidecar after its signal is deleted; reads reject
    /// the stale signal association. Deleting the figure drops any remaining network.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidRcNetwork`] for a foreign or stale network handle.
    pub fn free_rc_network(&mut self, id: LogicalRcNetworkId) -> Result<(), LogicalError> {
        let figure_id = LogicalFigureId {
            database: id.database,
            index: id.figure_index,
        };
        let figure = self
            .get_figure_mut(figure_id)
            .map_err(|_| LogicalError::InvalidRcNetwork)?;
        match figure.rc_networks.get(&id.signal_index) {
            Some(network) if network.id == id => {
                figure.rc_networks.remove(&id.signal_index);
                Ok(())
            }
            _ => Err(LogicalError::InvalidRcNetwork),
        }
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
