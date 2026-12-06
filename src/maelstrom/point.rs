use super::Unit;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    x: Unit,
    y: Unit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointError {
    ArithmeticOverflow,
}

impl Point {
    pub const fn new(x: Unit, y: Unit) -> Self {
        Self { x, y }
    }

    pub const fn get_x(&self) -> Unit {
        self.x
    }

    pub const fn get_y(&self) -> Unit {
        self.y
    }

    pub fn set_x(&mut self, x: Unit) {
        self.x = x;
    }

    pub fn set_y(&mut self, y: Unit) {
        self.y = y;
    }

    pub fn checked_add(&self, other: Self) -> Result<Self, PointError> {
        let x = self
            .x
            .checked_add(other.x)
            .ok_or(PointError::ArithmeticOverflow)?;
        let y = self
            .y
            .checked_add(other.y)
            .ok_or(PointError::ArithmeticOverflow)?;
        Ok(Self::new(x, y))
    }

    pub fn checked_sub(&self, other: Self) -> Result<Self, PointError> {
        let x = self
            .x
            .checked_sub(other.x)
            .ok_or(PointError::ArithmeticOverflow)?;
        let y = self
            .y
            .checked_sub(other.y)
            .ok_or(PointError::ArithmeticOverflow)?;
        Ok(Self::new(x, y))
    }

    pub fn checked_add_assign(&mut self, other: Self) -> Result<&mut Self, PointError> {
        let result = self.checked_add(other)?;
        *self = result;
        Ok(self)
    }

    pub fn checked_sub_assign(&mut self, other: Self) -> Result<&mut Self, PointError> {
        let result = self.checked_sub(other)?;
        *self = result;
        Ok(self)
    }

    pub fn translate(&mut self, dx: Unit, dy: Unit) -> Result<&mut Self, PointError> {
        self.checked_add_assign(Self::new(dx, dy))
    }

    pub fn get_translated(&self, dx: Unit, dy: Unit) -> Result<Self, PointError> {
        let mut translated = *self;
        translated.translate(dx, dy)?;
        Ok(translated)
    }

    pub fn manhattan_distance(&self, other: &Self) -> Result<Unit, PointError> {
        let dx = (i128::from(self.x) - i128::from(other.x)).abs();
        let dy = (i128::from(self.y) - i128::from(other.y)).abs();
        Unit::try_from(dx + dy).map_err(|_| PointError::ArithmeticOverflow)
    }
}

#[cfg(test)]
mod tests {
    use super::{Point, PointError};
    use crate::maelstrom::Unit;

    #[test]
    fn constructors_accessors_and_mutators_match_hurricane() {
        assert_eq!(Point::default(), Point::new(0, 0));

        let mut point = Point::new(3, -4);
        assert_eq!(point.get_x(), 3);
        assert_eq!(point.get_y(), -4);

        point.set_x(-9);
        point.set_y(11);
        assert_eq!(point, Point::new(-9, 11));
    }

    #[test]
    fn equality_and_copy_semantics_match_hurricane() {
        let point = Point::new(3, -4);
        let copied = point;

        assert_eq!(point, copied);
        assert_ne!(point, Point::new(2, -4));
        assert_ne!(point, Point::new(3, -3));
    }

    #[test]
    fn checked_arithmetic_matches_hurricane() {
        let point = Point::new(3, -4);
        let other = Point::new(-2, 5);

        assert_eq!(point.checked_add(other), Ok(Point::new(1, 1)));
        assert_eq!(point.checked_sub(other), Ok(Point::new(5, -9)));

        let mut sum = point;
        assert_eq!(*sum.checked_add_assign(other).unwrap(), Point::new(1, 1));

        let mut difference = point;
        assert_eq!(
            *difference.checked_sub_assign(other).unwrap(),
            Point::new(5, -9)
        );
    }

    #[test]
    fn translations_match_oracle_and_do_not_mutate_the_source_copy() {
        let mut point = Point::new(3, -4);
        assert_eq!(*point.translate(2, 6).unwrap(), Point::new(5, 2));
        assert_eq!(point, Point::new(5, 2));

        let translated = point.get_translated(-10, 9).unwrap();
        assert_eq!(translated, Point::new(-5, 11));
        assert_eq!(point, Point::new(5, 2));
    }

    #[test]
    fn manhattan_distance_matches_oracle_and_reports_unrepresentable_results() {
        let point = Point::new(3, -4);
        let other = Point::new(-2, 5);

        assert_eq!(point.manhattan_distance(&other), Ok(14));
        assert_eq!(
            Point::default().manhattan_distance(&Point::default()),
            Ok(0)
        );
        assert_eq!(
            Point::new(Unit::MIN, Unit::MIN).manhattan_distance(&Point::new(Unit::MAX, Unit::MAX)),
            Err(PointError::ArithmeticOverflow)
        );
    }

    #[test]
    fn checked_addition_reports_axis_overflow_without_mutating() {
        assert_eq!(
            Point::new(Unit::MAX, 0).checked_add(Point::new(1, 0)),
            Err(PointError::ArithmeticOverflow)
        );
        assert_eq!(
            Point::new(0, Unit::MAX).checked_add(Point::new(0, 1)),
            Err(PointError::ArithmeticOverflow)
        );

        let mut point = Point::new(Unit::MAX, 2);
        assert_eq!(
            point.checked_add_assign(Point::new(1, 3)),
            Err(PointError::ArithmeticOverflow)
        );
        assert_eq!(point, Point::new(Unit::MAX, 2));
    }

    #[test]
    fn checked_subtraction_reports_axis_overflow_without_mutating() {
        assert_eq!(
            Point::new(Unit::MIN, 0).checked_sub(Point::new(1, 0)),
            Err(PointError::ArithmeticOverflow)
        );
        assert_eq!(
            Point::new(0, Unit::MIN).checked_sub(Point::new(0, 1)),
            Err(PointError::ArithmeticOverflow)
        );

        let mut point = Point::new(2, Unit::MIN);
        assert_eq!(
            point.checked_sub_assign(Point::new(1, 1)),
            Err(PointError::ArithmeticOverflow)
        );
        assert_eq!(point, Point::new(2, Unit::MIN));
    }

    #[test]
    fn overflowing_translations_are_atomic() {
        let mut point = Point::new(Unit::MAX, 4);
        assert_eq!(point.translate(1, 2), Err(PointError::ArithmeticOverflow));
        assert_eq!(point, Point::new(Unit::MAX, 4));
        assert_eq!(
            point.get_translated(1, 0),
            Err(PointError::ArithmeticOverflow)
        );

        let mut y_overflow = Point::new(4, Unit::MAX);
        assert_eq!(
            y_overflow.translate(2, 1),
            Err(PointError::ArithmeticOverflow)
        );
        assert_eq!(y_overflow, Point::new(4, Unit::MAX));
    }
}
