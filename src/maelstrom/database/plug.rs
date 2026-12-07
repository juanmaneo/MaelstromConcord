//! Hurricane `Plug`: an instance-owned connection to one external master-cell net.

use std::collections::HashSet;

use super::component::{PlugId, find};
use super::{
    CellId, Component, ComponentId, ComponentKind, DataBase, DatabaseError, InstanceId, NetId,
};
use crate::maelstrom::HardwareBox;
use crate::maelstrom::point::Point;
use crate::maelstrom::transformation::TransformationError;

/// Per-plug data. The connected net lives on the shared component record.
pub(super) struct Plug {
    pub(super) instance: InstanceId,
    master_net: NetId,
}

impl DataBase {
    /// Returns the plugs of an instance in creation order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidInstance`];
    /// [`DatabaseError::InvalidPlug`] indicates an inconsistent instance-to-plug link.
    pub fn get_instance_plugs(&self, id: InstanceId) -> Result<Vec<PlugId>, DatabaseError> {
        self.ensure_alive()?;
        let instance = self.instance(id)?;
        for plug_id in &instance.plugs {
            if self.plug(*plug_id)?.instance != id {
                return Err(DatabaseError::InvalidPlug);
            }
        }
        Ok(instance.plugs.clone())
    }

    /// Returns the plug for a master net, if that external net has an instance plug.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidInstance`];
    /// [`DatabaseError::InvalidPlug`] indicates an inconsistent instance-to-plug link.
    pub fn get_instance_plug(
        &self,
        instance_id: InstanceId,
        master_net_id: NetId,
    ) -> Result<Option<PlugId>, DatabaseError> {
        self.ensure_alive()?;
        let instance = self.instance(instance_id)?;
        for plug_id in &instance.plugs {
            let plug = self.plug(*plug_id)?;
            if plug.instance != instance_id {
                return Err(DatabaseError::InvalidPlug);
            }
            if plug.master_net == master_net_id {
                return Ok(Some(*plug_id));
            }
        }
        Ok(None)
    }

    /// Returns the connected plugs of an instance in creation order.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`DataBase::get_instance_plugs`].
    pub fn get_instance_connected_plugs(
        &self,
        id: InstanceId,
    ) -> Result<Vec<PlugId>, DatabaseError> {
        let mut connected_plugs = Vec::new();
        for plug_id in self.get_instance_plugs(id)? {
            if self.is_plug_connected(plug_id)? {
                connected_plugs.push(plug_id);
            }
        }
        Ok(connected_plugs)
    }

    /// Returns the unconnected plugs of an instance in creation order.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`DataBase::get_instance_plugs`].
    pub fn get_instance_unconnected_plugs(
        &self,
        id: InstanceId,
    ) -> Result<Vec<PlugId>, DatabaseError> {
        let mut unconnected_plugs = Vec::new();
        for plug_id in self.get_instance_plugs(id)? {
            if !self.is_plug_connected(plug_id)? {
                unconnected_plugs.push(plug_id);
            }
        }
        Ok(unconnected_plugs)
    }

    /// Returns the owning instance of a plug (Hurricane `Plug::getInstance`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidPlug`] or
    /// [`DatabaseError::InvalidInstance`].
    pub fn get_plug_instance(&self, id: PlugId) -> Result<InstanceId, DatabaseError> {
        self.plug(id).map(|plug| plug.instance)
    }

    /// Returns the external master-cell net referenced by a plug.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidPlug`] or
    /// [`DatabaseError::InvalidNet`].
    pub fn get_plug_master_net(&self, id: PlugId) -> Result<NetId, DatabaseError> {
        self.plug(id).map(|plug| plug.master_net)
    }

    /// Returns the net connected to a plug, or `None` when it is unconnected.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidPlug`].
    pub fn get_plug_net(&self, id: PlugId) -> Result<Option<NetId>, DatabaseError> {
        self.plug(id)?;
        self.live_component(id.component_id())
            .map(|component| component.net)
    }

    /// Reports whether a plug is connected to a net.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`DataBase::get_plug_net`].
    pub fn is_plug_connected(&self, id: PlugId) -> Result<bool, DatabaseError> {
        self.get_plug_net(id).map(|net| net.is_some())
    }

