pub const UPSTREAM_HEADERS: &[&str] = &["genpat.h"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeUnit {
    Virtual,
    Femtosecond,
    Picosecond,
    Nanosecond,
    Microsecond,
    Millisecond,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeUnitFactors {
    pub femtoseconds: f32,
    pub picoseconds: f32,
    pub nanoseconds: f32,
    pub microseconds: f32,
    pub milliseconds: f32,
}

impl TimeUnit {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "" | "vu" => Some(Self::Virtual),
            "fs" => Some(Self::Femtosecond),
            "ps" => Some(Self::Picosecond),
            "ns" => Some(Self::Nanosecond),
            "us" => Some(Self::Microsecond),
            "ms" => Some(Self::Millisecond),
            _ => None,
        }
    }

    pub const fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Virtual),
            1 => Some(Self::Femtosecond),
            2 => Some(Self::Picosecond),
            3 => Some(Self::Nanosecond),
            4 => Some(Self::Microsecond),
            5 => Some(Self::Millisecond),
            _ => None,
        }
    }

    pub const fn code(self) -> i32 {
        match self {
            Self::Virtual => 0,
            Self::Femtosecond => 1,
            Self::Picosecond => 2,
            Self::Nanosecond => 3,
            Self::Microsecond => 4,
            Self::Millisecond => 5,
        }
    }

    pub const fn factors(self) -> TimeUnitFactors {
        match self {
            Self::Virtual => TimeUnitFactors {
                femtoseconds: 0.0,
                picoseconds: 0.0,
                nanoseconds: 0.0,
                microseconds: 0.0,
                milliseconds: 0.0,
            },
            Self::Femtosecond => TimeUnitFactors {
                femtoseconds: 1.0,
                picoseconds: 1.0e3,
                nanoseconds: 1.0e6,
                microseconds: 1.0e9,
                milliseconds: 1.0e12,
            },
            Self::Picosecond => TimeUnitFactors {
                femtoseconds: 1.0e-3,
                picoseconds: 1.0,
                nanoseconds: 1.0e3,
                microseconds: 1.0e6,
                milliseconds: 1.0e9,
            },
            Self::Nanosecond => TimeUnitFactors {
                femtoseconds: 1.0e-6,
                picoseconds: 1.0e-3,
                nanoseconds: 1.0,
                microseconds: 1.0e3,
                milliseconds: 1.0e6,
            },
            Self::Microsecond => TimeUnitFactors {
                femtoseconds: 1.0e-9,
                picoseconds: 1.0e-6,
                nanoseconds: 1.0e-3,
                microseconds: 1.0,
                milliseconds: 1.0e3,
            },
            Self::Millisecond => TimeUnitFactors {
                femtoseconds: 1.0e-12,
                picoseconds: 1.0e-9,
                nanoseconds: 1.0e-6,
                microseconds: 1.0e-3,
                milliseconds: 1.0,
            },
        }
    }
}
