//! Hurricane `Segment`, `Horizontal` and `Vertical`: a wire running between two optional
//! anchors, with a width, a layer and offsets relative to its anchors.

use super::component::{
    ComponentKind, HorizontalId, SegmentId, VerticalId, find, find_mut, inflated, shifted,
};
use super::{BasicLayerId, ComponentId, DataBase, DatabaseError, NetId};
use crate::maelstrom::point::Point;
use crate::maelstrom::{HardwareBox, Unit};

/// Per-segment data. `fixed` is the Y of a horizontal and the X of a vertical; the offsets
/// apply along the free axis and are relative to the anchor when there is one.
pub(super) struct Segment {
    pub(super) horizontal: bool,
    pub(super) width: Unit,
    pub(super) source: Option<ComponentId>,
    pub(super) target: Option<ComponentId>,
    pub(super) fixed: Unit,
    pub(super) source_offset: Unit,
    pub(super) target_offset: Unit,
}

/// Creation parameters shared by horizontals and verticals.
struct SegmentSpec {
    horizontal: bool,
    layer: BasicLayerId,
    width: Unit,
    fixed: Unit,
    source_offset: Unit,
    target_offset: Unit,
}

fn point_at(horizontal: bool, along: Unit, fixed: Unit) -> Point {
    if horizontal {
        Point::new(along, fixed)
    } else {
        Point::new(fixed, along)
    }
}

/// Coordinate of `point` along the free axis of a segment.
fn along_of(horizontal: bool, point: &Point) -> Unit {
    if horizontal {
        point.get_x()
    } else {
        point.get_y()
    }
}

/// Applies a translation to the three mutable coordinates of a segment. An anchored end keeps
/// following its anchor, so only free ends slide.
fn translated(segment: &Segment, dx: Unit, dy: Unit) -> Result<(Unit, Unit, Unit), DatabaseError> {
    let (across, along) = if segment.horizontal {
        (dy, dx)
    } else {
        (dx, dy)
    };
    let slide = |anchor: Option<ComponentId>, offset: Unit| {
        if anchor.is_some() {
            Ok(offset)
        } else {
            shifted(offset, along)
        }
    };
    shifted(segment.fixed, across).and_then(|fixed| {
        slide(segment.source, segment.source_offset).and_then(|source_offset| {
            slide(segment.target, segment.target_offset)
                .map(|target_offset| (fixed, source_offset, target_offset))
        })
    })
}

impl DataBase {
    /// Creates a free horizontal segment (Hurricane `Horizontal::create(net, layer, y, width,
    /// dxSource, dxTarget)`); the offsets are then absolute X coordinates.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidNet`],
    /// [`DatabaseError::InvalidBasicLayer`] or [`DatabaseError::InvalidGeometry`] for a
    /// negative width.
    pub fn create_horizontal(
        &mut self,
        net_id: NetId,
        layer_id: BasicLayerId,
        y: Unit,
        width: Unit,
        dx_source: Unit,
        dx_target: Unit,
    ) -> Result<HorizontalId, DatabaseError> {
        self.create_segment(
            net_id,
            None,
            &SegmentSpec {
                horizontal: true,
                layer: layer_id,
                width,
                fixed: y,
                source_offset: dx_source,
                target_offset: dx_target,
            },
        )
        .map(HorizontalId::wrap)
    }

    /// Creates a horizontal segment anchored on two components of the same net (Hurricane
    /// `Horizontal::create(source, target, layer, y, width, dxSource, dxTarget)`). The
    /// segment joins the net of its anchors and the offsets are relative to them.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidComponent`] for an
    /// invalid anchor, [`DatabaseError::IncompatibleAnchor`] when the anchors are not in the
    /// same net, [`DatabaseError::InvalidBasicLayer`] or [`DatabaseError::InvalidGeometry`]
    /// for a negative width.
    pub fn create_horizontal_between(
        &mut self,
        anchors: (ComponentId, ComponentId),
        layer_id: BasicLayerId,
        y: Unit,
        width: Unit,
        dx_source: Unit,
        dx_target: Unit,
    ) -> Result<HorizontalId, DatabaseError> {
        self.common_anchor_net(anchors)
            .and_then(|net_id| {
                self.create_segment(
                    net_id,
                    Some(anchors),
                    &SegmentSpec {
                        horizontal: true,
                        layer: layer_id,
                        width,
                        fixed: y,
                        source_offset: dx_source,
                        target_offset: dx_target,
                    },
                )
            })
            .map(HorizontalId::wrap)
    }

