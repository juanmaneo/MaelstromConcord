use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs::File;
use std::path::{Path, PathBuf};

fn find_in_final_field(name: &[u8], needle: &[u8], separator: u8) -> Option<usize> {
    let name = name.split(|byte| *byte == 0).next().unwrap_or_default();
    let needle = needle.split(|byte| *byte == 0).next().unwrap_or_default();
    let field_start = if separator == 0 {
        0
    } else {
        name.iter()
            .rposition(|byte| *byte == separator)
            .map_or(0, |index| index + 1)
    };
    let field = &name[field_start..];
    if needle.is_empty() {
        return Some(field_start);
    }
    field
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|offset| field_start + offset)
}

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

/// Library paths and catalog filename read by Alliance `mbkenv`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MbkLibrarySettings {
    /// Directory used for the working library (default `.`).
    pub work_library: PathBuf,
    /// Read-only catalog library directories (default `.` when unset).
    pub catalog_libraries: Vec<PathBuf>,
    /// Catalog filename in the working library (default `CATAL`).
    pub catalog_name: OsString,
}

impl Default for MbkLibrarySettings {
    fn default() -> Self {
        Self {
            work_library: PathBuf::from("."),
            catalog_libraries: vec![PathBuf::from(".")],
            catalog_name: OsString::from("CATAL"),
        }
    }
}

impl MbkLibrarySettings {
    /// Reads library and catalog paths from the process environment.
    #[must_use]
    pub fn from_environment() -> Self {
        Self::from_lookup(|name| std::env::var_os(name))
    }

    /// Builds library settings from an environment-variable lookup function.
    #[must_use]
    pub fn from_lookup(mut lookup: impl FnMut(&str) -> Option<OsString>) -> Self {
        let defaults = Self::default();
        let work_library =
            lookup("MBK_WORK_LIB").map_or(defaults.work_library.clone(), PathBuf::from);
        let catalog_libraries = lookup("MBK_CATA_LIB")
            .map_or(defaults.catalog_libraries.clone(), split_catalog_libraries);
        let catalog_name = lookup("MBK_CATAL_NAME").unwrap_or(defaults.catalog_name);
        Self {
            work_library,
            catalog_libraries,
            catalog_name,
        }
    }

    /// Finds an openable file using Alliance `filepath` search order.
    ///
    /// The working library is searched first, then each catalog library. In each directory,
    /// the unfiltered filename is tried before the filtered-suffix filename. The latter is
    /// considered only when both an input filter and filter suffix are configured. Unlike the
    /// C function's shared mutable buffer, this returns an independently owned path.
    #[must_use]
    pub fn find_file_path(
        &self,
        name: &OsStr,
        extension: Option<&OsStr>,
        string_settings: &MbkStringSettings,
    ) -> Option<PathBuf> {
        let filtered_suffix = string_settings
            .input_filter
            .as_ref()
            .and(string_settings.filter_suffix.as_deref());
        std::iter::once(self.work_library.as_path())
            .chain(self.catalog_libraries.iter().map(PathBuf::as_path))
            .find_map(|directory| {
                let plain_path = candidate_path(directory, name, extension, None);
                if File::open(&plain_path).is_ok() {
                    return Some(plain_path);
                }
                let suffix = filtered_suffix?;
                let filtered_path = candidate_path(directory, name, extension, Some(suffix));
                File::open(&filtered_path).ok().map(|_| filtered_path)
            })
    }

    /// Removes a file from the working library only, matching Alliance `mbkunlink`.
    ///
    /// The extension is appended with a dot when present. Files in catalog libraries are never
    /// considered. I/O failures are returned as `std::io::Error` instead of an integer errno.
    pub fn unlink_working_file(
        &self,
        name: &OsStr,
        extension: Option<&OsStr>,
    ) -> std::io::Result<()> {
        let path = candidate_path(&self.work_library, name, extension, None);
        std::fs::remove_file(path)
    }
}

pub(crate) fn candidate_path(
    directory: &Path,
    name: &OsStr,
    extension: Option<&OsStr>,
    suffix: Option<&OsStr>,
) -> PathBuf {
    let mut path = OsString::from(directory.as_os_str());
    path.push("/");
    path.push(name);
    if let Some(extension) = extension {
        path.push(".");
        path.push(extension);
    }
    if let Some(suffix) = suffix {
        path.push(suffix);
    }
    PathBuf::from(path)
}

