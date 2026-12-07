use std::ops::BitOr;

use super::{
    LogicalDatabase, LogicalError, LogicalFigure, LogicalFigureId, LogicalPassiveId,
    LogicalSignalId, LogicalTransistorId, UserData, canonical_name,
};
use crate::concord::mbk::util::{InternedName, with_canonical};

const TRANSISTOR_P_BIT: u8 = 1;
const TRANSISTOR_FAST_BIT: u8 = 1 << 1;
const TRANSISTOR_HVIO_BIT: u8 = 1 << 3;

/// Transistor type bit set (`TRANSN`, `TRANSP`, `TRANSFAST`, `TRANSHVIO` in `mlo.h`).
///
/// Upstream's `TRANSN_FAST`, `TRANSP_FAST`, `TRANSN_HVIO` and `TRANSP_HVIO` macros are
/// written with `&` and always evaluate to zero or one; combine the constants with `|`
/// (or use [`LogicalTransistorType::new`]) to get the intended flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogicalTransistorType(u8);

impl LogicalTransistorType {
    /// N-channel transistor (`TRANSN`).
    pub const N: Self = Self(0);
    /// P-channel transistor (`TRANSP`).
    pub const P: Self = Self(TRANSISTOR_P_BIT);
    /// Fast flag (`TRANSFAST`).
    pub const FAST: Self = Self(TRANSISTOR_FAST_BIT);
    /// High-voltage I/O flag (`TRANSHVIO`).
    pub const HVIO: Self = Self(TRANSISTOR_HVIO_BIT);

    /// Builds a type from its three independent properties.
    #[must_use]
    pub fn new(p_channel: bool, fast: bool, hvio: bool) -> Self {
        Self(
            (u8::from(p_channel) * TRANSISTOR_P_BIT)
                | (u8::from(fast) * TRANSISTOR_FAST_BIT)
                | (u8::from(hvio) * TRANSISTOR_HVIO_BIT),
        )
    }

    /// Builds a type from the raw Alliance `char` value, rejecting undefined bits.
    #[must_use]
    pub fn from_bits(bits: u8) -> Option<Self> {
        let known = TRANSISTOR_P_BIT | TRANSISTOR_FAST_BIT | TRANSISTOR_HVIO_BIT;
        (bits & !known == 0).then_some(Self(bits))
    }

    /// Returns the raw Alliance `char` value.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// `IsTransP`.
    #[must_use]
    pub const fn is_p(self) -> bool {
        self.0 & TRANSISTOR_P_BIT != 0
    }

    /// `IsTransN`.
    #[must_use]
    pub const fn is_n(self) -> bool {
        !self.is_p()
    }

    /// `IsTransFast`.
    #[must_use]
    pub const fn is_fast(self) -> bool {
        self.0 & TRANSISTOR_FAST_BIT != 0
    }

    /// `IsTransSlow`.
    #[must_use]
    pub const fn is_slow(self) -> bool {
        !self.is_fast()
    }

    /// `IsTransHvio`.
    #[must_use]
    pub const fn is_hvio(self) -> bool {
        self.0 & TRANSISTOR_HVIO_BIT != 0
    }
}

impl BitOr for LogicalTransistorType {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// Transistor placement and geometry values (`X`, `Y`, `WIDTH`, `LENGTH`, `PS`, `PD`,
/// `XS`, `XD` of `lotrs_list`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LogicalTransistorGeometry {
    /// Abscissa.
    pub x: i64,
    /// Ordinate.
    pub y: i64,
    /// Channel width.
    pub width: i64,
    /// Channel length.
    pub length: i64,
    /// Source perimeter.
    pub ps: i64,
    /// Drain perimeter.
    pub pd: i64,
    /// Source area value.
    pub xs: i64,
    /// Drain area value.
    pub xd: i64,
}