    /// Creates a free vertical segment (Hurricane `Vertical::create(net, layer, x, width,
    /// dySource, dyTarget)`); the offsets are then absolute Y coordinates.
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::create_horizontal`].
    pub fn create_vertical(
        &mut self,
        net_id: NetId,
        layer_id: BasicLayerId,
        x: Unit,
        width: Unit,
        dy_source: Unit,
        dy_target: Unit,
    ) -> Result<VerticalId, DatabaseError> {
        self.create_segment(
            net_id,
            None,
            &SegmentSpec {
                horizontal: false,
                layer: layer_id,
                width,
                fixed: x,
                source_offset: dy_source,
                target_offset: dy_target,
            },
        )
        .map(VerticalId::wrap)
    }

    /// Creates a vertical segment anchored on two components of the same net.
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::create_horizontal_between`].
    pub fn create_vertical_between(
        &mut self,
        anchors: (ComponentId, ComponentId),
        layer_id: BasicLayerId,
        x: Unit,
        width: Unit,
        dy_source: Unit,
        dy_target: Unit,
    ) -> Result<VerticalId, DatabaseError> {
        self.common_anchor_net(anchors)
            .and_then(|net_id| {
                self.create_segment(
                    net_id,
                    Some(anchors),
                    &SegmentSpec {
                        horizontal: false,
                        layer: layer_id,
                        width,
                        fixed: x,
                        source_offset: dy_source,
                        target_offset: dy_target,
                    },
                )
            })
            .map(VerticalId::wrap)
    }

    /// Returns the width of a segment (Hurricane `Segment::getWidth`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidSegment`].
    pub fn get_segment_width(&self, id: SegmentId) -> Result<Unit, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)
            .map(|segment| segment.width)
    }

    /// Returns half the width of a segment (Hurricane `Segment::getHalfWidth`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_width`].
    pub fn get_segment_half_width(&self, id: SegmentId) -> Result<Unit, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)
            .map(|segment| segment.width / 2)
    }

    /// Returns the component the source end hangs on, if any (Hurricane
    /// `Segment::getSource`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_width`].
    pub fn get_segment_source(&self, id: SegmentId) -> Result<Option<ComponentId>, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)
            .map(|segment| segment.source)
    }

    /// Returns the component the target end hangs on, if any (Hurricane
    /// `Segment::getTarget`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_width`].
    pub fn get_segment_target(&self, id: SegmentId) -> Result<Option<ComponentId>, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)
            .map(|segment| segment.target)
    }

    /// Returns the anchor at the other end than `anchor`, or `None` when `anchor` is neither
    /// anchor of the segment (Hurricane `Segment::getOppositeAnchor`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_width`].
    pub fn get_segment_opposite_anchor(
        &self,
        id: SegmentId,
        anchor: ComponentId,
    ) -> Result<Option<ComponentId>, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)
            .map(|segment| {
                if segment.source == Some(anchor) {
                    segment.target
                } else if segment.target == Some(anchor) {
                    segment.source
                } else {
                    None
                }
            })
    }

    /// Returns the source point of a segment (Hurricane `Segment::getSourcePosition`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidSegment`] or
    /// [`DatabaseError::ArithmeticOverflow`].
    pub fn get_segment_source_position(&self, id: SegmentId) -> Result<Point, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)
            .and_then(|segment| self.segment_endpoint(segment, true))
    }

    /// Returns the target point of a segment (Hurricane `Segment::getTargetPosition`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_source_position`].
    pub fn get_segment_target_position(&self, id: SegmentId) -> Result<Point, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)
            .and_then(|segment| self.segment_endpoint(segment, false))
    }

    /// Returns the X of the source end (Hurricane `Segment::getSourceX`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_source_position`].
    pub fn get_segment_source_x(&self, id: SegmentId) -> Result<Unit, DatabaseError> {
        self.get_segment_source_position(id)
            .map(|point| point.get_x())
    }

    /// Returns the Y of the source end (Hurricane `Segment::getSourceY`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_source_position`].
    pub fn get_segment_source_y(&self, id: SegmentId) -> Result<Unit, DatabaseError> {
        self.get_segment_source_position(id)
            .map(|point| point.get_y())
    }

    /// Returns the X of the target end (Hurricane `Segment::getTargetX`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_source_position`].
    pub fn get_segment_target_x(&self, id: SegmentId) -> Result<Unit, DatabaseError> {
        self.get_segment_target_position(id)
            .map(|point| point.get_x())
    }

    /// Returns the Y of the target end (Hurricane `Segment::getTargetY`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_source_position`].
    pub fn get_segment_target_y(&self, id: SegmentId) -> Result<Unit, DatabaseError> {
        self.get_segment_target_position(id)
            .map(|point| point.get_y())
    }

    /// Returns the distance between both ends along the free axis (Hurricane
    /// `Horizontal::getLength` / `Vertical::getLength`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_segment_source_position`].
    pub fn get_segment_length(&self, id: SegmentId) -> Result<Unit, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)
            .and_then(|segment| {
                self.segment_endpoints(segment).and_then(|(from, to)| {
                    along_of(segment.horizontal, &from)
                        .checked_sub(along_of(segment.horizontal, &to))
                        .and_then(Unit::checked_abs)
                        .ok_or(DatabaseError::ArithmeticOverflow)
                })
            })
    }

    /// Changes the width of a segment (Hurricane `Segment::setWidth`). A negative width is
    /// rejected, like at creation, whereas Hurricane stores it unchecked.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidSegment`] or
    /// [`DatabaseError::InvalidGeometry`] for a negative width.
    pub fn set_segment_width(&mut self, id: SegmentId, width: Unit) -> Result<(), DatabaseError> {
        self.segment_mut(id.component, DatabaseError::InvalidSegment)
            .and_then(|segment| {
                if width < 0 {
                    return Err(DatabaseError::InvalidGeometry);
                }
                segment.width = width;
                Ok(())
            })
    }

    /// Moves a segment to another layer (Hurricane `Segment::setLayer`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidSegment`] or
    /// [`DatabaseError::InvalidBasicLayer`].
    pub fn set_segment_layer(
        &mut self,
        id: SegmentId,
        layer_id: BasicLayerId,
    ) -> Result<(), DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)?;
        self.assign_layer(id.component, layer_id)
    }

    /// Swaps the source and target anchors, keeping the offsets in place (Hurricane
    /// `Segment::invert`). Nothing changes unless both ends are anchored on different
    /// components.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidSegment`].
    pub fn invert_segment(&mut self, id: SegmentId) -> Result<(), DatabaseError> {
        self.segment_mut(id.component, DatabaseError::InvalidSegment)
            .map(|segment| {
                if let (Some(source), Some(target)) = (segment.source, segment.target)
                    && source != target
                {
                    segment.source = Some(target);
                    segment.target = Some(source);
                }
            })
    }

    /// Destroys a segment together with the components anchored on it (Hurricane
    /// `Segment::destroy`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidSegment`] or
    /// [`DatabaseError::InvalidNet`] for a corrupted net link.
    pub fn destroy_segment(&mut self, id: SegmentId) -> Result<(), DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidSegment)?;
        self.destroy_component_tree(id.component)
    }

    /// Returns the Y of a horizontal (Hurricane `Horizontal::getY`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidHorizontal`].
    pub fn get_horizontal_y(&self, id: HorizontalId) -> Result<Unit, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidHorizontal)
            .map(|segment| segment.fixed)
    }

    /// Returns the source offset of a horizontal (Hurricane `Horizontal::getDxSource`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_horizontal_y`].
    pub fn get_horizontal_dx_source(&self, id: HorizontalId) -> Result<Unit, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidHorizontal)
            .map(|segment| segment.source_offset)
    }

    /// Returns the target offset of a horizontal (Hurricane `Horizontal::getDxTarget`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_horizontal_y`].
    pub fn get_horizontal_dx_target(&self, id: HorizontalId) -> Result<Unit, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidHorizontal)
            .map(|segment| segment.target_offset)
    }

    /// Moves a horizontal to another Y (Hurricane `Horizontal::setY`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_horizontal_y`].
    pub fn set_horizontal_y(&mut self, id: HorizontalId, y: Unit) -> Result<(), DatabaseError> {
        self.segment_mut(id.component, DatabaseError::InvalidHorizontal)
            .map(|segment| segment.fixed = y)
    }

    /// Changes the source offset of a horizontal (Hurricane `Horizontal::setDxSource`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_horizontal_y`].
    pub fn set_horizontal_dx_source(
        &mut self,
        id: HorizontalId,
        dx_source: Unit,
    ) -> Result<(), DatabaseError> {
        self.segment_mut(id.component, DatabaseError::InvalidHorizontal)
            .map(|segment| segment.source_offset = dx_source)
    }

    /// Changes the target offset of a horizontal (Hurricane `Horizontal::setDxTarget`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_horizontal_y`].
    pub fn set_horizontal_dx_target(
        &mut self,
        id: HorizontalId,
        dx_target: Unit,
    ) -> Result<(), DatabaseError> {
        self.segment_mut(id.component, DatabaseError::InvalidHorizontal)
            .map(|segment| segment.target_offset = dx_target)
    }

    /// Translates a horizontal (Hurricane `Horizontal::translate(dx, dy)`): `dy` moves the
    /// Y and `dx` slides the ends that are not anchored.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidHorizontal`] or
    /// [`DatabaseError::ArithmeticOverflow`]; the segment is unchanged on error.
    pub fn translate_horizontal(
        &mut self,
        id: HorizontalId,
        dx: Unit,
        dy: Unit,
    ) -> Result<(), DatabaseError> {
        self.translate_segment(id.component, DatabaseError::InvalidHorizontal, dx, dy)
    }

    /// Returns the X of a vertical (Hurricane `Vertical::getX`).
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`] or [`DatabaseError::InvalidVertical`].
    pub fn get_vertical_x(&self, id: VerticalId) -> Result<Unit, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidVertical)
            .map(|segment| segment.fixed)
    }

    /// Returns the source offset of a vertical (Hurricane `Vertical::getDySource`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_vertical_x`].
    pub fn get_vertical_dy_source(&self, id: VerticalId) -> Result<Unit, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidVertical)
            .map(|segment| segment.source_offset)
    }

    /// Returns the target offset of a vertical (Hurricane `Vertical::getDyTarget`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_vertical_x`].
    pub fn get_vertical_dy_target(&self, id: VerticalId) -> Result<Unit, DatabaseError> {
        self.segment(id.component, DatabaseError::InvalidVertical)
            .map(|segment| segment.target_offset)
    }

    /// Moves a vertical to another X (Hurricane `Vertical::setX`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_vertical_x`].
    pub fn set_vertical_x(&mut self, id: VerticalId, x: Unit) -> Result<(), DatabaseError> {
        self.segment_mut(id.component, DatabaseError::InvalidVertical)
            .map(|segment| segment.fixed = x)
    }

    /// Changes the source offset of a vertical (Hurricane `Vertical::setDySource`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_vertical_x`].
    pub fn set_vertical_dy_source(
        &mut self,
        id: VerticalId,
        dy_source: Unit,
    ) -> Result<(), DatabaseError> {
        self.segment_mut(id.component, DatabaseError::InvalidVertical)
            .map(|segment| segment.source_offset = dy_source)
    }

    /// Changes the target offset of a vertical (Hurricane `Vertical::setDyTarget`).
    ///
    /// # Errors
    ///
    /// Same as [`DataBase::get_vertical_x`].
    pub fn set_vertical_dy_target(
        &mut self,
        id: VerticalId,
        dy_target: Unit,
    ) -> Result<(), DatabaseError> {
        self.segment_mut(id.component, DatabaseError::InvalidVertical)
            .map(|segment| segment.target_offset = dy_target)
    }

    /// Translates a vertical (Hurricane `Vertical::translate(dx, dy)`): `dx` moves the X and
    /// `dy` slides the ends that are not anchored.
    ///
    /// # Errors
    ///
    /// Returns [`DatabaseError::Destroyed`], [`DatabaseError::InvalidVertical`] or
    /// [`DatabaseError::ArithmeticOverflow`]; the segment is unchanged on error.
    pub fn translate_vertical(
        &mut self,
        id: VerticalId,
        dx: Unit,
        dy: Unit,
    ) -> Result<(), DatabaseError> {
        self.translate_segment(id.component, DatabaseError::InvalidVertical, dx, dy)
    }

    pub(super) fn segment(
        &self,
        id: ComponentId,
        error: DatabaseError,
    ) -> Result<&Segment, DatabaseError> {
        self.ensure_alive()
            .and_then(|()| find(&self.segments, self.id, id, error))
    }

    fn segment_mut(
        &mut self,
        id: ComponentId,
        error: DatabaseError,
    ) -> Result<&mut Segment, DatabaseError> {
        let database = self.id;
        self.ensure_alive()
            .and_then(|()| find_mut(&mut self.segments, database, id, error))
    }

    /// Both anchors must live in one net, which then becomes the net of the segment.
    fn common_anchor_net(
        &self,
        anchors: (ComponentId, ComponentId),
    ) -> Result<NetId, DatabaseError> {
        let source_net = self.live_component(anchors.0)?.net;
        let target_net = self.live_component(anchors.1)?.net;
        source_net
            .filter(|net_id| target_net == Some(*net_id))
            .ok_or(DatabaseError::IncompatibleAnchor)
    }

    fn create_segment(
        &mut self,
        net_id: NetId,
        anchors: Option<(ComponentId, ComponentId)>,
        spec: &SegmentSpec,
    ) -> Result<ComponentId, DatabaseError> {
        let kind = if spec.horizontal {
            ComponentKind::Horizontal
        } else {
            ComponentKind::Vertical
        };
        let id = self.add_component(net_id, spec.layer, kind, spec.width >= 0)?;
        self.segments.insert(
            id.index,
            Segment {
                horizontal: spec.horizontal,
                width: spec.width,
                source: anchors.map(|pair| pair.0),
                target: anchors.map(|pair| pair.1),
                fixed: spec.fixed,
                source_offset: spec.source_offset,
                target_offset: spec.target_offset,
            },
        );
        Ok(id)
    }

    /// Free-axis coordinate of one end: the anchor position, if any, plus the offset.
    fn along(
        &self,
        anchor: Option<ComponentId>,
        offset: Unit,
        horizontal: bool,
    ) -> Result<Unit, DatabaseError> {
        anchor
            .map_or(Ok(0), |anchor_id| {
                self.component_position(anchor_id)
                    .map(|position| along_of(horizontal, &position))
            })
            .and_then(|base| shifted(base, offset))
    }

    fn segment_endpoint(&self, segment: &Segment, source: bool) -> Result<Point, DatabaseError> {
        let (anchor, offset) = if source {
            (segment.source, segment.source_offset)
        } else {
            (segment.target, segment.target_offset)
        };
        self.along(anchor, offset, segment.horizontal)
            .map(|along| point_at(segment.horizontal, along, segment.fixed))
    }

    fn segment_endpoints(&self, segment: &Segment) -> Result<(Point, Point), DatabaseError> {
        self.segment_endpoint(segment, true)
            .and_then(|from| self.segment_endpoint(segment, false).map(|to| (from, to)))
    }

    pub(super) fn segment_center(&self, segment: &Segment) -> Result<Point, DatabaseError> {
        self.segment_endpoints(segment).and_then(|(from, to)| {
            along_of(segment.horizontal, &from)
                .checked_add(along_of(segment.horizontal, &to))
                .map(|sum| point_at(segment.horizontal, sum / 2, segment.fixed))
                .ok_or(DatabaseError::ArithmeticOverflow)
        })
    }

    pub(super) fn segment_bounding_box(
        &self,
        segment: &Segment,
    ) -> Result<HardwareBox, DatabaseError> {
        let half_width = segment.width / 2;
        let (dx, dy) = if segment.horizontal {
            (0, half_width)
        } else {
            (half_width, 0)
        };
        self.segment_endpoints(segment)
            .and_then(|(from, to)| inflated(HardwareBox::from_point_pair(from, to), dx, dy))
    }

    pub(super) fn translate_segment(
        &mut self,
        id: ComponentId,
        error: DatabaseError,
        dx: Unit,
        dy: Unit,
    ) -> Result<(), DatabaseError> {
        self.segment_mut(id, error).and_then(|segment| {
            translated(segment, dx, dy).map(|(fixed, source_offset, target_offset)| {
                segment.fixed = fixed;
                segment.source_offset = source_offset;
                segment.target_offset = target_offset;
            })
        })
    }
}