fn split_catalog_libraries(value: OsString) -> Vec<PathBuf> {
    if value.is_empty() {
        return Vec::new();
    }
    let has_trailing_separator = value.as_encoded_bytes().last() == Some(&b':');
    let mut paths = std::env::split_paths(&value).collect::<Vec<_>>();
    if has_trailing_separator {
        paths.pop();
    }
    paths
}

/// Power, clock, separator, and file-filter settings read by Alliance `mbkenv`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MbkStringSettings {
    /// User-defined high-power signal name (`MBK_VDD`, default `vdd`).
    pub vdd_name: OsString,
    /// User-defined ground signal name (`MBK_VSS`, default `vss`).
    pub vss_name: OsString,
    /// User-defined clock signal name (`MBK_CK`, default `ck`).
    pub clock_name: OsString,
    /// First byte of `MBK_SEPAR` (default `.`; zero for an explicitly empty value).
    pub separator: u8,
    /// Optional command used to read filtered input files.
    pub input_filter: Option<OsString>,
    /// Optional command used to write filtered output files.
    pub output_filter: Option<OsString>,
    /// Optional suffix appended to filtered filenames.
    pub filter_suffix: Option<OsString>,
}

impl Default for MbkStringSettings {
    fn default() -> Self {
        Self {
            vdd_name: OsString::from("vdd"),
            vss_name: OsString::from("vss"),
            clock_name: OsString::from("ck"),
            separator: b'.',
            input_filter: None,
            output_filter: None,
            filter_suffix: None,
        }
    }
}

impl MbkStringSettings {
    /// Checks whether `name` exactly matches Alliance's configured clock name.
    ///
    /// This is the initialized-settings equivalent of `isck`; matching is case-sensitive,
    /// and a missing name returns `false`.
    #[must_use]
    pub fn is_clock_name(&self, name: Option<&OsStr>) -> bool {
        name.is_some_and(|name| name == self.clock_name)
    }

    /// Finds the configured power name in the final MBK name field.
    ///
    /// The returned byte offset matches the pointer result of Alliance's `isvdd` macro;
    /// matching is case-sensitive and may match a substring within the final field.
    #[must_use]
    pub fn find_vdd(&self, name: Option<&OsStr>) -> Option<usize> {
        find_in_final_field(
            name?.as_encoded_bytes(),
            self.vdd_name.as_encoded_bytes(),
            self.separator,
        )
    }

    /// Finds the configured ground name in the final MBK name field.
    ///
    /// The returned byte offset matches the pointer result of Alliance's `isvss` macro;
    /// matching is case-sensitive and may match a substring within the final field.
    #[must_use]
    pub fn find_vss(&self, name: Option<&OsStr>) -> Option<usize> {
        find_in_final_field(
            name?.as_encoded_bytes(),
            self.vss_name.as_encoded_bytes(),
            self.separator,
        )
    }

    /// Reads the string settings from the process environment.
    #[must_use]
    pub fn from_environment() -> Self {
        Self::from_lookup(|name| std::env::var_os(name))
    }

    /// Builds string settings from an environment-variable lookup function.
    #[must_use]
    pub fn from_lookup(mut lookup: impl FnMut(&str) -> Option<OsString>) -> Self {
        let defaults = Self::default();
        let separator = lookup("MBK_SEPAR").map_or(defaults.separator, |value| {
            value.as_encoded_bytes().first().copied().unwrap_or(0)
        });
        Self {
            vdd_name: lookup("MBK_VDD").unwrap_or(defaults.vdd_name),
            vss_name: lookup("MBK_VSS").unwrap_or(defaults.vss_name),
            clock_name: lookup("MBK_CK").unwrap_or(defaults.clock_name),
            separator,
            input_filter: lookup("MBK_IN_FILTER"),
            output_filter: lookup("MBK_OUT_FILTER"),
            filter_suffix: lookup("MBK_FILTER_SFX"),
        }
    }
}

/// File-open tracing behavior selected by `MBK_TRACE_FILE`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MbkFileTraceMode {
    /// No file-open tracing.
    #[default]
    Disabled,
    /// Emit the regular file-open trace for every attempt (`Y` or `all`).
    Always,
    /// Emit the verbose file-open information (`yes`).
    Verbose,
    /// Emit the regular trace only when opening succeeded (`true`).
    Successful,
}

impl MbkFileTraceMode {
    /// Parses an `MBK_TRACE_FILE` value using Alliance's accepted spellings.
    #[must_use]
    pub fn from_value(value: Option<&OsStr>) -> Self {
        match value.and_then(OsStr::to_str) {
            Some("true") => Self::Successful,
            Some("yes") => Self::Verbose,
            Some("Y" | "all") => Self::Always,
            _ => Self::Disabled,
        }
    }