    /// Returns the fully-qualified name of a plug (`instance.master_net`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidPlug`],
    /// [`DatabaseError::InvalidInstance`] or [`DatabaseError::InvalidNet`].
    pub fn get_plug_name(&self, id: PlugId) -> Result<String, DatabaseError> {
        let plug = self.plug(id)?;
        let instance_name = self.instance(plug.instance)?.name.as_str();
        let master_net_name = self.net(plug.master_net)?.name.as_str();
        Ok(format!("{instance_name}.{master_net_name}"))
    }

    /// Connects, disconnects or reassigns a plug to a net in its owning cell.
    ///
    /// Like Hurricane, changing the net is rejected while components are anchored to the plug.
    /// Assigning the already-connected net is a no-op even when components are anchored.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidPlug`],
    /// [`DatabaseError::InvalidNet`], [`DatabaseError::IncompatiblePlugNet`] when the net is
    /// not in the instance's cell, or [`DatabaseError::PlugHasComponents`] when changing a
    /// plug that still has anchored components. The plug is unchanged on error.
    pub fn set_plug_net(&mut self, id: PlugId, net_id: Option<NetId>) -> Result<(), DatabaseError> {
        let plug = self.plug(id)?;
        let instance_id = plug.instance;
        let current_net = self.live_component(id.component_id())?.net;
        if current_net == net_id {
            if let Some(existing_net) = net_id {
                self.net(existing_net)?;
            }
            return Ok(());
        }
        let owner_cell = self.instance(instance_id)?.cell;
        if let Some(new_net_id) = net_id
            && self.net(new_net_id)?.cell != owner_cell
        {
            return Err(DatabaseError::IncompatiblePlugNet);
        }
        if let Some(old_net_id) = current_net {
            self.net(old_net_id)?;
        }
        if !self.anchored_on(id.component_id()).is_empty() {
            return Err(DatabaseError::PlugHasComponents);
        }

        if let Some(old_net_id) = current_net {
            self.net_mut(old_net_id)?
                .components
                .retain(|component_id| *component_id != id.component_id());
        }
        if let Some(new_net_id) = net_id {
            self.net_mut(new_net_id)?.components.push(id.component_id());
        }
        self.components
            .get_mut(id.component_id().index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidPlug)?
            .net = net_id;
        Ok(())
    }

    pub(super) fn plug_instance(&self, id: ComponentId) -> Result<InstanceId, DatabaseError> {
        self.plug(PlugId::wrap(id)).map(|plug| plug.instance)
    }

    pub(super) fn plug_position(&self, id: ComponentId) -> Result<Point, DatabaseError> {
        let plug = self.plug(PlugId::wrap(id))?;
        let master_position = self.net(plug.master_net)?.position;
        self.instance(plug.instance)?
            .transformation
            .get_point(&master_position)
            .map_err(|TransformationError::ArithmeticOverflow| DatabaseError::ArithmeticOverflow)
    }

    pub(super) fn plug_bounding_box(&self, id: ComponentId) -> Result<HardwareBox, DatabaseError> {
        let plug = self.plug(PlugId::wrap(id))?;
        let master_position = self.net(plug.master_net)?.position;
        self.instance(plug.instance)?
            .transformation
            .get_box(&HardwareBox::from_point(master_position))
            .map_err(|TransformationError::ArithmeticOverflow| DatabaseError::ArithmeticOverflow)
    }

