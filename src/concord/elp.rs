use std::ffi::{OsStr, OsString};
use std::num::NonZeroI64;

/// Header files installed by the upstream Alliance `elp` package.
pub const UPSTREAM_HEADERS: &[&str] = &["elp.h"];

/// Owned technology-file selection produced by Alliance's `elpenv`.
///
/// This replaces the global `elpTechnoFile` buffer; selecting a filename does
/// not open the file or parse technology parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElpEnvironment {
    /// Selected filename, preserving its original operating-system spelling.
    pub technology_file: OsString,
}

impl ElpEnvironment {
    /// Selects a technology file from the process environment.
    ///
    /// `compiled_alliance_top` supplies the build-specific `ALLIANCE_TOP` C
    /// macro used when neither environment variable is present.
    #[must_use]
    pub fn from_environment(compiled_alliance_top: &OsStr) -> Self {
        Self::from_lookup(compiled_alliance_top, |name| std::env::var_os(name))
    }

    /// Selects a technology file using an injectable environment lookup.
    ///
    /// A present `ELP_TECHNO_NAME` wins, even if empty. Otherwise the result is
    /// `ALLIANCE_TOP` plus the literal `/etc/prol.elp` suffix, falling back to
    /// `compiled_alliance_top` if `ALLIANCE_TOP` is absent. Inputs are OS
    /// environment strings (without embedded NULs); no path normalization or
    /// UTF-8 conversion is performed. Unlike C's unchecked 256-byte buffer,
    /// owned storage also safely represents longer paths. MBK lookup tracing
    /// and process-global mutation are not reproduced.
    #[must_use]
    pub fn from_lookup(
        compiled_alliance_top: &OsStr,
        mut lookup: impl FnMut(&str) -> Option<OsString>,
    ) -> Self {
        let technology_file = lookup("ELP_TECHNO_NAME").unwrap_or_else(|| {
            let mut top =
                lookup("ALLIANCE_TOP").unwrap_or_else(|| compiled_alliance_top.to_os_string());
            // PathBuf::push would alter empty roots and trailing separators.
            top.push("/etc/prol.elp");
            top
        });
        Self { technology_file }
    }
}

/// Number of supported transistor kinds in an ELP technology file.
pub const TRANSISTOR_COUNT: usize = 4;
/// Number of values in the transistor shrink parameter table.
pub const SHRINK_PARAMETER_COUNT: usize = 10;
/// Number of values in each transistor model parameter table.
pub const MODEL_PARAMETER_COUNT: usize = 4;
/// Number of voltage parameters.
pub const VOLTAGE_PARAMETER_COUNT: usize = 4;
/// Number of capacitance parameters per transistor kind.
pub const CAPACITANCE_PARAMETER_COUNT: usize = 10;
/// Number of general simulation parameters.
pub const GENERAL_PARAMETER_COUNT: usize = 3;

/// A transistor family represented in Alliance ELP tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransistorType {
    /// N-channel MOS transistor.
    Nmos,
    /// P-channel MOS transistor.
    Pmos,
    /// Enhancement-mode MESFET.
    Emes,
    /// Depletion-mode MESFET.
    Dmes,
}

impl TransistorType {
    /// Returns the Alliance table index for this transistor family.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Nmos => 0,
            Self::Pmos => 1,
            Self::Emes => 2,
            Self::Dmes => 3,
        }
    }
}

/// A transistor-dimension shrink parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShrinkParameter {
    /// Length multiplier.
    LengthMultiplier,
    /// Width multiplier.
    WidthMultiplier,
    /// N-channel MOS length reduction.
    NmosLengthReduction,
    /// N-channel MOS width reduction.
    NmosWidthReduction,
    /// P-channel MOS length reduction.
    PmosLengthReduction,
    /// P-channel MOS width reduction.
    PmosWidthReduction,
    /// Enhancement MESFET length reduction.
    EmesLengthReduction,
    /// Enhancement MESFET width reduction.
    EmesWidthReduction,
    /// Depletion MESFET length reduction.
    DmesLengthReduction,
    /// Depletion MESFET width reduction.
    DmesWidthReduction,
}

impl ShrinkParameter {
    /// Returns the Alliance table index for this parameter.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::LengthMultiplier => 0,
            Self::WidthMultiplier => 1,
            Self::NmosLengthReduction => 2,
            Self::NmosWidthReduction => 3,
            Self::PmosLengthReduction => 4,
            Self::PmosWidthReduction => 5,
            Self::EmesLengthReduction => 6,
            Self::EmesWidthReduction => 7,
            Self::DmesLengthReduction => 8,
            Self::DmesWidthReduction => 9,
        }
    }
}