    /// Reads the current `MBK_TRACE_FILE` environment value.
    #[must_use]
    pub fn from_environment() -> Self {
        Self::from_value(std::env::var_os("MBK_TRACE_FILE").as_deref())
    }

    /// Returns the numeric Alliance `TRACE_FILE` value.
    #[must_use]
    pub const fn code(self) -> i32 {
        match self {
            Self::Disabled => 0,
            Self::Always => 1,
            Self::Verbose => 2,
            Self::Successful => 3,
        }
    }
}

/// Scalar mode and layout settings initialized by Alliance `mbkenv`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MbkRuntimeSettings {
    /// Enables `mbkgetenv` tracing for the upstream values `yes` and `Y`.
    pub trace_getenv: bool,
    /// Enables MBK debug mode for the upstream value `yes`.
    pub debug_mode: bool,
    /// Enables MBK trace mode for the upstream value `yes`.
    pub trace_mode: bool,
    /// Enables MBK fast mode for the upstream value `yes`.
    pub fast_mode: bool,
    /// File-open tracing selection.
    pub trace_file: MbkFileTraceMode,
    /// Distance scale, initialized from `MBK_SCALE_X` (default `100`).
    pub scale_x: i64,
    /// X grid size (default `5`).
    pub x_grid: i64,
    /// Y grid size (default `5`).
    pub y_grid: i64,
    /// Y slice size (default `50`).
    pub y_slice: i64,
    /// VSS wire width (default `6`).
    pub width_vss: i64,
    /// VDD wire width (default `6`).
    pub width_vdd: i64,
    /// Track widths for ALU1 through ALU8 (defaults `[2, 2, 2, 2, 2, 2, 2, 0]`).
    pub track_widths: [i64; 8],
    /// Track spacings for ALU1 through ALU8 (defaults `[3, 3, 3, 3, 8, 8, 8, 0]`).
    pub track_spacings: [i64; 8],
}

impl Default for MbkRuntimeSettings {
    fn default() -> Self {
        Self {
            trace_getenv: false,
            debug_mode: false,
            trace_mode: false,
            fast_mode: false,
            trace_file: MbkFileTraceMode::Disabled,
            scale_x: 100,
            x_grid: 5,
            y_grid: 5,
            y_slice: 50,
            width_vss: 6,
            width_vdd: 6,
            track_widths: [2, 2, 2, 2, 2, 2, 2, 0],
            track_spacings: [3, 3, 3, 3, 8, 8, 8, 0],
        }
    }
}

impl MbkRuntimeSettings {
    /// Reads the scalar mode and layout settings from the process environment.
    pub fn from_environment() -> Self {
        Self::from_lookup(|name| std::env::var_os(name))
    }

    /// Builds scalar settings from an environment-variable lookup function.
    pub fn from_lookup(mut lookup: impl FnMut(&str) -> Option<OsString>) -> Self {
        let defaults = Self::default();
        let trace_getenv = lookup("MBK_TRACE_GETENV")
            .is_some_and(|value| matches!(value.to_str(), Some("yes" | "Y")));
        let debug_mode = env_is_yes(lookup("MBK_DEBUG_MODE"));
        let trace_mode = env_is_yes(lookup("MBK_TRACE_MODE"));
        let fast_mode = env_is_yes(lookup("MBK_FAST_MODE"));
        let trace_file = MbkFileTraceMode::from_value(lookup("MBK_TRACE_FILE").as_deref());
        let mut settings = Self {
            trace_getenv,
            debug_mode,
            trace_mode,
            fast_mode,
            trace_file,
            scale_x: read_atoi(&mut lookup, "MBK_SCALE_X", defaults.scale_x),
            x_grid: read_atoi(&mut lookup, "MBK_X_GRID", defaults.x_grid),
            y_grid: read_atoi(&mut lookup, "MBK_Y_GRID", defaults.y_grid),
            y_slice: read_atoi(&mut lookup, "MBK_Y_SLICE", defaults.y_slice),
            width_vss: read_atoi(&mut lookup, "MBK_WIDTH_VSS", defaults.width_vss),
            width_vdd: read_atoi(&mut lookup, "MBK_WIDTH_VDD", defaults.width_vdd),
            ..defaults
        };
        settings.track_widths = std::array::from_fn(|index| {
            let variable = format!("MBK_TRACK_WIDTH_ALU{}", index + 1);
            read_atoi(&mut lookup, &variable, defaults.track_widths[index])
        });
        settings.track_spacings = std::array::from_fn(|index| {
            let variable = format!("MBK_TRACK_SPACING_ALU{}", index + 1);
            read_atoi(&mut lookup, &variable, defaults.track_spacings[index])
        });
        settings
    }
}