    pub(super) fn set_net_external_with_plugs(
        &mut self,
        net_id: NetId,
        is_external: bool,
    ) -> Result<(), DatabaseError> {
        self.ensure_alive()?;
        let (master_cell_id, was_external) = {
            let state_net = self.net(net_id)?;
            (state_net.cell, state_net.is_external)
        };
        if was_external == is_external {
            return Ok(());
        }

        let mut additions = Vec::new();
        if is_external {
            let mut instances_with_plugs = HashSet::new();
            for existing_component_id in self.master_plug_components(net_id)? {
                let existing_plug = self.plug(PlugId::wrap(existing_component_id))?;
                instances_with_plugs.insert(existing_plug.instance);
            }
            let mut next_component_index = self.components.len();
            for (instance_index, instance_option) in self.instances.iter().enumerate() {
                let Some(candidate_instance) = instance_option.as_ref() else {
                    continue;
                };
                if candidate_instance.master_cell != master_cell_id {
                    continue;
                }
                let instance_id = InstanceId {
                    database: self.id,
                    index: instance_index,
                };
                self.instance(instance_id)?;
                if instances_with_plugs.contains(&instance_id) {
                    continue;
                }
                let component_id = ComponentId {
                    database: self.id,
                    index: next_component_index,
                };
                next_component_index = next_component_index
                    .checked_add(1)
                    .ok_or(DatabaseError::ArithmeticOverflow)?;
                additions.push((
                    instance_id,
                    component_id,
                    Plug {
                        instance: instance_id,
                        master_net: net_id,
                    },
                ));
            }
        } else {
            for slave_component_id in self.master_plug_components(net_id)? {
                if self.live_component(slave_component_id)?.net.is_some() {
                    return Err(DatabaseError::NetHasConnectedPlugs);
                }
            }
        }

        {
            let target_net = self.net_mut(net_id)?;
            if is_external {
                target_net.position = Point::default();
            } else {
                target_net.direction = super::NetDirection::Undefined;
            }
            target_net.is_external = is_external;
        }
        for (instance_index, instance_option) in self.instances.iter_mut().enumerate() {
            if let Some(updated_instance) = instance_option.as_mut() {
                for (owner_instance, component_id, _) in &additions {
                    if owner_instance.index == instance_index {
                        updated_instance.plugs.push(PlugId::wrap(*component_id));
                    }
                }
            }
        }
        for (_, new_component_id, new_plug_record) in additions {
            self.components.push(Some(Component {
                net: None,
                layer: None,
                kind: ComponentKind::Plug,
                is_external_component: false,
            }));
            self.plugs.insert(new_component_id.index, new_plug_record);
        }
        Ok(())
    }

    pub(super) fn master_plug_components(
        &self,
        master_net_id: NetId,
    ) -> Result<Vec<ComponentId>, DatabaseError> {
        self.net(master_net_id)?;
        let mut master_plugs = Vec::new();
        for (instance_index, instance_option) in self.instances.iter().enumerate() {
            let Some(instance_record) = instance_option.as_ref() else {
                continue;
            };
            let instance_id = InstanceId {
                database: self.id,
                index: instance_index,
            };
            self.instance(instance_id)?;
            for plug_id in &instance_record.plugs {
                let plug_record = self.plug(*plug_id)?;
                if plug_record.instance != instance_id {
                    return Err(DatabaseError::InvalidPlug);
                }
                if plug_record.master_net == master_net_id {
                    master_plugs.push(plug_id.component_id());
                }
            }
        }
        Ok(master_plugs)
    }

    pub(super) fn prepare_instance_plugs(
        &self,
        instance_id: InstanceId,
        master_cell_id: CellId,
    ) -> Result<Vec<(ComponentId, Plug)>, DatabaseError> {
        let master_nets = self.get_external_nets(master_cell_id)?;
        let next_component_index = self.components.len();
        next_component_index
            .checked_add(master_nets.len())
            .ok_or(DatabaseError::ArithmeticOverflow)?;
        master_nets
            .into_iter()
            .enumerate()
            .map(|(offset, master_net)| {
                let index = next_component_index
                    .checked_add(offset)
                    .ok_or(DatabaseError::ArithmeticOverflow)?;
                Ok((
                    ComponentId {
                        database: self.id,
                        index,
                    },
                    Plug {
                        instance: instance_id,
                        master_net,
                    },
                ))
            })
            .collect()
    }

