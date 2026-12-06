use super::Unit;
use super::point::Point;

const EMPTY_MIN: Unit = 1;
const EMPTY_MAX: Unit = -1;

#[derive(Clone, Copy, Debug)]
pub struct HardwareBox {
    x_min: Unit,
    y_min: Unit,
    x_max: Unit,
    y_max: Unit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HardwareBoxError {
    ArithmeticOverflow,
    EmptyBox,
}

impl HardwareBox {
    pub const fn empty() -> Self {
        Self {
            x_min: EMPTY_MIN,
            y_min: EMPTY_MIN,
            x_max: EMPTY_MAX,
            y_max: EMPTY_MAX,
        }
    }

    pub const fn from_xy(x: Unit, y: Unit) -> Self {
        Self {
            x_min: x,
            y_min: y,
            x_max: x,
            y_max: y,
        }
    }

    pub const fn from_point(point: Point) -> Self {
        Self::from_xy(point.get_x(), point.get_y())
    }

    pub const fn new(x1: Unit, y1: Unit, x2: Unit, y2: Unit) -> Self {
        Self {
            x_min: if x1 <= x2 { x1 } else { x2 },
            y_min: if y1 <= y2 { y1 } else { y2 },
            x_max: if x1 <= x2 { x2 } else { x1 },
            y_max: if y1 <= y2 { y2 } else { y1 },
        }
    }

    pub const fn from_point_pair(point1: Point, point2: Point) -> Self {
        Self::new(
            point1.get_x(),
            point1.get_y(),
            point2.get_x(),
            point2.get_y(),
        )
    }

    pub const fn get_x_min(&self) -> Unit {
        self.x_min
    }

    pub const fn get_y_min(&self) -> Unit {
        self.y_min
    }

    pub const fn get_x_max(&self) -> Unit {
        self.x_max
    }

    pub const fn get_y_max(&self) -> Unit {
        self.y_max
    }

    pub fn get_x_center(&self) -> Unit {
        ((i128::from(self.x_min) + i128::from(self.x_max)) / 2) as Unit
    }

    pub fn get_y_center(&self) -> Unit {
        ((i128::from(self.y_min) + i128::from(self.y_max)) / 2) as Unit
    }

    pub fn get_center(&self) -> Point {
        Point::new(self.get_x_center(), self.get_y_center())
    }

    pub fn get_corner_bl(&self) -> Point {
        Point::new(self.x_min, self.y_min)
    }

    pub fn get_corner_tl(&self) -> Point {
        Point::new(self.x_min, self.y_max)
    }

    pub fn get_corner_tr(&self) -> Point {
        Point::new(self.x_max, self.y_max)
    }

    pub fn get_corner_br(&self) -> Point {
        Point::new(self.x_max, self.y_min)
    }

    pub fn get_width(&self) -> Result<Unit, HardwareBoxError> {
        self.x_max
            .checked_sub(self.x_min)
            .ok_or(HardwareBoxError::ArithmeticOverflow)
    }

    pub fn get_half_width(&self) -> Result<Unit, HardwareBoxError> {
        Ok(self.get_width()? / 2)
    }

    pub fn get_height(&self) -> Result<Unit, HardwareBoxError> {
        self.y_max
            .checked_sub(self.y_min)
            .ok_or(HardwareBoxError::ArithmeticOverflow)
    }

    pub fn get_half_height(&self) -> Result<Unit, HardwareBoxError> {
        Ok(self.get_height()? / 2)
    }

    pub fn get_union(&self, other: &Self) -> Self {
        if self.is_empty() && other.is_empty() {
            return Self::empty();
        }
        Self::new(
            self.x_min.min(other.x_min),
            self.y_min.min(other.y_min),
            self.x_max.max(other.x_max),
            self.y_max.max(other.y_max),
        )
    }

    pub fn get_intersection(&self, other: &Self) -> Self {
        if !self.intersects(other) {
            return Self::empty();
        }
        Self::new(
            self.x_min.max(other.x_min),
            self.y_min.max(other.y_min),
            self.x_max.min(other.x_max),
            self.y_max.min(other.y_max),
        )
    }

