use super::Unit;
use super::hardware_box::HardwareBox;
use super::point::Point;

const COMPOSE: [[Orientation; 8]; 8] = [
    [
        Orientation::Id,
        Orientation::R1,
        Orientation::R2,
        Orientation::R3,
        Orientation::Mx,
        Orientation::Xr,
        Orientation::My,
        Orientation::Yr,
    ],
    [
        Orientation::R1,
        Orientation::R2,
        Orientation::R3,
        Orientation::Id,
        Orientation::Xr,
        Orientation::My,
        Orientation::Yr,
        Orientation::Mx,
    ],
    [
        Orientation::R2,
        Orientation::R3,
        Orientation::Id,
        Orientation::R1,
        Orientation::My,
        Orientation::Yr,
        Orientation::Mx,
        Orientation::Xr,
    ],
    [
        Orientation::R3,
        Orientation::Id,
        Orientation::R1,
        Orientation::R2,
        Orientation::Yr,
        Orientation::Mx,
        Orientation::Xr,
        Orientation::My,
    ],
    [
        Orientation::Mx,
        Orientation::Yr,
        Orientation::My,
        Orientation::Xr,
        Orientation::Id,
        Orientation::R3,
        Orientation::R2,
        Orientation::R1,
    ],
    [
        Orientation::Xr,
        Orientation::Mx,
        Orientation::Yr,
        Orientation::My,
        Orientation::R1,
        Orientation::Id,
        Orientation::R3,
        Orientation::R2,
    ],
    [
        Orientation::My,
        Orientation::Xr,
        Orientation::Mx,
        Orientation::Yr,
        Orientation::R2,
        Orientation::R1,
        Orientation::Id,
        Orientation::R3,
    ],
    [
        Orientation::Yr,
        Orientation::My,
        Orientation::Xr,
        Orientation::Mx,
        Orientation::R3,
        Orientation::R2,
        Orientation::R1,
        Orientation::Id,
    ],
];

