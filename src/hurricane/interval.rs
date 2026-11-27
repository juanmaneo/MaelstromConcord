use std::cmp::Ordering;

use super::Unit;

const EMPTY_MIN: Unit = 1;
const EMPTY_MAX: Unit = -1;

#[derive(Clone, Copy, Debug)]
pub struct Interval {
    v_min: Unit,
    v_max: Unit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalError {
    ArithmeticOverflow,
}

impl Interval {
    pub const fn empty() -> Self {
        Self {
            v_min: EMPTY_MIN,
            v_max: EMPTY_MAX,
        }
    }

    pub const fn full() -> Self {
        Self {
            v_min: Unit::MIN,
            v_max: Unit::MAX,
        }
    }

    pub const fn new(v1: Unit, v2: Unit) -> Self {
        if v1 <= v2 {
            Self {
                v_min: v1,
                v_max: v2,
            }
        } else {
            Self {
                v_min: v2,
                v_max: v1,
            }
        }
    }

    pub const fn from_value(value: Unit) -> Self {
        Self {
            v_min: value,
            v_max: value,
        }
    }

    pub const fn get_v_min(&self) -> Unit {
        self.v_min
    }

    pub const fn get_v_max(&self) -> Unit {
        self.v_max
    }

    pub fn get_center(&self) -> Unit {
        ((i128::from(self.v_min) + i128::from(self.v_max)) / 2) as Unit
    }

    pub fn get_size(&self) -> Unit {
        if self.is_empty() {
            return 0;
        }
        if self.is_full() {
            return Unit::MAX;
        }

        let size = i128::from(self.v_max) - i128::from(self.v_min);
        if size > i128::from(Unit::MAX) {
            Unit::MAX
        } else {
            size as Unit
        }
    }

    pub fn get_half_size(&self) -> Unit {
        self.get_size() / 2
    }

    pub fn is_empty(&self) -> bool {
        self.v_max < self.v_min
    }

    pub fn is_full(&self) -> bool {
        self.v_min == Unit::MIN && self.v_max == Unit::MAX
    }

    pub fn is_ponctual(&self) -> bool {
        self.v_max == self.v_min
    }

    pub fn get_union(&self, other: &Self) -> Self {
        if self.is_empty() && other.is_empty() {
            return Self::empty();
        }
        Self::new(self.v_min.min(other.v_min), self.v_max.max(other.v_max))
    }

    pub fn get_intersection(&self, other: &Self) -> Self {
        if !self.intersects(other, false) {
            return Self::empty();
        }
        Self::new(self.v_min.max(other.v_min), self.v_max.min(other.v_max))
    }

    pub fn contains_value(&self, value: Unit) -> bool {
        !self.is_empty() && self.v_min <= value && value <= self.v_max
    }

    pub fn contains_interval(&self, other: &Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.v_min <= other.v_min
            && other.v_max <= self.v_max
    }

    pub fn intersects(&self, other: &Self, strict: bool) -> bool {
        if self.is_empty() || other.is_empty() {
            return false;
        }
        if self.v_max < other.v_min || other.v_max < self.v_min {
            return false;
        }
        !strict || self.v_max > other.v_min || other.v_max > self.v_min
    }

    pub fn inferior(&self, other: &Self, strict: bool) -> bool {
        if self.v_max == other.v_min {
            return !strict;
        }
        self.v_max < other.v_min
    }

    pub fn superior(&self, other: &Self, strict: bool) -> bool {
        if self.v_min > other.v_max {
            return true;
        }
        !(strict || self.v_min != other.v_max)
    }

    pub fn is_constrained_by(&self, other: &Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && (self.v_min == other.v_min || self.v_max == other.v_max)
    }

    pub fn make_empty(&mut self) -> &mut Self {
        self.v_min = EMPTY_MIN;
        self.v_max = EMPTY_MAX;
        self
    }

    pub fn shrink_v_min(&mut self, v_min: Unit) -> &mut Self {
        if v_min > self.v_min {
            self.v_min = v_min;
        }
        self
    }

    pub fn shrink_v_max(&mut self, v_max: Unit) -> &mut Self {
        if v_max < self.v_max {
            self.v_max = v_max;
        }
        self
    }

    pub fn inflate(&mut self, amount: Unit) -> Result<&mut Self, IntervalError> {
        self.inflate_by(amount, amount)
    }