/// Reads an environment value with Alliance `mbkgetenv` trace behavior.
///
/// A missing `name` safely returns `None` after emitting Alliance's null-name diagnostic;
/// unlike the C function, this does not pass a null pointer to `getenv`. Values are returned
/// as owned `OsString`s rather than borrowed pointers into the process environment.
pub fn mbkgetenv(
    name: Option<&OsStr>,
    trace_getenv: bool,
    mut lookup: impl FnMut(&OsStr) -> Option<OsString>,
    output: &mut impl std::io::Write,
) -> std::io::Result<Option<OsString>> {
    if name.is_none() {
        output.write_all(b"--- mbk --- ERROR : mbkgetenv(NULL)\n")?;
    }
    let value = name.and_then(&mut lookup);
    if trace_getenv {
        output.write_all(b"--- mbk --- mbkgetenv ")?;
        write_c_string_bytes(output, name)?;
        output.write_all(b" : ")?;
        write_c_string_bytes(output, value.as_deref())?;
        output.write_all(b"\n")?;
    }
    Ok(value)
}

fn write_c_string_bytes(
    output: &mut impl std::io::Write,
    value: Option<&OsStr>,
) -> std::io::Result<()> {
    if let Some(value) = value {
        let bytes = value.as_encoded_bytes();
        let c_string = &bytes[..bytes
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(bytes.len())];
        output.write_all(c_string)?;
    } else {
        output.write_all(b"NULL")?;
    }
    Ok(())
}

fn env_is_yes(value: Option<OsString>) -> bool {
    value.is_some_and(|value| value.to_str() == Some("yes"))
}

fn read_atoi(
    lookup: &mut impl FnMut(&str) -> Option<OsString>,
    variable: &str,
    default: i64,
) -> i64 {
    lookup(variable).map_or(default, |value| alliance_atoi(&value))
}

