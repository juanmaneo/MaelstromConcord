use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_PHYSICAL_DATABASE_ID: AtomicU64 = AtomicU64::new(1);

pub type PhysicalUnit = i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicalFigureId {
    database: u64,
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalFigureMode {
    All,
    Peripheral,
}

impl PhysicalFigureMode {
    pub const fn from_code(code: char) -> Self {
        if code == 'A' {
            Self::All
        } else {
            Self::Peripheral
        }
    }

    pub const fn code(self) -> char {
        match self {
            Self::All => 'A',
            Self::Peripheral => 'P',
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AbutmentBox {
    x1: PhysicalUnit,
    y1: PhysicalUnit,
    x2: PhysicalUnit,
    y2: PhysicalUnit,
}

impl AbutmentBox {
    pub const fn new(
        x1: PhysicalUnit,
        y1: PhysicalUnit,
        x2: PhysicalUnit,
        y2: PhysicalUnit,
    ) -> Self {
        Self { x1, y1, x2, y2 }
    }

    pub const fn get_x1(&self) -> PhysicalUnit {
        self.x1
    }

    pub const fn get_y1(&self) -> PhysicalUnit {
        self.y1
    }

    pub const fn get_x2(&self) -> PhysicalUnit {
        self.x2
    }

    pub const fn get_y2(&self) -> PhysicalUnit {
        self.y2
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalFigure {
    name: String,
    mode: PhysicalFigureMode,
    abutment_box: AbutmentBox,
}

impl PhysicalFigure {
    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub const fn get_mode(&self) -> PhysicalFigureMode {
        self.mode
    }

    pub const fn get_abutment_box(&self) -> AbutmentBox {
        self.abutment_box
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalError {
    EmptyName,
    DuplicateFigure,
    InvalidFigure,
}

#[derive(Debug)]
pub struct PhysicalDatabase {
    id: u64,
    figures: Vec<Option<PhysicalFigure>>,
    figure_names: HashMap<String, usize>,
}

impl Default for PhysicalDatabase {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicalDatabase {
    pub fn new() -> Self {
        Self {
            id: NEXT_PHYSICAL_DATABASE_ID.fetch_add(1, Ordering::Relaxed),
            figures: Vec::new(),
            figure_names: HashMap::new(),
        }
    }

    pub fn create_figure(
        &mut self,
        name: impl Into<String>,
    ) -> Result<PhysicalFigureId, PhysicalError> {
        let name = name.into();
        if name.is_empty() {
            return Err(PhysicalError::EmptyName);
        }
        if self.figure_names.contains_key(&name) {
            return Err(PhysicalError::DuplicateFigure);
        }

        let index = self.figures.len();
        self.figures.push(Some(PhysicalFigure {
            name: name.clone(),
            mode: PhysicalFigureMode::All,
            abutment_box: AbutmentBox::default(),
        }));
        self.figure_names.insert(name, index);
        Ok(PhysicalFigureId {
            database: self.id,
            index,
        })
    }

    pub fn get_figure_by_name(&self, name: &str) -> Option<PhysicalFigureId> {
        self.figure_names.get(name).map(|index| PhysicalFigureId {
            database: self.id,
            index: *index,
        })
    }

    pub fn get_figure(&self, id: PhysicalFigureId) -> Result<&PhysicalFigure, PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidFigure);
        }
        self.figures
            .get(id.index)
            .and_then(Option::as_ref)
            .ok_or(PhysicalError::InvalidFigure)
    }

    pub fn get_figures(&self) -> Vec<PhysicalFigureId> {
        self.figures
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(index, figure)| {
                figure.as_ref().map(|_| PhysicalFigureId {
                    database: self.id,
                    index,
                })
            })
            .collect()
    }

    pub fn set_abutment_box(
        &mut self,
        id: PhysicalFigureId,
        abutment_box: AbutmentBox,
    ) -> Result<(), PhysicalError> {
        self.get_figure_mut(id)?.abutment_box = abutment_box;
        Ok(())
    }

    pub fn set_figure_mode(
        &mut self,
        id: PhysicalFigureId,
        mode: PhysicalFigureMode,
    ) -> Result<(), PhysicalError> {
        self.get_figure_mut(id)?.mode = mode;
        Ok(())
    }

    pub fn delete_figure(&mut self, id: PhysicalFigureId) -> Result<(), PhysicalError> {
        let name = self.get_figure(id)?.name.clone();
        self.figures[id.index] = None;
        self.figure_names.remove(&name);
        Ok(())
    }

    fn get_figure_mut(
        &mut self,
        id: PhysicalFigureId,
    ) -> Result<&mut PhysicalFigure, PhysicalError> {
        if id.database != self.id {
            return Err(PhysicalError::InvalidFigure);
        }
        self.figures
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(PhysicalError::InvalidFigure)
    }
}

#[cfg(test)]
mod tests {
    use super::{AbutmentBox, PhysicalDatabase, PhysicalError, PhysicalFigureMode};

    #[test]
    fn creates_physical_figures_with_concord_defaults_and_lookup() {
        let mut database = PhysicalDatabase::new();
        assert!(database.get_figures().is_empty());

        let figure_id = database.create_figure("alu").unwrap();
        let figure = database.get_figure(figure_id).unwrap();
        assert_eq!(figure.get_name(), "alu");
        assert_eq!(figure.get_mode(), PhysicalFigureMode::All);
        assert_eq!(figure.get_mode().code(), 'A');
        assert_eq!(figure.get_abutment_box(), AbutmentBox::new(0, 0, 0, 0));
        assert_eq!(database.get_figure_by_name("alu"), Some(figure_id));
        assert_eq!(database.get_figure_by_name("missing"), None);
        assert_eq!(database.get_figures(), vec![figure_id]);
    }

    #[test]
    fn figure_enumeration_matches_concord_head_insertion_order() {
        let mut database = PhysicalDatabase::default();
        let first = database.create_figure("first").unwrap();
        let second = database.create_figure("second").unwrap();
        let third = database.create_figure("third").unwrap();

        assert_eq!(database.get_figures(), vec![third, second, first]);
    }

    #[test]
    fn rejects_empty_and_duplicate_names_without_mutating_figures() {
        let mut database = PhysicalDatabase::new();
        assert_eq!(database.create_figure(""), Err(PhysicalError::EmptyName));

        let first = database.create_figure("cell").unwrap();
        assert_eq!(
            database.create_figure("cell"),
            Err(PhysicalError::DuplicateFigure)
        );
        assert_eq!(database.get_figures(), vec![first]);
        assert_eq!(database.get_figure_by_name("cell"), Some(first));
    }

    #[test]
    fn updates_abutment_coordinates_without_normalizing_them() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("core").unwrap();
        let abutment = AbutmentBox::new(40, 30, -20, -10);

        database.set_abutment_box(figure, abutment).unwrap();
        assert_eq!(
            database.get_figure(figure).unwrap().get_abutment_box(),
            abutment
        );
        assert_eq!(abutment.get_x1(), 40);
        assert_eq!(abutment.get_y1(), 30);
        assert_eq!(abutment.get_x2(), -20);
        assert_eq!(abutment.get_y2(), -10);
        assert_eq!(
            database.set_abutment_box(figure, AbutmentBox::default()),
            Ok(())
        );
        assert_eq!(
            database.get_figure(figure).unwrap().get_abutment_box(),
            AbutmentBox::default()
        );
    }

    #[test]
    fn deleting_a_figure_invalidates_its_handle_and_releases_its_name() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("temporary").unwrap();

        assert_eq!(database.delete_figure(figure), Ok(()));
        assert_eq!(
            database.get_figure(figure),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            database.set_abutment_box(figure, AbutmentBox::default()),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            database.delete_figure(figure),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(database.get_figure_by_name("temporary"), None);
        assert!(database.get_figures().is_empty());

        let replacement = database.create_figure("temporary").unwrap();
        assert_ne!(replacement, figure);
    }

    #[test]
    fn rejects_handles_owned_by_another_database() {
        let mut first_database = PhysicalDatabase::new();
        let figure = first_database.create_figure("cell").unwrap();
        let mut second_database = PhysicalDatabase::new();
        let second_figure = second_database.create_figure("cell").unwrap();

        assert_eq!(
            second_database.get_figure(figure),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database.delete_figure(figure),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database.set_abutment_box(figure, AbutmentBox::default()),
            Err(PhysicalError::InvalidFigure)
        );
        assert_eq!(
            second_database
                .get_figure(second_figure)
                .unwrap()
                .get_name(),
            "cell"
        );
        assert_eq!(
            first_database.get_figure(figure).unwrap().get_name(),
            "cell"
        );
    }

    #[test]
    fn figure_mode_can_be_updated_and_rejects_stale_handles() {
        let mut database = PhysicalDatabase::new();
        let figure = database.create_figure("mode").unwrap();

        database
            .set_figure_mode(figure, PhysicalFigureMode::Peripheral)
            .unwrap();
        assert_eq!(
            database.get_figure(figure).unwrap().get_mode(),
            PhysicalFigureMode::Peripheral
        );
        database
            .set_figure_mode(figure, PhysicalFigureMode::All)
            .unwrap();
        assert_eq!(
            database.get_figure(figure).unwrap().get_mode(),
            PhysicalFigureMode::All
        );

        database.delete_figure(figure).unwrap();
        assert_eq!(
            database.set_figure_mode(figure, PhysicalFigureMode::All),
            Err(PhysicalError::InvalidFigure)
        );
    }

    #[test]
    fn physical_figure_modes_map_to_concord_mode_codes() {
        assert_eq!(PhysicalFigureMode::All.code(), 'A');
        assert_eq!(PhysicalFigureMode::Peripheral.code(), 'P');
        assert_eq!(PhysicalFigureMode::from_code('A'), PhysicalFigureMode::All);
        assert_eq!(
            PhysicalFigureMode::from_code('P'),
            PhysicalFigureMode::Peripheral
        );
        assert_eq!(
            PhysicalFigureMode::from_code('X'),
            PhysicalFigureMode::Peripheral
        );
    }
}