    pub fn manhattan_distance_to_point(&self, point: &Point) -> Result<Unit, HardwareBoxError> {
        if self.is_empty() {
            return Err(HardwareBoxError::EmptyBox);
        }
        let mut distance: i128 = 0;
        if point.get_x() < self.x_min {
            distance = i128::from(self.x_min) - i128::from(point.get_x());
        } else if point.get_x() > self.x_max {
            distance = i128::from(point.get_x()) - i128::from(self.x_max);
        }
        if point.get_y() < self.y_min {
            distance += i128::from(self.y_min) - i128::from(point.get_y());
        } else if point.get_y() > self.y_max {
            distance += i128::from(point.get_y()) - i128::from(self.y_max);
        }
        Unit::try_from(distance).map_err(|_| HardwareBoxError::ArithmeticOverflow)
    }

    pub fn manhattan_distance_to_box(&self, other: &Self) -> Result<Unit, HardwareBoxError> {
        if self.is_empty() || other.is_empty() {
            return Err(HardwareBoxError::EmptyBox);
        }
        let mut dx = i128::from(other.x_min) - i128::from(self.x_max);
        if dx < 0 {
            dx = i128::from(self.x_min) - i128::from(other.x_max);
            if dx < 0 {
                dx = 0;
            }
        }
        let mut dy = i128::from(other.y_min) - i128::from(self.y_max);
        if dy < 0 {
            dy = i128::from(self.y_min) - i128::from(other.y_max);
            if dy < 0 {
                dy = 0;
            }
        }
        Unit::try_from(dx + dy).map_err(|_| HardwareBoxError::ArithmeticOverflow)
    }

    pub fn is_empty(&self) -> bool {
        (self.x_max < self.x_min) || (self.y_max < self.y_min)
    }

    pub fn is_flat(&self) -> bool {
        !self.is_empty()
            && ((self.x_min == self.x_max && self.y_min < self.y_max)
                || (self.x_min < self.x_max && self.y_min == self.y_max))
    }

    pub fn is_ponctual(&self) -> bool {
        !self.is_empty() && self.x_max == self.x_min && self.y_max == self.y_min
    }

    pub fn contains_xy(&self, x: Unit, y: Unit) -> bool {
        !self.is_empty() && self.x_min <= x && self.y_min <= y && x <= self.x_max && y <= self.y_max
    }

    pub fn contains_point(&self, point: &Point) -> bool {
        self.contains_xy(point.get_x(), point.get_y())
    }

    pub fn contains_box(&self, other: &Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.x_min <= other.x_min
            && other.x_max <= self.x_max
            && self.y_min <= other.y_min
            && other.y_max <= self.y_max
    }

    pub fn intersects(&self, other: &Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && !((self.x_max < other.x_min)
                || (other.x_max < self.x_min)
                || (self.y_max < other.y_min)
                || (other.y_max < self.y_min))
    }

    pub fn is_constrained_by(&self, other: &Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && ((self.x_min == other.x_min)
                || (self.y_min == other.y_min)
                || (self.x_max == other.x_max)
                || (self.y_max == other.y_max))
    }

    pub fn make_empty(&mut self) -> &mut Self {
        self.x_min = EMPTY_MIN;
        self.y_min = EMPTY_MIN;
        self.x_max = EMPTY_MAX;
        self.y_max = EMPTY_MAX;
        self
    }

    pub fn inflate(&mut self, d: Unit) -> Result<&mut Self, HardwareBoxError> {
        self.inflate_by(d, d, d, d)
    }

    pub fn inflate_xy(&mut self, dx: Unit, dy: Unit) -> Result<&mut Self, HardwareBoxError> {
        self.inflate_by(dx, dy, dx, dy)
    }