const INVERSE: [Orientation; 8] = [
    Orientation::Id,
    Orientation::R3,
    Orientation::R2,
    Orientation::R1,
    Orientation::Mx,
    Orientation::Xr,
    Orientation::My,
    Orientation::Yr,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Orientation {
    Id = 0,
    R1 = 1,
    R2 = 2,
    R3 = 3,
    Mx = 4,
    Xr = 5,
    My = 6,
    Yr = 7,
}

impl Orientation {
    const fn matrix(self) -> (i128, i128, i128, i128) {
        match self {
            Self::Id => (1, 0, 0, 1),
            Self::R1 => (0, -1, 1, 0),
            Self::R2 => (-1, 0, 0, -1),
            Self::R3 => (0, 1, -1, 0),
            Self::Mx => (-1, 0, 0, 1),
            Self::Xr => (0, -1, -1, 0),
            Self::My => (1, 0, 0, -1),
            Self::Yr => (0, 1, 1, 0),
        }
    }

    const fn compose(self, other: Self) -> Self {
        COMPOSE[self as usize][other as usize]
    }

    const fn inverse(self) -> Self {
        INVERSE[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformationError {
    ArithmeticOverflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transformation {
    tx: Unit,
    ty: Unit,
    orientation: Orientation,
}

impl Default for Transformation {
    fn default() -> Self {
        Self::new(0, 0, Orientation::Id)
    }
}

impl Transformation {
    pub const fn new(tx: Unit, ty: Unit, orientation: Orientation) -> Self {
        Self {
            tx,
            ty,
            orientation,
        }
    }

    pub const fn get_tx(&self) -> Unit {
        self.tx
    }

    pub const fn get_ty(&self) -> Unit {
        self.ty
    }

    pub const fn get_translation(&self) -> Point {
        Point::new(self.tx, self.ty)
    }

    pub const fn get_orientation(&self) -> Orientation {
        self.orientation
    }

    pub const fn is_even(&self) -> bool {
        (self.orientation as usize) & 1 == 0
    }

    pub const fn is_odd(&self) -> bool {
        (self.orientation as usize) & 1 == 1
    }

    pub fn get_x(&self, x: Unit, y: Unit) -> Result<Unit, TransformationError> {
        let (a, b, _, _) = self.orientation.matrix();
        Self::checked_linear(a, x, b, y, self.tx)
    }

    pub fn get_y(&self, x: Unit, y: Unit) -> Result<Unit, TransformationError> {
        let (_, _, c, d) = self.orientation.matrix();
        Self::checked_linear(c, x, d, y, self.ty)
    }

    pub fn get_x_of(&self, point: &Point) -> Result<Unit, TransformationError> {
        self.get_x(point.get_x(), point.get_y())
    }

    pub fn get_y_of(&self, point: &Point) -> Result<Unit, TransformationError> {
        self.get_y(point.get_x(), point.get_y())
    }

    pub fn get_dx(&self, dx: Unit, dy: Unit) -> Result<Unit, TransformationError> {
        let (a, b, _, _) = self.orientation.matrix();
        Self::checked_linear(a, dx, b, dy, 0)
    }

    pub fn get_dy(&self, dx: Unit, dy: Unit) -> Result<Unit, TransformationError> {
        let (_, _, c, d) = self.orientation.matrix();
        Self::checked_linear(c, dx, d, dy, 0)
    }

    pub fn get_point_xy(&self, x: Unit, y: Unit) -> Result<Point, TransformationError> {
        Ok(Point::new(self.get_x(x, y)?, self.get_y(x, y)?))
    }

    pub fn get_point(&self, point: &Point) -> Result<Point, TransformationError> {
        self.get_point_xy(point.get_x(), point.get_y())
    }

    pub fn get_box_xy(
        &self,
        x1: Unit,
        y1: Unit,
        x2: Unit,
        y2: Unit,
    ) -> Result<HardwareBox, TransformationError> {
        let first = self.get_point_xy(x1, y1)?;
        let second = self.get_point_xy(x2, y2)?;
        Ok(HardwareBox::new(
            first.get_x(),
            first.get_y(),
            second.get_x(),
            second.get_y(),
        ))
    }

    pub fn get_box(&self, bounds: &HardwareBox) -> Result<HardwareBox, TransformationError> {
        if bounds.is_empty() {
            return Ok(*bounds);
        }
        self.get_box_xy(
            bounds.get_x_min(),
            bounds.get_y_min(),
            bounds.get_x_max(),
            bounds.get_y_max(),
        )
    }

    pub fn get_transformation(&self, other: &Self) -> Result<Self, TransformationError> {
        let translation = self.get_point_xy(other.tx, other.ty)?;
        Ok(Self::new(
            translation.get_x(),
            translation.get_y(),
            self.orientation.compose(other.orientation),
        ))
    }

    pub fn get_invert(&self) -> Result<Self, TransformationError> {
        let mut inverse = *self;
        inverse.invert()?;
        Ok(inverse)
    }

    pub fn invert(&mut self) -> Result<&mut Self, TransformationError> {
        let orientation = self.orientation.inverse();
        let (a, b, c, d) = orientation.matrix();
        let tx = Self::checked_linear(-a, self.tx, -b, self.ty, 0)?;
        let ty = Self::checked_linear(-c, self.tx, -d, self.ty, 0)?;
        *self = Self::new(tx, ty, orientation);
        Ok(self)
    }

    pub fn apply_on_coordinates(
        &self,
        x: &mut Unit,
        y: &mut Unit,
    ) -> Result<(), TransformationError> {
        let point = self.get_point_xy(*x, *y)?;
        *x = point.get_x();
        *y = point.get_y();
        Ok(())
    }

    pub fn apply_on_point(&self, point: &mut Point) -> Result<(), TransformationError> {
        *point = self.get_point(point)?;
        Ok(())
    }

    pub fn apply_on_box(&self, bounds: &mut HardwareBox) -> Result<(), TransformationError> {
        *bounds = self.get_box(bounds)?;
        Ok(())
    }

    pub fn apply_on_transformation(
        &self,
        transformation: &mut Self,
    ) -> Result<(), TransformationError> {
        *transformation = self.get_transformation(transformation)?;
        Ok(())
    }

    fn checked_linear(
        a: i128,
        x: Unit,
        b: i128,
        y: Unit,
        translation: Unit,
    ) -> Result<Unit, TransformationError> {
        Unit::try_from(a * i128::from(x) + b * i128::from(y) + i128::from(translation))
            .map_err(|_| TransformationError::ArithmeticOverflow)
    }
}

#[cfg(test)]
mod tests {
    use super::{Orientation as O, Transformation as T, TransformationError as E};
    use crate::maelstrom::{Unit, hardware_box::HardwareBox, point::Point};

    const ORIENTATIONS: [O; 8] = [O::Id, O::R1, O::R2, O::R3, O::Mx, O::Xr, O::My, O::Yr];

    #[test]
    fn identity_translation_and_orientation_properties_match_hurricane() {
        let identity = T::default();
        assert_eq!(identity, T::new(0, 0, O::Id));
        assert_eq!(identity.get_tx(), 0);
        assert_eq!(identity.get_ty(), 0);
        assert_eq!(identity.get_translation(), Point::new(0, 0));
        assert_eq!(identity.get_orientation(), O::Id);

        for orientation in ORIENTATIONS {
            let transform = T::new(5, -7, orientation);
            assert_eq!(
                transform.is_even(),
                (orientation as usize).is_multiple_of(2)
            );
            assert_eq!(
                transform.is_odd(),
                !(orientation as usize).is_multiple_of(2)
            );
        }
    }

    #[test]
    fn every_orientation_transforms_points_vectors_and_boxes_like_hurricane() {
        let expected = [
            ((7, -4), (2, 3), (6, -5, 9, -1)),
            ((2, -5), (-3, 2), (-1, -6, 3, -3)),
            ((3, -10), (-2, -3), (1, -13, 4, -9)),
            ((8, -9), (3, -2), (7, -11, 11, -8)),
            ((3, -4), (-2, 3), (1, -5, 4, -1)),
            ((2, -9), (-3, -2), (-1, -11, 3, -8)),
            ((7, -10), (2, -3), (6, -13, 9, -9)),
            ((8, -5), (3, 2), (7, -6, 11, -3)),
        ];
        for (orientation, (point_xy, vector, bounds)) in ORIENTATIONS.into_iter().zip(expected) {
            let transform = T::new(5, -7, orientation);
            assert_eq!(
                transform.get_point_xy(2, 3),
                Ok(Point::new(point_xy.0, point_xy.1))
            );
            assert_eq!(transform.get_x_of(&Point::new(2, 3)), Ok(point_xy.0));
            assert_eq!(transform.get_y_of(&Point::new(2, 3)), Ok(point_xy.1));
            assert_eq!(transform.get_dx(2, 3), Ok(vector.0));
            assert_eq!(transform.get_dy(2, 3), Ok(vector.1));
            assert_eq!(
                transform.get_box_xy(1, 2, 4, 6),
                Ok(HardwareBox::new(bounds.0, bounds.1, bounds.2, bounds.3))
            );
        }
    }

    #[test]
    fn transformation_composition_matches_hurricane_for_all_orientations() {
        for outer_orientation in ORIENTATIONS {
            for inner_orientation in ORIENTATIONS {
                let outer = T::new(5, -7, outer_orientation);
                let inner = T::new(2, 3, inner_orientation);
                let combined = outer.get_transformation(&inner).unwrap();
                let nested = outer
                    .get_point(&inner.get_point(&Point::new(11, -13)).unwrap())
                    .unwrap();
                assert_eq!(combined.get_point(&Point::new(11, -13)), Ok(nested));
                assert_eq!(
                    combined.get_orientation(),
                    T::new(0, 0, outer_orientation)
                        .get_transformation(&T::new(0, 0, inner_orientation))
                        .unwrap()
                        .get_orientation()
                );
            }
        }
    }

    #[test]
    fn inverse_and_mutating_operations_are_atomic_and_match_hurricane() {
        for orientation in ORIENTATIONS {
            let transform = T::new(5, -7, orientation);
            let inverse = transform.get_invert().unwrap();
            assert_eq!(inverse.get_transformation(&transform), Ok(T::default()));
            assert_eq!(transform.get_transformation(&inverse), Ok(T::default()));
            let mut in_place = transform;
            assert_eq!(*in_place.invert().unwrap(), inverse);
        }

        let transform = T::new(5, -7, O::R1);
        let mut coordinates = (2, 3);
        transform
            .apply_on_coordinates(&mut coordinates.0, &mut coordinates.1)
            .unwrap();
        assert_eq!(coordinates, (2, -5));
        let mut point = Point::new(2, 3);
        transform.apply_on_point(&mut point).unwrap();
        assert_eq!(point, Point::new(2, -5));
        let mut bounds = HardwareBox::new(1, 2, 4, 6);
        transform.apply_on_box(&mut bounds).unwrap();
        assert_eq!(bounds, HardwareBox::new(-1, -6, 3, -3));
        let mut other = T::new(2, 3, O::Mx);
        transform.apply_on_transformation(&mut other).unwrap();
        assert_eq!(other, T::new(2, -5, O::Xr));
    }

    #[test]
    fn empty_boxes_are_preserved_and_point_pair_box_transform_is_normalized() {
        let transform = T::new(5, -7, O::R1);
        let empty = transform.get_box(&HardwareBox::empty()).unwrap();
        assert!(empty.is_empty());
        assert_eq!(empty.get_x_min(), 1);
        assert_eq!(empty.get_y_min(), 1);
        assert_eq!(empty.get_x_max(), -1);
        assert_eq!(empty.get_y_max(), -1);
        assert_eq!(
            transform.get_box_xy(4, 6, 1, 2),
            Ok(HardwareBox::new(-1, -6, 3, -3))
        );
        assert_eq!(
            transform.get_box(&HardwareBox::new(1, 2, 4, 6)),
            Ok(HardwareBox::new(-1, -6, 3, -3))
        );
        assert_eq!(
            transform.get_point(&Point::new(2, 3)),
            Ok(Point::new(2, -5))
        );
    }

    #[test]
    fn overflows_are_reported_without_mutating_values() {
        assert_eq!(
            T::new(1, 0, O::Id).get_x(Unit::MAX, 1),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(
            T::new(0, 1, O::Id).get_y(1, Unit::MAX),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(
            T::new(1, 0, O::Id).get_point_xy(Unit::MAX, 0),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(
            T::new(0, 1, O::Id).get_point_xy(0, Unit::MAX),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(
            T::new(1, 0, O::Id).get_box_xy(Unit::MAX, 0, 1, 1),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(
            T::new(0, 1, O::Id).get_box_xy(0, 0, 0, Unit::MAX),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(
            T::new(1, 0, O::Id).get_transformation(&T::new(Unit::MAX, 0, O::Id)),
            Err(E::ArithmeticOverflow)
        );

        for orientation in ORIENTATIONS {
            let mut transform = T::new(Unit::MIN, 0, orientation);
            let original = transform;
            if transform.get_invert().is_err() {
                assert_eq!(transform.invert(), Err(E::ArithmeticOverflow));
                assert_eq!(transform, original);
            }
        }

        let mut coordinates = (Unit::MAX, 0);
        assert_eq!(
            T::new(1, 0, O::Id).apply_on_coordinates(&mut coordinates.0, &mut coordinates.1),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(coordinates, (Unit::MAX, 0));
        let mut point = Point::new(Unit::MAX, 0);
        assert_eq!(
            T::new(1, 0, O::Id).apply_on_point(&mut point),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(point, Point::new(Unit::MAX, 0));
        let mut bounds = HardwareBox::new(Unit::MAX - 1, 0, Unit::MAX, 1);
        assert_eq!(
            T::new(1, 0, O::Id).apply_on_box(&mut bounds),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(bounds, HardwareBox::new(Unit::MAX - 1, 0, Unit::MAX, 1));
        let mut other = T::new(Unit::MAX, 0, O::Id);
        assert_eq!(
            T::new(1, 0, O::Id).apply_on_transformation(&mut other),
            Err(E::ArithmeticOverflow)
        );
        assert_eq!(other, T::new(Unit::MAX, 0, O::Id));
    }
}