/// Signals attached to the four connectors of a transistor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogicalTransistorSignals {
    /// Gate signal (`grid` connector).
    pub grid: LogicalSignalId,
    /// Source signal.
    pub source: LogicalSignalId,
    /// Drain signal.
    pub drain: LogicalSignalId,
    /// Optional bulk signal.
    pub bulk: Option<LogicalSignalId>,
}

impl LogicalTransistorSignals {
    fn iter(&self) -> impl Iterator<Item = LogicalSignalId> {
        [
            Some(self.grid),
            Some(self.source),
            Some(self.drain),
            self.bulk,
        ]
        .into_iter()
        .flatten()
    }
}

/// Connector of a transistor; Alliance creates four of them in `addlotrs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogicalTransistorTerminal {
    /// The `grid` connector.
    Grid,
    /// The `drain` connector.
    Drain,
    /// The `source` connector.
    Source,
    /// The `bulk` connector.
    Bulk,
}

impl LogicalTransistorTerminal {
    /// Returns the Alliance connector name (`TRANSCV` typed, direction `I`).
    #[must_use]
    pub const fn connector_name(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Drain => "drain",
            Self::Source => "source",
            Self::Bulk => "bulk",
        }
    }
}

/// Logical transistor record (`lotrs_list`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogicalTransistor {
    pub(super) name: InternedName,
    pub(super) transistor_type: LogicalTransistorType,
    pub(super) geometry: LogicalTransistorGeometry,
    pub(super) signals: LogicalTransistorSignals,
    pub(super) user: UserData,
}

impl LogicalTransistor {
    /// Returns the canonical instance name (`TRNAME`).
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Returns the transistor type.
    #[must_use]
    pub const fn get_type(&self) -> LogicalTransistorType {
        self.transistor_type
    }

    /// Returns the placement and geometry values.
    #[must_use]
    pub const fn get_geometry(&self) -> LogicalTransistorGeometry {
        self.geometry
    }

    /// Returns all connector signals.
    #[must_use]
    pub const fn get_signals(&self) -> LogicalTransistorSignals {
        self.signals
    }

    /// Returns the signal of one connector; only the bulk can be unconnected.
    #[must_use]
    pub const fn get_signal(&self, terminal: LogicalTransistorTerminal) -> Option<LogicalSignalId> {
        match terminal {
            LogicalTransistorTerminal::Grid => Some(self.signals.grid),
            LogicalTransistorTerminal::Drain => Some(self.signals.drain),
            LogicalTransistorTerminal::Source => Some(self.signals.source),
            LogicalTransistorTerminal::Bulk => self.signals.bulk,
        }
    }
}

/// Kind of analog two-terminal element (`locap`, `lores`, `loself`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogicalPassiveKind {
    /// A capacitor (`locap_list`).
    Capacitor,
    /// A resistor (`lores_list`).
    Resistor,
    /// An inductor (`loself_list`).
    Inductor,
}

impl LogicalPassiveKind {
    /// Returns the connector type character used by Alliance (`TRANSCV2`/`3`/`4`).
    #[must_use]
    pub const fn connector_type_code(self) -> char {
        match self {
            Self::Capacitor => 'P',
            Self::Resistor => 'R',
            Self::Inductor => 'L',
        }
    }
}

/// Technology type of a passive element (`CAPMIM`, `CAPPNWELL`, `RESMIM`, `SELFMIM`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogicalPassiveType {
    /// Metal-inter-metal; valid for every kind.
    Mim,
    /// Poly-NWell; valid for capacitors only.
    PolyNWell,
}

impl LogicalPassiveType {
    /// Converts an Alliance type code (`0` or `1`).
    #[must_use]
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Mim),
            1 => Some(Self::PolyNWell),
            _ => None,
        }
    }

    /// Returns the Alliance type code.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Mim => 0,
            Self::PolyNWell => 1,
        }
    }
}

/// Terminal of a two-terminal passive element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogicalPassiveTerminal {
    /// `tplate`, `rcon1` or `scon1`.
    First,
    /// `bplate`, `rcon2` or `scon2`.
    Second,
}