/// A transistor model parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModelParameter {
    /// Threshold voltage.
    ThresholdVoltage,
    /// Model coefficient A.
    CoefficientA,
    /// Model coefficient B.
    CoefficientB,
    /// Linear-region resistance.
    LinearResistance,
}

impl ModelParameter {
    /// Returns the Alliance table index for this parameter.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::ThresholdVoltage => 0,
            Self::CoefficientA => 1,
            Self::CoefficientB => 2,
            Self::LinearResistance => 3,
        }
    }
}

/// A voltage parameter in an ELP technology file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VoltageParameter {
    /// Maximum supply voltage.
    SupplyMaximum,
    /// Degraded high logic level.
    DegradedHigh,
    /// Degraded low logic level.
    DegradedLow,
    /// Voltage threshold used for propagation-time measurements.
    PropagationThreshold,
}

impl VoltageParameter {
    /// Returns the Alliance table index for this parameter.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::SupplyMaximum => 0,
            Self::DegradedHigh => 1,
            Self::DegradedLow => 2,
            Self::PropagationThreshold => 3,
        }
    }
}

/// A transistor capacitance contribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CapacitanceParameter {
    /// Gate area contribution.
    GateArea,
    /// Gate perimeter contribution.
    GatePerimeter,
    /// Drain area contribution.
    DrainArea,
    /// Drain perimeter contribution.
    DrainPerimeter,
    /// Drain width contribution.
    DrainWidth,
    /// Source area contribution.
    SourceArea,
    /// Source perimeter contribution.
    SourcePerimeter,
    /// Source width contribution.
    SourceWidth,
    /// MESFET gate-to-drain contribution.
    GateDrain,
    /// MESFET gate-to-source contribution.
    GateSource,
}

impl CapacitanceParameter {
    /// Returns the Alliance table index for this parameter.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::GateArea => 0,
            Self::GatePerimeter => 1,
            Self::DrainArea => 2,
            Self::DrainPerimeter => 3,
            Self::DrainWidth => 4,
            Self::SourceArea => 5,
            Self::SourcePerimeter => 6,
            Self::SourceWidth => 7,
            Self::GateDrain => 8,
            Self::GateSource => 9,
        }
    }
}

/// A general electrical simulation parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeneralParameter {
    /// Dynamic-capacitance calculation method.
    CapacitanceMethod,
    /// Simulation and analysis temperature.
    Temperature,
    /// Input connector slope.
    InputSlope,
}

impl GeneralParameter {
    /// Returns the Alliance table index for this parameter.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::CapacitanceMethod => 0,
            Self::Temperature => 1,
            Self::InputSlope => 2,
        }
    }
}

/// The transistor model family selected by an ELP technology file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SimulatorModel {
    /// MOS transistor model.
    Mos,
    /// MESFET transistor model.
    Mes,
}

impl SimulatorModel {
    /// Returns the Alliance model code.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Mos => 0,
            Self::Mes => 1,
        }
    }

    /// Returns the model name stored in Alliance technology files.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mos => "MOS",
            Self::Mes => "MES",
        }
    }
}

/// The default ELP transistor model name (`MOS`).
pub const DEFAULT_MODEL: SimulatorModel = SimulatorModel::Mos;

/// The diagnostic language used by Alliance ELP.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    /// English diagnostics (`E`).
    English,
    /// French diagnostics (`F`).
    French,
}

impl Language {
    /// Returns the Alliance language code.
    #[must_use]
    pub const fn code(self) -> char {
        match self {
            Self::English => 'E',
            Self::French => 'F',
        }
    }
}

/// The default diagnostic language selected by Alliance ELP.
pub const DEFAULT_LANGUAGE: Language = Language::English;

/// The MBK transistor polarity (`TRANSN` / `TRANSP`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelPolarity {
    /// N-type transistor (`TRANSN`).
    N,
    /// P-type transistor (`TRANSP`).
    P,
}

impl ChannelPolarity {
    /// Returns the ELP table row selected by the model family, like `elp.c`.
    #[must_use]
    pub const fn transistor_type(self, model: SimulatorModel) -> TransistorType {
        match (model, self) {
            (SimulatorModel::Mos, Self::N) => TransistorType::Nmos,
            (SimulatorModel::Mos, Self::P) => TransistorType::Pmos,
            (SimulatorModel::Mes, Self::N) => TransistorType::Emes,
            (SimulatorModel::Mes, Self::P) => TransistorType::Dmes,
        }
    }
}

/// Whether the gate shares a signal with each diffusion terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridShorts {
    /// Gate and drain share a signal.
    pub drain: bool,
    /// Gate and source share a signal.
    pub source: bool,
}

