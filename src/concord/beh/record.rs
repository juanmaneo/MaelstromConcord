use crate::concord::abl::Expression;
use crate::concord::bdd::Index;
use crate::concord::mbk::util::{InternedName, namealloc};

use super::list::{BehList, BehRecord};
use super::{ASSIGN_INERTIAL, TIME_PS};

/// A BEH port (`struct bepor`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehPort {
    /// Process-interned (lower-case) port name.
    pub name: InternedName,
    /// Direction character (`beh_addbepor`'s `DIRECTION`).
    pub direction: char,
    /// Type character (`beh_addbepor`'s `TYPE`).
    pub kind: char,
}

impl BehPort {
    /// Creates a port with a process-interned `namealloc` name.
    #[must_use]
    pub fn new(name: &str, direction: char, kind: char) -> Self {
        Self {
            name: namealloc(name),
            direction,
            kind,
        }
    }
}

impl BehRecord for BehPort {
    fn name(&self) -> &str {
        &self.name
    }
}

/// A guarded expression driver (`struct biabl`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehDriver {
    /// Label, kept as given: upstream does not intern it.
    pub label: Option<String>,
    /// Guard expression.
    pub condition: Option<Expression>,
    /// Driven value expression.
    pub value: Option<Expression>,
    /// Assignment delay.
    pub time: u32,
    /// Assignment kind, [`ASSIGN_INERTIAL`] by default.
    pub flag: u8,
}

impl BehDriver {
    /// Creates a driver with a zero delay and the inertial flag.
    #[must_use]
    pub fn new(
        label: Option<&str>,
        condition: Option<Expression>,
        value: Option<Expression>,
    ) -> Self {
        Self {
            label: label.map(str::to_owned),
            condition,
            value,
            time: 0,
            flag: ASSIGN_INERTIAL,
        }
    }
}

/// A BDD-node driver (`struct binode`); BDD nodes are opaque handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehNodeDriver {
    /// Guard node.
    pub condition: Option<Index>,
    /// Value node.
    pub value: Option<Index>,
    /// Assignment delay.
    pub time: u32,
    /// Assignment kind, [`ASSIGN_INERTIAL`] by default.
    pub flag: u8,
}

impl BehNodeDriver {
    /// Creates a node driver with a zero delay and the inertial flag.
    #[must_use]
    pub const fn new(condition: Option<Index>, value: Option<Index>) -> Self {
        Self {
            condition,
            value,
            time: 0,
            flag: ASSIGN_INERTIAL,
        }
    }
}

/// A named assigned expression: the shared shape of `struct beout` and
/// `struct beaux`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehSignal {
    /// Process-interned (lower-case) signal name.
    pub name: InternedName,
    /// Assigned expression.
    pub expression: Option<Expression>,
    /// Assigned BDD node.
    pub node: Option<Index>,
    /// Assignment delay.
    pub time: u32,
    /// Assignment kind, [`ASSIGN_INERTIAL`] by default.
    pub flag: u8,
}

/// An output port assignment (`struct beout`).
pub type BehOutput = BehSignal;
/// An internal signal assignment (`struct beaux`); also used for delayed signals.
pub type BehAux = BehSignal;

impl BehSignal {
    /// Creates a signal with a process-interned `namealloc` name.
    #[must_use]
    pub fn new(name: &str, expression: Option<Expression>, node: Option<Index>) -> Self {
        Self {
            name: namealloc(name),
            expression,
            node,
            time: 0,
            flag: ASSIGN_INERTIAL,
        }
    }
}

impl BehRecord for BehSignal {
    fn name(&self) -> &str {
        &self.name
    }
}

/// A bus (`struct bebus`); `struct bebux` shares its shape.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehBus {
    /// Process-interned (lower-case) name.
    pub name: InternedName,
    /// Expression drivers.
    pub drivers: BehList<BehDriver>,
    /// BDD drivers.
    pub node_drivers: BehList<BehNodeDriver>,
    /// Type character.
    pub kind: char,
}

/// A bus with auxiliary drivers (`struct bebux`), shaped like [`BehBus`].
pub type BehBux = BehBus;

impl BehBus {
    /// Creates a bus with a process-interned `namealloc` name.
    #[must_use]
    pub fn new(
        name: &str,
        drivers: BehList<BehDriver>,
        node_drivers: BehList<BehNodeDriver>,
        kind: char,
    ) -> Self {
        Self {
            name: namealloc(name),
            drivers,
            node_drivers,
            kind,
        }
    }
}

impl BehRecord for BehBus {
    fn name(&self) -> &str {
        &self.name
    }
}