    pub fn inflate_by(
        &mut self,
        dx_min: Unit,
        dy_min: Unit,
        dx_max: Unit,
        dy_max: Unit,
    ) -> Result<&mut Self, HardwareBoxError> {
        if self.is_empty() {
            return Ok(self);
        }
        let x_min = self
            .x_min
            .checked_sub(dx_min)
            .ok_or(HardwareBoxError::ArithmeticOverflow)?;
        let y_min = self
            .y_min
            .checked_sub(dy_min)
            .ok_or(HardwareBoxError::ArithmeticOverflow)?;
        let x_max = self
            .x_max
            .checked_add(dx_max)
            .ok_or(HardwareBoxError::ArithmeticOverflow)?;
        let y_max = self
            .y_max
            .checked_add(dy_max)
            .ok_or(HardwareBoxError::ArithmeticOverflow)?;
        self.x_min = x_min;
        self.y_min = y_min;
        self.x_max = x_max;
        self.y_max = y_max;
        Ok(self)
    }

    pub fn get_inflated(&self, d: Unit) -> Result<Self, HardwareBoxError> {
        let mut inflated = *self;
        inflated.inflate(d)?;
        Ok(inflated)
    }

    pub fn merge_xy(&mut self, x: Unit, y: Unit) -> &mut Self {
        if self.is_empty() {
            self.x_min = x;
            self.y_min = y;
            self.x_max = x;
            self.y_max = y;
        } else {
            self.x_min = self.x_min.min(x);
            self.y_min = self.y_min.min(y);
            self.x_max = self.x_max.max(x);
            self.y_max = self.y_max.max(y);
        }
        self
    }

    pub fn merge_point(&mut self, point: &Point) -> &mut Self {
        self.merge_xy(point.get_x(), point.get_y())
    }

    pub fn merge_coords(&mut self, x1: Unit, y1: Unit, x2: Unit, y2: Unit) -> &mut Self {
        self.merge_xy(x1, y1);
        self.merge_xy(x2, y2)
    }

    pub fn merge_box(&mut self, other: &Self) -> &mut Self {
        if !other.is_empty() {
            self.merge_xy(other.x_min, other.y_min);
            self.merge_xy(other.x_max, other.y_max);
        }
        self
    }

    pub fn translate(&mut self, dx: Unit, dy: Unit) -> Result<&mut Self, HardwareBoxError> {
        if self.is_empty() {
            return Ok(self);
        }
        let x_min = self
            .x_min
            .checked_add(dx)
            .ok_or(HardwareBoxError::ArithmeticOverflow)?;
        let y_min = self
            .y_min
            .checked_add(dy)
            .ok_or(HardwareBoxError::ArithmeticOverflow)?;
        let x_max = self
            .x_max
            .checked_add(dx)
            .ok_or(HardwareBoxError::ArithmeticOverflow)?;
        let y_max = self
            .y_max
            .checked_add(dy)
            .ok_or(HardwareBoxError::ArithmeticOverflow)?;
        self.x_min = x_min;
        self.y_min = y_min;
        self.x_max = x_max;
        self.y_max = y_max;
        Ok(self)
    }
}

impl Default for HardwareBox {
    fn default() -> Self {
        Self::empty()
    }
}

impl PartialEq for HardwareBox {
    fn eq(&self, other: &Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.x_min == other.x_min
            && self.y_min == other.y_min
            && self.x_max == other.x_max
            && self.y_max == other.y_max
    }
}

#[cfg(test)]
mod tests {
    use super::{HardwareBox, HardwareBoxError};
    use crate::maelstrom::Unit;
    use crate::maelstrom::point::Point;

    fn coords(box_: &HardwareBox) -> (Unit, Unit, Unit, Unit) {
        (
            box_.get_x_min(),
            box_.get_y_min(),
            box_.get_x_max(),
            box_.get_y_max(),
        )
    }