/// Mutable ELP numeric parameters with the upstream global-table defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct TechnologyParameters {
    shrink: [f64; SHRINK_PARAMETER_COUNT],
    model: [[f64; MODEL_PARAMETER_COUNT]; TRANSISTOR_COUNT],
    voltage: [f64; VOLTAGE_PARAMETER_COUNT],
    capacitance: [[f64; CAPACITANCE_PARAMETER_COUNT]; TRANSISTOR_COUNT],
    general: [f64; GENERAL_PARAMETER_COUNT],
}

impl TechnologyParameters {
    /// Returns one dimension-shrink value.
    #[must_use]
    pub const fn shrink(&self, parameter: ShrinkParameter) -> f64 {
        self.shrink[parameter.index()]
    }

    /// Updates one dimension-shrink value.
    pub fn set_shrink(&mut self, parameter: ShrinkParameter, value: f64) {
        self.shrink[parameter.index()] = value;
    }

    /// Returns one transistor model value.
    #[must_use]
    pub const fn model(&self, transistor: TransistorType, parameter: ModelParameter) -> f64 {
        self.model[transistor.index()][parameter.index()]
    }

    /// Updates one transistor model value.
    pub fn set_model(&mut self, transistor: TransistorType, parameter: ModelParameter, value: f64) {
        self.model[transistor.index()][parameter.index()] = value;
    }

    /// Returns one voltage value.
    #[must_use]
    pub const fn voltage(&self, parameter: VoltageParameter) -> f64 {
        self.voltage[parameter.index()]
    }

    /// Updates one voltage value.
    pub fn set_voltage(&mut self, parameter: VoltageParameter, value: f64) {
        self.voltage[parameter.index()] = value;
    }

    /// Returns one capacitance contribution for a transistor family.
    #[must_use]
    pub const fn capacitance(
        &self,
        transistor: TransistorType,
        parameter: CapacitanceParameter,
    ) -> f64 {
        self.capacitance[transistor.index()][parameter.index()]
    }

    /// Updates one capacitance contribution for a transistor family.
    pub fn set_capacitance(
        &mut self,
        transistor: TransistorType,
        parameter: CapacitanceParameter,
        value: f64,
    ) {
        self.capacitance[transistor.index()][parameter.index()] = value;
    }

    /// Computes the gate capacitance of a transistor (`elpLotrsCapaGrid`).
    ///
    /// `model` is the global `elpModelType` and `polarity` the MBK transistor
    /// type; together they select the table row. `width` and `length` are in
    /// lambda units and `scale` is `SCALE_X`. MOS devices use the area term
    /// `CGS` plus the perimeter term `CGP`; MESFETs add the `CSGD`/`CSGS` area
    /// term of each terminal not shorted to the gate. The `double` sum is
    /// rounded to `f32`, like the C `float` return.
    #[must_use]
    pub fn grid_capacitance(
        &self,
        model: SimulatorModel,
        polarity: ChannelPolarity,
        width: i64,
        length: i64,
        scale: NonZeroI64,
        shorts: GridShorts,
    ) -> f32 {
        // Alliance converts geometry to double before the calculation.
        let scale_value = scale.get() as f64;
        let width_value = width as f64;
        let area = width_value * (length as f64) / (scale_value * scale_value);
        let transistor = polarity.transistor_type(model);
        let sum = match model {
            SimulatorModel::Mos => {
                area * self.capacitance(transistor, CapacitanceParameter::GateArea)
                    + (2.0 * width_value / scale_value)
                        * self.capacitance(transistor, CapacitanceParameter::GatePerimeter)
            }
            SimulatorModel::Mes => {
                let drain = if shorts.drain {
                    0.0
                } else {
                    self.capacitance(transistor, CapacitanceParameter::GateDrain)
                };
                let source = if shorts.source {
                    0.0
                } else {
                    self.capacitance(transistor, CapacitanceParameter::GateSource)
                };
                area * (drain + source)
            }
        };
        // Alliance returns the double expression as a C float.
        sum as f32
    }

    /// Returns one general simulation value.
    #[must_use]
    pub const fn general(&self, parameter: GeneralParameter) -> f64 {
        self.general[parameter.index()]
    }

    /// Updates one general simulation value.
    pub fn set_general(&mut self, parameter: GeneralParameter, value: f64) {
        self.general[parameter.index()] = value;
    }
}

impl Default for TechnologyParameters {
    fn default() -> Self {
        Self {
            shrink: [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            model: [[0.0; MODEL_PARAMETER_COUNT]; TRANSISTOR_COUNT],
            voltage: [0.0; VOLTAGE_PARAMETER_COUNT],
            capacitance: [[0.0; CAPACITANCE_PARAMETER_COUNT]; TRANSISTOR_COUNT],
            general: [0.0, 0.0, 1000.0],
        }
    }
}