/// A register (`struct bereg`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehRegister {
    /// Process-interned (lower-case) name.
    pub name: InternedName,
    /// Expression drivers.
    pub drivers: BehList<BehDriver>,
    /// BDD drivers.
    pub node_drivers: BehList<BehNodeDriver>,
}

impl BehRegister {
    /// Creates a register with a process-interned `namealloc` name.
    #[must_use]
    pub fn new(
        name: &str,
        drivers: BehList<BehDriver>,
        node_drivers: BehList<BehNodeDriver>,
    ) -> Self {
        Self {
            name: namealloc(name),
            drivers,
            node_drivers,
        }
    }
}

impl BehRecord for BehRegister {
    fn name(&self) -> &str {
        &self.name
    }
}

/// An assertion message (`struct bemsg`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehMessage {
    /// Process-interned (lower-case) label.
    pub label: InternedName,
    /// Message text, kept as given: upstream does not intern it.
    pub message: String,
    /// Assertion expression.
    pub expression: Option<Expression>,
    /// Assertion BDD node.
    pub node: Option<Index>,
    /// Severity character.
    pub level: char,
}

impl BehMessage {
    /// Creates a message with a process-interned `namealloc` label.
    #[must_use]
    pub fn new(
        label: &str,
        level: char,
        message: &str,
        expression: Option<Expression>,
        node: Option<Index>,
    ) -> Self {
        Self {
            label: namealloc(label),
            message: message.to_owned(),
            expression,
            node,
            level,
        }
    }
}

impl BehRecord for BehMessage {
    fn name(&self) -> &str {
        &self.label
    }
}

/// A figure input with its dependency back-references (`struct berin`).
///
/// Each `*_refs` vector holds names of the figure objects that use the input.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehInput {
    /// Process-interned (lower-case) input name.
    pub name: InternedName,
    /// Outputs using this input (`OUT_REF`).
    pub output_refs: Vec<String>,
    /// Buses using this input (`BUS_REF`).
    pub bus_refs: Vec<String>,
    /// Auxiliary signals using this input (`AUX_REF`).
    pub aux_refs: Vec<String>,
    /// Registers using this input (`REG_REF`).
    pub register_refs: Vec<String>,
    /// Bus auxiliaries using this input (`BUX_REF`).
    pub bux_refs: Vec<String>,
    /// Messages using this input (`MSG_REF`).
    pub message_refs: Vec<String>,
    /// Delayed signals using this input (`DLY_REF`).
    pub delayed_refs: Vec<String>,
}

impl BehInput {
    /// Creates an input without any reference and with a process-interned name.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: namealloc(name),
            output_refs: Vec::new(),
            bus_refs: Vec::new(),
            aux_refs: Vec::new(),
            register_refs: Vec::new(),
            bux_refs: Vec::new(),
            message_refs: Vec::new(),
            delayed_refs: Vec::new(),
        }
    }
}

impl BehRecord for BehInput {
    fn name(&self) -> &str {
        &self.name
    }
}

/// A VHDL generic (`struct begen`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehGeneric {
    /// Process-interned (lower-case) generic name.
    pub name: InternedName,
    /// Process-interned (lower-case) type name.
    pub type_name: InternedName,
    /// Opaque value bytes (`void *VALUE` upstream).
    pub value: Option<Vec<u8>>,
}

impl BehGeneric {
    /// Creates a generic with process-interned name and type.
    #[must_use]
    pub fn new(name: &str, type_name: &str, value: Option<Vec<u8>>) -> Self {
        Self {
            name: namealloc(name),
            type_name: namealloc(type_name),
            value,
        }
    }
}

impl BehRecord for BehGeneric {
    fn name(&self) -> &str {
        &self.name
    }
}

/// A general expression tree node (`struct begex`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehGex {
    /// Operand nodes; empty for a terminal.
    pub operands: Vec<BehGex>,
    /// Terminal number.
    pub term: u32,
    /// Operator or terminal type.
    pub kind: u16,
}

impl BehGex {
    /// Creates an expression node.
    #[must_use]
    pub const fn new(operands: Vec<Self>, term: u32, kind: u16) -> Self {
        Self {
            operands,
            term,
            kind,
        }
    }
}

/// A derivative entry (`struct beder`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehDerivative {
    /// Index of the variable the node derives by.
    pub index: i16,
    /// Derivative BDD node.
    pub node: Option<Index>,
}

impl BehDerivative {
    /// Creates a derivative entry (`beh_addbeder`).
    #[must_use]
    pub const fn new(node: Option<Index>, index: i16) -> Self {
        Self { index, node }
    }
}