    #[test]
    fn constructors_normalize_and_default_to_empty() {
        assert_eq!(coords(&HardwareBox::default()), (1, 1, -1, -1));
        assert_eq!(coords(&HardwareBox::empty()), (1, 1, -1, -1));

        assert_eq!(coords(&HardwareBox::from_xy(3, -4)), (3, -4, 3, -4));
        assert_eq!(
            coords(&HardwareBox::from_point(Point::new(3, -4))),
            (3, -4, 3, -4)
        );

        assert_eq!(coords(&HardwareBox::new(0, 0, 10, 20)), (0, 0, 10, 20));
        assert_eq!(coords(&HardwareBox::new(10, 20, 0, 0)), (0, 0, 10, 20));
        assert_eq!(coords(&HardwareBox::new(10, 0, 0, 20)), (0, 0, 10, 20));
        assert_eq!(coords(&HardwareBox::new(0, 20, 10, 0)), (0, 0, 10, 20));

        assert_eq!(
            coords(&HardwareBox::from_point_pair(
                Point::new(10, 0),
                Point::new(0, 20)
            )),
            (0, 0, 10, 20)
        );
    }

    #[test]
    fn equality_matches_hurricane_empty_box_behavior() {
        let box_ = HardwareBox::new(0, 0, 10, 20);
        assert_eq!(box_, HardwareBox::new(0, 0, 10, 20));
        assert_eq!(HardwareBox::new(10, 20, 0, 0), box_);
        assert_ne!(box_, HardwareBox::new(1, 0, 10, 20));
        assert_ne!(box_, HardwareBox::new(0, 1, 10, 20));
        assert_ne!(box_, HardwareBox::new(0, 0, 11, 20));
        assert_ne!(box_, HardwareBox::new(0, 0, 10, 21));

        assert_ne!(HardwareBox::empty(), HardwareBox::empty());
        assert_ne!(HardwareBox::empty(), box_);
        assert_ne!(box_, HardwareBox::empty());
    }

