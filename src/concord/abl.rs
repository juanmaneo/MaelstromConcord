pub const UPSTREAM_HEADERS: &[&str] = &["abl.h"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Operator {
    Or,
    And,
    Xor,
    Not,
    Nor,
    Nand,
    Nxor,
    Stable,
    Af,
    Ag,
    Ax,
    Au,
    Ef,
    Eg,
    Ex,
    Eu,
}

#[derive(Clone, Copy)]
enum BooleanOperator {
    Or,
    And,
    Xor,
    Nor,
    Nand,
    Nxor,
}

impl BooleanOperator {
    const fn operator(self) -> Operator {
        match self {
            Self::Or => Operator::Or,
            Self::And => Operator::And,
            Self::Xor => Operator::Xor,
            Self::Nor => Operator::Nor,
            Self::Nand => Operator::Nand,
            Self::Nxor => Operator::Nxor,
        }
    }
}

impl Operator {
    pub const MAX_OPERATOR: i64 = 16;

    pub const fn from_code(code: i64) -> Option<Self> {
        match code {
            0 => Some(Self::Or),
            1 => Some(Self::And),
            2 => Some(Self::Xor),
            3 => Some(Self::Not),
            4 => Some(Self::Nor),
            5 => Some(Self::Nand),
            6 => Some(Self::Nxor),
            7 => Some(Self::Stable),
            8 => Some(Self::Af),
            9 => Some(Self::Ag),
            10 => Some(Self::Ax),
            11 => Some(Self::Au),
            12 => Some(Self::Ef),
            13 => Some(Self::Eg),
            14 => Some(Self::Ex),
            15 => Some(Self::Eu),
            _ => None,
        }
    }

    pub const fn code(self) -> i64 {
        match self {
            Self::Or => 0,
            Self::And => 1,
            Self::Xor => 2,
            Self::Not => 3,
            Self::Nor => 4,
            Self::Nand => 5,
            Self::Nxor => 6,
            Self::Stable => 7,
            Self::Af => 8,
            Self::Ag => 9,
            Self::Ax => 10,
            Self::Au => 11,
            Self::Ef => 12,
            Self::Eg => 13,
            Self::Ex => 14,
            Self::Eu => 15,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Or => "or",
            Self::And => "and",
            Self::Xor => "xor",
            Self::Not => "not",
            Self::Nor => "nor",
            Self::Nand => "nand",
            Self::Nxor => "nxor",
            Self::Stable => "stable",
            Self::Af => "af",
            Self::Ag => "ag",
            Self::Ax => "ax",
            Self::Au => "au",
            Self::Ef => "ef",
            Self::Eg => "eg",
            Self::Ex => "ex",
            Self::Eu => "eu",
        }
    }

    pub const fn upper_name(self) -> &'static str {
        match self {
            Self::Or => "OR",
            Self::And => "AND",
            Self::Xor => "XOR",
            Self::Not => "NOT",
            Self::Nor => "NOR",
            Self::Nand => "NAND",
            Self::Nxor => "NXOR",
            Self::Stable => "STABLE",
            Self::Af => "AF",
            Self::Ag => "AG",
            Self::Ax => "AX",
            Self::Au => "AU",
            Self::Ef => "EF",
            Self::Eg => "EG",
            Self::Ex => "EX",
            Self::Eu => "EU",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_uppercase().as_str() {
            "OR" => Some(Self::Or),
            "AND" => Some(Self::And),
            "XOR" => Some(Self::Xor),
            "NOT" => Some(Self::Not),
            "NOR" => Some(Self::Nor),
            "NAND" => Some(Self::Nand),
            "NXOR" => Some(Self::Nxor),
            "STABLE" => Some(Self::Stable),
            "AF" => Some(Self::Af),
            "AG" => Some(Self::Ag),
            "AX" => Some(Self::Ax),
            "AU" => Some(Self::Au),
            "EF" => Some(Self::Ef),
            "EG" => Some(Self::Eg),
            "EX" => Some(Self::Ex),
            "EU" => Some(Self::Eu),
            _ => None,
        }
    }

    pub const fn not_operator(self) -> Option<Self> {
        match self {
            Self::Or => Some(Self::Nor),
            Self::And => Some(Self::Nand),
            Self::Xor => Some(Self::Nxor),
            Self::Nor => Some(Self::Or),
            Self::Nand => Some(Self::And),
            Self::Nxor => Some(Self::Xor),
            Self::Not
            | Self::Stable
            | Self::Af
            | Self::Ag
            | Self::Ax
            | Self::Au
            | Self::Ef
            | Self::Eg
            | Self::Ex
            | Self::Eu => None,
        }
    }

    pub const fn arity(self) -> usize {
        match self {
            Self::Or
            | Self::And
            | Self::Xor
            | Self::Nor
            | Self::Nand
            | Self::Nxor
            | Self::Au
            | Self::Eu => 2,
            Self::Not
            | Self::Stable
            | Self::Af
            | Self::Ag
            | Self::Ax
            | Self::Ef
            | Self::Eg
            | Self::Ex => 1,
        }
    }

    pub const fn is_unary(self) -> bool {
        self.arity() == 1
    }

    pub const fn is_binary(self) -> bool {
        self.arity() == 2
    }

    pub const fn polarity(self) -> Polarity {
        match self {
            Self::Not | Self::Nor | Self::Nand | Self::Nxor => Polarity::Negative,
            Self::Or
            | Self::And
            | Self::Xor
            | Self::Stable
            | Self::Af
            | Self::Ag
            | Self::Ax
            | Self::Au
            | Self::Ef
            | Self::Eg
            | Self::Ex
            | Self::Eu => Polarity::Positive,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Polarity {
    Negative,
    Positive,
}

impl Polarity {
    pub const fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Negative),
            1 => Some(Self::Positive),
            _ => None,
        }
    }

    pub const fn code(self) -> i32 {
        match self {
            Self::Negative => 0,
            Self::Positive => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ViewMode {
    Infix,
    Prefix,
    Postfix,
    Vhdl,
}

impl ViewMode {
    pub const fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Infix),
            1 => Some(Self::Prefix),
            2 => Some(Self::Postfix),
            3 => Some(Self::Vhdl),
            _ => None,
        }
    }

    pub const fn code(self) -> i32 {
        match self {
            Self::Infix => 0,
            Self::Prefix => 1,
            Self::Postfix => 2,
            Self::Vhdl => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SupportType {
    Chain,
    PType,
}

impl SupportType {
    pub const fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Chain),
            1 => Some(Self::PType),
            _ => None,
        }
    }

    pub const fn code(self) -> i32 {
        match self {
            Self::Chain => 0,
            Self::PType => 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expression {
    Atom(String),
    Operation {
        operator: Operator,
        operands: Vec<Self>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpressionError {
    WrongArity {
        operator: Operator,
        expected: usize,
        actual: usize,
    },
    InvalidXorOperator {
        operator: Operator,
    },
    UnsupportedPolarityOperator {
        operator: Operator,
    },
    NotOperation,
}

impl std::fmt::Display for ExpressionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongArity {
                operator,
                expected,
                actual,
            } => write!(
                formatter,
                "operator {} expects {expected} operands, received {actual}",
                operator.name()
            ),
            Self::InvalidXorOperator { operator } => {
                write!(formatter, "operator {} is not XOR or NXOR", operator.name())
            }
            Self::UnsupportedPolarityOperator { operator } => {
                write!(
                    formatter,
                    "operator {} has no polarity complement",
                    operator.name()
                )
            }
            Self::NotOperation => formatter.write_str("atoms cannot contain operands"),
        }
    }
}

impl std::error::Error for ExpressionError {}

impl Expression {
    pub fn atom(atom: impl Into<String>) -> Self {
        Self::Atom(atom.into())
    }

    pub fn zero() -> Self {
        Self::atom("'0'")
    }

    pub fn one() -> Self {
        Self::atom("'1'")
    }

    pub fn dont_care() -> Self {
        Self::atom("'d'")
    }

    pub fn tristate() -> Self {
        Self::atom("'z'")
    }

    pub fn unary(operator: Operator, operand: Self) -> Result<Self, ExpressionError> {
        Self::operation(operator, vec![operand])
    }

    pub fn binary(operator: Operator, first: Self, second: Self) -> Result<Self, ExpressionError> {
        Self::operation(operator, vec![first, second])
    }

    /// Expands an XOR or NXOR operator into its equivalent OR/AND expression tree.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::InvalidXorOperator`] when `operator` is neither XOR nor NXOR.
    pub fn xor_binary(
        operator: Operator,
        left: Self,
        right: Self,
    ) -> Result<Self, ExpressionError> {
        match operator {
            Operator::Xor => Ok(Self::Operation {
                operator: Operator::Or,
                operands: vec![
                    Self::Operation {
                        operator: Operator::And,
                        operands: vec![left.clone().logical_not(), right.clone()],
                    },
                    Self::Operation {
                        operator: Operator::And,
                        operands: vec![left, right.logical_not()],
                    },
                ],
            }),
            Operator::Nxor => Ok(Self::Operation {
                operator: Operator::Or,
                operands: vec![
                    Self::Operation {
                        operator: Operator::And,
                        operands: vec![left.clone().logical_not(), right.clone().logical_not()],
                    },
                    Self::Operation {
                        operator: Operator::And,
                        operands: vec![left, right],
                    },
                ],
            }),
            operator => Err(ExpressionError::InvalidXorOperator { operator }),
        }
    }

    /// Builds a binary expression, flattening nested positive operators of the same kind.
    ///
    /// Negative operators and temporal AU/EU nodes retain their nested structure.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::WrongArity`] when `operator` is not binary.
    pub fn optimized_binary(
        operator: Operator,
        first: Self,
        second: Self,
    ) -> Result<Self, ExpressionError> {
        if !operator.is_binary() {
            return Err(ExpressionError::WrongArity {
                operator,
                expected: 1,
                actual: 2,
            });
        }

        Ok(Self::optimized_binary_valid(operator, first, second))
    }

    /// Negates an expression while simplifying literals, double negation, and operator polarity.
    pub fn optimized_not(expression: Self) -> Self {
        match expression {
            Self::Atom(atom) if atom == "'0'" => Self::one(),
            Self::Atom(atom) if atom == "'1'" => Self::zero(),
            Self::Operation {
                operator: Operator::Not,
                operands,
            } => match operands.as_slice() {
                [operand] => operand.clone(),
                _ => Self::Operation {
                    operator: Operator::Not,
                    operands,
                },
            },
            Self::Operation { operator, operands } => match operator.not_operator() {
                Some(negated) => Self::Operation {
                    operator: negated,
                    operands,
                },
                None => Self::Operation {
                    operator: Operator::Not,
                    operands: vec![Self::Operation { operator, operands }],
                },
            },
            Self::Atom(atom) => Self::Operation {
                operator: Operator::Not,
                operands: vec![Self::Atom(atom)],
            },
        }
    }

    /// Expands XOR or NXOR and applies the optimized binary and negation constructors.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::InvalidXorOperator`] when `operator` is neither XOR nor NXOR.
    pub fn optimized_xor_binary(
        operator: Operator,
        left: Self,
        right: Self,
    ) -> Result<Self, ExpressionError> {
        match operator {
            Operator::Xor => Ok(Self::optimized_xor_binary_valid(left, right)),
            Operator::Nxor => Ok(Self::optimized_nxor_binary_valid(left, right)),
            operator => Err(ExpressionError::InvalidXorOperator { operator }),
        }
    }

    fn optimized_xor_binary_valid(left: Self, right: Self) -> Self {
        let not_left = Self::optimized_not(left.clone());
        let not_right = Self::optimized_not(right.clone());
        let first = Self::optimized_binary_valid(Operator::And, not_left, right.clone());
        let second = Self::optimized_binary_valid(Operator::And, left, not_right);
        Self::optimized_binary_valid(Operator::Or, first, second)
    }

    fn optimized_nxor_binary_valid(left: Self, right: Self) -> Self {
        let not_left = Self::optimized_not(left.clone());
        let not_right = Self::optimized_not(right.clone());
        let first = Self::optimized_binary_valid(Operator::And, not_left, not_right);
        let second = Self::optimized_binary_valid(Operator::And, left, right);
        Self::optimized_binary_valid(Operator::Or, first, second)
    }

    /// Builds a unary expression, simplifying it when the operator is NOT.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::WrongArity`] when `operator` is not unary.
    pub fn optimized_unary(operator: Operator, operand: Self) -> Result<Self, ExpressionError> {
        if !operator.is_unary() {
            return Err(ExpressionError::WrongArity {
                operator,
                expected: 2,
                actual: 1,
            });
        }

        if operator == Operator::Not {
            Ok(Self::optimized_not(operand))
        } else {
            Ok(Self::Operation {
                operator,
                operands: vec![operand],
            })
        }
    }

    fn optimized_binary_valid(operator: Operator, first: Self, second: Self) -> Self {
        if operator.polarity() == Polarity::Negative
            || matches!(operator, Operator::Au | Operator::Eu)
        {
            return Self::Operation {
                operator,
                operands: vec![first, second],
            };
        }

        let mut operands = Vec::new();
        Self::append_optimized_operand(operator, first, &mut operands);
        Self::append_optimized_operand(operator, second, &mut operands);
        Self::Operation { operator, operands }
    }

    fn append_optimized_operand(operator: Operator, operand: Self, operands: &mut Vec<Self>) {
        match operand {
            Self::Operation {
                operator: nested_operator,
                operands: nested_operands,
            } if nested_operator == operator => operands.extend(nested_operands),
            expression => operands.push(expression),
        }
    }

    pub fn operation(operator: Operator, operands: Vec<Self>) -> Result<Self, ExpressionError> {
        let expected = operator.arity();
        if operands.len() != expected {
            return Err(ExpressionError::WrongArity {
                operator,
                expected,
                actual: operands.len(),
            });
        }
        Ok(Self::Operation { operator, operands })
    }

    pub fn logical_not(self) -> Self {
        match self {
            Self::Atom(atom) if atom == "'0'" => Self::one(),
            Self::Atom(atom) if atom == "'1'" => Self::zero(),
            expression => Self::Operation {
                operator: Operator::Not,
                operands: vec![expression],
            },
        }
    }

    /// Rewrites an expression into the requested polarity, pushing negation through boolean
    /// operators where Alliance defines a corresponding operator mapping.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::WrongArity`] for malformed operations and
    /// [`ExpressionError::UnsupportedPolarityOperator`] for binary temporal operators.
    pub fn polarize(&self, polarity: Polarity) -> Result<Self, ExpressionError> {
        match self {
            Self::Atom(_) => Ok(match polarity {
                Polarity::Positive => self.clone(),
                Polarity::Negative => Self::optimized_not(self.clone()),
            }),
            Self::Operation { operator, operands } => match operator {
                Operator::Not => {
                    if operands.len() != 1 {
                        return Err(ExpressionError::WrongArity {
                            operator: *operator,
                            expected: 1,
                            actual: operands.len(),
                        });
                    }

                    operands[0].polarize(match polarity {
                        Polarity::Positive => Polarity::Negative,
                        Polarity::Negative => Polarity::Positive,
                    })
                }
                Operator::Stable
                | Operator::Af
                | Operator::Ag
                | Operator::Ax
                | Operator::Ef
                | Operator::Eg
                | Operator::Ex => {
                    if operands.len() != 1 {
                        return Err(ExpressionError::WrongArity {
                            operator: *operator,
                            expected: 1,
                            actual: operands.len(),
                        });
                    }

                    let positive = Self::Operation {
                        operator: *operator,
                        operands: vec![operands[0].polarize(Polarity::Positive)?],
                    };
                    Ok(match polarity {
                        Polarity::Positive => positive,
                        Polarity::Negative => Self::optimized_not(positive),
                    })
                }
                Operator::Au | Operator::Eu => {
                    if operands.len() != 2 {
                        return Err(ExpressionError::WrongArity {
                            operator: *operator,
                            expected: 2,
                            actual: operands.len(),
                        });
                    }
                    Err(ExpressionError::UnsupportedPolarityOperator {
                        operator: *operator,
                    })
                }
                Operator::Or => self.polarize_boolean(BooleanOperator::Or, operands, polarity),
                Operator::And => self.polarize_boolean(BooleanOperator::And, operands, polarity),
                Operator::Xor => self.polarize_boolean(BooleanOperator::Xor, operands, polarity),
                Operator::Nor => self.polarize_boolean(BooleanOperator::Nor, operands, polarity),
                Operator::Nand => self.polarize_boolean(BooleanOperator::Nand, operands, polarity),
                Operator::Nxor => self.polarize_boolean(BooleanOperator::Nxor, operands, polarity),
            },
        }
    }

    fn polarize_boolean(
        &self,
        operator: BooleanOperator,
        operands: &[Self],
        polarity: Polarity,
    ) -> Result<Self, ExpressionError> {
        if operands.len() < 2 {
            return Err(ExpressionError::WrongArity {
                operator: operator.operator(),
                expected: 2,
                actual: operands.len(),
            });
        }

        let (result_operator, operand_polarity) = match (operator, polarity) {
            (BooleanOperator::Or, Polarity::Positive) => (Operator::Or, Polarity::Positive),
            (BooleanOperator::Or, Polarity::Negative) => (Operator::And, Polarity::Negative),
            (BooleanOperator::And, Polarity::Positive) => (Operator::And, Polarity::Positive),
            (BooleanOperator::And, Polarity::Negative) => (Operator::Or, Polarity::Negative),
            (BooleanOperator::Xor, Polarity::Positive) => (Operator::Xor, Polarity::Positive),
            (BooleanOperator::Xor, Polarity::Negative) => (Operator::Nxor, Polarity::Positive),
            (BooleanOperator::Nor, Polarity::Positive) => (Operator::And, Polarity::Negative),
            (BooleanOperator::Nor, Polarity::Negative) => (Operator::Or, Polarity::Positive),
            (BooleanOperator::Nand, Polarity::Positive) => (Operator::Or, Polarity::Negative),
            (BooleanOperator::Nand, Polarity::Negative) => (Operator::And, Polarity::Positive),
            (BooleanOperator::Nxor, Polarity::Positive) => (Operator::Nxor, Polarity::Positive),
            (BooleanOperator::Nxor, Polarity::Negative) => (Operator::Xor, Polarity::Positive),
        };
        let polarized_operands = operands
            .iter()
            .map(|operand| operand.polarize(operand_polarity))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::Operation {
            operator: result_operator,
            operands: polarized_operands,
        })
    }

    /// Recursively folds Boolean literals and simplifies negation in an ABL expression.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::WrongArity`] when a unary or temporal operation is malformed.
    pub fn simplify(&self) -> Result<Self, ExpressionError> {
        let Self::Operation { operator, operands } = self else {
            return Ok(self.clone());
        };

        let boolean_operator = matches!(
            operator,
            Operator::Or
                | Operator::And
                | Operator::Xor
                | Operator::Nor
                | Operator::Nand
                | Operator::Nxor
        );
        if !boolean_operator {
            let expected = operator.arity();
            if operands.len() != expected {
                return Err(ExpressionError::WrongArity {
                    operator: *operator,
                    expected,
                    actual: operands.len(),
                });
            }
        }

        let simplified_operands = operands
            .iter()
            .map(Self::simplify)
            .collect::<Result<Vec<_>, _>>()?;

        match operator {
            Operator::Not => Ok(Self::optimized_not(simplified_operands[0].clone())),
            Operator::Stable
            | Operator::Af
            | Operator::Ag
            | Operator::Ax
            | Operator::Ef
            | Operator::Eg
            | Operator::Ex
            | Operator::Au
            | Operator::Eu => Ok(Self::Operation {
                operator: *operator,
                operands: simplified_operands,
            }),
            Operator::Or | Operator::Nor => {
                let (result, _) = Self::fold_or(&simplified_operands);
                Ok(if *operator == Operator::Nor {
                    Self::optimized_not(result)
                } else {
                    result
                })
            }
            Operator::And | Operator::Nand => {
                let (result, _) = Self::fold_and(&simplified_operands);
                Ok(if *operator == Operator::Nand {
                    Self::optimized_not(result)
                } else {
                    result
                })
            }
            Operator::Xor | Operator::Nxor => {
                let (result, _) = Self::fold_xor(&simplified_operands);
                Ok(if *operator == Operator::Nxor {
                    Self::optimized_not(result)
                } else {
                    result
                })
            }
        }
    }

    /// Rewrites CTL operators into Alliance's existential/Boolean normal form.
    ///
    /// `AX`, `AF`, `AG`, `EF`, and `AU` are expanded according to `ablctlnorm.c`;
    /// other operators are retained while their operands are normalized recursively.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::WrongArity`] when a unary CTL operator does not
    /// have one operand or `AU` does not have two operands.
    pub fn normalize_ctl(&self) -> Result<Self, ExpressionError> {
        let Self::Operation { operator, operands } = self else {
            return Ok(self.clone());
        };

        if (operator.is_unary() || *operator == Operator::Au) && operands.len() != operator.arity()
        {
            return Err(ExpressionError::WrongArity {
                operator: *operator,
                expected: operator.arity(),
                actual: operands.len(),
            });
        }

        let normalized_operands = operands
            .iter()
            .map(Self::normalize_ctl)
            .collect::<Result<Vec<_>, _>>()?;

        match operator {
            Operator::Ax => {
                let negated_operand = normalized_operands[0].clone().logical_not();
                Ok(Self::Operation {
                    operator: Operator::Not,
                    operands: vec![Self::Operation {
                        operator: Operator::Ex,
                        operands: vec![negated_operand],
                    }],
                })
            }
            Operator::Ef => Ok(Self::Operation {
                operator: Operator::Eu,
                operands: vec![Self::one(), normalized_operands[0].clone()],
            }),
            Operator::Af => {
                let negated_operand = normalized_operands[0].clone().logical_not();
                Ok(Self::Operation {
                    operator: Operator::Not,
                    operands: vec![Self::Operation {
                        operator: Operator::Eg,
                        operands: vec![negated_operand],
                    }],
                })
            }
            Operator::Ag => {
                let negated_operand = normalized_operands[0].clone().logical_not();
                Ok(Self::Operation {
                    operator: Operator::Not,
                    operands: vec![Self::Operation {
                        operator: Operator::Eu,
                        operands: vec![Self::one(), negated_operand],
                    }],
                })
            }
            Operator::Au => {
                let left_operand = normalized_operands[0].clone();
                let right_operand = normalized_operands[1].clone();
                let negated_left = left_operand.logical_not();
                let negated_right = right_operand.logical_not();
                let until_consequent = Self::Operation {
                    operator: Operator::And,
                    operands: vec![negated_left, negated_right.clone()],
                };
                let negated_until = Self::Operation {
                    operator: Operator::Not,
                    operands: vec![Self::Operation {
                        operator: Operator::Eu,
                        operands: vec![negated_right.clone(), until_consequent],
                    }],
                };
                let negated_globally = Self::Operation {
                    operator: Operator::Not,
                    operands: vec![Self::Operation {
                        operator: Operator::Eg,
                        operands: vec![negated_right],
                    }],
                };
                Ok(Self::Operation {
                    operator: Operator::And,
                    operands: vec![negated_until, negated_globally],
                })
            }
            _ => Ok(Self::Operation {
                operator: *operator,
                operands: normalized_operands,
            }),
        }
    }

    /// Applies common CTL temporal identities to an expression tree.
    ///
    /// This includes repeated temporal operators, `AG(EG(f))`, `EF(AF(f))`,
    /// matching `AU` prefixes, `AND(AG(f), AG(g))`, and `OR(EF(f), EF(g))`.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::WrongArity`] for malformed unary or `AU` expressions.
    pub fn simplify_ctl(&self) -> Result<Self, ExpressionError> {
        let Self::Operation { operator, operands } = self else {
            return Ok(self.clone());
        };

        if (operator.is_unary() || *operator == Operator::Au) && operands.len() != operator.arity()
        {
            return Err(ExpressionError::WrongArity {
                operator: *operator,
                expected: operator.arity(),
                actual: operands.len(),
            });
        }

        let simplified_operands = operands
            .iter()
            .map(Self::simplify_ctl)
            .collect::<Result<Vec<_>, _>>()?;

        if matches!(
            operator,
            Operator::Af | Operator::Ag | Operator::Ef | Operator::Eg
        ) && let Some(child_expression) = simplified_operands.first()
            && let Self::Operation {
                operator: child_operator,
                operands: child_operands,
            } = child_expression
        {
            if *child_operator == *operator {
                return Ok(child_expression.clone());
            }

            let collapses_to_same_operator = (*operator == Operator::Ag
                && *child_operator == Operator::Eg)
                || (*operator == Operator::Ef && *child_operator == Operator::Af);
            if collapses_to_same_operator
                && let Some(grandchild_expression) = child_operands.first()
            {
                return Ok(Self::Operation {
                    operator: *operator,
                    operands: vec![grandchild_expression.clone()],
                });
            }
        }

        if *operator == Operator::Au
            && let (Some(left_operand), Some(right_operand)) =
                (simplified_operands.first(), simplified_operands.get(1))
            && let Self::Operation {
                operator: nested_operator,
                operands: nested_operands,
            } = right_operand
            && *nested_operator == Operator::Au
            && nested_operands.first() == Some(left_operand)
        {
            return Ok(right_operand.clone());
        }

        let common_temporal_operator = match operator {
            Operator::And => Some(Operator::Ag),
            Operator::Or => Some(Operator::Ef),
            _ => None,
        };
        if let Some(temporal_operator) = common_temporal_operator
            && simplified_operands.len() == 2
            && let (Some(left_expression), Some(right_expression)) =
                (simplified_operands.first(), simplified_operands.get(1))
            && let (
                Self::Operation {
                    operator: left_operator,
                    operands: left_operands,
                },
                Self::Operation {
                    operator: right_operator,
                    operands: right_operands,
                },
            ) = (left_expression, right_expression)
            && *left_operator == temporal_operator
            && *right_operator == temporal_operator
            && let (Some(left_inner), Some(right_inner)) =
                (left_operands.first(), right_operands.first())
        {
            let combined_operands = Self::Operation {
                operator: *operator,
                operands: vec![left_inner.clone(), right_inner.clone()],
            };
            return Ok(Self::Operation {
                operator: temporal_operator,
                operands: vec![combined_operands],
            });
        }

        Ok(Self::Operation {
            operator: *operator,
            operands: simplified_operands,
        })
    }

    fn fold_or(operands: &[Self]) -> (Self, bool) {
        let mut kept = Vec::new();
        for operand in operands {
            match operand {
                Self::Atom(atom) if atom == "'1'" => return (Self::one(), true),
                Self::Atom(atom) if atom == "'0'" => {}
                _ => kept.push(operand.clone()),
            }
        }

        match kept.as_slice() {
            [] => (Self::zero(), true),
            [single_operand] => (single_operand.clone(), true),
            _ => (
                Self::Operation {
                    operator: Operator::Or,
                    operands: kept,
                },
                false,
            ),
        }
    }

    fn fold_and(operands: &[Self]) -> (Self, bool) {
        let mut kept = Vec::new();
        for operand in operands {
            match operand {
                Self::Atom(atom) if atom == "'0'" => return (Self::zero(), true),
                Self::Atom(atom) if atom == "'1'" => {}
                _ => kept.push(operand.clone()),
            }
        }

        match kept.as_slice() {
            [] => (Self::one(), true),
            [single_operand] => (single_operand.clone(), true),
            _ => (
                Self::Operation {
                    operator: Operator::And,
                    operands: kept,
                },
                false,
            ),
        }
    }

    fn fold_xor(operands: &[Self]) -> (Self, bool) {
        let mut kept = Vec::new();
        let mut negate = false;
        for operand in operands {
            match operand {
                Self::Atom(atom) if atom == "'0'" => {}
                Self::Atom(atom) if atom == "'1'" => negate = !negate,
                _ => kept.push(operand.clone()),
            }
        }

        let result = match kept.as_slice() {
            [] => Self::zero(),
            [single_operand] => single_operand.clone(),
            _ => Self::Operation {
                operator: Operator::Xor,
                operands: kept,
            },
        };
        let collapsed = !matches!(
            result,
            Self::Operation {
                operator: Operator::Xor,
                ..
            }
        );
        (
            if negate {
                Self::optimized_not(result)
            } else {
                result
            },
            collapsed,
        )
    }

    pub const fn operator(&self) -> Option<Operator> {
        match self {
            Self::Atom(_) => None,
            Self::Operation { operator, .. } => Some(*operator),
        }
    }

    pub fn operands(&self) -> &[Self] {
        match self {
            Self::Atom(_) => &[],
            Self::Operation { operands, .. } => operands,
        }
    }

    /// Calls `function` for each direct operand in source order.
    ///
    /// Atoms have no operands, so the callback is not invoked for them.
    pub fn for_each_operand<F>(&self, mut function: F)
    where
        F: FnMut(&Self),
    {
        for operand in self.operands() {
            function(operand);
        }
    }

    /// Maps direct operands and builds an expression with `operator`.
    ///
    /// The callback runs in source order, while the mapped operands in the result are reversed to
    /// match Alliance's `mapabloperexpr` behavior. Atoms produce an operation with no operands.
    pub fn map_operands_as<F>(&self, operator: Operator, mut function: F) -> Self
    where
        F: FnMut(&Self) -> Self,
    {
        let mut operands = self
            .operands()
            .iter()
            .map(&mut function)
            .collect::<Vec<_>>();
        operands.reverse();
        Self::Operation { operator, operands }
    }

    /// Returns whether any direct operand matches `predicate`, stopping at the first match.
    ///
    /// Returns `false` for atoms because they have no operands.
    pub fn any_operand<F>(&self, mut predicate: F) -> bool
    where
        F: FnMut(&Self) -> bool,
    {
        self.operands().iter().any(&mut predicate)
    }

    /// Returns whether every direct operand matches `predicate`, stopping at the first mismatch.
    ///
    /// Returns `true` for atoms because they have no operands.
    pub fn all_operands<F>(&self, mut predicate: F) -> bool
    where
        F: FnMut(&Self) -> bool,
    {
        self.operands().iter().all(&mut predicate)
    }

    /// Substitute all atoms named `name` by `replacement`.
    ///
    /// The replacement expression is cloned as-is; its own atoms are not substituted.
    #[must_use]
    pub fn substitute(&self, name: &str, replacement: &Self) -> Self {
        match self {
            Self::Atom(atom) if atom == name => replacement.clone(),
            Self::Atom(_) => self.clone(),
            Self::Operation { operator, operands } => Self::Operation {
                operator: *operator,
                operands: operands
                    .iter()
                    .map(|operand| operand.substitute(name, replacement))
                    .collect(),
            },
        }
    }

    /// Flatten nested positive binary operators of the same kind.
    ///
    /// For example, `Or(Or(a, b), c)` becomes `Or(a, b, c)`.
    /// Negative operators and unary operators are not flattened.
    pub fn flatten(&self) -> Self {
        match self {
            Self::Atom(_) => self.clone(),
            Self::Operation { operator, operands } => {
                if operator.is_binary() && operator.polarity() == Polarity::Positive {
                    let mut new_operands = Vec::new();
                    for operand in operands {
                        let flat = operand.flatten();
                        if let Self::Operation {
                            operator: nested_operator,
                            operands: nested_operands,
                        } = &flat
                            && *nested_operator == *operator
                            && nested_operator.polarity() == Polarity::Positive
                        {
                            new_operands.extend(nested_operands.iter().cloned());
                            continue;
                        }
                        new_operands.push(flat);
                    }
                    Self::Operation {
                        operator: *operator,
                        operands: new_operands,
                    }
                } else {
                    let new_operands = operands.iter().map(|o| o.flatten()).collect();
                    Self::Operation {
                        operator: *operator,
                        operands: new_operands,
                    }
                }
            }
        }
    }

    /// Develops XOR and NXOR operators into equivalent OR/AND expression trees.
    ///
    /// Each operand is developed first and the operands are folded
    /// left-associatively with [`Expression::optimized_xor_binary`]. Other
    /// operators are rebuilt with their operands developed recursively.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::WrongArity`] when an XOR or NXOR operation has
    /// fewer than two operands.
    pub fn develop_xor(&self) -> Result<Self, ExpressionError> {
        match self {
            Self::Atom(_) => Ok(self.clone()),
            Self::Operation {
                operator: Operator::Xor,
                operands,
            } => Self::develop_xor_operands(
                Operator::Xor,
                operands,
                Self::optimized_xor_binary_valid,
            ),
            Self::Operation {
                operator: Operator::Nxor,
                operands,
            } => Self::develop_xor_operands(
                Operator::Nxor,
                operands,
                Self::optimized_nxor_binary_valid,
            ),
            Self::Operation { operator, operands } => Ok(Self::Operation {
                operator: *operator,
                operands: operands
                    .iter()
                    .map(|operand| operand.develop_xor())
                    .collect::<Result<Vec<_>, _>>()?,
            }),
        }
    }

    fn develop_xor_operands(
        operator: Operator,
        operands: &[Self],
        combine: fn(Self, Self) -> Self,
    ) -> Result<Self, ExpressionError> {
        if operands.len() < 2 {
            return Err(ExpressionError::WrongArity {
                operator,
                expected: 2,
                actual: operands.len(),
            });
        }

        let mut developed = operands[0].develop_xor()?;
        for operand in &operands[1..] {
            developed = combine(developed, operand.develop_xor()?);
        }
        Ok(developed)
    }

    /// Rebuilds flattened n-ary binary operators as right-associated trees.
    ///
    /// A positive binary operator with more than two operands keeps its first
    /// operand and nests the remaining ones under the same operator, so
    /// `Or(a, b, c, d)` becomes `Or(a, Or(b, Or(c, d)))`. A negative binary
    /// operator is swapped to its positive counterpart and wrapped in NOT
    /// before its operands are processed. Every operand is unflattened
    /// recursively, mirroring Alliance's `unflatablexpr` traversal order.
    pub fn unflatten(&self) -> Self {
        let (operator, operands) = match self {
            Self::Atom(_) => return self.clone(),
            Self::Operation { operator, operands } => (*operator, operands.as_slice()),
        };

        let mut result_operator = operator;
        let mut result_operands = operands.to_vec();

        if operator.is_binary() && operands.len() > 2 {
            match operator {
                Operator::Nor => {
                    result_operator = Operator::Not;
                    result_operands = vec![Self::Operation {
                        operator: Operator::Or,
                        operands: operands.to_vec(),
                    }];
                }
                Operator::Nand => {
                    result_operator = Operator::Not;
                    result_operands = vec![Self::Operation {
                        operator: Operator::And,
                        operands: operands.to_vec(),
                    }];
                }
                Operator::Nxor => {
                    result_operator = Operator::Not;
                    result_operands = vec![Self::Operation {
                        operator: Operator::Xor,
                        operands: operands.to_vec(),
                    }];
                }
                _ => {
                    let nested = Self::Operation {
                        operator,
                        operands: result_operands.split_off(1),
                    };
                    result_operands.push(nested);
                }
            }
        }

        Self::Operation {
            operator: result_operator,
            operands: result_operands
                .iter()
                .map(|operand| operand.unflatten())
                .collect(),
        }
    }

    /// Returns a string representation of the expression in infix notation.
    ///
    /// Operands are separated by ", ". The operator name matches Alliance's C names
    /// (`or`, `and`, ... `eu`).
    pub fn to_infix(&self) -> String {
        match self {
            Self::Atom(atom) => atom.clone(),
            Self::Operation { operator, operands } => {
                let op_str = match operator {
                    Operator::Or => "or".to_string(),
                    Operator::And => "and".to_string(),
                    Operator::Xor => "xor".to_string(),
                    Operator::Not => "not".to_string(),
                    Operator::Nor => "nor".to_string(),
                    Operator::Nand => "nand".to_string(),
                    Operator::Nxor => "nxor".to_string(),
                    Operator::Stable => "stable".to_string(),
                    Operator::Af => "af".to_string(),
                    Operator::Ag => "ag".to_string(),
                    Operator::Ax => "ax".to_string(),
                    Operator::Au => "au".to_string(),
                    Operator::Ef => "ef".to_string(),
                    Operator::Eg => "eg".to_string(),
                    Operator::Ex => "ex".to_string(),
                    Operator::Eu => "eu".to_string(),
                };
                let mut result = op_str.clone();
                result.push_str(" (");
                for (i, op) in operands.iter().enumerate() {
                    result.push_str(&op.to_infix());
                    if i < operands.len() - 1 {
                        result.push_str(" , ");
                    }
                }
                result.push(')');
                result
            }
        }
    }

    /// Formats the expression using an Alliance ABL view mode.
    ///
    /// View modes use uppercase operator names. VHDL mode converts atom names
    /// with [`vhdl_name`] and renders negative binary operators as `NOT` of
    /// their positive counterpart.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::WrongArity`] when a unary operation does not
    /// contain exactly one operand.
    pub fn to_view(&self, mode: ViewMode) -> Result<String, ExpressionError> {
        let mut output = ViewOutput::default();
        output.write_expression(self, mode)?;
        Ok(output.text)
    }

    /// Formats the expression like [`Expression::to_view`] and appends one newline.
    ///
    /// This models `viewablexprstrln` (`ablview.c`) only. The file and stdout variants
    /// (`viewablexprfileln`, `viewablexprln`) use a different wrap counter that resets after each
    /// wrap, so their later wrap positions can differ from this string view.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Expression::to_view`].
    pub fn to_view_line(&self, mode: ViewMode) -> Result<String, ExpressionError> {
        let mut text = self.to_view(mode)?;
        text.push('\n');
        Ok(text)
    }

    /// Returns the VHDL-compatible identifier corresponding to an ABL atom name.
    ///
    /// VHDL reserved words are prefixed with `x_`; unsupported characters are
    /// replaced with `x` as in Alliance's `vhdlablname`.
    #[must_use]
    pub fn vhdl_name(name: &str) -> String {
        vhdl_name(name)
    }

    /// Splits a vector name at its first space and parses its decimal index.
    ///
    /// The index accepts the leading signed decimal portion, matching C's
    /// `atoi` behavior for ordinary valid indices. An absent separator or an
    /// out-of-range index returns `None`.
    #[must_use]
    pub fn vhdl_vector(name: &str) -> Option<(String, i64)> {
        let (vector_name, index_text) = name.split_once(' ')?;
        let trimmed_index = index_text.trim_start();
        let index_bytes = trimmed_index.as_bytes();
        let mut end = usize::from(matches!(index_bytes.first(), Some(b'+') | Some(b'-')));
        let digit_start = end;
        while index_bytes.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }

        let index = if end == digit_start {
            0
        } else {
            match trimmed_index[..end].parse::<i64>() {
                Ok(index) => index,
                Err(_) => return None,
            }
        };

        Some((vector_name.to_owned(), index))
    }

    /// Returns an operand by its zero-based position, if present.
    #[must_use]
    pub fn operand(&self, index: usize) -> Option<&Self> {
        self.operands().get(index)
    }

    /// Appends an operand to an operation, matching ABL's queue-expression append.
    ///
    /// This intentionally permits n-ary operators, as the C chain representation does.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::NotOperation`] when called on an atom.
    pub fn append_operand(&mut self, operand: Self) -> Result<(), ExpressionError> {
        match self {
            Self::Atom(_) => Err(ExpressionError::NotOperation),
            Self::Operation { operands, .. } => {
                operands.push(operand);
                Ok(())
            }
        }
    }

    /// Inserts an operand before the current first operand, matching `addablhexpr`.
    ///
    /// # Errors
    ///
    /// Returns [`ExpressionError::NotOperation`] when called on an atom.
    pub fn prepend_operand(&mut self, operand: Self) -> Result<(), ExpressionError> {
        match self {
            Self::Atom(_) => Err(ExpressionError::NotOperation),
            Self::Operation { operands, .. } => {
                operands.insert(0, operand);
                Ok(())
            }
        }
    }

    /// Returns an owned deep copy, matching `dupablexpr` without allocator state.
    #[must_use]
    pub fn duplicate(&self) -> Self {
        self.clone()
    }

    /// Removes and returns an operand by its zero-based position, matching `delablexprnum`.
    ///
    /// Returns `None` for atoms and out-of-range positions. Dropping an expression replaces
    /// `delablexpr`; explicit C-style deallocation is not needed for owned Rust values.
    pub fn remove_operand(&mut self, index: usize) -> Option<Self> {
        match self {
            Self::Atom(_) => None,
            Self::Operation { operands, .. } => {
                if index < operands.len() {
                    Some(operands.remove(index))
                } else {
                    None
                }
            }
        }
    }

    pub fn minimum_operand_by<F>(&self, mut value: F) -> Option<&Self>
    where
        F: FnMut(&Self) -> i32,
    {
        let mut operands = self.operands().iter();
        let mut minimum = operands.next()?;
        let mut minimum_value = value(minimum);

        for operand in operands {
            let operand_value = value(operand);
            if operand_value < minimum_value {
                minimum = operand;
                minimum_value = operand_value;
            }
        }

        Some(minimum)
    }

    pub fn maximum_operand_by<F>(&self, mut value: F) -> Option<&Self>
    where
        F: FnMut(&Self) -> i32,
    {
        let mut operands = self.operands().iter();
        let mut maximum = operands.next()?;
        let mut maximum_value = value(maximum);

        for operand in operands {
            let operand_value = value(operand);
            if operand_value > maximum_value {
                maximum = operand;
                maximum_value = operand_value;
            }
        }

        Some(maximum)
    }

    pub fn support(&self, _support_type: SupportType) -> Vec<String> {
        let mut support = Vec::new();
        self.extend_support(&mut support);
        support
    }

    pub fn union_support(&self, support: &[String], _support_type: SupportType) -> Vec<String> {
        let mut union = support.to_vec();
        self.extend_support(&mut union);
        union
    }

    fn extend_support(&self, support: &mut Vec<String>) {
        match self {
            Self::Atom(atom) => {
                if !matches!(atom.as_str(), "'0'" | "'1'" | "'d'" | "'z'")
                    && !support.iter().any(|name| name == atom)
                {
                    support.push(atom.clone());
                }
            }
            Self::Operation { operands, .. } => {
                for operand in operands {
                    operand.extend_support(support);
                }
            }
        }
    }

    pub fn depth(&self) -> usize {
        match self {
            Self::Atom(_) => 0,
            Self::Operation { operands, .. } => {
                operands.iter().map(Self::depth).max().unwrap_or(0) + 1
            }
        }
    }

    pub fn length(&self) -> usize {
        match self {
            Self::Atom(_) => 1,
            Self::Operation { operands, .. } => operands.len(),
        }
    }

    pub fn atom_count(&self) -> usize {
        match self {
            Self::Atom(_) => 1,
            Self::Operation { operands, .. } => operands.iter().map(Self::atom_count).sum(),
        }
    }

    pub fn binary_operator_count(&self) -> usize {
        match self {
            Self::Atom(_) => 0,
            Self::Operation { operands, .. } => {
                operands.len().saturating_sub(1)
                    + operands
                        .iter()
                        .map(Self::binary_operator_count)
                        .sum::<usize>()
            }
        }
    }

    pub fn atom_occurrences(&self, atom: &str) -> usize {
        match self {
            Self::Atom(value) => usize::from(value == atom),
            Self::Operation { operands, .. } => operands
                .iter()
                .map(|operand| operand.atom_occurrences(atom))
                .sum(),
        }
    }

    pub fn contains_operator(&self, operator: Operator) -> bool {
        match self {
            Self::Atom(_) => false,
            Self::Operation {
                operator: current,
                operands,
            } => {
                *current == operator
                    || operands
                        .iter()
                        .any(|operand| operand.contains_operator(operator))
            }
        }
    }

    pub fn contains_atom(&self, atom: &str) -> bool {
        self.atom_occurrences(atom) > 0
    }

    pub fn is_equal_to(&self, other: &Self) -> bool {
        self == other
    }

    pub fn is_similar_to(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Atom(_), Self::Atom(_)) => true,
            (
                Self::Operation {
                    operator: left_operator,
                    operands: left_operands,
                },
                Self::Operation {
                    operator: right_operator,
                    operands: right_operands,
                },
            ) => left_operator == right_operator && left_operands == right_operands,
            _ => false,
        }
    }

    pub fn is_not_of(&self, other: &Self) -> bool {
        if let Self::Operation {
            operator: Operator::Not,
            operands,
        } = self
            && operands.first() == Some(other)
        {
            return true;
        }

        if let Self::Operation {
            operator: Operator::Not,
            operands,
        } = other
            && operands.first() == Some(self)
        {
            return true;
        }

        if let (
            Self::Operation {
                operator: left_operator,
                operands: left_operands,
            },
            Self::Operation {
                operator: right_operator,
                operands: right_operands,
            },
        ) = (self, other)
            && left_operator.not_operator() == Some(*right_operator)
            && matches!(
                (
                    left_operands.first(),
                    left_operands.get(1),
                    right_operands.first(),
                    right_operands.get(1),
                ),
                (Some(left_first), Some(left_second), Some(right_first), Some(right_second))
                    if left_first == right_first && left_second == right_second
            )
        {
            return true;
        }

        false
    }
}

