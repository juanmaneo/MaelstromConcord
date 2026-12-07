/// Header files installed by the upstream Alliance `druc` package.
pub const UPSTREAM_HEADERS: &[&str] = &["vrd.h"];

/// Identifies an RDS instance referenced by a DRUC rectangle annotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DrucInstanceId(u64);

impl DrucInstanceId {
    /// Creates an identifier for an RDS instance in the caller's database.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the identifier value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Identifies an RDS rectangle referenced by a DRUC equivalence link.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DrucRectangleId(u64);

impl DrucRectangleId {
    /// Creates an identifier for a rectangle in the caller's database.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the identifier value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Identifies the next DRUC rectangle annotation in the definition chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DrucDefinitionId(u64);

impl DrucDefinitionId {
    /// Creates an identifier for a definition record in the caller's database.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the identifier value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// DRUC metadata stored alongside a rectangle, corresponding to `DrucTypeStructPlusRect`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrucRectangleAnnotation {
    number: i32,
    instance: Option<DrucInstanceId>,
    next_equivalent: Option<DrucRectangleId>,
    next_definition: Option<DrucDefinitionId>,
}

impl DrucRectangleAnnotation {
    /// Creates annotation metadata; `number` is the rule or layer index in the source context.
    #[must_use]
    pub const fn new(
        number: i32,
        instance: Option<DrucInstanceId>,
        next_equivalent: Option<DrucRectangleId>,
        next_definition: Option<DrucDefinitionId>,
    ) -> Self {
        Self {
            number,
            instance,
            next_equivalent,
            next_definition,
        }
    }

    /// Returns the overloaded rule/layer number stored by the upstream record.
    #[must_use]
    pub const fn number(self) -> i32 {
        self.number
    }

    /// Returns the associated RDS instance identifier, if present.
    #[must_use]
    pub const fn instance(self) -> Option<DrucInstanceId> {
        self.instance
    }

    /// Returns the next equivalent rectangle identifier, if present.
    #[must_use]
    pub const fn next_equivalent(self) -> Option<DrucRectangleId> {
        self.next_equivalent
    }

    /// Returns the next definition-chain identifier, if present.
    #[must_use]
    pub const fn next_definition(self) -> Option<DrucDefinitionId> {
        self.next_definition
    }
}

/// Rule-number to human-readable comment mappings used by DRUC error reporting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrucRuleComments {
    comments: std::collections::BTreeMap<i64, String>,
}

impl DrucRuleComments {
    /// Creates an empty rule-comment table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds or replaces the comment associated with a rule number.
    pub fn set(&mut self, rule: i64, comment: impl Into<String>) {
        self.comments.insert(rule, comment.into());
    }

    /// Returns the comment associated with a rule number.
    #[must_use]
    pub fn get(&self, rule: i64) -> Option<&str> {
        self.comments.get(&rule).map(String::as_str)
    }

    /// Returns the rule comment or the source-compatible `"No comment"` fallback.
    #[must_use]
    pub fn get_or_default(&self, rule: i64) -> &str {
        match self.get(rule) {
            Some(comment) => comment,
            None => "No comment",
        }
    }
}
