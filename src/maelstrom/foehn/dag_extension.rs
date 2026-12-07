//! DAG metadata attached to a local net or instance handle.

/// The kind of database object represented by a [`DagEntity`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DagEntityKind {
    /// A net in a connectivity graph.
    Net,
    /// An instance in a connectivity graph.
    Instance,
    /// A database object that is neither a net nor an instance.
    Other,
}

/// A compact identifier for the instance driving a DAG net.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstanceId(u64);

impl InstanceId {
    /// Creates an instance identifier from the caller's database identifier.
    ///
    /// # Errors
    ///
    /// This constructor is infallible.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the underlying database identifier.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// A minimal local database entity carrying optional Foehn metadata.
///
/// Coriolis stores this property on Hurricane `DBo` objects. This local handle
/// provides the same ownership distinction without depending on unfinished
/// Hurricane property attachment APIs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DagEntity {
    kind: DagEntityKind,
    property: Option<DagProperty>,
}

impl DagEntity {
    /// Creates an entity without an attached DAG property.
    ///
    /// # Errors
    ///
    /// This constructor is infallible.
    #[must_use]
    pub const fn new(kind: DagEntityKind) -> Self {
        Self {
            kind,
            property: None,
        }
    }

    /// Returns the represented database-object kind.
    ///
    /// # Errors
    ///
    /// This accessor is infallible.
    #[must_use]
    pub const fn kind(&self) -> DagEntityKind {
        self.kind
    }
}

/// Foehn metadata stored on a net or instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DagProperty {
    flags: u64,
    min_depth: i32,
    max_depth: i32,
    driver: Option<InstanceId>,
}

impl DagProperty {
    const fn new() -> Self {
        Self {
            flags: 0,
            min_depth: -1,
            max_depth: -1,
            driver: None,
        }
    }
}

/// Operations on DAG properties, matching Foehn's registered `DagExtension` API.
#[derive(Debug, Clone, Copy, Default)]
pub struct DagExtension;

impl DagExtension {
    /// Marks an object ignored during direct propagation.
    pub const IGNORE: u64 = 1;
    /// Marks an object reached during direct propagation.
    pub const REACHED: u64 = 2;

    /// Attaches an empty DAG property if the entity does not already have one.
    ///
    /// Existing metadata is preserved, matching `DagExtension::create`.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn create(entity: &mut DagEntity) {
        if entity.property.is_none() {
            entity.property = Some(DagProperty::new());
        }
    }

    /// Reports whether a DAG property is attached to the entity.
    ///
    /// # Errors
    ///
    /// This query is infallible.
    #[must_use]
    pub const fn is_present(entity: &DagEntity) -> bool {
        entity.property.is_some()
    }

    /// Reports whether the attached property belongs to a net.
    ///
    /// # Errors
    ///
    /// This query is infallible.
    #[must_use]
    pub const fn is_net_owned(entity: &DagEntity) -> bool {
        entity.property.is_some() && matches!(entity.kind, DagEntityKind::Net)
    }

    /// Reports whether the attached property belongs to an instance.
    ///
    /// # Errors
    ///
    /// This query is infallible.
    #[must_use]
    pub const fn is_instance_owned(entity: &DagEntity) -> bool {
        entity.property.is_some() && matches!(entity.kind, DagEntityKind::Instance)
    }

    /// Returns the attached property's flags, or zero when no property exists.
    ///
    /// # Errors
    ///
    /// This query is infallible.
    #[must_use]
    pub const fn get_flags(entity: &DagEntity) -> u64 {
        match entity.property {
            Some(property) => property.flags,
            None => 0,
        }
    }

    /// Adds flags to the attached property; absent properties remain absent.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn set_flags(entity: &mut DagEntity, flags: u64) {
        if let Some(property) = entity.property.as_mut() {
            property.flags |= flags;
        }
    }

    /// Clears the selected flags from the attached property.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn reset_flags(entity: &mut DagEntity, flags: u64) {
        if let Some(property) = entity.property.as_mut() {
            property.flags &= !flags;
        }
    }

    /// Returns the minimum depth, or `-1` when no property exists.
    ///
    /// # Errors
    ///
    /// This query is infallible.
    #[must_use]
    pub const fn get_min_depth(entity: &DagEntity) -> i32 {
        match entity.property {
            Some(property) => property.min_depth,
            None => -1,
        }
    }

    /// Returns the maximum depth, or `-1` when no property exists.
    ///
    /// # Errors
    ///
    /// This query is infallible.
    #[must_use]
    pub const fn get_max_depth(entity: &DagEntity) -> i32 {
        match entity.property {
            Some(property) => property.max_depth,
            None => -1,
        }
    }

    /// Sets the minimum depth when a property exists.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn set_min_depth(entity: &mut DagEntity, depth: i32) {
        if let Some(property) = entity.property.as_mut() {
            property.min_depth = depth;
        }
    }

    /// Sets the maximum depth when a property exists.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    ///
    /// Unlike the pinned C++ inline setter, this stores into the maximum-depth
    /// field; the upstream setter mistakenly writes the minimum-depth field.
    pub fn set_max_depth(entity: &mut DagEntity, depth: i32) {
        if let Some(property) = entity.property.as_mut() {
            property.max_depth = depth;
        }
    }

    /// Returns the optional driver identifier stored on the property.
    ///
    /// # Errors
    ///
    /// This query is infallible.
    #[must_use]
    pub const fn get_driver(entity: &DagEntity) -> Option<InstanceId> {
        match entity.property {
            Some(property) => property.driver,
            None => None,
        }
    }

    /// Stores a driver identifier when a property exists.
    ///
    /// # Errors
    ///
    /// This operation is infallible.
    pub fn set_driver(entity: &mut DagEntity, driver: InstanceId) {
        if let Some(property) = entity.property.as_mut() {
            property.driver = Some(driver);
        }
    }
}
