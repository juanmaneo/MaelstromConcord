use std::ffi::OsString;
use std::fmt;

/// A logical netlist format accepted by Alliance MBK.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LogicalFormat {
    /// HNS netlist.
    Hns,
    /// FNE netlist.
    Fne,
    /// HDN netlist.
    Hdn,
    /// FDN netlist.
    Fdn,
    /// Alliance netlist.
    Al,
    /// Extended Alliance netlist.
    Alx,
    /// SPICE netlist.
    Spi,
    /// SP netlist.
    Sp,
    /// CIR netlist.
    Cir,
    /// EDIF netlist.
    Edi,
    /// VST netlist.
    Vst,
    /// CCT netlist (output only).
    Cct,
    /// VLG netlist (output only).
    Vlg,
}

impl LogicalFormat {
    /// Returns the environment-variable spelling used by Alliance.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Hns => "hns",
            Self::Fne => "fne",
            Self::Hdn => "hdn",
            Self::Fdn => "fdn",
            Self::Al => "al",
            Self::Alx => "alx",
            Self::Spi => "spi",
            Self::Sp => "sp",
            Self::Cir => "cir",
            Self::Edi => "edi",
            Self::Vst => "vst",
            Self::Cct => "cct",
            Self::Vlg => "vlg",
        }
    }
}

/// A physical layout format accepted by Alliance MBK.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PhysicalFormat {
    /// CIF layout.
    Cp,
    /// Alliance physical layout.
    Ap,
    /// Mag layout.
    Mg,
}

impl PhysicalFormat {
    /// Returns the environment-variable spelling used by Alliance.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Cp => "cp",
            Self::Ap => "ap",
            Self::Mg => "mg",
        }
    }
}

/// Typed settings corresponding to `MBK_IN_LO`, `MBK_OUT_LO`, `MBK_IN_PH`, and `MBK_OUT_PH`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MbkFormatSettings {
    /// Selected logical netlist reader format.
    pub input_logical: LogicalFormat,
    /// Selected logical netlist writer format.
    pub output_logical: LogicalFormat,
    /// Selected physical layout reader format.
    pub input_physical: PhysicalFormat,
    /// Selected physical layout writer format.
    pub output_physical: PhysicalFormat,
}

impl Default for MbkFormatSettings {
    fn default() -> Self {
        Self {
            input_logical: LogicalFormat::Al,
            output_logical: LogicalFormat::Al,
            input_physical: PhysicalFormat::Ap,
            output_physical: PhysicalFormat::Ap,
        }
    }
}

impl MbkFormatSettings {
    /// Reads Alliance's four MBK format selectors from the process environment.
    ///
    /// Missing values use the same defaults as Alliance (`al` for logical netlists and `ap`
    /// for physical layouts). Invalid values are returned as errors instead of terminating the
    /// process as `mbkenv` does.
    pub fn from_environment() -> Result<Self, MbkFormatError> {
        Self::from_lookup(|name| std::env::var_os(name))
    }

    /// Builds format settings from an environment-variable lookup function.
    ///
    /// This is useful when a caller needs deterministic configuration without changing the
    /// process-wide environment. Variable values are matched case-sensitively, as in Alliance.
    pub fn from_lookup(
        mut lookup: impl FnMut(&str) -> Option<OsString>,
    ) -> Result<Self, MbkFormatError> {
        let defaults = Self::default();
        Ok(Self {
            input_logical: read_logical_format(
                "MBK_IN_LO",
                lookup("MBK_IN_LO"),
                false,
                defaults.input_logical,
            )?,
            output_logical: read_logical_format(
                "MBK_OUT_LO",
                lookup("MBK_OUT_LO"),
                true,
                defaults.output_logical,
            )?,
            input_physical: read_physical_format(
                "MBK_IN_PH",
                lookup("MBK_IN_PH"),
                defaults.input_physical,
            )?,
            output_physical: read_physical_format(
                "MBK_OUT_PH",
                lookup("MBK_OUT_PH"),
                defaults.output_physical,
            )?,
        })
    }
}

/// An unsupported value for an Alliance MBK format selector.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MbkFormatError {
    /// Name of the environment variable containing the unsupported value.
    pub variable: &'static str,
    /// Original value, retained without requiring it to be UTF-8.
    pub value: OsString,
}

impl fmt::Display for MbkFormatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "unsupported value {:?} for {}",
            self.value, self.variable
        )
    }
}

impl std::error::Error for MbkFormatError {}

