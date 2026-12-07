//! Behavioral-figure algorithms of the Alliance `abt` package: expression
//! release (`beh_freabl`), dependency collection (`beh_depend`) and
//! auxiliary-signal elimination (`beh_delauxabl`).
//!
//! The upstream code keeps its working state in process-global hash tables and
//! terminates the process on errors. Here the working state is local to each
//! call and errors are typed values.

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::concord::abl::{Expression, Operator};
use crate::concord::beh::{BehAux, BehDriver, BehFigure, BehList};
use crate::concord::bhl::terminal_names;
use crate::concord::mbk::util::lowercase;

/// Header files installed by the upstream Alliance `abt` package.
pub const UPSTREAM_HEADERS: &[&str] = &["abt.h"];

/// A failed ABT operation.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AbtError {
    /// A record that needs an expression has none (`BHL_EXPR_NULL_ERROR`).
    NullExpression,
    /// An auxiliary signal depends on itself (`BHL_EXPR_LOOP_ERROR`).
    CombinatoryLoop {
        /// The auxiliary signal found again while it was being expanded.
        name: String,
    },
    /// An atom is neither a constant, an input nor an auxiliary signal
    /// (`BHL_UNKNOWN_ATOM_ERROR`).
    UnknownAtom {
        /// The unresolved name.
        name: String,
    },
    /// A STABLE operation without an atom as first operand
    /// (`BHL_ILLEGAL_STABLE_ERROR`).
    IllegalStable,
    /// An operator applied to the wrong number of operands
    /// (`BHL_OPERATOR_ERROR`).
    Operator {
        /// The misused operator.
        operator: Operator,
    },
}

impl fmt::Display for AbtError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NullExpression => formatter.write_str("empty expression"),
            Self::CombinatoryLoop { name } => write!(formatter, "combinatory loop on `{name}`"),
            Self::UnknownAtom { name } => write!(formatter, "unknown atom `{name}`"),
            Self::IllegalStable => formatter.write_str("illegal use of the STABLE attribute"),
            Self::Operator { operator } => {
                write!(formatter, "wrong operand count for `{}`", operator.name())
            }
        }
    }
}

impl std::error::Error for AbtError {}

fn release_drivers(drivers: &mut BehList<BehDriver>) {
    for driver in drivers.iter_mut() {
        driver.condition = None;
        driver.value = None;
    }
}

/// Drops every ABL expression attached to the figure (`beh_freabl`).
///
/// Ownership already frees expressions on drop; this clears them in place, in
/// the upstream order (auxiliaries, delayed signals, messages, outputs, bus
/// drivers, BUX drivers, register drivers), and keeps the records.
pub fn free_expressions(figure: &mut BehFigure) {
    for aux in figure.auxiliaries.iter_mut() {
        aux.expression = None;
    }
    for delayed in figure.delayed.iter_mut() {
        delayed.expression = None;
    }
    for message in figure.messages.iter_mut() {
        message.expression = None;
    }
    for output in figure.outputs.iter_mut() {
        output.expression = None;
    }
    for bus in figure.buses.iter_mut() {
        release_drivers(&mut bus.drivers);
    }
    for bux in figure.bux.iter_mut() {
        release_drivers(&mut bux.drivers);
    }
    for register in figure.registers.iter_mut() {
        release_drivers(&mut register.drivers);
    }
}

fn collect_terminals(
    figure: &BehFigure,
    expression: Option<&Expression>,
    unresolved: &mut Vec<String>,
) -> Result<(), AbtError> {
    let expression = expression.ok_or(AbtError::NullExpression)?;
    let names = terminal_names(expression).map_err(|_| AbtError::IllegalStable)?;
    for name in names {
        if figure.inputs.find(&name).is_none() {
            unresolved.push(name);
        }
    }
    Ok(())
}

fn collect_driver_terminals(
    figure: &BehFigure,
    drivers: &BehList<BehDriver>,
    unresolved: &mut Vec<String>,
) -> Result<(), AbtError> {
    for driver in drivers {
        collect_terminals(figure, driver.value.as_ref(), unresolved)?;
        collect_terminals(figure, driver.condition.as_ref(), unresolved)?;
    }
    Ok(())
}