    pub fn inflate_by(&mut self, dv_min: Unit, dv_max: Unit) -> Result<&mut Self, IntervalError> {
        if self.is_empty() {
            return Ok(self);
        }

        let v_min = self
            .v_min
            .checked_sub(dv_min)
            .ok_or(IntervalError::ArithmeticOverflow)?;
        let v_max = self
            .v_max
            .checked_add(dv_max)
            .ok_or(IntervalError::ArithmeticOverflow)?;
        self.v_min = v_min;
        self.v_max = v_max;
        Ok(self)
    }

    pub fn merge_value(&mut self, value: Unit) -> &mut Self {
        if self.is_empty() {
            self.v_min = value;
            self.v_max = value;
        } else {
            self.v_min = self.v_min.min(value);
            self.v_max = self.v_max.max(value);
        }
        self
    }

    pub fn merge_interval(&mut self, other: &Self) -> &mut Self {
        if self.is_empty() {
            self.v_min = other.v_min;
            self.v_max = other.v_max;
        } else if !other.is_empty() {
            self.v_min = self.v_min.min(other.v_min);
            self.v_max = self.v_max.max(other.v_max);
        }
        self
    }

    pub fn intersection_with_bounds(&mut self, v_min: Unit, v_max: Unit) -> &mut Self {
        self.intersection(&Self::new(v_min, v_max))
    }

    pub fn intersection(&mut self, other: &Self) -> &mut Self {
        if self.intersects(other, false) {
            self.v_min = self.v_min.max(other.v_min);
            self.v_max = self.v_max.min(other.v_max);
        } else {
            self.make_empty();
        }
        self
    }

    pub fn translate(&mut self, delta: Unit) -> Result<&mut Self, IntervalError> {
        if self.is_empty() {
            return Ok(self);
        }

        let v_min = self
            .v_min
            .checked_add(delta)
            .ok_or(IntervalError::ArithmeticOverflow)?;
        let v_max = self
            .v_max
            .checked_add(delta)
            .ok_or(IntervalError::ArithmeticOverflow)?;
        self.v_min = v_min;
        self.v_max = v_max;
        Ok(self)
    }

    pub fn compare_by_min(&self, other: &Self) -> Ordering {
        self.v_min.cmp(&other.v_min)
    }