#[derive(Default)]
struct ViewOutput {
    text: String,
    line_length: usize,
}

impl ViewOutput {
    fn write_token(&mut self, token: &str) {
        self.line_length += token.len();
        if self.line_length >= 50 {
            self.line_length = 1;
            self.text.push('\n');
        }
        self.text.push_str(token);
    }

    fn write_expression(
        &mut self,
        expression: &Expression,
        mode: ViewMode,
    ) -> Result<(), ExpressionError> {
        match expression {
            Expression::Atom(atom) => {
                if mode == ViewMode::Vhdl && !matches!(atom.as_str(), "'0'" | "'1'" | "'d'" | "'z'")
                {
                    let converted_name = vhdl_name(atom);
                    self.write_token(&converted_name);
                } else {
                    self.write_token(atom);
                }
            }
            Expression::Operation { operator, operands } => {
                if operator.is_unary() && operands.len() != 1 {
                    return Err(ExpressionError::WrongArity {
                        operator: *operator,
                        expected: 1,
                        actual: operands.len(),
                    });
                }

                // The arity check guarantees that unary operations have an operand at index zero.
                match mode {
                    ViewMode::Prefix => {
                        self.write_token("(");
                        self.write_token(operator.upper_name());
                        for operand in operands {
                            self.write_token(" ");
                            self.write_expression(operand, mode)?;
                        }
                        self.write_token(")");
                    }
                    ViewMode::Postfix => {
                        self.write_token("(");
                        for operand in operands {
                            self.write_expression(operand, mode)?;
                            self.write_token(" ");
                        }
                        self.write_token(operator.upper_name());
                        self.write_token(")");
                    }
                    ViewMode::Infix => {
                        self.write_token("(");
                        if operator.is_unary() {
                            self.write_token(operator.upper_name());
                            self.write_token(" ");
                            self.write_expression(&operands[0], mode)?;
                        } else {
                            for (index, operand) in operands.iter().enumerate() {
                                if index > 0 {
                                    self.write_token(" ");
                                    self.write_token(operator.upper_name());
                                    self.write_token(" ");
                                }
                                self.write_expression(operand, mode)?;
                            }
                        }
                        self.write_token(")");
                    }
                    ViewMode::Vhdl => {
                        if operator.is_unary() {
                            if *operator == Operator::Stable {
                                self.write_token("(");
                                self.write_expression(&operands[0], mode)?;
                                self.write_token("'");
                                self.write_token(operator.upper_name());
                            } else {
                                self.write_token(operator.upper_name());
                                self.write_token("(");
                                self.write_expression(&operands[0], mode)?;
                            }
                        } else {
                            let operation_name = match operator {
                                Operator::Nor => {
                                    self.write_token("NOT(");
                                    Operator::Or.upper_name()
                                }
                                Operator::Nand => {
                                    self.write_token("NOT(");
                                    Operator::And.upper_name()
                                }
                                Operator::Nxor => {
                                    self.write_token("NOT(");
                                    Operator::Xor.upper_name()
                                }
                                _ => {
                                    self.write_token("(");
                                    operator.upper_name()
                                }
                            };
                            for (index, operand) in operands.iter().enumerate() {
                                if index > 0 {
                                    self.write_token(" ");
                                    self.write_token(operation_name);
                                    self.write_token(" ");
                                }
                                self.write_expression(operand, mode)?;
                            }
                        }
                        self.write_token(")");
                    }
                }
            }
        }
        Ok(())
    }
}

