use super::Unit;

const MAXIMAL_PRECISION: u32 = 3;
const UNIT_MAX_F64: f64 = 9_223_372_036_854_775_808.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum UnitPower {
    Pico = 1,
    Nano = 2,
    Micro = 3,
    Milli = 4,
    Unity = 5,
    Kilo = 6,
}

impl UnitPower {
    pub const fn scale(self) -> f64 {
        match self {
            Self::Pico => 1.0e-12,
            Self::Nano => 1.0e-9,
            Self::Micro => 1.0e-6,
            Self::Milli => 1.0e-3,
            Self::Unity => 1.0,
            Self::Kilo => 1.0e3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapMode {
    Inferior,
    Superior,
    Nearest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbUError {
    NonFiniteValue,
    OutOfRange,
    InvalidPrecision,
    InvalidScale,
    InvalidSnapStep,
    ArithmeticOverflow,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DbU {
    precision: u32,
    resolution: f64,
    grids_per_lambda: f64,
    physicals_per_grid: f64,
    real_snap_grid_step: Unit,
    symbolic_snap_grid_step: Unit,
    polygon_step: Unit,
}

impl Default for DbU {
    fn default() -> Self {
        Self {
            precision: 1,
            resolution: 0.1,
            grids_per_lambda: 10.0,
            physicals_per_grid: 1.0,
            real_snap_grid_step: 100,
            symbolic_snap_grid_step: 100,
            polygon_step: 10,
        }
    }
}

impl DbU {
    pub const fn get_maximal_precision(&self) -> u32 {
        MAXIMAL_PRECISION
    }

    pub const fn get_precision(&self) -> u32 {
        self.precision
    }

    pub const fn get_resolution(&self) -> f64 {
        self.resolution
    }

    pub const fn get_grids_per_lambda(&self) -> f64 {
        self.grids_per_lambda
    }

    pub const fn get_physicals_per_grid(&self) -> f64 {
        self.physicals_per_grid
    }

    pub const fn get_real_snap_grid_step(&self) -> Unit {
        self.real_snap_grid_step
    }

    pub const fn get_symbolic_snap_grid_step(&self) -> Unit {
        self.symbolic_snap_grid_step
    }

    pub const fn get_polygon_step(&self) -> Unit {
        self.polygon_step
    }

    pub fn set_precision(&mut self, precision: u32) -> Result<(), DbUError> {
        if precision > MAXIMAL_PRECISION {
            return Err(DbUError::InvalidPrecision);
        }
        let mut candidate = self.clone();
        candidate.precision = precision;
        candidate.resolution = 10_f64.powi(-(precision as i32));
        let symbolic_snap_grid_step = candidate.from_lambda(1.0)?;
        let real_snap_grid_step = 10_i64.pow(precision + 1);

        self.precision = candidate.precision;
        self.resolution = candidate.resolution;
        self.symbolic_snap_grid_step = symbolic_snap_grid_step;
        self.real_snap_grid_step = real_snap_grid_step;
        Ok(())
    }

    pub fn get_unit_power(power: UnitPower) -> f64 {
        power.scale()
    }

    pub fn set_physicals_per_grid(
        &mut self,
        physicals_per_grid: f64,
        power: UnitPower,
    ) -> Result<(), DbUError> {
        if !physicals_per_grid.is_finite() {
            return Err(DbUError::NonFiniteValue);
        }
        let scale = physicals_per_grid * power.scale();
        if scale <= 0.0 || !scale.is_finite() {
            return Err(DbUError::InvalidScale);
        }
        self.physicals_per_grid = scale;
        Ok(())
    }

    pub fn physical_to_grid(&self, physical: f64, power: UnitPower) -> Result<f64, DbUError> {
        if !physical.is_finite() {
            return Err(DbUError::NonFiniteValue);
        }
        Ok((physical * power.scale()) / self.physicals_per_grid)
    }

    pub fn set_grids_per_lambda(&mut self, grids_per_lambda: f64) -> Result<(), DbUError> {
        if !grids_per_lambda.is_finite() {
            return Err(DbUError::NonFiniteValue);
        }
        if grids_per_lambda <= 0.0 || grids_per_lambda.fract() != 0.0 {
            return Err(DbUError::InvalidScale);
        }
        let mut candidate = self.clone();
        candidate.grids_per_lambda = grids_per_lambda;
        let symbolic_snap_grid_step = candidate.from_lambda(1.0)?;

        self.grids_per_lambda = grids_per_lambda;
        self.symbolic_snap_grid_step = symbolic_snap_grid_step;
        Ok(())
    }

    pub fn from_db(&self, value: Unit) -> Unit {
        value
    }

    pub fn from_grid(&self, value: f64) -> Result<Unit, DbUError> {
        if !value.is_finite() {
            return Err(DbUError::NonFiniteValue);
        }
        if value.abs() >= self.grid_max() {
            return Err(DbUError::OutOfRange);
        }
        Self::checked_round_to_unit(value / self.resolution)
    }

    pub fn from_lambda(&self, value: f64) -> Result<Unit, DbUError> {
        if !value.is_finite() {
            return Err(DbUError::NonFiniteValue);
        }
        if value.abs() >= self.lambda_max() {
            return Err(DbUError::OutOfRange);
        }
        self.from_grid(value * self.grids_per_lambda)
    }

    pub fn from_physical(&self, value: f64, power: UnitPower) -> Result<Unit, DbUError> {
        if !value.is_finite() {
            return Err(DbUError::NonFiniteValue);
        }
        if (value.abs() * power.scale()) >= self.physical_max() {
            return Err(DbUError::OutOfRange);
        }
        self.from_grid((value * power.scale()) / self.physicals_per_grid)
    }

    pub fn to_db(&self, value: Unit) -> Unit {
        value
    }

    pub fn to_grid(&self, value: Unit) -> f64 {
        self.resolution * value as f64
    }

    pub fn to_lambda(&self, value: Unit) -> f64 {
        self.to_grid(value) / self.grids_per_lambda
    }

    pub fn to_physical(&self, value: Unit, power: UnitPower) -> f64 {
        (self.physicals_per_grid * self.resolution * value as f64) / power.scale()
    }

    pub fn set_real_snap_grid_step(&mut self, step: Unit) -> Result<(), DbUError> {
        if step <= 0 {
            return Err(DbUError::InvalidSnapStep);
        }
        self.real_snap_grid_step = step;
        Ok(())
    }

    pub fn set_symbolic_snap_grid_step(&mut self, step: Unit) -> Result<(), DbUError> {
        if step <= 0 {
            return Err(DbUError::InvalidSnapStep);
        }
        self.symbolic_snap_grid_step = step;
        Ok(())
    }

    pub fn set_polygon_step(&mut self, step: Unit) {
        self.polygon_step = step;
    }

    pub fn get_on_custom_grid(
        &self,
        value: Unit,
        step: Unit,
        mode: SnapMode,
    ) -> Result<Unit, DbUError> {
        if step <= 0 {
            return Err(DbUError::InvalidSnapStep);
        }
        let lower = i128::from(value).div_euclid(i128::from(step)) * i128::from(step);
        let remainder = i128::from(value).rem_euclid(i128::from(step));
        let snapped = match mode {
            SnapMode::Inferior => lower,
            SnapMode::Superior if remainder == 0 => lower,
            SnapMode::Superior => lower + i128::from(step),
            SnapMode::Nearest if remainder * 2 > i128::from(step) => lower + i128::from(step),
            SnapMode::Nearest => lower,
        };
        Unit::try_from(snapped).map_err(|_| DbUError::ArithmeticOverflow)
    }

    pub fn get_on_real_snap_grid(&self, value: Unit, mode: SnapMode) -> Result<Unit, DbUError> {
        self.get_on_custom_grid(value, self.real_snap_grid_step, mode)
    }

    pub fn get_on_symbolic_snap_grid(&self, value: Unit, mode: SnapMode) -> Result<Unit, DbUError> {
        self.get_on_custom_grid(value, self.symbolic_snap_grid_step, mode)
    }

    pub fn get_on_physical_grid(&self, value: Unit, mode: SnapMode) -> Result<Unit, DbUError> {
        self.get_on_custom_grid(value, 10_i64.pow(self.precision), mode)
    }

    fn grid_max(&self) -> f64 {
        self.resolution * UNIT_MAX_F64
    }

    fn lambda_max(&self) -> f64 {
        self.grid_max() / self.grids_per_lambda
    }

    fn physical_max(&self) -> f64 {
        self.physicals_per_grid * self.resolution * UNIT_MAX_F64
    }

    fn checked_round_to_unit(value: f64) -> Result<Unit, DbUError> {
        let rounded = value.round_ties_even();
        if !rounded.is_finite() {
            return Err(DbUError::NonFiniteValue);
        }
        if rounded < -UNIT_MAX_F64 || rounded >= UNIT_MAX_F64 {
            return Err(DbUError::OutOfRange);
        }
        Ok(rounded as Unit)
    }
}

#[cfg(test)]
mod tests {
    use super::{DbU, DbUError, SnapMode, UnitPower};

    #[test]
    fn defaults_and_accessors_match_hurricane() {
        let dbu = DbU::default();
        assert_eq!(dbu.get_precision(), 1);
        assert_eq!(dbu.get_maximal_precision(), 3);
        assert_eq!(dbu.get_resolution(), 0.1);
        assert_eq!(dbu.get_grids_per_lambda(), 10.0);
        assert_eq!(dbu.get_physicals_per_grid(), 1.0);
        assert_eq!(dbu.get_real_snap_grid_step(), 100);
        assert_eq!(dbu.get_symbolic_snap_grid_step(), 100);
        assert_eq!(dbu.get_polygon_step(), 10);
        assert_eq!(dbu.from_db(-23), -23);
        assert_eq!(dbu.to_db(23), 23);
    }

    #[test]
    fn unit_power_scales_and_conversions_match_oracle() {
        assert_eq!(DbU::get_unit_power(UnitPower::Pico), 1.0e-12);
        assert_eq!(DbU::get_unit_power(UnitPower::Nano), 1.0e-9);
        assert_eq!(DbU::get_unit_power(UnitPower::Micro), 1.0e-6);
        assert_eq!(DbU::get_unit_power(UnitPower::Milli), 1.0e-3);
        assert_eq!(DbU::get_unit_power(UnitPower::Unity), 1.0);
        assert_eq!(DbU::get_unit_power(UnitPower::Kilo), 1.0e3);

        let dbu = DbU::default();
        assert_eq!(dbu.from_grid(0.25), Ok(2));
        assert_eq!(dbu.from_grid(-0.25), Ok(-2));
        assert_eq!(dbu.from_lambda(0.25), Ok(25));
        assert_eq!(dbu.from_physical(2.0, UnitPower::Unity), Ok(20));
        assert_eq!(dbu.from_physical(2.0, UnitPower::Micro), Ok(0));
        assert_eq!(dbu.to_grid(3), 0.30000000000000004);
        assert_eq!(dbu.to_lambda(3), 0.030000000000000006);
        assert_eq!(dbu.to_physical(3, UnitPower::Unity), 0.30000000000000004);
        assert_eq!(dbu.physical_to_grid(2.0, UnitPower::Unity), Ok(2.0));
    }

    #[test]
    fn checked_float_conversion_rejects_non_finite_and_unrepresentable_results() {
        assert_eq!(
            DbU::checked_round_to_unit(f64::INFINITY),
            Err(DbUError::NonFiniteValue)
        );
        assert_eq!(
            DbU::checked_round_to_unit(super::UNIT_MAX_F64),
            Err(DbUError::OutOfRange)
        );
        assert_eq!(
            DbU::checked_round_to_unit(-super::UNIT_MAX_F64 - 4096.0),
            Err(DbUError::OutOfRange)
        );
    }

    #[test]
    fn conversions_reject_non_finite_and_out_of_range_values() {
        let dbu = DbU::default();
        assert_eq!(dbu.from_grid(f64::NAN), Err(DbUError::NonFiniteValue));
        assert_eq!(
            dbu.from_lambda(f64::INFINITY),
            Err(DbUError::NonFiniteValue)
        );
        assert_eq!(
            dbu.from_physical(f64::NEG_INFINITY, UnitPower::Nano),
            Err(DbUError::NonFiniteValue)
        );
        assert_eq!(
            dbu.from_grid(dbu.get_resolution() * 9_223_372_036_854_775_808.0),
            Err(DbUError::OutOfRange)
        );
        assert_eq!(
            dbu.from_lambda(dbu.get_grids_per_lambda() * 9_223_372_036_854_775_808.0),
            Err(DbUError::OutOfRange)
        );
        assert_eq!(
            dbu.from_physical(1.0e30, UnitPower::Unity),
            Err(DbUError::OutOfRange)
        );
        assert_eq!(
            dbu.physical_to_grid(f64::NAN, UnitPower::Unity),
            Err(DbUError::NonFiniteValue)
        );
    }

    #[test]
    fn precision_changes_resolution_and_resets_default_grids() {
        let mut dbu = DbU::default();
        dbu.set_real_snap_grid_step(7).unwrap();
        dbu.set_symbolic_snap_grid_step(9).unwrap();
        assert_eq!(dbu.set_precision(2), Ok(()));
        assert_eq!(dbu.get_resolution(), 0.01);
        assert_eq!(dbu.get_real_snap_grid_step(), 1000);
        assert_eq!(dbu.get_symbolic_snap_grid_step(), 1000);
        assert_eq!(dbu.from_grid(0.25), Ok(25));
        assert_eq!(dbu.set_precision(0), Ok(()));
        assert_eq!(dbu.get_resolution(), 1.0);
        assert_eq!(dbu.set_precision(4), Err(DbUError::InvalidPrecision));
        assert_eq!(dbu.get_precision(), 0);

        let mut large_grid = DbU::default();
        assert_eq!(large_grid.set_grids_per_lambda(1.0e17), Ok(()));
        assert_eq!(large_grid.set_precision(3), Err(DbUError::OutOfRange));
        assert_eq!(large_grid.get_precision(), 1);
        assert_eq!(large_grid.get_resolution(), 0.1);
        assert_eq!(large_grid.get_grids_per_lambda(), 1.0e17);
    }

    #[test]
    fn physical_and_symbolic_scales_validate_and_reconfigure() {
        let mut dbu = DbU::default();
        assert_eq!(dbu.set_physicals_per_grid(2.0, UnitPower::Micro), Ok(()));
        assert_eq!(dbu.get_physicals_per_grid(), 2.0e-6);
        assert_eq!(dbu.physical_to_grid(4.0, UnitPower::Micro), Ok(2.0));
        assert_eq!(dbu.from_physical(4.0, UnitPower::Micro), Ok(20));
        assert_eq!(dbu.to_physical(20, UnitPower::Micro), 4.0);
        assert_eq!(
            dbu.set_physicals_per_grid(0.0, UnitPower::Nano),
            Err(DbUError::InvalidScale)
        );
        assert_eq!(
            dbu.set_physicals_per_grid(f64::NAN, UnitPower::Nano),
            Err(DbUError::NonFiniteValue)
        );
        assert_eq!(dbu.set_grids_per_lambda(20.0), Ok(()));
        assert_eq!(dbu.get_grids_per_lambda(), 20.0);
        assert_eq!(dbu.get_symbolic_snap_grid_step(), 200);
        assert_eq!(dbu.from_lambda(0.25), Ok(50));
        assert_eq!(dbu.set_grids_per_lambda(2.5), Err(DbUError::InvalidScale));
        assert_eq!(dbu.set_grids_per_lambda(0.0), Err(DbUError::InvalidScale));
        assert_eq!(dbu.set_grids_per_lambda(1.0e18), Err(DbUError::OutOfRange));
        assert_eq!(dbu.get_grids_per_lambda(), 20.0);
        assert_eq!(dbu.get_symbolic_snap_grid_step(), 200);
        assert_eq!(
            dbu.set_grids_per_lambda(f64::INFINITY),
            Err(DbUError::NonFiniteValue)
        );
    }

    #[test]
    fn custom_snapping_matches_hurricane_for_signs_modes_and_ties() {
        let dbu = DbU::default();
        assert_eq!(dbu.get_on_custom_grid(25, 10, SnapMode::Inferior), Ok(20));
        assert_eq!(dbu.get_on_custom_grid(25, 10, SnapMode::Superior), Ok(30));
        assert_eq!(dbu.get_on_custom_grid(25, 10, SnapMode::Nearest), Ok(20));
        assert_eq!(dbu.get_on_custom_grid(26, 10, SnapMode::Nearest), Ok(30));
        assert_eq!(dbu.get_on_custom_grid(-25, 10, SnapMode::Inferior), Ok(-30));
        assert_eq!(dbu.get_on_custom_grid(-25, 10, SnapMode::Superior), Ok(-20));
        assert_eq!(dbu.get_on_custom_grid(-25, 10, SnapMode::Nearest), Ok(-30));
        assert_eq!(dbu.get_on_custom_grid(-24, 10, SnapMode::Nearest), Ok(-20));
        assert_eq!(dbu.get_on_custom_grid(-20, 10, SnapMode::Superior), Ok(-20));
        assert_eq!(
            dbu.get_on_custom_grid(1, 0, SnapMode::Nearest),
            Err(DbUError::InvalidSnapStep)
        );
    }

    #[test]
    fn configured_snaps_and_polygon_step_match_hurricane_defaults() {
        let mut dbu = DbU::default();
        assert_eq!(dbu.get_on_real_snap_grid(155, SnapMode::Nearest), Ok(200));
        assert_eq!(
            dbu.get_on_symbolic_snap_grid(-155, SnapMode::Nearest),
            Ok(-200)
        );
        assert_eq!(dbu.get_on_physical_grid(155, SnapMode::Nearest), Ok(150));
        assert_eq!(
            dbu.set_real_snap_grid_step(0),
            Err(DbUError::InvalidSnapStep)
        );
        assert_eq!(
            dbu.set_symbolic_snap_grid_step(-1),
            Err(DbUError::InvalidSnapStep)
        );
        dbu.set_polygon_step(17);
        assert_eq!(dbu.get_polygon_step(), 17);
    }

    #[test]
    fn snapping_reports_unrepresentable_results() {
        let dbu = DbU::default();
        assert_eq!(
            dbu.get_on_custom_grid(i64::MAX, i64::MAX - 1, SnapMode::Superior),
            Err(DbUError::ArithmeticOverflow)
        );
    }
}