impl LogicalPassiveTerminal {
    /// Returns the Alliance connector name for an element kind.
    #[must_use]
    pub const fn connector_name(self, kind: LogicalPassiveKind) -> &'static str {
        match (kind, self) {
            (LogicalPassiveKind::Capacitor, Self::First) => "tplate",
            (LogicalPassiveKind::Capacitor, Self::Second) => "bplate",
            (LogicalPassiveKind::Resistor, Self::First) => "rcon1",
            (LogicalPassiveKind::Resistor, Self::Second) => "rcon2",
            (LogicalPassiveKind::Inductor, Self::First) => "scon1",
            (LogicalPassiveKind::Inductor, Self::Second) => "scon2",
        }
    }
}

/// Creation parameters of a capacitor, resistor, or inductor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogicalPassiveParams {
    /// Element kind.
    pub kind: LogicalPassiveKind,
    /// Technology type.
    pub passive_type: LogicalPassiveType,
    /// Capacitance (fF), resistance (ohms) or inductance (H).
    pub value: f64,
    /// Signal on the first terminal.
    pub first: LogicalSignalId,
    /// Signal on the second terminal.
    pub second: LogicalSignalId,
}

/// Logical capacitor, resistor, or inductor record.
#[derive(Clone, Debug, PartialEq)]
pub struct LogicalPassive {
    pub(super) name: InternedName,
    pub(super) params: LogicalPassiveParams,
    pub(super) user: UserData,
}

impl LogicalPassive {
    /// Returns the canonical instance name.
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Returns the element kind.
    #[must_use]
    pub const fn get_kind(&self) -> LogicalPassiveKind {
        self.params.kind
    }

    /// Returns the technology type.
    #[must_use]
    pub const fn get_type(&self) -> LogicalPassiveType {
        self.params.passive_type
    }

    /// Returns the capacitance, resistance or inductance value.
    #[must_use]
    pub const fn get_value(&self) -> f64 {
        self.params.value
    }

    /// Returns the signal on a terminal.
    #[must_use]
    pub const fn get_signal(&self, terminal: LogicalPassiveTerminal) -> LogicalSignalId {
        match terminal {
            LogicalPassiveTerminal::First => self.params.first,
            LogicalPassiveTerminal::Second => self.params.second,
        }
    }
}

impl LogicalFigure {
    // The figure is validated before its signals so that one lookup serves both checks.
    pub(super) fn check_signals(
        &self,
        signals: impl IntoIterator<Item = LogicalSignalId>,
    ) -> Result<(), LogicalError> {
        for signal in signals {
            let live = signal.database == self.id.database
                && signal.figure_index == self.id.index
                && self.signals.get(signal.index).is_some_and(Option::is_some);
            if !live {
                return Err(LogicalError::InvalidSignal);
            }
        }
        Ok(())
    }

    // Alliance scans newest first, so the first match is the newest element.
    fn find_transistor(&self, name: &str) -> Option<usize> {
        self.transistors
            .iter()
            .enumerate()
            .rev()
            .find(|(_, item)| item.as_ref().is_some_and(|item| item.name.as_ref() == name))
            .map(|(slot, _)| slot)
    }

    fn find_passive(&self, kind: LogicalPassiveKind, name: &str) -> Option<usize> {
        self.passives
            .iter()
            .enumerate()
            .rev()
            .find(|(_, item)| {
                item.as_ref()
                    .is_some_and(|item| item.params.kind == kind && item.name.as_ref() == name)
            })
            .map(|(slot, _)| slot)
    }
}