fn alliance_atoi(value: &OsStr) -> i64 {
    let bytes = value.as_encoded_bytes();
    let mut index = 0;
    while bytes.get(index).is_some_and(u8::is_ascii_whitespace) {
        index += 1;
    }
    let negative = match bytes.get(index) {
        Some(b'-') => {
            index += 1;
            true
        }
        Some(b'+') => {
            index += 1;
            false
        }
        _ => false,
    };
    let mut parsed = 0_i32;
    let mut digits = 0;
    while let Some(byte @ b'0'..=b'9') = bytes.get(index) {
        parsed = parsed
            .wrapping_mul(10)
            .wrapping_add(i32::from(*byte - b'0'));
        digits += 1;
        index += 1;
    }
    if digits == 0 {
        return 0;
    }
    if negative {
        parsed = parsed.wrapping_neg();
    }
    i64::from(parsed)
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
    use super::{
        LogicalFormat, MbkFileTraceMode, MbkFormatError, MbkFormatSettings, MbkLibrarySettings,
        MbkRuntimeSettings, MbkStringSettings, PhysicalFormat, mbkgetenv,
    };
    use std::collections::HashMap;
    use std::ffi::{OsStr, OsString};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn settings(values: &[(&str, &str)]) -> Result<MbkFormatSettings, MbkFormatError> {
        let values = values
            .iter()
            .map(|(key, value)| ((*key).to_owned(), OsString::from(value)))
            .collect::<HashMap<_, _>>();
        MbkFormatSettings::from_lookup(|key| values.get(key).cloned())
    }

    fn runtime_settings(values: &[(&str, &str)]) -> MbkRuntimeSettings {
        let values = values
            .iter()
            .map(|(key, value)| ((*key).to_owned(), OsString::from(value)))
            .collect::<HashMap<_, _>>();
        MbkRuntimeSettings::from_lookup(|key| values.get(key).cloned())
    }

    fn library_settings(values: &[(&str, &str)]) -> MbkLibrarySettings {
        let values = values
            .iter()
            .map(|(key, value)| ((*key).to_owned(), OsString::from(value)))
            .collect::<HashMap<_, _>>();
        MbkLibrarySettings::from_lookup(|key| values.get(key).cloned())
    }

    fn string_settings(values: &[(&str, &str)]) -> MbkStringSettings {
        let values = values
            .iter()
            .map(|(key, value)| ((*key).to_owned(), OsString::from(value)))
            .collect::<HashMap<_, _>>();
        MbkStringSettings::from_lookup(|key| values.get(key).cloned())
    }

    struct TemporaryDirectory(PathBuf);

    impl TemporaryDirectory {
        fn new() -> Self {
            static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(1);
            let path = std::env::temp_dir().join(format!(
                "maelstrom-concord-mbk-{}-{}",
                std::process::id(),
                NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&path).expect("create unique temporary directory");
            Self(path)
        }

        fn path(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl Drop for TemporaryDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn string_settings_match_alliance_defaults_and_environment_values() {
        let defaults = MbkStringSettings::default();
        assert_eq!(string_settings(&[]), defaults);
        assert_eq!(defaults.vdd_name, OsString::from("vdd"));
        assert_eq!(defaults.vss_name, OsString::from("vss"));
        assert_eq!(defaults.clock_name, OsString::from("ck"));
        assert_eq!(defaults.separator, b'.');
        assert_eq!(defaults.input_filter, None);
        assert_eq!(defaults.output_filter, None);
        assert_eq!(defaults.filter_suffix, None);

        let configured = string_settings(&[
            ("MBK_VDD", "VDD_CORE"),
            ("MBK_VSS", "GND"),
            ("MBK_CK", "CLK"),
            ("MBK_SEPAR", "::"),
            ("MBK_IN_FILTER", "gzip -dc"),
            ("MBK_OUT_FILTER", "gzip -c"),
            ("MBK_FILTER_SFX", ".gz"),
        ]);
        assert_eq!(configured.vdd_name, OsString::from("VDD_CORE"));
        assert_eq!(configured.vss_name, OsString::from("GND"));
        assert_eq!(configured.clock_name, OsString::from("CLK"));
        assert_eq!(configured.separator, b':');
        assert_eq!(configured.input_filter, Some(OsString::from("gzip -dc")));
        assert_eq!(configured.output_filter, Some(OsString::from("gzip -c")));
        assert_eq!(configured.filter_suffix, Some(OsString::from(".gz")));
    }

    #[test]
    fn is_clock_name_matches_alliance_exact_comparison() {
        let defaults = MbkStringSettings::default();
        assert!(defaults.is_clock_name(Some(OsStr::new("ck"))));
        assert!(!defaults.is_clock_name(Some(OsStr::new("CK"))));
        assert!(!defaults.is_clock_name(None));

        let configured = string_settings(&[("MBK_CK", "CLK")]);
        assert!(configured.is_clock_name(Some(OsStr::new("CLK"))));
        assert!(!configured.is_clock_name(Some(OsStr::new("clk"))));
        assert!(!configured.is_clock_name(Some(OsStr::new("CLK0"))));
    }

    #[test]
    fn power_and_ground_helpers_search_only_the_final_name_field() {
        let defaults = MbkStringSettings::default();
        assert_eq!(defaults.find_vdd(Some(OsStr::new("chip.vdd"))), Some(5));
        assert_eq!(
            defaults.find_vdd(Some(OsStr::new("chip.vdd_core"))),
            Some(5)
        );
        assert_eq!(defaults.find_vdd(Some(OsStr::new("vdd.chip"))), None);
        assert_eq!(defaults.find_vdd(None), None);
        assert_eq!(
            defaults.find_vdd(Some(OsStr::new("chip.vdd\0ignored"))),
            Some(5)
        );
        assert_eq!(defaults.find_vss(Some(OsStr::new("chip.vss"))), Some(5));

        let configured = string_settings(&[("MBK_VSS", "GND"), ("MBK_SEPAR", ":")]);
        assert_eq!(
            configured.find_vss(Some(OsStr::new("chip:ground:GND"))),
            Some(12)
        );
        assert_eq!(configured.find_vss(Some(OsStr::new("GND:chip"))), None);

        let empty_name = string_settings(&[("MBK_VDD", "")]);
        assert_eq!(empty_name.find_vdd(Some(OsStr::new("chip.vss"))), Some(5));
    }

    #[cfg(unix)]
    #[test]
    fn power_helpers_compare_non_unicode_names_without_lossy_conversion() {
        use std::os::unix::ffi::OsStringExt;

        let settings = MbkStringSettings::from_lookup(|key| {
            (key == "MBK_VDD").then(|| OsString::from_vec(vec![0xff]))
        });
        let name = OsString::from_vec(vec![b'c', b'h', b'i', b'p', b'.', 0xff]);

        assert_eq!(settings.find_vdd(Some(&name)), Some(5));
    }

    #[test]
    fn string_settings_preserve_empty_filters_and_nul_separator() {
        let configured =
            string_settings(&[("MBK_VDD", ""), ("MBK_SEPAR", ""), ("MBK_IN_FILTER", "")]);
        assert_eq!(configured.vdd_name, OsString::new());
        assert_eq!(configured.separator, 0);
        assert_eq!(configured.input_filter, Some(OsString::new()));
        assert_eq!(configured.output_filter, None);
        assert_eq!(configured.filter_suffix, None);
    }

    #[test]
    fn library_settings_match_alliance_defaults_and_preserve_search_order() {
        let defaults = MbkLibrarySettings::default();
        assert_eq!(library_settings(&[]), defaults);
        assert_eq!(defaults.work_library, PathBuf::from("."));
        assert_eq!(defaults.catalog_libraries, [PathBuf::from(".")]);
        assert_eq!(defaults.catalog_name, OsString::from("CATAL"));

        let configured = library_settings(&[
            ("MBK_WORK_LIB", "/work"),
            ("MBK_CATA_LIB", "/read/first:/read/second"),
            ("MBK_CATAL_NAME", "CELLS"),
        ]);
        assert_eq!(configured.work_library, PathBuf::from("/work"));
        assert_eq!(
            configured.catalog_libraries,
            [PathBuf::from("/read/first"), PathBuf::from("/read/second")]
        );
        assert_eq!(configured.catalog_name, OsString::from("CELLS"));
    }

    #[test]
    fn filepath_searches_work_library_then_catalog_libraries_in_order() {
        use std::ffi::OsStr;

        let temporary = TemporaryDirectory::new();
        let work = temporary.path().join("work");
        let first_catalog = temporary.path().join("catalog-first");
        let second_catalog = temporary.path().join("catalog-second");
        std::fs::create_dir(&work).expect("create work library");
        std::fs::create_dir(&first_catalog).expect("create first catalog library");
        std::fs::create_dir(&second_catalog).expect("create second catalog library");
        let libraries = MbkLibrarySettings {
            work_library: work.clone(),
            catalog_libraries: vec![first_catalog.clone(), second_catalog.clone()],
            catalog_name: OsString::from("CATAL"),
        };
        let filters = MbkStringSettings::default();
        let work_file = work.join("top.vst");
        let first_catalog_file = first_catalog.join("top.vst");
        let second_catalog_file = second_catalog.join("top.vst");
        std::fs::write(&first_catalog_file, b"first").expect("write first catalog file");
        std::fs::write(&second_catalog_file, b"second").expect("write second catalog file");

        assert_eq!(
            libraries.find_file_path(OsStr::new("top"), Some(OsStr::new("vst")), &filters),
            Some(first_catalog_file.clone())
        );
        std::fs::remove_file(&first_catalog_file).expect("remove first catalog file");
        assert_eq!(
            libraries.find_file_path(OsStr::new("top"), Some(OsStr::new("vst")), &filters),
            Some(second_catalog_file)
        );
        std::fs::write(&work_file, b"work").expect("write working-library file");
        assert_eq!(
            libraries.find_file_path(OsStr::new("top"), Some(OsStr::new("vst")), &filters),
            Some(work_file)
        );
    }

    #[test]
    fn filepath_prefers_plain_files_and_searches_filtered_files_only_when_configured() {
        use std::ffi::OsStr;

        let temporary = TemporaryDirectory::new();
        let libraries = MbkLibrarySettings {
            work_library: temporary.path().to_owned(),
            catalog_libraries: Vec::new(),
            catalog_name: OsString::from("CATAL"),
        };
        let filtered_file = temporary.path().join("top.vst.gz");
        std::fs::write(&filtered_file, b"filtered").expect("write filtered file");
        let suffix_only = string_settings(&[("MBK_FILTER_SFX", ".gz")]);

        assert_eq!(
            libraries.find_file_path(OsStr::new("top"), Some(OsStr::new("vst")), &suffix_only),
            None
        );
        let configured =
            string_settings(&[("MBK_IN_FILTER", "gzip -dc"), ("MBK_FILTER_SFX", ".gz")]);
        assert_eq!(
            libraries.find_file_path(OsStr::new("top"), Some(OsStr::new("vst")), &configured),
            Some(filtered_file.clone())
        );
        let catalog = temporary.path().join("catalog");
        std::fs::create_dir(&catalog).expect("create catalog library");
        let catalog_plain_file = catalog.join("top.vst");
        std::fs::write(&catalog_plain_file, b"catalog").expect("write catalog file");
        let libraries_with_catalog = MbkLibrarySettings {
            catalog_libraries: vec![catalog],
            ..libraries.clone()
        };
        assert_eq!(
            libraries_with_catalog.find_file_path(
                OsStr::new("top"),
                Some(OsStr::new("vst")),
                &configured
            ),
            Some(filtered_file.clone())
        );
        let plain_file = temporary.path().join("top.vst");
        std::fs::write(&plain_file, b"plain").expect("write plain file");
        assert_eq!(
            libraries.find_file_path(OsStr::new("top"), Some(OsStr::new("vst")), &configured),
            Some(plain_file)
        );

        let extensionless_file = temporary.path().join("raw.gz");
        std::fs::write(&extensionless_file, b"filtered").expect("write extensionless file");
        assert_eq!(
            libraries.find_file_path(OsStr::new("raw"), None, &configured),
            Some(extensionless_file)
        );
    }

    #[cfg(unix)]
    #[test]
    fn filepath_preserves_non_unicode_filename_bytes() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStringExt;

        let temporary = TemporaryDirectory::new();
        let libraries = MbkLibrarySettings {
            work_library: temporary.path().to_owned(),
            catalog_libraries: Vec::new(),
            catalog_name: OsString::from("CATAL"),
        };
        let name = OsString::from_vec(vec![b'c', b'e', b'l', b'l', 0xff]);
        let path = temporary.path().join(&name);
        std::fs::write(&path, b"contents").expect("write non-Unicode filename");

        assert_eq!(
            libraries.find_file_path(&name, None, &MbkStringSettings::default()),
            Some(path)
        );
        assert!(OsStr::new(&name).as_encoded_bytes().contains(&0xff));
    }

    #[test]
    fn mbkunlink_removes_only_working_library_files() {
        use std::ffi::OsStr;

        let temporary = TemporaryDirectory::new();
        let work = temporary.path().join("work");
        let catalog = temporary.path().join("catalog");
        std::fs::create_dir(&work).expect("create work library");
        std::fs::create_dir(&catalog).expect("create catalog library");
        let libraries = MbkLibrarySettings {
            work_library: work.clone(),
            catalog_libraries: vec![catalog.clone()],
            catalog_name: OsString::from("CATAL"),
        };
        let working_file = work.join("cell.vst");
        let catalog_file = catalog.join("cell.vst");
        let extensionless_file = work.join("raw");
        std::fs::write(&working_file, b"working").expect("write working file");
        std::fs::write(&catalog_file, b"catalog").expect("write catalog file");
        std::fs::write(&extensionless_file, b"raw").expect("write extensionless file");

        libraries
            .unlink_working_file(OsStr::new("cell"), Some(OsStr::new("vst")))
            .expect("remove file with extension from work library");
        assert!(!working_file.exists());
        assert_eq!(
            std::fs::read(&catalog_file).expect("catalog file remains"),
            b"catalog"
        );
        libraries
            .unlink_working_file(OsStr::new("raw"), None)
            .expect("remove extensionless file from work library");
        assert!(!extensionless_file.exists());
        assert_eq!(
            libraries
                .unlink_working_file(OsStr::new("missing"), None)
                .expect_err("missing work file should return the OS error")
                .kind(),
            std::io::ErrorKind::NotFound
        );
    }

    #[test]
    fn catalog_path_splitting_matches_alliance_empty_and_trailing_components() {
        let empty = library_settings(&[("MBK_CATA_LIB", "")]);
        assert!(empty.catalog_libraries.is_empty());

        let paths = library_settings(&[("MBK_CATA_LIB", "/one::/three:")]);
        assert_eq!(
            paths.catalog_libraries,
            [
                PathBuf::from("/one"),
                PathBuf::from(""),
                PathBuf::from("/three")
            ]
        );

        let empty_work = library_settings(&[("MBK_WORK_LIB", "")]);
        assert_eq!(empty_work.work_library, PathBuf::from(""));
    }

    #[test]
    fn mbkgetenv_returns_values_and_emits_alliance_trace() {
        let values = HashMap::from([(OsString::from("MBK_TEST_VALUE"), OsString::from("found"))]);
        let mut output = Vec::new();
        let value = mbkgetenv(
            Some(OsStr::new("MBK_TEST_VALUE")),
            true,
            |name| values.get(name).cloned(),
            &mut output,
        )
        .expect("write trace");

        assert_eq!(value, Some(OsString::from("found")));
        assert_eq!(output, b"--- mbk --- mbkgetenv MBK_TEST_VALUE : found\n");

        output.clear();
        let missing = mbkgetenv(
            Some(OsStr::new("MBK_MISSING_VALUE")),
            true,
            |_| None,
            &mut output,
        )
        .expect("write missing-value trace");
        assert_eq!(missing, None);
        assert_eq!(output, b"--- mbk --- mbkgetenv MBK_MISSING_VALUE : NULL\n");
    }

    #[test]
    fn mbkgetenv_reports_null_names_without_calling_the_lookup() {
        let mut output = Vec::new();
        let value = mbkgetenv(
            None,
            true,
            |_| panic!("null name must not be looked up"),
            &mut output,
        )
        .expect("write null-name diagnostics");

        assert_eq!(value, None);
        assert_eq!(
            output,
            b"--- mbk --- ERROR : mbkgetenv(NULL)\n--- mbk --- mbkgetenv NULL : NULL\n"
        );
    }

    #[test]
    fn runtime_settings_match_alliance_defaults() {
        let defaults = MbkRuntimeSettings::default();
        assert_eq!(runtime_settings(&[]), defaults);
        assert_eq!(defaults.trace_file.code(), 0);
        assert_eq!(defaults.scale_x, 100);
        assert_eq!(defaults.x_grid, 5);
        assert_eq!(defaults.y_grid, 5);
        assert_eq!(defaults.y_slice, 50);
        assert_eq!(defaults.width_vss, 6);
        assert_eq!(defaults.width_vdd, 6);
        assert_eq!(defaults.track_widths, [2, 2, 2, 2, 2, 2, 2, 0]);
        assert_eq!(defaults.track_spacings, [3, 3, 3, 3, 8, 8, 8, 0]);
    }

    #[test]
    fn runtime_mode_switches_and_file_tracing_match_alliance_values() {
        let enabled = runtime_settings(&[
            ("MBK_TRACE_GETENV", "Y"),
            ("MBK_DEBUG_MODE", "yes"),
            ("MBK_TRACE_MODE", "yes"),
            ("MBK_FAST_MODE", "yes"),
            ("MBK_TRACE_FILE", "true"),
        ]);
        assert!(enabled.trace_getenv);
        assert!(enabled.debug_mode);
        assert!(enabled.trace_mode);
        assert!(enabled.fast_mode);
        assert_eq!(enabled.trace_file, MbkFileTraceMode::Successful);
        assert_eq!(enabled.trace_file.code(), 3);

        for (value, expected, code) in [
            ("yes", MbkFileTraceMode::Verbose, 2),
            ("Y", MbkFileTraceMode::Always, 1),
            ("all", MbkFileTraceMode::Always, 1),
            ("true", MbkFileTraceMode::Successful, 3),
            ("True", MbkFileTraceMode::Disabled, 0),
        ] {
            let parsed = runtime_settings(&[("MBK_TRACE_FILE", value)]);
            assert_eq!(parsed.trace_file, expected, "trace value {value}");
            assert_eq!(parsed.trace_file.code(), code, "trace value {value}");
        }

        let disabled = runtime_settings(&[
            ("MBK_TRACE_GETENV", "true"),
            ("MBK_DEBUG_MODE", "Y"),
            ("MBK_TRACE_MODE", "YES"),
            ("MBK_FAST_MODE", "1"),
        ]);
        assert!(!disabled.trace_getenv);
        assert!(!disabled.debug_mode);
        assert!(!disabled.trace_mode);
        assert!(!disabled.fast_mode);
    }

    #[test]
    fn runtime_numeric_settings_follow_atoi_prefix_behavior() {
        let parsed = runtime_settings(&[
            ("MBK_SCALE_X", "  -12units"),
            ("MBK_X_GRID", "+7grid"),
            ("MBK_Y_GRID", "not-a-number"),
            ("MBK_Y_SLICE", "50.9"),
            ("MBK_WIDTH_VSS", "-4x"),
            ("MBK_WIDTH_VDD", ""),
            ("MBK_TRACK_WIDTH_ALU2", "9units"),
            ("MBK_TRACK_WIDTH_ALU8", "bad"),
            ("MBK_TRACK_SPACING_ALU5", "14x"),
        ]);
        assert_eq!(parsed.scale_x, -12);
        assert_eq!(parsed.x_grid, 7);
        assert_eq!(parsed.y_grid, 0);
        assert_eq!(parsed.y_slice, 50);
        assert_eq!(parsed.width_vss, -4);
        assert_eq!(parsed.width_vdd, 0);
        assert_eq!(parsed.track_widths[1], 9);
        assert_eq!(parsed.track_widths[7], 0);
        assert_eq!(parsed.track_spacings[4], 14);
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