    pub fn compare_by_min_max(&self, other: &Self) -> Ordering {
        self.v_min
            .cmp(&other.v_min)
            .then_with(|| self.v_max.cmp(&other.v_max))
    }
}

impl Default for Interval {
    fn default() -> Self {
        Self::empty()
    }
}

impl PartialEq for Interval {
    fn eq(&self, other: &Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.v_min == other.v_min
            && self.v_max == other.v_max
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::{Interval, IntervalError};

    #[test]
    fn constructors_and_measurements_match_hurricane() {
        let empty = Interval::default();
        assert!(empty.is_empty());
        assert_eq!(empty.get_v_min(), 1);
        assert_eq!(empty.get_v_max(), -1);
        assert_eq!(empty.get_size(), 0);
        assert!(!empty.is_full());
        assert!(!empty.is_ponctual());

        let full = Interval::full();
        assert!(!full.is_empty());
        assert!(full.is_full());
        assert_eq!(full.get_size(), i64::MAX);
        assert_eq!(full.get_half_size(), i64::MAX / 2);

        let point = Interval::from_value(-7);
        assert_eq!(point.get_v_min(), -7);
        assert_eq!(point.get_v_max(), -7);
        assert_eq!(point.get_center(), -7);
        assert_eq!(point.get_size(), 0);
        assert!(point.is_ponctual());

        let interval = Interval::new(2, -3);
        assert_eq!(interval.get_v_min(), -3);
        assert_eq!(interval.get_v_max(), 2);
        assert_eq!(interval.get_center(), 0);
        assert_eq!(interval.get_size(), 5);
        assert_eq!(interval.get_half_size(), 2);
        assert!(!interval.is_ponctual());

        assert_eq!(Interval::new(-3, 0).get_center(), -1);
        assert_eq!(Interval::new(i64::MIN, 0).get_size(), i64::MAX);
    }

    #[test]
    fn equality_matches_hurricane_empty_interval_behavior() {
        assert_eq!(Interval::new(1, 4), Interval::new(1, 4));
        assert_ne!(Interval::new(1, 4), Interval::new(2, 4));
        assert_ne!(Interval::new(1, 4), Interval::new(1, 5));
        assert_ne!(Interval::empty(), Interval::empty());
        assert_ne!(Interval::empty(), Interval::new(1, 4));
        assert_ne!(Interval::new(1, 4), Interval::empty());
    }

    #[test]
    fn unions_and_intersections_match_hurricane() {
        let empty = Interval::empty();
        assert!(empty.get_union(&Interval::empty()).is_empty());

        let negative = Interval::new(-5, -2);
        let legacy_union = empty.get_union(&negative);
        assert_eq!(legacy_union.get_v_min(), -5);
        assert_eq!(legacy_union.get_v_max(), -1);

        let union = Interval::new(0, 4).get_union(&Interval::new(4, 8));
        assert_eq!(union.get_v_min(), 0);
        assert_eq!(union.get_v_max(), 8);

        let touching = Interval::new(0, 4).get_intersection(&Interval::new(4, 8));
        assert_eq!(touching.get_v_min(), 4);
        assert_eq!(touching.get_v_max(), 4);

        assert!(
            Interval::new(0, 2)
                .get_intersection(&Interval::new(4, 6))
                .is_empty()
        );
        assert!(empty.get_intersection(&Interval::new(0, 2)).is_empty());
    }

    #[test]
    fn contains_and_intersects_cover_empty_disjoint_touching_and_overlap() {
        let interval = Interval::new(0, 4);
        assert!(interval.contains_value(0));
        assert!(interval.contains_value(4));
        assert!(!interval.contains_value(-1));
        assert!(!Interval::empty().contains_value(1));

        assert!(interval.contains_interval(&Interval::new(1, 3)));
        assert!(!interval.contains_interval(&Interval::new(-1, 3)));
        assert!(!interval.contains_interval(&Interval::new(1, 5)));
        assert!(!interval.contains_interval(&Interval::empty()));
        assert!(!Interval::empty().contains_interval(&interval));

        assert!(!Interval::empty().intersects(&interval, false));
        assert!(!interval.intersects(&Interval::empty(), false));
        assert!(!interval.intersects(&Interval::new(5, 7), false));
        assert!(!interval.intersects(&Interval::new(-3, -1), false));
        assert!(interval.intersects(&Interval::new(4, 8), false));
        assert!(interval.intersects(&Interval::new(4, 8), true));
        assert!(!Interval::from_value(4).intersects(&Interval::from_value(4), true));
        assert!(Interval::new(0, 5).intersects(&Interval::new(3, 8), true));
    }

    #[test]
    fn relative_and_constraint_predicates_match_hurricane() {
        let left = Interval::new(0, 3);
        let touching = Interval::new(3, 7);
        let right = Interval::new(5, 8);

        assert!(!left.inferior(&touching, true));
        assert!(left.inferior(&touching, false));
        assert!(left.inferior(&right, true));
        assert!(!right.inferior(&left, false));

        assert!(right.superior(&left, true));
        assert!(touching.superior(&left, false));
        assert!(!touching.superior(&left, true));
        assert!(!left.superior(&right, false));

        assert!(left.is_constrained_by(&Interval::new(0, 5)));
        assert!(left.is_constrained_by(&Interval::new(-1, 3)));
        assert!(!left.is_constrained_by(&right));
        assert!(!Interval::empty().is_constrained_by(&left));
        assert!(!left.is_constrained_by(&Interval::empty()));
    }

    #[test]
    fn shrinking_and_making_empty_preserve_mutating_api() {
        let mut interval = Interval::new(2, 8);
        interval.shrink_v_min(1).shrink_v_max(9);
        assert_eq!(interval.get_v_min(), 2);
        assert_eq!(interval.get_v_max(), 8);

        interval.shrink_v_min(4).shrink_v_max(6);
        assert_eq!(interval.get_v_min(), 4);
        assert_eq!(interval.get_v_max(), 6);

        interval.shrink_v_min(7);
        assert!(interval.is_empty());
        interval.make_empty();
        assert_eq!(interval.get_v_min(), 1);
        assert_eq!(interval.get_v_max(), -1);
    }

    #[test]
    fn inflation_is_checked_and_atomic() {
        let mut interval = Interval::new(2, 5);
        interval
            .inflate(2)
            .expect("ordinary inflation should succeed");
        assert_eq!(interval.get_v_min(), 0);
        assert_eq!(interval.get_v_max(), 7);

        interval
            .inflate_by(1, 3)
            .expect("asymmetric inflation should succeed");
        assert_eq!(interval.get_v_min(), -1);
        assert_eq!(interval.get_v_max(), 10);

        let mut empty = Interval::empty();
        empty
            .inflate_by(i64::MAX, i64::MAX)
            .expect("empty interval inflation is a no-op");
        assert!(empty.is_empty());

        let mut lower_overflow = Interval::new(i64::MIN, 0);
        assert_eq!(
            lower_overflow.inflate_by(1, 0),
            Err(IntervalError::ArithmeticOverflow)
        );
        assert_eq!(lower_overflow.get_v_min(), i64::MIN);
        assert_eq!(lower_overflow.get_v_max(), 0);

        let mut upper_overflow = Interval::new(0, i64::MAX - 1);
        assert_eq!(
            upper_overflow.inflate_by(0, 2),
            Err(IntervalError::ArithmeticOverflow)
        );
        assert_eq!(upper_overflow.get_v_min(), 0);
        assert_eq!(upper_overflow.get_v_max(), i64::MAX - 1);

        let mut inverted = Interval::new(2, 5);
        inverted
            .inflate_by(-2, -2)
            .expect("negative inflation should remain defined");
        assert!(inverted.is_empty());
    }

    #[test]
    fn merging_values_and_intervals_matches_hurricane() {
        let mut interval = Interval::empty();
        interval.merge_value(-4);
        assert_eq!(interval.get_v_min(), -4);
        assert_eq!(interval.get_v_max(), -4);

        interval.merge_value(3);
        assert_eq!(interval.get_v_min(), -4);
        assert_eq!(interval.get_v_max(), 3);
        interval.merge_value(-8);
        assert_eq!(interval.get_v_min(), -8);
        assert_eq!(interval.get_v_max(), 3);

        let mut merged = Interval::empty();
        merged.merge_interval(&Interval::new(4, 1));
        assert_eq!(merged.get_v_min(), 1);
        assert_eq!(merged.get_v_max(), 4);
        merged.merge_interval(&Interval::empty());
        assert_eq!(merged.get_v_min(), 1);
        assert_eq!(merged.get_v_max(), 4);
        merged.merge_interval(&Interval::new(-2, 7));
        assert_eq!(merged.get_v_min(), -2);
        assert_eq!(merged.get_v_max(), 7);
    }

    #[test]
    fn intersections_and_translations_are_safe() {
        let mut interval = Interval::new(0, 8);
        interval.intersection_with_bounds(6, 2);
        assert_eq!(interval.get_v_min(), 2);
        assert_eq!(interval.get_v_max(), 6);
        interval.intersection(&Interval::new(4, 9));
        assert_eq!(interval.get_v_min(), 4);
        assert_eq!(interval.get_v_max(), 6);
        interval.intersection(&Interval::new(9, 10));
        assert!(interval.is_empty());

        let mut translated = Interval::new(2, 5);
        translated
            .translate(3)
            .expect("ordinary translation should succeed");
        assert_eq!(translated.get_v_min(), 5);
        assert_eq!(translated.get_v_max(), 8);

        let mut empty = Interval::empty();
        empty
            .translate(i64::MAX)
            .expect("empty interval translation is a no-op");
        assert!(empty.is_empty());

        let mut lower_overflow = Interval::new(i64::MIN + 1, 0);
        assert_eq!(
            lower_overflow.translate(-2),
            Err(IntervalError::ArithmeticOverflow)
        );
        assert_eq!(lower_overflow.get_v_min(), i64::MIN + 1);
        assert_eq!(lower_overflow.get_v_max(), 0);

        let mut upper_overflow = Interval::new(0, i64::MAX - 1);
        assert_eq!(
            upper_overflow.translate(2),
            Err(IntervalError::ArithmeticOverflow)
        );
        assert_eq!(upper_overflow.get_v_min(), 0);
        assert_eq!(upper_overflow.get_v_max(), i64::MAX - 1);
    }

    #[test]
    fn interval_orderings_match_hurricane_comparators() {
        let base = Interval::new(2, 5);
        assert_eq!(base.compare_by_min(&Interval::new(3, 4)), Ordering::Less);
        assert_eq!(base.compare_by_min(&Interval::new(2, 6)), Ordering::Equal);
        assert_eq!(
            base.compare_by_min_max(&Interval::new(3, 4)),
            Ordering::Less
        );
        assert_eq!(
            base.compare_by_min_max(&Interval::new(2, 6)),
            Ordering::Less
        );
        assert_eq!(
            base.compare_by_min_max(&Interval::new(2, 4)),
            Ordering::Greater
        );
        assert_eq!(
            base.compare_by_min_max(&Interval::new(2, 5)),
            Ordering::Equal
        );
    }
}