impl LogicalDatabase {
    /// Adds a transistor (`addlotrs`); like Alliance it does not check name uniqueness.
    ///
    /// # Errors
    /// Returns [`LogicalError::EmptyName`], [`LogicalError::InvalidSignal`] when a signal
    /// is foreign, stale, or belongs to another figure, or [`LogicalError::InvalidFigure`].
    pub fn create_transistor(
        &mut self,
        figure_id: LogicalFigureId,
        name: &str,
        transistor_type: LogicalTransistorType,
        geometry: LogicalTransistorGeometry,
        signals: LogicalTransistorSignals,
    ) -> Result<LogicalTransistorId, LogicalError> {
        let canonical = canonical_name(name)?;
        let figure_mut = self.get_figure_mut(figure_id)?;
        figure_mut.check_signals(signals.iter())?;
        let slot = figure_mut.transistors.len();
        figure_mut.transistors.push(Some(LogicalTransistor {
            name: canonical,
            transistor_type,
            geometry,
            signals,
            user: UserData::new(),
        }));
        Ok(figure_mut.transistor_handle(slot))
    }

    /// Returns a transistor associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidTransistor`] for a foreign or stale handle.
    pub fn get_transistor(
        &self,
        id: LogicalTransistorId,
    ) -> Result<&LogicalTransistor, LogicalError> {
        self.element_ref(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidTransistor,
            |figure| &figure.transistors,
        )
    }

    /// Looks up the newest transistor with a name (`getlotrs`).
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale figure handle.
    pub fn get_transistor_by_name(
        &self,
        figure_id: LogicalFigureId,
        name: &str,
    ) -> Result<Option<LogicalTransistorId>, LogicalError> {
        let figure = self.get_figure(figure_id)?;
        Ok(
            with_canonical(name, |canonical| figure.find_transistor(canonical))
                .map(|slot| figure.transistor_handle(slot)),
        )
    }

    /// Adds a capacitor, resistor, or inductor (`addlocap`, `addlores`, `addloself`);
    /// like Alliance it does not check name uniqueness.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidPassiveType`] for a Poly-NWell resistor or inductor,
    /// [`LogicalError::EmptyName`], [`LogicalError::InvalidSignal`], or
    /// [`LogicalError::InvalidFigure`].
    pub fn create_passive(
        &mut self,
        figure_id: LogicalFigureId,
        name: &str,
        params: LogicalPassiveParams,
    ) -> Result<LogicalPassiveId, LogicalError> {
        if params.passive_type == LogicalPassiveType::PolyNWell
            && params.kind != LogicalPassiveKind::Capacitor
        {
            return Err(LogicalError::InvalidPassiveType);
        }
        let canonical = canonical_name(name)?;
        let figure_mut = self.get_figure_mut(figure_id)?;
        figure_mut.check_signals([params.first, params.second])?;
        let slot = figure_mut.passives.len();
        figure_mut.passives.push(Some(LogicalPassive {
            name: canonical,
            params,
            user: UserData::new(),
        }));
        Ok(figure_mut.passive_handle(slot))
    }

    /// Returns a capacitor, resistor, or inductor associated with a handle.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidPassive`] for a foreign or stale handle.
    pub fn get_passive(&self, id: LogicalPassiveId) -> Result<&LogicalPassive, LogicalError> {
        self.element_ref(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidPassive,
            |figure| &figure.passives,
        )
    }

    /// Looks up the newest element of a kind with a name.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale figure handle.
    pub fn get_passive_by_name(
        &self,
        figure_id: LogicalFigureId,
        kind: LogicalPassiveKind,
        name: &str,
    ) -> Result<Option<LogicalPassiveId>, LogicalError> {
        let figure = self.get_figure(figure_id)?;
        Ok(
            with_canonical(name, |canonical| figure.find_passive(kind, canonical))
                .map(|slot| figure.passive_handle(slot)),
        )
    }

    /// Changes the capacitance, resistance or inductance of an element.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidPassive`] for a foreign or stale handle.
    pub fn set_passive_value(
        &mut self,
        id: LogicalPassiveId,
        value: f64,
    ) -> Result<(), LogicalError> {
        self.passive_mut(id)?.params.value = value;
        Ok(())
    }
}
