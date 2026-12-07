//! Hurricane `Plug`: an instance-owned connection to one external master-cell net.

use std::collections::HashSet;

use super::component::{PlugId, find};
use super::{
    CellId, Component, ComponentId, ComponentKind, DataBase, DatabaseError, Instance, InstanceId,
    Net, NetId,
};
use crate::maelstrom::HardwareBox;
use crate::maelstrom::point::Point;
use crate::maelstrom::transformation::TransformationError;

/// Per-plug data. The connected net lives on the shared component record.
pub(super) struct Plug {
    pub(super) instance: InstanceId,
    master_net: NetId,
}

/// A plug to attach to `instance`: its owner, its component handle and its record.
type PlugAddition = (InstanceId, ComponentId, Plug);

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
        self.plugs_by_connection(id, true)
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
        self.plugs_by_connection(id, false)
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
        self.plug_links(id)
            .map(|(_, instance, master_net)| format!("{}.{}", instance.name, master_net.name))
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
        let (owner_cell, current_net) = self
            .plug(id)
            .and_then(|plug| self.instance(plug.instance))
            .and_then(|instance| {
                self.live_component(id.component_id())
                    .map(|component| (instance.cell, component.net))
            })?;
        if current_net == net_id {
            if let Some(existing_net_id) = net_id {
                self.net(existing_net_id)?;
            }
            return Ok(());
        }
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

        let component_id = id.component_id();
        let detached = current_net.map_or(Ok(()), |old_net_id| {
            self.net_mut(old_net_id).map(|old_net| {
                old_net
                    .components
                    .retain(|candidate| *candidate != component_id);
            })
        });
        detached
            .and_then(|()| {
                net_id.map_or(Ok(()), |new_net_id| {
                    self.net_mut(new_net_id)
                        .map(|new_net| new_net.components.push(component_id))
                })
            })
            .and_then(|()| {
                self.component_mut(component_id)
                    .map(|component| component.net = net_id)
            })
    }

    pub(super) fn plug_instance(&self, id: ComponentId) -> Result<InstanceId, DatabaseError> {
        self.plug(PlugId::wrap(id)).map(|plug| plug.instance)
    }

    pub(super) fn plug_position(&self, id: ComponentId) -> Result<Point, DatabaseError> {
        self.plug_links(PlugId::wrap(id))
            .and_then(|(_, instance, master_net)| {
                instance
                    .transformation
                    .get_point(&master_net.position)
                    .map_err(|TransformationError::ArithmeticOverflow| {
                        DatabaseError::ArithmeticOverflow
                    })
            })
    }

    pub(super) fn plug_bounding_box(&self, id: ComponentId) -> Result<HardwareBox, DatabaseError> {
        self.plug_links(PlugId::wrap(id))
            .and_then(|(_, instance, master_net)| {
                instance
                    .transformation
                    .get_box(&HardwareBox::from_point(master_net.position))
                    .map_err(|TransformationError::ArithmeticOverflow| {
                        DatabaseError::ArithmeticOverflow
                    })
            })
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

        let additions = if is_external {
            self.external_plug_additions(net_id, master_cell_id)
        } else {
            self.ensure_no_connected_plugs(net_id).map(|()| Vec::new())
        }?;

        self.net_mut(net_id)
            .map(|target_net| {
                if is_external {
                    target_net.position = Point::default();
                } else {
                    target_net.direction = super::NetDirection::Undefined;
                }
                target_net.is_external = is_external;
            })
            .map(|()| self.attach_plugs(additions))
    }

    pub(super) fn master_plug_components(
        &self,
        master_net_id: NetId,
    ) -> Result<Vec<ComponentId>, DatabaseError> {
        self.net(master_net_id)
            .and_then(|_| {
                self.instances
                    .iter()
                    .flatten()
                    .flat_map(|instance_record| instance_record.plugs.iter())
                    .map(|plug_id| {
                        self.plug(*plug_id)
                            .map(|plug_record| (plug_id.component_id(), plug_record.master_net))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .map(|master_plugs| {
                master_plugs
                    .into_iter()
                    .filter(|(_, master_net)| *master_net == master_net_id)
                    .map(|(component_id, _)| component_id)
                    .collect()
            })
    }

    pub(super) fn new_plug_records(
        &self,
        instance_id: InstanceId,
        master_nets: &[NetId],
    ) -> Vec<(ComponentId, Plug)> {
        (self.components.len()..)
            .zip(master_nets.iter().copied())
            .map(|(index, master_net)| {
                (
                    ComponentId {
                        database: self.id,
                        index,
                    },
                    Plug {
                        instance: instance_id,
                        master_net,
                    },
                )
            })
            .collect()
    }

    pub(super) fn rebuild_instance_plugs(
        &mut self,
        instance_id: InstanceId,
        master_cell_id: CellId,
    ) -> Result<(), DatabaseError> {
        self.instance(instance_id)
            .map(|instance| (instance.master_cell, instance.plugs.clone()))
            .and_then(|(old_master_cell, old_plugs)| {
                if old_master_cell == master_cell_id {
                    Ok(())
                } else {
                    self.replace_instance_plugs(instance_id, master_cell_id, old_plugs)
                }
            })
    }

    /// Returns the plugs of an instance in creation order, filtered by connection state.
    fn plugs_by_connection(
        &self,
        id: InstanceId,
        connected: bool,
    ) -> Result<Vec<PlugId>, DatabaseError> {
        self.get_instance_plugs(id)
            .and_then(|plug_ids| {
                plug_ids
                    .into_iter()
                    .map(|plug_id| {
                        self.is_plug_connected(plug_id)
                            .map(|is_connected| (plug_id, is_connected))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .map(|plugs| {
                plugs
                    .into_iter()
                    .filter(|(_, is_connected)| *is_connected == connected)
                    .map(|(plug_id, _)| plug_id)
                    .collect()
            })
    }

    /// Resolves a plug together with the instance and master net it is linked to.
    fn plug_links(&self, id: PlugId) -> Result<(&Plug, &Instance, &Net), DatabaseError> {
        self.plug(id).and_then(|plug| {
            self.instance(plug.instance).and_then(|instance| {
                self.net(plug.master_net)
                    .map(|master_net| (plug, instance, master_net))
            })
        })
    }

    /// Plans one plug per instance of `master_cell_id` that lacks one on `net_id`, in index order.
    fn external_plug_additions(
        &self,
        net_id: NetId,
        master_cell_id: CellId,
    ) -> Result<Vec<PlugAddition>, DatabaseError> {
        self.master_plug_components(net_id)
            .and_then(|existing| {
                existing
                    .into_iter()
                    .map(|component_id| {
                        self.plug(PlugId::wrap(component_id))
                            .map(|plug| plug.instance)
                    })
                    .collect::<Result<HashSet<_>, _>>()
            })
            .map(|instances_with_plugs| {
                self.instances
                    .iter()
                    .enumerate()
                    .filter_map(|(index, instance)| {
                        instance
                            .as_ref()
                            .filter(|candidate| candidate.master_cell == master_cell_id)
                            .map(|_| InstanceId {
                                database: self.id,
                                index,
                            })
                    })
                    .filter(|instance_id| !instances_with_plugs.contains(instance_id))
                    .zip(self.components.len()..)
                    .map(|(instance_id, index)| {
                        (
                            instance_id,
                            ComponentId {
                                database: self.id,
                                index,
                            },
                            Plug {
                                instance: instance_id,
                                master_net: net_id,
                            },
                        )
                    })
                    .collect()
            })
    }

    /// Rejects detaching a net while one of its master plugs is still connected.
    fn ensure_no_connected_plugs(&self, net_id: NetId) -> Result<(), DatabaseError> {
        self.master_plug_components(net_id)
            .and_then(|slaves| {
                slaves
                    .into_iter()
                    .map(|slave| {
                        self.live_component(slave)
                            .map(|component| component.net.is_some())
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .and_then(|connected| {
                if connected.contains(&true) {
                    Err(DatabaseError::NetHasConnectedPlugs)
                } else {
                    Ok(())
                }
            })
    }

    /// Registers planned plugs on their owning instances and in the component table.
    fn attach_plugs(&mut self, additions: Vec<PlugAddition>) {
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
    }

    /// Re-targets an instance's plugs onto `master_cell_id`, keeping the connected ones.
    fn replace_instance_plugs(
        &mut self,
        instance_id: InstanceId,
        master_cell_id: CellId,
        old_plugs: Vec<PlugId>,
    ) -> Result<(), DatabaseError> {
        self.get_external_nets(master_cell_id)
            .and_then(|external_nets| {
                old_plugs
                    .into_iter()
                    .map(|plug_id| {
                        self.replacement_master_net(plug_id, master_cell_id)
                            .map(|replacement| (plug_id, replacement))
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map(|classified| (external_nets, classified))
            })
            .and_then(|(external_nets, classified)| {
                self.apply_plug_rebuild(instance_id, master_cell_id, external_nets, classified)
            })
    }

    /// Returns the replacement master net for a connected plug, or `None` for an unconnected one.
    fn replacement_master_net(
        &self,
        plug_id: PlugId,
        master_cell_id: CellId,
    ) -> Result<Option<NetId>, DatabaseError> {
        self.plug(plug_id)
            .and_then(|plug| {
                self.live_component(plug_id.component_id())
                    .map(|component| (plug.master_net, component.net))
            })
            .and_then(|(master_net, connected_net)| {
                connected_net.map_or(Ok(None), |_| {
                    self.compatible_master_net(master_net, master_cell_id)
                        .map(Some)
                })
            })
    }

    /// Returns the external net of `master_cell_id` that shares the name of `old_master_net`.
    fn compatible_master_net(
        &self,
        old_master_net: NetId,
        master_cell_id: CellId,
    ) -> Result<NetId, DatabaseError> {
        self.net(old_master_net)
            .and_then(|old| self.get_net(master_cell_id, &old.name))
            .and_then(|replacement| replacement.ok_or(DatabaseError::IncompatibleMasterNet))
            .and_then(|replacement| {
                self.net(replacement)
                    .map(|net| (replacement, net.is_external))
            })
            .and_then(|(replacement, is_external)| {
                is_external
                    .then_some(replacement)
                    .ok_or(DatabaseError::IncompatibleMasterNet)
            })
    }

    fn apply_plug_rebuild(
        &mut self,
        instance_id: InstanceId,
        master_cell_id: CellId,
        external_nets: Vec<NetId>,
        classified: Vec<(PlugId, Option<NetId>)>,
    ) -> Result<(), DatabaseError> {
        let preserved: Vec<(PlugId, NetId)> = classified
            .iter()
            .filter_map(|(plug_id, replacement)| replacement.map(|net| (*plug_id, net)))
            .collect();
        let removal_seeds: Vec<ComponentId> = classified
            .iter()
            .filter(|(_, replacement)| replacement.is_none())
            .map(|(plug_id, _)| plug_id.component_id())
            .collect();
        let preserved_master_nets: Vec<NetId> = preserved
            .iter()
            .map(|(_, master_net)| *master_net)
            .collect();
        let additions: Vec<NetId> = external_nets
            .into_iter()
            .filter(|master_net| !preserved_master_nets.contains(master_net))
            .collect();

        for (plug_id, master_net) in &preserved {
            self.plugs.insert(
                plug_id.component_id().index,
                Plug {
                    instance: instance_id,
                    master_net: *master_net,
                },
            );
        }
        let new_plug_records = self.new_plug_records(instance_id, &additions);
        self.destroy_components(&removal_seeds);

        let mut new_plug_ids: Vec<PlugId> = preserved.iter().map(|(plug_id, _)| *plug_id).collect();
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
        self.instance_mut(instance_id).map(|instance| {
            instance.plugs = new_plug_ids;
            instance.master_cell = master_cell_id;
        })
    }

    fn plug(&self, id: PlugId) -> Result<&Plug, DatabaseError> {
        self.ensure_alive()?;
        let plug = find(
            &self.plugs,
            self.id,
            id.component_id(),
            DatabaseError::InvalidPlug,
        )?;
        Ok(plug)
    }
}