/// Converts an ABL atom name to Alliance's VHDL identifier spelling.
///
/// Unsupported characters are replaced with `x`, one leading digit is
/// prefixed with `x`, and VHDL reserved words receive an `x_` prefix.
#[must_use]
pub fn vhdl_name(name: &str) -> String {
    let mut result = String::new();
    let mut first_space_seen = false;
    let mut previous_character_was_underscore = false;

    for (index, character) in name.chars().enumerate() {
        if character.is_ascii_alphabetic()
            || (character == '_' && index > 0 && !previous_character_was_underscore)
        {
            result.push(character);
        } else if character.is_ascii_digit() {
            if index == 0 {
                result.push('x');
            }
            result.push(character);
        } else if character == ' ' && !first_space_seen {
            result.push('(');
            first_space_seen = true;
        } else {
            result.push('x');
        }
        previous_character_was_underscore = character == '_';
    }

    if result.ends_with('_') {
        result.push('x');
    }
    if first_space_seen {
        result.push(')');
    }
    if result.is_empty() {
        result.push('x');
    }

    const VHDL_RESERVED_WORDS: &[&str] = &[
        "abs",
        "access",
        "after",
        "alias",
        "all",
        "and",
        "architecture",
        "array",
        "assert",
        "attribute",
        "begin",
        "bit",
        "bit_vector",
        "block",
        "body",
        "buffer",
        "bus",
        "case",
        "component",
        "configuration",
        "constant",
        "disconnect",
        "downto",
        "else",
        "elsif",
        "end",
        "entity",
        "error",
        "exit",
        "file",
        "for",
        "function",
        "generate",
        "generic",
        "guarded",
        "if",
        "in",
        "inout",
        "is",
        "label",
        "library",
        "linkage",
        "loop",
        "map",
        "mod",
        "mux_bit",
        "mux_vector",
        "nand",
        "natural",
        "new",
        "next",
        "nor",
        "not",
        "null",
        "of",
        "on",
        "open",
        "or",
        "others",
        "out",
        "package",
        "port",
        "procedure",
        "process",
        "range",
        "record",
        "reg_bit",
        "reg_vector",
        "register",
        "rem",
        "report",
        "return",
        "select",
        "severity",
        "signal",
        "stable",
        "subtype",
        "then",
        "to",
        "transport",
        "type",
        "units",
        "until",
        "use",
        "variable",
        "wait",
        "warning",
        "when",
        "while",
        "with",
        "wor_bit",
        "wor_vector",
        "xor",
    ];
    if VHDL_RESERVED_WORDS.contains(&result.as_str()) {
        format!("x_{result}")
    } else {
        result
    }
}