impl BehList<BehDerivative> {
    /// Removes and returns the first derivative with this index (`beh_rmvbeder`).
    ///
    /// Upstream searches with a sentinel whose index is zero, so index zero is
    /// undefined behavior there; this port simply matches a real zero index.
    pub fn remove_index(&mut self, index: i16) -> Option<BehDerivative> {
        let position = self
            .as_slice()
            .iter()
            .position(|derivative| derivative.index == index)?;
        self.delete(position)
    }
}

/// A bundle of BDD, general-expression and derivative data (`struct bequad`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehQuad {
    /// BDD node.
    pub bdd: Option<Index>,
    /// General expression.
    pub gex: Option<BehGex>,
    /// Variable names (`VARLIST` chain).
    pub variables: Vec<String>,
    /// Derivatives.
    pub derivatives: BehList<BehDerivative>,
    /// Opaque user bytes, empty after creation.
    pub user: Option<Vec<u8>>,
}

impl BehQuad {
    /// Creates a standalone quad with no user data (`beh_addbequad`).
    #[must_use]
    pub const fn new(
        bdd: Option<Index>,
        gex: Option<BehGex>,
        variables: Vec<String>,
        derivatives: BehList<BehDerivative>,
    ) -> Self {
        Self {
            bdd,
            gex,
            variables,
            derivatives,
            user: None,
        }
    }
}

/// A behavioral figure (`struct befig`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehFigure {
    /// Process-interned (lower-case) figure name.
    pub name: InternedName,
    /// Registers (`BEREG`).
    pub registers: BehList<BehRegister>,
    /// Assertion messages (`BEMSG`).
    pub messages: BehList<BehMessage>,
    /// Inputs (`BERIN`).
    pub inputs: BehList<BehInput>,
    /// Outputs (`BEOUT`).
    pub outputs: BehList<BehOutput>,
    /// Buses (`BEBUS`).
    pub buses: BehList<BehBus>,
    /// Auxiliary signals (`BEAUX`).
    pub auxiliaries: BehList<BehAux>,
    /// Delayed signals (`BEDLY`).
    pub delayed: BehList<BehAux>,
    /// Bus auxiliaries (`BEBUX`).
    pub bux: BehList<BehBux>,
    /// Ports (`BEPOR`).
    pub ports: BehList<BehPort>,
    /// Generics (`BEGEN`).
    pub generics: BehList<BehGeneric>,
    /// Whether the description is erroneous (`ERRFLG`).
    pub error_flag: bool,
    /// Description type (`TYPE`), zero after creation.
    pub description_type: u8,
    /// Figure flags (`FLAG`), zero after creation.
    pub flags: u8,
    /// Time unit, one of the `TIME_*` constants.
    pub time_unit: u8,
    /// Time step.
    pub time_step: u32,
}

impl BehFigure {
    /// Creates an empty figure with the default picosecond unit and step one
    /// (`beh_addbefig` with default time globals).
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: namealloc(name),
            registers: BehList::new(),
            messages: BehList::new(),
            inputs: BehList::new(),
            outputs: BehList::new(),
            buses: BehList::new(),
            auxiliaries: BehList::new(),
            delayed: BehList::new(),
            bux: BehList::new(),
            ports: BehList::new(),
            generics: BehList::new(),
            error_flag: false,
            description_type: 0,
            flags: 0,
            time_unit: TIME_PS,
            time_step: 1,
        }
    }

    /// Returns the value of the generic with this exact name (`beh_getgenval`).
    ///
    /// `None` covers both a missing generic and a generic without value, like
    /// the `NULL` upstream returns in both cases.
    #[must_use]
    pub fn generic_value(&self, name: &str) -> Option<&[u8]> {
        self.generics.find(name)?.value.as_deref()
    }
}

impl BehRecord for BehFigure {
    fn name(&self) -> &str {
        &self.name
    }
}

/// An owned replacement for the `BEH_HEADFIG` list and the `BEH_TIMEUNIT` /
/// `BEH_TIMESTEP` globals.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BehLibrary {
    /// Figures, most recently added first.
    pub figures: BehList<BehFigure>,
    /// Time unit given to new figures (`BEH_TIMEUNIT`).
    pub time_unit: u8,
    /// Time step given to new figures (`BEH_TIMESTEP`).
    pub time_step: u32,
}

impl Default for BehLibrary {
    fn default() -> Self {
        Self::new()
    }
}

impl BehLibrary {
    /// Creates an empty library with the picosecond unit and step one.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            figures: BehList::new(),
            time_unit: TIME_PS,
            time_step: 1,
        }
    }

    /// Adds an empty figure at the head of the list (`beh_addbefig`), using the
    /// library time settings.
    pub fn add_figure(&mut self, name: &str) {
        let mut figure = BehFigure::new(name);
        figure.time_unit = self.time_unit;
        figure.time_step = self.time_step;
        self.figures.add(figure);
    }
}