/// Checks the terminals of every expression of a figure against its inputs
/// (`beh_depend`) and returns the terminal names that are not inputs.
///
/// Upstream also tries to fill the `*_REF` lists of the inputs, but its helper
/// `beh_expdepend` always returns an empty list, so those lists are never
/// populated; the only effect of the C function is a `beh_error(3, name)`
/// diagnostic per unresolved terminal. This port reports those names (in
/// upstream traversal order, duplicates kept; see
/// [`error_message`](crate::concord::beh::diagnostic::error_message) for the
/// text) and leaves the figure untouched. A figure whose `error_flag` is set
/// yields no names, like upstream.
///
/// The traversal order is: auxiliaries, delayed signals, outputs, buses, BUX,
/// registers, messages; drivers are read value first, then condition.
///
/// # Errors
///
/// Returns [`AbtError::NullExpression`] when a record has no expression and
/// [`AbtError::IllegalStable`] when a STABLE operation has no single atom
/// operand.
pub fn depend(figure: &BehFigure) -> Result<Vec<String>, AbtError> {
    let mut unresolved = Vec::new();
    if figure.error_flag {
        return Ok(unresolved);
    }
    for aux in &figure.auxiliaries {
        collect_terminals(figure, aux.expression.as_ref(), &mut unresolved)?;
    }
    for delayed in &figure.delayed {
        collect_terminals(figure, delayed.expression.as_ref(), &mut unresolved)?;
    }
    for output in &figure.outputs {
        collect_terminals(figure, output.expression.as_ref(), &mut unresolved)?;
    }
    for bus in &figure.buses {
        collect_driver_terminals(figure, &bus.drivers, &mut unresolved)?;
    }
    for bux in &figure.bux {
        collect_driver_terminals(figure, &bux.drivers, &mut unresolved)?;
    }
    for register in &figure.registers {
        collect_driver_terminals(figure, &register.drivers, &mut unresolved)?;
    }
    for message in &figure.messages {
        collect_terminals(figure, message.expression.as_ref(), &mut unresolved)?;
    }
    Ok(unresolved)
}

fn is_constant(name: &str) -> bool {
    matches!(name, "'0'" | "'1'" | "'d'")
}

/// The working state of one `beh_delauxabl` run.
struct Resolver<'figure> {
    inputs: HashSet<&'figure str>,
    auxiliaries: &'figure [BehAux],
    // Names being expanded, to detect loops.
    stack: Vec<String>,
    // Expanded auxiliary expressions, so shared signals are expanded once.
    expanded: HashMap<String, Expression>,
}

impl<'figure> Resolver<'figure> {
    fn rewrite(
        &mut self,
        name: Option<&str>,
        slot: &mut Option<Expression>,
    ) -> Result<(), AbtError> {
        let resolved = self.resolve_named(name, slot.as_ref())?;
        *slot = Some(resolved);
        Ok(())
    }

    fn rewrite_drivers(
        &mut self,
        condition_name: Option<&str>,
        value_name: Option<&str>,
        drivers: &mut BehList<BehDriver>,
    ) -> Result<(), AbtError> {
        for driver in drivers.iter_mut() {
            self.rewrite(condition_name, &mut driver.condition)?;
            self.rewrite(value_name, &mut driver.value)?;
        }
        Ok(())
    }

    fn resolve_named(
        &mut self,
        name: Option<&str>,
        expression: Option<&Expression>,
    ) -> Result<Expression, AbtError> {
        let depth = self.stack.len();
        if let Some(label) = name {
            self.stack.push(label.to_owned());
        }
        let resolved = self.resolve(expression.ok_or(AbtError::NullExpression)?)?;
        self.stack.truncate(depth);
        Ok(resolved)
    }

    fn resolve_atom(&mut self, name: &str) -> Result<Expression, AbtError> {
        if is_constant(name) || self.inputs.contains(name) {
            return Ok(Expression::atom(name));
        }
        // Copy the slice reference so the borrow does not tie up `self`.
        let auxiliaries = self.auxiliaries;
        let aux = auxiliaries
            .iter()
            .find(|candidate| candidate.name.as_ref() == name)
            .ok_or_else(|| AbtError::UnknownAtom {
                name: name.to_owned(),
            })?;
        if self.stack.iter().any(|active| active == name) {
            return Err(AbtError::CombinatoryLoop {
                name: name.to_owned(),
            });
        }
        if let Some(known) = self.expanded.get(name) {
            return Ok(known.clone());
        }
        let resolved = self.resolve_named(Some(&aux.name), aux.expression.as_ref())?;
        self.expanded.insert(aux.name.to_string(), resolved.clone());
        Ok(resolved)
    }

    // Upstream only checks the two input names and keeps the expression as is.
    fn check_stable(&self, operands: &[Expression]) -> Result<(), AbtError> {
        let Some(Expression::Atom(atom)) = operands.first() else {
            return Err(AbtError::IllegalStable);
        };
        if !self.inputs.contains(atom.as_str()) {
            return Err(AbtError::UnknownAtom { name: atom.clone() });
        }
        let delayed = lowercase(&format!("{atom}'delayed"));
        if !self.inputs.contains(delayed.as_str()) {
            return Err(AbtError::UnknownAtom { name: delayed });
        }
        Ok(())
    }

