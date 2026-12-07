//! Hurricane `Component` model: typed handles, shared geometry, net membership, anchor
//! bookkeeping and the destruction cascade used by every component kind.

use std::collections::{HashMap, HashSet};

use super::{
    BasicLayerId, CellId, Component, ComponentId, Contact, ContactId, DataBase, DatabaseError,
    NetId,
};
use crate::maelstrom::point::Point;

use crate::maelstrom::{HardwareBox, HardwareBoxError, Unit};

/// The concrete Hurricane class behind a [`ComponentId`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ComponentKind {
    /// Hurricane `Contact`.
    Contact,
    /// Hurricane `Horizontal` segment.
    Horizontal,
    /// Hurricane `Vertical` segment.
    Vertical,
    /// Hurricane `Pad`.
    Pad,
    /// Hurricane `Plug`.
    Plug,
}

macro_rules! component_handles {
    ($($(#[$meta:meta])* $name:ident),* $(,)?) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
            pub struct $name {
                pub(super) component: ComponentId,
            }

            impl $name {
                pub(super) const fn wrap(component: ComponentId) -> Self {
                    Self { component }
                }

                /// Returns the generic component handle shared by every component kind.
                #[must_use]
                pub const fn component_id(self) -> ComponentId {
                    self.component
                }
            }
        )*
    };
}

component_handles! {
    /// Database-scoped handle of a Hurricane `Segment` (a `Horizontal` or a `Vertical`).
    SegmentId,
    /// Database-scoped handle of a Hurricane `Horizontal`.
    HorizontalId,
    /// Database-scoped handle of a Hurricane `Vertical`.
    VerticalId,
    /// Database-scoped handle of a Hurricane `Pad`.
    PadId,
    /// Database-scoped handle of an instance's Hurricane `Plug`.
    PlugId,
}

impl HorizontalId {
    /// Returns this handle as a generic segment handle.
    #[must_use]
    pub const fn segment_id(self) -> SegmentId {
        SegmentId::wrap(self.component)
    }
}

impl VerticalId {
    /// Returns this handle as a generic segment handle.
    #[must_use]
    pub const fn segment_id(self) -> SegmentId {
        SegmentId::wrap(self.component)
    }
}

impl From<HardwareBoxError> for DatabaseError {
    fn from(_: HardwareBoxError) -> Self {
        Self::ArithmeticOverflow
    }
}

/// Finds the per-kind record of `id`, rejecting handles owned by another database.
pub(super) fn find<T>(
    items: &HashMap<usize, T>,
    database: u64,
    id: ComponentId,
    error: DatabaseError,
) -> Result<&T, DatabaseError> {
    (id.database == database)
        .then(|| items.get(&id.index))
        .flatten()
        .ok_or(error)
}

/// Mutable counterpart of [`find`].
pub(super) fn find_mut<T>(
    items: &mut HashMap<usize, T>,
    database: u64,
    id: ComponentId,
    error: DatabaseError,
) -> Result<&mut T, DatabaseError> {
    (id.database == database)
        .then(|| items.get_mut(&id.index))
        .flatten()
        .ok_or(error)
}

pub(super) fn shifted(value: Unit, delta: Unit) -> Result<Unit, DatabaseError> {
    value
        .checked_add(delta)
        .ok_or(DatabaseError::ArithmeticOverflow)
}

pub(super) fn inflated(
    mut bounds: HardwareBox,
    dx: Unit,
    dy: Unit,
) -> Result<HardwareBox, DatabaseError> {
    bounds
        .inflate_xy(dx, dy)
        .map(|inflated_bounds| *inflated_bounds)
        .map_err(DatabaseError::from)
}

fn contact_bounds(contact: &Contact) -> Result<HardwareBox, DatabaseError> {
    inflated(
        HardwareBox::from_point(contact.position),
        contact.width / 2,
        contact.height / 2,
    )
}

impl DataBase {
    /// Returns the concrete kind of a component.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] for a destroyed database and
    /// [`DatabaseError::InvalidComponent`] for a stale or foreign handle.
    pub fn get_component_kind(&self, id: ComponentId) -> Result<ComponentKind, DatabaseError> {
        self.live_component(id).map(|component| component.kind)
    }

    /// Returns the net a component belongs to (Hurricane `Component::getNet`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] for a destroyed database and
    /// [`DatabaseError::InvalidComponent`] for a stale or foreign handle.
    pub fn get_component_net(&self, id: ComponentId) -> Result<Option<NetId>, DatabaseError> {
        self.live_component(id).map(|component| component.net)
    }

    /// Returns the layer of a component (Hurricane `Component::getLayer`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] for a destroyed database and
    /// [`DatabaseError::InvalidComponent`] for a stale or foreign handle.
    pub fn get_component_layer(
        &self,
        id: ComponentId,
    ) -> Result<Option<BasicLayerId>, DatabaseError> {
        self.live_component(id).map(|component| component.layer)
    }

    /// Returns the cell owning a component (Hurricane `Component::getCell`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] for a destroyed database,
    /// [`DatabaseError::InvalidComponent`] for a stale or foreign handle and
    /// [`DatabaseError::InvalidNet`] for a corrupted net link.
    pub fn get_component_cell(&self, id: ComponentId) -> Result<CellId, DatabaseError> {
        let component = self.live_component(id)?;
        match component.kind {
            ComponentKind::Plug => self
                .plug_instance(id)
                .and_then(|instance_id| self.instance(instance_id))
                .map(|instance| instance.cell),
            _ => component
                .net
                .ok_or(DatabaseError::InvalidComponent)
                .and_then(|net_id| self.net(net_id))
                .map(|net| net.cell),
        }
    }

    /// Returns the position of a component (Hurricane `Component::getPosition`).
    ///
    /// A segment reports `0` for its free coordinate, like Hurricane.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidComponent`] or
    /// [`DatabaseError::ArithmeticOverflow`].
    pub fn get_component_position(&self, id: ComponentId) -> Result<Point, DatabaseError> {
        self.ensure_alive()
            .and_then(|()| self.component_position(id))
    }

    /// Returns the X coordinate of a component (Hurricane `Component::getX`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_component_position`].
    pub fn get_component_x(&self, id: ComponentId) -> Result<Unit, DatabaseError> {
        self.get_component_position(id)
            .map(|position| position.get_x())
    }

    /// Returns the Y coordinate of a component (Hurricane `Component::getY`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_component_position`].
    pub fn get_component_y(&self, id: ComponentId) -> Result<Unit, DatabaseError> {
        self.get_component_position(id)
            .map(|position| position.get_y())
    }

    /// Returns the center of a component (Hurricane `Component::getCenter`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidComponent`] or
    /// [`DatabaseError::ArithmeticOverflow`].
    pub fn get_component_center(&self, id: ComponentId) -> Result<Point, DatabaseError> {
        self.ensure_alive().and_then(|()| self.component_center(id))
    }

    /// Returns the bounding box of a component (Hurricane `Component::getBoundingBox`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidComponent`] or
    /// [`DatabaseError::ArithmeticOverflow`].
    pub fn get_component_bounding_box(
        &self,
        id: ComponentId,
    ) -> Result<HardwareBox, DatabaseError> {
        self.ensure_alive()
            .and_then(|()| self.component_bounding_box(id))
    }

    /// Returns the bounding box of a component restricted to one basic layer; the box is empty
    /// unless the component lives on that layer (Hurricane `getBoundingBox(basicLayer)`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidComponent`],
    /// [`DatabaseError::InvalidBasicLayer`] or [`DatabaseError::ArithmeticOverflow`].
    pub fn get_component_bounding_box_on_layer(
        &self,
        id: ComponentId,
        layer: BasicLayerId,
    ) -> Result<HardwareBox, DatabaseError> {
        let component_layer = self.live_component(id)?.layer;
        self.basic_layer(layer)?;
        if component_layer == Some(layer) {
            self.component_bounding_box(id)
        } else {
            Ok(HardwareBox::empty())
        }
    }

    /// Returns the four corners of the bounding box in Hurricane's contour order: bottom-left,
    /// top-left, top-right, bottom-right (`Component::getContour`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_component_bounding_box`].
    pub fn get_component_contour(&self, id: ComponentId) -> Result<Vec<Point>, DatabaseError> {
        self.get_component_bounding_box(id).map(|bounds| {
            vec![
                bounds.get_corner_bl(),
                bounds.get_corner_tl(),
                bounds.get_corner_tr(),
                bounds.get_corner_br(),
            ]
        })
    }

    /// Returns the components transitively anchored on this one, excluding itself (Hurricane
    /// `Component::getSlaveComponents`), in upstream locator order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidComponent`].
    pub fn get_slave_components(&self, id: ComponentId) -> Result<Vec<ComponentId>, DatabaseError> {
        self.live_component(id).map(|_| self.slaves_of(id))
    }

    /// Returns the components electrically connected through anchors, the component first:
    /// the connected set of the anchor graph (Hurricane `Component::getConnexComponents`),
    /// in upstream locator order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidComponent`].
    pub fn get_connex_components(
        &self,
        id: ComponentId,
    ) -> Result<Vec<ComponentId>, DatabaseError> {
        self.live_component(id).map(|_| self.connex_of(id))
    }

    /// Translates a component (Hurricane `Component::translate`). Anchored segment ends keep
    /// following their anchor; routing-pad-like kinds ignore the request.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidComponent`] or
    /// [`DatabaseError::ArithmeticOverflow`]; the component is unchanged on error.
    pub fn translate_component(
        &mut self,
        id: ComponentId,
        dx: Unit,
        dy: Unit,
    ) -> Result<(), DatabaseError> {
        match self.live_component(id)?.kind {
            ComponentKind::Contact => self.translate_contact(id, dx, dy),
            ComponentKind::Horizontal | ComponentKind::Vertical => {
                self.translate_segment(id, DatabaseError::InvalidComponent, dx, dy)
            }
            ComponentKind::Pad => {
                self.translate_pad_bounds(id, DatabaseError::InvalidComponent, dx, dy)
            }
            ComponentKind::Plug => Ok(()),
        }
    }

    /// Returns the contacts of a net in creation order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidNet`].
    pub fn get_contacts(&self, id: NetId) -> Result<Vec<ContactId>, DatabaseError> {
        self.typed_components(id, &[ComponentKind::Contact], |component| ContactId {
            database: component.database,
            index: component.index,
        })
    }

    /// Returns the segments (horizontal and vertical) of a net in creation order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidNet`].
    pub fn get_segments(&self, id: NetId) -> Result<Vec<SegmentId>, DatabaseError> {
        self.typed_components(
            id,
            &[ComponentKind::Horizontal, ComponentKind::Vertical],
            SegmentId::wrap,
        )
    }

    /// Returns the horizontal segments of a net in creation order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidNet`].
    pub fn get_horizontals(&self, id: NetId) -> Result<Vec<HorizontalId>, DatabaseError> {
        self.typed_components(id, &[ComponentKind::Horizontal], HorizontalId::wrap)
    }

    /// Returns the vertical segments of a net in creation order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidNet`].
    pub fn get_verticals(&self, id: NetId) -> Result<Vec<VerticalId>, DatabaseError> {
        self.typed_components(id, &[ComponentKind::Vertical], VerticalId::wrap)
    }

    /// Returns the pads of a net in creation order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidNet`].
    pub fn get_pads(&self, id: NetId) -> Result<Vec<PadId>, DatabaseError> {
        self.typed_components(id, &[ComponentKind::Pad], PadId::wrap)
    }

    /// Returns the connected plugs attached to a net in creation order.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidNet`].
    pub fn get_plugs(&self, id: NetId) -> Result<Vec<PlugId>, DatabaseError> {
        self.typed_components(id, &[ComponentKind::Plug], PlugId::wrap)
    }

    pub(super) fn live_component(&self, id: ComponentId) -> Result<&Component, DatabaseError> {
        self.ensure_alive().and_then(|()| self.component(id))
    }

    pub(super) fn contact(&self, id: ContactId) -> Result<&Contact, DatabaseError> {
        find(
            &self.contacts,
            self.id,
            id.component_id(),
            DatabaseError::InvalidContact,
        )
    }

    pub(super) fn contact_mut(&mut self, id: ContactId) -> Result<&mut Contact, DatabaseError> {
        find_mut(
            &mut self.contacts,
            self.id,
            id.component_id(),
            DatabaseError::InvalidContact,
        )
    }

    /// Validates the net, layer and geometry, then registers a new component on the net.
    pub(super) fn add_component(
        &mut self,
        net_id: NetId,
        layer_id: BasicLayerId,
        kind: ComponentKind,
        valid_geometry: bool,
    ) -> Result<ComponentId, DatabaseError> {
        self.ensure_alive()?;
        self.net(net_id)?;
        self.basic_layer(layer_id)?;
        if !valid_geometry {
            return Err(DatabaseError::InvalidGeometry);
        }
        let net = self
            .nets
            .get_mut(net_id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidNet)?;
        let id = ComponentId {
            database: self.id,
            index: self.components.len(),
        };
        self.components.push(Some(Component {
            net: Some(net_id),
            layer: Some(layer_id),
            kind,
            is_external_component: false,
        }));
        net.components.push(id);
        Ok(id)
    }

    pub(super) fn assign_layer(
        &mut self,
        id: ComponentId,
        layer: BasicLayerId,
    ) -> Result<(), DatabaseError> {
        self.basic_layer(layer)?;
        self.components
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(DatabaseError::InvalidComponent)?
            .layer = Some(layer);
        Ok(())
    }

    fn typed_components<T>(
        &self,
        net_id: NetId,
        kinds: &[ComponentKind],
        wrap: fn(ComponentId) -> T,
    ) -> Result<Vec<T>, DatabaseError> {
        let net = self.ensure_alive().and_then(|()| self.net(net_id))?;
        let mut selected = Vec::new();
        for candidate in &net.components {
            let component = self.component(*candidate)?;
            if kinds.contains(&component.kind) {
                selected.push(wrap(*candidate));
            }
        }
        Ok(selected)
    }

    pub(super) fn component_position(&self, id: ComponentId) -> Result<Point, DatabaseError> {
        match self.component(id)?.kind {
            ComponentKind::Contact => self
                .contacts
                .get(&id.index)
                .map(|contact| contact.position)
                .ok_or(DatabaseError::InvalidComponent),
            ComponentKind::Horizontal | ComponentKind::Vertical => self
                .segments
                .get(&id.index)
                .map(|segment| {
                    if segment.horizontal {
                        Point::new(0, segment.fixed)
                    } else {
                        Point::new(segment.fixed, 0)
                    }
                })
                .ok_or(DatabaseError::InvalidComponent),
            ComponentKind::Pad => self
                .pads
                .get(&id.index)
                .map(|pad| pad.bounds.get_center())
                .ok_or(DatabaseError::InvalidComponent),
            ComponentKind::Plug => self.plug_position(id),
        }
    }

    pub(super) fn component_center(&self, id: ComponentId) -> Result<Point, DatabaseError> {
        match self.component(id)?.kind {
            ComponentKind::Horizontal | ComponentKind::Vertical => self
                .segments
                .get(&id.index)
                .ok_or(DatabaseError::InvalidComponent)
                .and_then(|segment| self.segment_center(segment)),
            ComponentKind::Contact | ComponentKind::Pad | ComponentKind::Plug => {
                self.component_position(id)
            }
        }
    }

    pub(super) fn component_bounding_box(
        &self,
        id: ComponentId,
    ) -> Result<HardwareBox, DatabaseError> {
        match self.component(id)?.kind {
            ComponentKind::Contact => self
                .contacts
                .get(&id.index)
                .ok_or(DatabaseError::InvalidComponent)
                .and_then(contact_bounds),
            ComponentKind::Horizontal | ComponentKind::Vertical => self
                .segments
                .get(&id.index)
                .ok_or(DatabaseError::InvalidComponent)
                .and_then(|segment| self.segment_bounding_box(segment)),
            ComponentKind::Pad => self
                .pads
                .get(&id.index)
                .map(|pad| pad.bounds)
                .ok_or(DatabaseError::InvalidComponent),
            ComponentKind::Plug => self.plug_bounding_box(id),
        }
    }

    fn translate_contact(
        &mut self,
        id: ComponentId,
        dx: Unit,
        dy: Unit,
    ) -> Result<(), DatabaseError> {
        self.contacts
            .get_mut(&id.index)
            .ok_or(DatabaseError::InvalidComponent)
            .and_then(|contact| {
                shifted(contact.position.get_x(), dx)
                    .and_then(|x| shifted(contact.position.get_y(), dy).map(|y| Point::new(x, y)))
                    .map(|position| contact.position = position)
            })
    }

    /// Components anchored directly on `anchor`, most recently created first: a Hurricane hook
    /// ring lists the newest slave hook right after its master.
    pub(super) fn anchored_on(&self, anchor: ComponentId) -> Vec<ComponentId> {
        let mut indices: Vec<usize> = self
            .segments
            .iter()
            .filter(|(_, segment)| [segment.source, segment.target].contains(&Some(anchor)))
            .map(|(index, _)| *index)
            .collect();
        indices.sort_unstable_by(|left, right| right.cmp(left));
        indices
            .into_iter()
            .map(|index| ComponentId {
                database: self.id,
                index,
            })
            .collect()
    }

    fn anchors_of(&self, id: ComponentId) -> Vec<ComponentId> {
        self.segments
            .get(&id.index)
            .map_or_else(Vec::new, |segment| {
                [segment.source, segment.target]
                    .into_iter()
                    .flatten()
                    .collect()
            })
    }

    // Mirrors the upstream locators: a LIFO stack where an element is reported when popped and
    // its neighbours are then pushed once, so the enumeration order matches Hurricane's.
    fn walk(
        &self,
        start: ComponentId,
        expand: fn(&Self, ComponentId) -> Vec<ComponentId>,
    ) -> Vec<ComponentId> {
        let mut seen = HashSet::from([start]);
        let mut stack = vec![start];
        let mut found = Vec::new();
        while let Some(current) = stack.pop() {
            found.push(current);
            for next in expand(self, current) {
                if seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        found
    }

    // The component itself is excluded: upstream only seeds its stack with the slave hooks.
    fn slaves_of(&self, id: ComponentId) -> Vec<ComponentId> {
        self.walk(id, Self::anchored_on)
            .into_iter()
            .skip(1)
            .collect()
    }

    fn connex_of(&self, id: ComponentId) -> Vec<ComponentId> {
        self.walk(id, |database, component| {
            let mut linked = database.anchored_on(component);
            linked.push(component);
            for anchor in database.anchors_of(component) {
                linked.extend(database.anchored_on(anchor));
                linked.push(anchor);
            }
            linked
        })
    }

    /// Destroys one component and everything depending on it, after validating its links.
    pub(super) fn destroy_component_tree(&mut self, id: ComponentId) -> Result<(), DatabaseError> {
        if let Some(net) = self.component(id)?.net {
            self.net(net)?;
        }
        self.destroy_components(&[id]);
        Ok(())
    }

    /// Removes `seeds` and, transitively, every component anchored on one of them.
    pub(super) fn destroy_components(&mut self, seeds: &[ComponentId]) {
        let mut doomed = seeds.to_vec();
        let mut cursor = 0;
        while let Some(current) = doomed.get(cursor).copied() {
            cursor += 1;
            for dependent in self.anchored_on(current) {
                if !doomed.contains(&dependent) {
                    doomed.push(dependent);
                }
            }
        }
        for victim in &doomed {
            self.remove_component(*victim);
        }
    }

    fn remove_component(&mut self, id: ComponentId) {
        let removed = self.components.get_mut(id.index).and_then(Option::take);
        if let Some(net) = removed
            .and_then(|component| component.net)
            .and_then(|net_id| self.nets.get_mut(net_id.index))
            .and_then(Option::as_mut)
        {
            net.components.retain(|candidate| *candidate != id);
        }
        self.contacts.remove(&id.index);
        self.segments.remove(&id.index);
        self.pads.remove(&id.index);
        if let Some(instance) = self
            .plugs
            .remove(&id.index)
            .and_then(|plug| self.instances.get_mut(plug.instance.index))
            .and_then(Option::as_mut)
        {
            instance.plugs.retain(|candidate| candidate.component != id);
        }
    }
}
