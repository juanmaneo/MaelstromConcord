//! Hurricane `Pad`: a rectangle on one layer.

use super::component::{ComponentKind, PadId, find, find_mut};
use super::{BasicLayerId, ComponentId, DataBase, DatabaseError, NetId};
use crate::maelstrom::{HardwareBox, Unit};

/// Per-pad data.
pub(super) struct Pad {
    pub(super) bounds: HardwareBox,
}

impl DataBase {
    /// Creates a pad covering `bounds` on a layer (Hurricane `Pad::create`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidNet`],
    /// [`DatabaseError::InvalidBasicLayer`] or [`DatabaseError::InvalidGeometry`] for an
    /// empty box.
    pub fn create_pad(
        &mut self,
        net_id: NetId,
        layer_id: BasicLayerId,
        bounds: HardwareBox,
    ) -> Result<PadId, DatabaseError> {
        self.add_component(net_id, layer_id, ComponentKind::Pad, !bounds.is_empty())
            .map(|id| {
                self.pads.insert(id.index, Pad { bounds });
                PadId::wrap(id)
            })
    }

    /// Returns the box of a pad (Hurricane `Pad::getBoundingBox`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidPad`].
    pub fn get_pad_bounding_box(&self, id: PadId) -> Result<HardwareBox, DatabaseError> {
        self.pad(id.component, DatabaseError::InvalidPad)
            .map(|pad| pad.bounds)
    }

    /// Replaces the box of a pad (Hurricane `Pad::setBoundingBox`). The current box must be
    /// non-empty; the replacement itself may be empty, matching Hurricane's setter semantics.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidPad`] or
    /// [`DatabaseError::InvalidGeometry`] if the current box is already empty.
    pub fn set_pad_bounding_box(
        &mut self,
        id: PadId,
        bounds: HardwareBox,
    ) -> Result<(), DatabaseError> {
        self.pad_mut(id.component, DatabaseError::InvalidPad)
            .and_then(|pad| {
                if pad.bounds.is_empty() {
                    return Err(DatabaseError::InvalidGeometry);
                }
                pad.bounds = bounds;
                Ok(())
            })
    }

    /// Moves a pad to another layer.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidPad`] or
    /// [`DatabaseError::InvalidBasicLayer`].
    pub fn set_pad_layer(
        &mut self,
        id: PadId,
        layer_id: BasicLayerId,
    ) -> Result<(), DatabaseError> {
        self.pad(id.component, DatabaseError::InvalidPad)?;
        self.assign_layer(id.component, layer_id)
    }

    /// Translates a pad (Hurricane `Pad::translate`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidPad`] or
    /// [`DatabaseError::ArithmeticOverflow`]; the pad is unchanged on error.
    pub fn translate_pad(&mut self, id: PadId, dx: Unit, dy: Unit) -> Result<(), DatabaseError> {
        self.translate_pad_bounds(id.component, DatabaseError::InvalidPad, dx, dy)
    }

    /// Destroys a pad together with the components anchored on it (Hurricane
    /// `Pad::destroy`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidPad`] or
    /// [`DatabaseError::InvalidNet`] for a corrupted net link.
    pub fn destroy_pad(&mut self, id: PadId) -> Result<(), DatabaseError> {
        self.pad(id.component, DatabaseError::InvalidPad)?;
        self.destroy_component_tree(id.component)
    }

    fn pad(&self, id: ComponentId, error: DatabaseError) -> Result<&Pad, DatabaseError> {
        self.ensure_alive()
            .and_then(|()| find(&self.pads, self.id, id, error))
    }

    fn pad_mut(
        &mut self,
        id: ComponentId,
        error: DatabaseError,
    ) -> Result<&mut Pad, DatabaseError> {
        let database = self.id;
        self.ensure_alive()
            .and_then(|()| find_mut(&mut self.pads, database, id, error))
    }

    pub(super) fn translate_pad_bounds(
        &mut self,
        id: ComponentId,
        error: DatabaseError,
        dx: Unit,
        dy: Unit,
    ) -> Result<(), DatabaseError> {
        self.pad_mut(id, error).and_then(|pad| {
            let mut moved = pad.bounds;
            moved
                .translate(dx, dy)
                .map_err(DatabaseError::from)
                .map(|translated| pad.bounds = *translated)
        })
    }
}