    fn resolve(&mut self, expression: &Expression) -> Result<Expression, AbtError> {
        match expression {
            Expression::Atom(name) => self.resolve_atom(name),
            Expression::Operation { operator, operands } => {
                self.resolve_operation(expression, *operator, operands)
            }
        }
    }

    fn resolve_operation(
        &mut self,
        expression: &Expression,
        operator: Operator,
        operands: &[Expression],
    ) -> Result<Expression, AbtError> {
        match operator {
            Operator::Not => {
                let [operand] = operands else {
                    return Err(AbtError::Operator { operator });
                };
                Ok(Expression::Operation {
                    operator,
                    operands: vec![self.resolve(operand)?],
                })
            }
            Operator::Stable => {
                self.check_stable(operands)?;
                Ok(expression.clone())
            }
            _ => {
                if operator.is_unary() || operands.len() < 2 {
                    return Err(AbtError::Operator { operator });
                }
                let resolved = operands
                    .iter()
                    .map(|operand| self.resolve(operand))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Expression::Operation {
                    operator,
                    operands: resolved,
                })
            }
        }
    }
}

/// Substitutes the auxiliary signals of a figure into every other expression,
/// then removes them (`beh_delauxabl`).
///
/// Each auxiliary signal removes the first input of the same name from the
/// figure, then every atom naming an auxiliary signal is replaced by its
/// expanded expression in the auxiliary signals, delayed signals, messages,
/// outputs, buses, BUX and registers; finally `auxiliaries` is emptied. Atoms
/// that are constants (`'0'`, `'1'`, `'d'`) or inputs are kept, and STABLE
/// operations are only checked (both the operand and its `'delayed` input must
/// exist). When several auxiliary signals share a name the first one wins.
///
/// The upstream function exits the process on the first error and leaves the
/// figure half rewritten; this one leaves the figure unchanged on error.
///
/// # Errors
///
/// Returns [`AbtError::NullExpression`] for a missing expression,
/// [`AbtError::UnknownAtom`] for an atom that is neither constant, input nor
/// auxiliary signal (or a STABLE operand without its `'delayed` input),
/// [`AbtError::CombinatoryLoop`] for a self-dependent auxiliary signal,
/// [`AbtError::IllegalStable`] for a STABLE operation without an atom operand
/// and [`AbtError::Operator`] for an operator with the wrong operand count.
pub fn remove_auxiliaries(figure: &mut BehFigure) -> Result<(), AbtError> {
    // Work on a copy so an error does not leave the figure half rewritten.
    let mut staged = figure.clone();
    let mut remaining: Vec<&str> = figure
        .inputs
        .iter()
        .map(|input| input.name.as_ref())
        .collect();
    for aux in &figure.auxiliaries {
        // `remaining` and `staged.inputs` share the same order, so one
        // position serves both.
        if let Some(position) = remaining.iter().position(|name| *name == aux.name.as_ref()) {
            remaining.remove(position);
            staged.inputs.delete(position);
        }
    }
    let mut resolver = Resolver {
        inputs: remaining.into_iter().collect(),
        auxiliaries: figure.auxiliaries.as_slice(),
        stack: Vec::new(),
        expanded: HashMap::new(),
    };
    for aux in &figure.auxiliaries {
        if !resolver.expanded.contains_key(aux.name.as_ref()) {
            let resolved = resolver.resolve_named(Some(&aux.name), aux.expression.as_ref())?;
            resolver.expanded.insert(aux.name.to_string(), resolved);
        }
    }
    for delayed in staged.delayed.iter_mut() {
        resolver.rewrite(Some(&delayed.name), &mut delayed.expression)?;
    }
    for message in staged.messages.iter_mut() {
        resolver.rewrite(None, &mut message.expression)?;
    }
    for output in staged.outputs.iter_mut() {
        resolver.rewrite(Some(&output.name), &mut output.expression)?;
    }
    for bus in staged.buses.iter_mut() {
        resolver.rewrite_drivers(None, Some(&bus.name), &mut bus.drivers)?;
    }
    for bux in staged.bux.iter_mut() {
        resolver.rewrite_drivers(None, None, &mut bux.drivers)?;
    }
    for register in staged.registers.iter_mut() {
        resolver.rewrite_drivers(None, None, &mut register.drivers)?;
    }
    staged.auxiliaries.clear();
    *figure = staged;
    Ok(())
}
