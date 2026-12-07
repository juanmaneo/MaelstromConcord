/// Header files installed by the upstream Alliance `ftl` package.
pub const UPSTREAM_HEADERS: &[&str] = &["ftl.h"];

/// Alliance's built-in FSM input and output format.
pub const DEFAULT_FSM_FORMAT: &str = "fsm";

/// A supported FSM serialization format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FsmFormat {
    /// The KISS2 state-machine format.
    Kiss2,
    /// Alliance's textual FSM/VHDL format.
    Vhdl,
}

impl FsmFormat {
    /// Returns the Alliance format name for this value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Kiss2 => "kiss2",
            Self::Vhdl => "fsm",
        }
    }
}

/// Identifies whether an unsupported format was selected for input or output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FsmDirection {
    /// The format used to read an FSM.
    Input,
    /// The format used to write an FSM.
    Output,
}

/// An error returned when an unsupported FSM format is selected.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FtlError {
    /// The configured input format is not supported.
    UnknownInputFormat { format: String },
    /// The configured output format is not supported.
    UnknownOutputFormat { format: String },
}

impl FtlError {
    /// Returns the category of this format-selection error.
    #[must_use]
    pub const fn kind(&self) -> FsmDirection {
        match self {
            Self::UnknownInputFormat { .. } => FsmDirection::Input,
            Self::UnknownOutputFormat { .. } => FsmDirection::Output,
        }
    }

    /// Returns an operating-system error code, if one exists.
    #[must_use]
    pub const fn raw_os_error(&self) -> Option<i32> {
        None
    }
}

impl std::fmt::Display for FtlError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownInputFormat { format } => {
                write!(formatter, "unsupported FSM input format: {format}")
            }
            Self::UnknownOutputFormat { format } => {
                write!(formatter, "unsupported FSM output format: {format}")
            }
        }
    }
}

impl std::error::Error for FtlError {}

/// Validated input and output format selections for FSM file access.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FsmFormats {
    input: FsmFormat,
    output: FsmFormat,
}

impl FsmFormats {
    /// Creates format selections, using Alliance defaults for omitted values.
    ///
    /// # Errors
    /// Returns an error if either selected format is not `"kiss2"` or `"fsm"`.
    pub fn new(input: Option<&str>, output: Option<&str>) -> Result<Self, FtlError> {
        let input_value = input.unwrap_or(DEFAULT_FSM_FORMAT);
        let output_value = output.unwrap_or(DEFAULT_FSM_FORMAT);
        let input_format = parse_format(input_value, FsmDirection::Input)?;
        let output_format = parse_format(output_value, FsmDirection::Output)?;

        Ok(Self {
            input: input_format,
            output: output_format,
        })
    }

    /// Returns the selected FSM input format.
    #[must_use]
    pub const fn input(self) -> FsmFormat {
        self.input
    }

    /// Returns the selected FSM output format.
    #[must_use]
    pub const fn output(self) -> FsmFormat {
        self.output
    }
}

impl Default for FsmFormats {
    fn default() -> Self {
        Self {
            input: FsmFormat::Vhdl,
            output: FsmFormat::Vhdl,
        }
    }
}

fn parse_format(value: &str, direction: FsmDirection) -> Result<FsmFormat, FtlError> {
    match value {
        "kiss2" => Ok(FsmFormat::Kiss2),
        "fsm" => Ok(FsmFormat::Vhdl),
        _ => match direction {
            FsmDirection::Input => Err(FtlError::UnknownInputFormat {
                format: value.to_owned(),
            }),
            FsmDirection::Output => Err(FtlError::UnknownOutputFormat {
                format: value.to_owned(),
            }),
        },
    }
}