    pub(super) fn rebuild_instance_plugs(
        &mut self,
        instance_id: InstanceId,
        master_cell_id: CellId,
    ) -> Result<(), DatabaseError> {
        let old_master_cell = self.instance(instance_id)?.master_cell;
        if old_master_cell == master_cell_id {
            return Ok(());
        }
        let old_plugs = self.instance(instance_id)?.plugs.clone();
        let external_nets = self.get_external_nets(master_cell_id)?;
        let mut preserved = Vec::new();
        let mut removed = Vec::new();
        for plug_id in old_plugs {
            let plug = self.plug(plug_id)?;
            if plug.instance != instance_id {
                return Err(DatabaseError::InvalidPlug);
            }
            let connected_net = self.live_component(plug_id.component_id())?.net;
            if connected_net.is_some() {
                let old_master_net = self.net(plug.master_net)?;
                let replacement = self
                    .get_net(master_cell_id, &old_master_net.name)?
                    .ok_or(DatabaseError::IncompatibleMasterNet)?;
                if !self.net(replacement)?.is_external {
                    return Err(DatabaseError::IncompatibleMasterNet);
                }
                preserved.push((plug_id, replacement));
            } else {
                removed.push(plug_id);
            }
        }

        let preserved_master_nets: Vec<NetId> = preserved
            .iter()
            .map(|(_, master_net)| *master_net)
            .collect();
        let additions: Vec<NetId> = external_nets
            .into_iter()
            .filter(|master_net| !preserved_master_nets.contains(master_net))
            .collect();
        let new_plug_records = self.prepare_plug_records(instance_id, &additions)?;

        let removal_seeds: Vec<ComponentId> = removed
            .iter()
            .map(|plug_id| plug_id.component_id())
            .collect();
        self.destroy_components(&removal_seeds);

        let mut new_plug_ids = Vec::new();
        for (plug_id, new_master_net) in &preserved {
            self.plugs
                .get_mut(&plug_id.component_id().index)
                .ok_or(DatabaseError::InvalidPlug)?
                .master_net = *new_master_net;
            new_plug_ids.push(*plug_id);
        }
        for (component_id, plug) in new_plug_records {
            new_plug_ids.push(PlugId::wrap(component_id));
            self.components.push(Some(Component {
                net: None,
                layer: None,
                kind: ComponentKind::Plug,
                is_external_component: false,
            }));
            self.plugs.insert(component_id.index, plug);
        }
        let instance = self
            .instances
            .get_mut(instance_id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidInstance)?;
        instance.plugs = new_plug_ids;
        instance.master_cell = master_cell_id;
        Ok(())
    }

    pub(super) fn destroy_instance_plugs(
        &mut self,
        instance_id: InstanceId,
    ) -> Result<(), DatabaseError> {
        let plug_ids = self.instance(instance_id)?.plugs.clone();
        let mut removal_seeds = Vec::with_capacity(plug_ids.len());
        for plug_id in plug_ids {
            let plug = self.plug(plug_id)?;
            if plug.instance != instance_id {
                return Err(DatabaseError::InvalidPlug);
            }
            if let Some(net_id) = self.live_component(plug_id.component_id())?.net {
                self.net(net_id)?;
            }
            removal_seeds.push(plug_id.component_id());
        }
        self.destroy_components(&removal_seeds);
        Ok(())
    }

    fn prepare_plug_records(
        &self,
        instance_id: InstanceId,
        master_nets: &[NetId],
    ) -> Result<Vec<(ComponentId, Plug)>, DatabaseError> {
        let next_component_index = self.components.len();
        next_component_index
            .checked_add(master_nets.len())
            .ok_or(DatabaseError::ArithmeticOverflow)?;
        master_nets
            .iter()
            .copied()
            .enumerate()
            .map(|(offset, master_net)| {
                let index = next_component_index
                    .checked_add(offset)
                    .ok_or(DatabaseError::ArithmeticOverflow)?;
                Ok((
                    ComponentId {
                        database: self.id,
                        index,
                    },
                    Plug {
                        instance: instance_id,
                        master_net,
                    },
                ))
            })
            .collect()
    }

    fn plug(&self, id: PlugId) -> Result<&Plug, DatabaseError> {
        self.ensure_alive()?;
        let plug = find(
            &self.plugs,
            self.id,
            id.component_id(),
            DatabaseError::InvalidPlug,
        )?;
        let instance = self.instance(plug.instance)?;
        if !instance.plugs.contains(&id) {
            return Err(DatabaseError::InvalidPlug);
        }
        self.net(plug.master_net)?;
        Ok(plug)
    }
}