fn read_logical_format(
    variable: &'static str,
    value: Option<OsString>,
    output: bool,
    default: LogicalFormat,
) -> Result<LogicalFormat, MbkFormatError> {
    let Some(value) = value else {
        return Ok(default);
    };
    let format = match value.to_str() {
        Some("hns") => Some(LogicalFormat::Hns),
        Some("fne") => Some(LogicalFormat::Fne),
        Some("hdn") => Some(LogicalFormat::Hdn),
        Some("fdn") => Some(LogicalFormat::Fdn),
        Some("al") => Some(LogicalFormat::Al),
        Some("alx") => Some(LogicalFormat::Alx),
        Some("spi") => Some(LogicalFormat::Spi),
        Some("sp") => Some(LogicalFormat::Sp),
        Some("cir") => Some(LogicalFormat::Cir),
        Some("edi") => Some(LogicalFormat::Edi),
        Some("vst") => Some(LogicalFormat::Vst),
        Some("cct") if output => Some(LogicalFormat::Cct),
        Some("vlg") if output => Some(LogicalFormat::Vlg),
        _ => None,
    };
    format.ok_or(MbkFormatError { variable, value })
}

fn read_physical_format(
    variable: &'static str,
    value: Option<OsString>,
    default: PhysicalFormat,
) -> Result<PhysicalFormat, MbkFormatError> {
    let Some(value) = value else {
        return Ok(default);
    };
    let format = match value.to_str() {
        Some("cp") => Some(PhysicalFormat::Cp),
        Some("ap") => Some(PhysicalFormat::Ap),
        Some("mg") => Some(PhysicalFormat::Mg),
        _ => None,
    };
    format.ok_or(MbkFormatError { variable, value })
}

#[cfg(test)]
mod tests {
    use super::{LogicalFormat, MbkFormatError, MbkFormatSettings, PhysicalFormat};
    use std::collections::HashMap;
    use std::ffi::OsString;

    fn settings(values: &[(&str, &str)]) -> Result<MbkFormatSettings, MbkFormatError> {
        let values = values
            .iter()
            .map(|(key, value)| ((*key).to_owned(), OsString::from(value)))
            .collect::<HashMap<_, _>>();
        MbkFormatSettings::from_lookup(|key| values.get(key).cloned())
    }

    #[test]
    fn format_settings_match_alliance_defaults() {
        assert_eq!(
            MbkFormatSettings::default(),
            MbkFormatSettings {
                input_logical: LogicalFormat::Al,
                output_logical: LogicalFormat::Al,
                input_physical: PhysicalFormat::Ap,
                output_physical: PhysicalFormat::Ap,
            }
        );
        assert_eq!(settings(&[]).unwrap(), MbkFormatSettings::default());
    }

    #[test]
    fn accepts_all_upstream_logical_and_physical_format_codes() {
        let input_logical = [
            ("hns", LogicalFormat::Hns),
            ("fne", LogicalFormat::Fne),
            ("hdn", LogicalFormat::Hdn),
            ("fdn", LogicalFormat::Fdn),
            ("al", LogicalFormat::Al),
            ("alx", LogicalFormat::Alx),
            ("spi", LogicalFormat::Spi),
            ("sp", LogicalFormat::Sp),
            ("cir", LogicalFormat::Cir),
            ("edi", LogicalFormat::Edi),
            ("vst", LogicalFormat::Vst),
        ];
        for (code, expected) in input_logical {
            assert_eq!(
                settings(&[("MBK_IN_LO", code)]).unwrap().input_logical,
                expected,
                "input code {code}"
            );
        }
        for (code, expected) in input_logical {
            assert_eq!(
                settings(&[("MBK_OUT_LO", code)]).unwrap().output_logical,
                expected,
                "output code {code}"
            );
        }
        assert_eq!(
            settings(&[("MBK_OUT_LO", "cct")]).unwrap().output_logical,
            LogicalFormat::Cct
        );
        assert_eq!(
            settings(&[("MBK_OUT_LO", "vlg")]).unwrap().output_logical,
            LogicalFormat::Vlg
        );
        for (code, expected) in [
            ("cp", PhysicalFormat::Cp),
            ("ap", PhysicalFormat::Ap),
            ("mg", PhysicalFormat::Mg),
        ] {
            assert_eq!(
                settings(&[("MBK_IN_PH", code)]).unwrap().input_physical,
                expected
            );
            assert_eq!(
                settings(&[("MBK_OUT_PH", code)]).unwrap().output_physical,
                expected
            );
        }
    }

    #[test]
    fn rejects_output_only_logical_formats_for_input_and_matches_case_exactly() {
        for value in ["cct", "vlg", "AL"] {
            let error = settings(&[("MBK_IN_LO", value)]).unwrap_err();
            assert_eq!(error.variable, "MBK_IN_LO");
            assert_eq!(error.value, OsString::from(value));
        }
        let error = settings(&[("MBK_OUT_LO", "AL")]).unwrap_err();
        assert_eq!(error.variable, "MBK_OUT_LO");
        assert_eq!(error.value, OsString::from("AL"));
    }

    #[test]
    fn rejects_unsupported_physical_formats_with_variable_context() {
        let error = settings(&[("MBK_IN_PH", "gds")]).unwrap_err();
        assert_eq!(error.variable, "MBK_IN_PH");
        assert_eq!(error.value, OsString::from("gds"));
    }
}