    #[test]
    fn measurements_centers_and_corners_match_hurricane() {
        let box_ = HardwareBox::new(0, 0, 10, 20);
        assert_eq!(box_.get_width(), Ok(10));
        assert_eq!(box_.get_half_width(), Ok(5));
        assert_eq!(box_.get_height(), Ok(20));
        assert_eq!(box_.get_half_height(), Ok(10));
        assert_eq!(box_.get_x_center(), 5);
        assert_eq!(box_.get_y_center(), 10);
        assert_eq!(box_.get_center(), Point::new(5, 10));
        assert_eq!(box_.get_corner_bl(), Point::new(0, 0));
        assert_eq!(box_.get_corner_tl(), Point::new(0, 20));
        assert_eq!(box_.get_corner_tr(), Point::new(10, 20));
        assert_eq!(box_.get_corner_br(), Point::new(10, 0));

        let negative = HardwareBox::new(-3, -3, -2, -2);
        assert_eq!(negative.get_x_center(), -2);
        assert_eq!(negative.get_y_center(), -2);

        assert_eq!(
            HardwareBox::new(Unit::MIN, 0, Unit::MAX, 0).get_width(),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(
            HardwareBox::new(0, Unit::MIN, 0, Unit::MAX).get_height(),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(
            HardwareBox::new(Unit::MIN, 0, Unit::MAX, 0).get_half_width(),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(
            HardwareBox::new(0, Unit::MIN, 0, Unit::MAX).get_half_height(),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
    }

    #[test]
    fn predicates_match_hurricane() {
        assert!(HardwareBox::empty().is_empty());
        assert!(
            HardwareBox::new(0, 0, 10, 10)
                .inflate_by(-6, 0, -6, 0)
                .unwrap()
                .is_empty()
        );
        assert!(
            HardwareBox::new(0, 0, 10, 10)
                .inflate_by(0, -6, 0, -6)
                .unwrap()
                .is_empty()
        );
        assert!(!HardwareBox::new(0, 0, 10, 20).is_empty());

        assert!(HardwareBox::new(0, 0, 0, 5).is_flat());
        assert!(HardwareBox::new(0, 0, 5, 0).is_flat());
        assert!(!HardwareBox::new(0, 0, 5, 5).is_flat());
        assert!(!HardwareBox::empty().is_flat());

        assert!(HardwareBox::from_xy(3, -4).is_ponctual());
        assert!(!HardwareBox::new(0, 0, 5, 5).is_ponctual());
        assert!(!HardwareBox::empty().is_ponctual());
    }

    #[test]
    fn contains_matches_hurricane() {
        let box_ = HardwareBox::new(0, 0, 10, 10);

        assert!(box_.contains_xy(0, 0));
        assert!(box_.contains_xy(10, 10));
        assert!(box_.contains_xy(5, 5));
        assert!(!box_.contains_xy(-1, 5));
        assert!(!box_.contains_xy(5, -1));
        assert!(!box_.contains_xy(11, 5));
        assert!(!box_.contains_xy(5, 11));
        assert!(!HardwareBox::empty().contains_xy(5, 5));

        assert!(box_.contains_point(&Point::new(5, 5)));
        assert!(!box_.contains_point(&Point::new(11, 5)));

        assert!(box_.contains_box(&HardwareBox::new(2, 2, 8, 8)));
        assert!(!box_.contains_box(&HardwareBox::new(-2, 2, 8, 8)));
        assert!(!box_.contains_box(&HardwareBox::new(2, 2, 12, 8)));
        assert!(!box_.contains_box(&HardwareBox::new(2, -2, 8, 8)));
        assert!(!box_.contains_box(&HardwareBox::new(2, 2, 8, 12)));
        assert!(!box_.contains_box(&HardwareBox::empty()));
        assert!(!HardwareBox::empty().contains_box(&box_));
    }

    #[test]
    fn intersects_and_is_constrained_by_match_hurricane() {
        let box_ = HardwareBox::new(0, 0, 10, 10);

        assert!(box_.intersects(&HardwareBox::new(5, 5, 15, 15)));
        assert!(!box_.intersects(&HardwareBox::new(11, 5, 15, 15)));
        assert!(!box_.intersects(&HardwareBox::new(-5, 5, -1, 15)));
        assert!(!box_.intersects(&HardwareBox::new(5, 11, 15, 15)));
        assert!(!box_.intersects(&HardwareBox::new(5, -5, 15, -1)));
        assert!(!box_.intersects(&HardwareBox::empty()));
        assert!(!HardwareBox::empty().intersects(&box_));

        assert!(box_.is_constrained_by(&HardwareBox::new(0, 5, 20, 15)));
        assert!(box_.is_constrained_by(&HardwareBox::new(5, 0, 20, 15)));
        assert!(box_.is_constrained_by(&HardwareBox::new(5, 5, 10, 15)));
        assert!(box_.is_constrained_by(&HardwareBox::new(5, 5, 20, 10)));
        assert!(!box_.is_constrained_by(&HardwareBox::new(1, 1, 2, 2)));
        assert!(!box_.is_constrained_by(&HardwareBox::empty()));
        assert!(!HardwareBox::empty().is_constrained_by(&box_));
    }

    #[test]
    fn unions_and_intersections_match_hurricane() {
        assert_eq!(
            coords(&HardwareBox::empty().get_union(&HardwareBox::empty())),
            (1, 1, -1, -1)
        );

        // Hurricane unions with an empty box keep the (1, 1) / (-1, -1) sentinels.
        assert_eq!(
            coords(&HardwareBox::empty().get_union(&HardwareBox::new(5, 5, 6, 6))),
            (1, 1, 6, 6)
        );
        assert_eq!(
            coords(&HardwareBox::new(5, 5, 6, 6).get_union(&HardwareBox::empty())),
            (1, 1, 6, 6)
        );

        assert_eq!(
            coords(&HardwareBox::new(0, 0, 10, 10).get_union(&HardwareBox::new(5, 20, 15, 25))),
            (0, 0, 15, 25)
        );

        assert_eq!(
            coords(
                &HardwareBox::new(0, 0, 10, 10).get_intersection(&HardwareBox::new(5, 5, 15, 15))
            ),
            (5, 5, 10, 10)
        );
        assert_eq!(
            coords(
                &HardwareBox::new(0, 0, 10, 10).get_intersection(&HardwareBox::new(11, 5, 15, 15))
            ),
            (1, 1, -1, -1)
        );
        assert_eq!(
            coords(&HardwareBox::empty().get_intersection(&HardwareBox::new(5, 5, 15, 15))),
            (1, 1, -1, -1)
        );
    }

    #[test]
    fn manhattan_distance_to_point_matches_hurricane() {
        let box_ = HardwareBox::new(0, 0, 10, 10);

        assert_eq!(box_.manhattan_distance_to_point(&Point::new(5, 5)), Ok(0));
        assert_eq!(box_.manhattan_distance_to_point(&Point::new(-3, 5)), Ok(3));
        assert_eq!(box_.manhattan_distance_to_point(&Point::new(13, 5)), Ok(3));
        assert_eq!(box_.manhattan_distance_to_point(&Point::new(5, -2)), Ok(2));
        assert_eq!(box_.manhattan_distance_to_point(&Point::new(5, 14)), Ok(4));
        assert_eq!(box_.manhattan_distance_to_point(&Point::new(-3, 14)), Ok(7));

        assert_eq!(
            HardwareBox::empty().manhattan_distance_to_point(&Point::new(5, 5)),
            Err(HardwareBoxError::EmptyBox)
        );
        assert_eq!(
            HardwareBox::from_xy(0, 0)
                .manhattan_distance_to_point(&Point::new(Unit::MIN, Unit::MIN)),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
    }

    #[test]
    fn manhattan_distance_to_box_matches_hurricane() {
        let box_ = HardwareBox::new(0, 0, 1, 1);

        assert_eq!(
            box_.manhattan_distance_to_box(&HardwareBox::new(3, 3, 4, 4)),
            Ok(4)
        );
        assert_eq!(
            box_.manhattan_distance_to_box(&HardwareBox::new(-3, -3, -2, -2)),
            Ok(4)
        );
        assert_eq!(
            box_.manhattan_distance_to_box(&HardwareBox::new(3, 0, 4, 1)),
            Ok(2)
        );
        assert_eq!(
            box_.manhattan_distance_to_box(&HardwareBox::new(0, 3, 1, 4)),
            Ok(2)
        );
        assert_eq!(
            box_.manhattan_distance_to_box(&HardwareBox::new(0, 0, 1, 1)),
            Ok(0)
        );
        assert_eq!(
            box_.manhattan_distance_to_box(&HardwareBox::new(-1, -1, 0, 0)),
            Ok(0)
        );

        assert_eq!(
            box_.manhattan_distance_to_box(&HardwareBox::empty()),
            Err(HardwareBoxError::EmptyBox)
        );
        assert_eq!(
            HardwareBox::empty().manhattan_distance_to_box(&box_),
            Err(HardwareBoxError::EmptyBox)
        );
        assert_eq!(
            HardwareBox::from_xy(0, 0).manhattan_distance_to_box(&HardwareBox::new(
                -(1 << 62),
                -(1 << 62),
                -(1 << 62),
                -(1 << 62)
            )),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
    }

    #[test]
    fn make_empty_and_merging_match_hurricane() {
        let mut box_ = HardwareBox::new(0, 0, 10, 10);
        box_.make_empty();
        assert_eq!(coords(&box_), (1, 1, -1, -1));

        let mut merged = HardwareBox::empty();
        merged.merge_xy(3, 4);
        assert_eq!(coords(&merged), (3, 4, 3, 4));

        merged.merge_xy(-5, 12);
        assert_eq!(coords(&merged), (-5, 4, 3, 12));
        merged.merge_xy(12, -1);
        assert_eq!(coords(&merged), (-5, -1, 12, 12));

        let mut point_merged = HardwareBox::new(0, 0, 10, 10);
        point_merged.merge_point(&Point::new(-5, 12));
        assert_eq!(coords(&point_merged), (-5, 0, 10, 12));

        let mut coords_merged = HardwareBox::new(0, 0, 10, 10);
        coords_merged.merge_coords(-5, -5, 12, 12);
        assert_eq!(coords(&coords_merged), (-5, -5, 12, 12));

        let mut box_merged = HardwareBox::new(0, 0, 10, 10);
        box_merged.merge_box(&HardwareBox::new(5, 20, 15, 25));
        assert_eq!(coords(&box_merged), (0, 0, 15, 25));
        box_merged.merge_box(&HardwareBox::empty());
        assert_eq!(coords(&box_merged), (0, 0, 15, 25));
    }

    #[test]
    fn inflation_is_checked_and_atomic() {
        let mut empty = HardwareBox::empty();
        assert!(empty.inflate(5).is_ok());
        assert_eq!(coords(&empty), (1, 1, -1, -1));

        let mut inflated = HardwareBox::new(5, 5, 10, 10);
        assert_eq!(
            *inflated.inflate(5).unwrap(),
            HardwareBox::new(0, 0, 15, 15)
        );

        let mut inflated_xy = HardwareBox::new(5, 5, 10, 10);
        assert_eq!(
            *inflated_xy.inflate_xy(2, 4).unwrap(),
            HardwareBox::new(3, 1, 12, 14)
        );

        let mut inflated_by = HardwareBox::new(5, 5, 10, 10);
        assert_eq!(
            *inflated_by.inflate_by(1, 2, 3, 4).unwrap(),
            HardwareBox::new(4, 3, 13, 14)
        );

        let original = HardwareBox::new(0, 0, 10, 10);
        assert_eq!(
            original.get_inflated(2),
            Ok(HardwareBox::new(-2, -2, 12, 12))
        );
        assert_eq!(original, HardwareBox::new(0, 0, 10, 10));

        let mut x_min_overflow = HardwareBox::new(Unit::MIN, 0, 0, 0);
        assert_eq!(
            x_min_overflow.inflate_by(1, 0, 0, 0),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(coords(&x_min_overflow), (Unit::MIN, 0, 0, 0));

        let mut y_min_overflow = HardwareBox::new(0, Unit::MIN, 0, 0);
        assert_eq!(
            y_min_overflow.inflate_by(0, 1, 0, 0),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(coords(&y_min_overflow), (0, Unit::MIN, 0, 0));

        let mut x_max_overflow = HardwareBox::new(0, 0, Unit::MAX, 0);
        assert_eq!(
            x_max_overflow.inflate_by(0, 0, 1, 0),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(coords(&x_max_overflow), (0, 0, Unit::MAX, 0));

        let mut y_max_overflow = HardwareBox::new(0, 0, 0, Unit::MAX);
        assert_eq!(
            y_max_overflow.inflate_by(0, 0, 0, 1),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(coords(&y_max_overflow), (0, 0, 0, Unit::MAX));

        assert_eq!(
            HardwareBox::new(0, 0, Unit::MAX, 0).get_inflated(1),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
    }

    #[test]
    fn translations_are_checked_and_atomic() {
        let mut empty = HardwareBox::empty();
        assert!(empty.translate(5, 5).is_ok());
        assert_eq!(coords(&empty), (1, 1, -1, -1));

        let mut translated = HardwareBox::new(0, 0, 10, 20);
        assert_eq!(
            *translated.translate(5, -3).unwrap(),
            HardwareBox::new(5, -3, 15, 17)
        );

        let mut x_min_overflow = HardwareBox::new(Unit::MIN, 0, 0, 0);
        assert_eq!(
            x_min_overflow.translate(-1, 0),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(coords(&x_min_overflow), (Unit::MIN, 0, 0, 0));

        let mut y_min_overflow = HardwareBox::new(0, Unit::MIN, 0, 0);
        assert_eq!(
            y_min_overflow.translate(0, -1),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(coords(&y_min_overflow), (0, Unit::MIN, 0, 0));

        let mut x_max_overflow = HardwareBox::new(0, 0, Unit::MAX, 0);
        assert_eq!(
            x_max_overflow.translate(1, 0),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(coords(&x_max_overflow), (0, 0, Unit::MAX, 0));

        let mut y_max_overflow = HardwareBox::new(0, 0, 0, Unit::MAX);
        assert_eq!(
            y_max_overflow.translate(0, 1),
            Err(HardwareBoxError::ArithmeticOverflow)
        );
        assert_eq!(coords(&y_max_overflow), (0, 0, 0, Unit::MAX));
    }
}
