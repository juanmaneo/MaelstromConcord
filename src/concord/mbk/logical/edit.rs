use std::collections::{HashMap, HashSet};
use std::mem;
use std::sync::Arc;

use super::{
    LogicalConnector, LogicalConnectorId, LogicalDatabase, LogicalError, LogicalFigure,
    LogicalFigureId, LogicalFigureMode, LogicalInstanceId, LogicalPassiveId, LogicalSignal,
    LogicalSignalId, LogicalSignalType, LogicalTransistorId, canonical_name, checked_figure_name,
};
use super::{LogicalInstance, LogicalPassive, LogicalTransistor};
use crate::concord::mbk::util::{InternedName, namealloc, natural_cmp, with_canonical};

fn connector_name(connectors: &[Option<LogicalConnector>], slot: usize) -> &str {
    connectors
        .get(slot)
        .and_then(Option::as_ref)
        .map_or("", |connector| connector.name.as_ref())
}

#[derive(Clone, Copy)]
enum ConnectorRadicalKind {
    Scalar,
    Vector,
}

fn connector_vector_index(suffix: &str) -> Result<i32, LogicalError> {
    if !suffix.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(LogicalError::InvalidConnectorVectorIndex);
    }
    if suffix.is_empty() {
        return Ok(0);
    }
    suffix
        .parse::<i32>()
        .map_err(|_| LogicalError::ConnectorVectorIndexOverflow)
}

impl LogicalFigure {
    // Only the `*` instance name may repeat, so the name lookup must keep pointing at the
    // newest live instance (the one Alliance finds first) or be dropped.
    fn reindex_instance_name(&mut self, name: &InternedName) {
        let newest = self
            .instances
            .iter()
            .rposition(|slot| slot.as_ref().is_some_and(|instance| instance.name == *name));
        match newest {
            Some(slot) => {
                self.instance_names.insert(Arc::clone(name), slot);
            }
            None => {
                self.instance_names.remove(name);
            }
        }
    }
}

impl LogicalDatabase {
    pub(super) fn signal_mut(
        &mut self,
        id: LogicalSignalId,
    ) -> Result<&mut LogicalSignal, LogicalError> {
        self.element_mut(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidSignal,
            |figure| &mut figure.signals,
        )
    }

    pub(super) fn connector_mut(
        &mut self,
        id: LogicalConnectorId,
    ) -> Result<&mut LogicalConnector, LogicalError> {
        self.element_mut(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidConnector,
            |figure| &mut figure.connectors,
        )
    }

    pub(super) fn instance_mut(
        &mut self,
        id: LogicalInstanceId,
    ) -> Result<&mut LogicalInstance, LogicalError> {
        self.element_mut(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidInstance,
            |figure| &mut figure.instances,
        )
    }

    pub(super) fn transistor_mut(
        &mut self,
        id: LogicalTransistorId,
    ) -> Result<&mut LogicalTransistor, LogicalError> {
        self.element_mut(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidTransistor,
            |figure| &mut figure.transistors,
        )
    }

    pub(super) fn passive_mut(
        &mut self,
        id: LogicalPassiveId,
    ) -> Result<&mut LogicalPassive, LogicalError> {
        self.element_mut(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidPassive,
            |figure| &mut figure.passives,
        )
    }

    fn take_element<T>(
        &mut self,
        database: u64,
        figure_index: usize,
        index: usize,
        error: LogicalError,
        pick: fn(&mut LogicalFigure) -> &mut [Option<T>],
    ) -> Result<bool, LogicalError> {
        let figure = self.figure_for_mut(database, figure_index, error)?;
        Ok(pick(figure).get_mut(index).and_then(Option::take).is_some())
    }

    /// Changes the load mode of a figure.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle.
    pub fn set_figure_mode(
        &mut self,
        figure_id: LogicalFigureId,
        mode: LogicalFigureMode,
    ) -> Result<(), LogicalError> {
        self.get_figure_mut(figure_id)?.mode = mode;
        Ok(())
    }

    /// Changes the signal block size (`setsigsize`).
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle,
    /// [`LogicalError::SignalBlocksAllocated`] once the figure had a signal, or
    /// [`LogicalError::InvalidSignalSize`] for a zero size.
    pub fn set_signal_size(
        &mut self,
        figure_id: LogicalFigureId,
        size: usize,
    ) -> Result<(), LogicalError> {
        let figure = self.get_figure_mut(figure_id)?;
        if figure.signal_blocks_allocated {
            return Err(LogicalError::SignalBlocksAllocated);
        }
        if size == 0 {
            return Err(LogicalError::InvalidSignalSize);
        }
        figure.signal_size = size;
        Ok(())
    }

    /// Adds a figure to the temporary model list (`addlomodel`).
    ///
    /// Model figures live in their own namespace, separate from the figures created by
    /// [`LogicalDatabase::create_figure`]. Upstream exits on a repeated name.
    ///
    /// # Errors
    /// Returns [`LogicalError::EmptyName`] or [`LogicalError::DuplicateFigure`].
    pub fn create_model_figure(&mut self, name: &str) -> Result<LogicalFigureId, LogicalError> {
        let canonical = checked_figure_name(name, &self.model_figure_names)?;
        let id = self.push_figure(Arc::clone(&canonical));
        self.model_figure_names.insert(canonical, id.index);
        Ok(id)
    }

    /// Looks up a model figure by case-insensitive name (`getlomodel`).
    #[must_use]
    pub fn get_model_figure(&self, name: &str) -> Option<LogicalFigureId> {
        with_canonical(name, |canonical| self.model_figure_names.get(canonical)).map(|index| {
            LogicalFigureId {
                database: self.id,
                index: *index,
            }
        })
    }

    /// Releases every model figure and invalidates their handles (`freelomodel`).
    pub fn free_model_figures(&mut self) {
        let freed = self
            .model_figure_names
            .drain()
            .map(|(_, index)| index)
            .collect::<HashSet<_>>();
        self.figures
            .iter_mut()
            .enumerate()
            .filter(|(index, _)| freed.contains(index))
            .for_each(|(_, slot)| *slot = None);
    }

    /// Deletes the signal with an Alliance index (`dellosig`).
    ///
    /// Returns `false` when no signal has the index. Connectors, instances and elements
    /// that referenced the signal keep handles that are now stale. If it has an RCN network,
    /// that network and its couplings are freed before the signal is removed.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle, or
    /// [`LogicalError::InvalidRcCoupling`] if the attached network contains a stale coupling
    /// reference during cleanup.
    pub fn delete_signal(
        &mut self,
        figure_id: LogicalFigureId,
        index: i64,
    ) -> Result<bool, LogicalError> {
        let network_id = {
            let figure = self.get_figure(figure_id)?;
            let Some(slot) = figure.signal_indexes.get(&index).copied() else {
                return Ok(false);
            };
            figure
                .rc_networks
                .get(&slot)
                .map(|network| network.get_id())
        };

        if let Some(network_id) = network_id {
            self.free_rc_network(network_id)?;
        }

        let figure = self.get_figure_mut(figure_id)?;
        let Some(slot) = figure.signal_indexes.remove(&index) else {
            return Ok(false);
        };
        figure.signal_order.retain(|ordered| *ordered != slot);
        Ok(figure
            .signals
            .get_mut(slot)
            .and_then(Option::take)
            .is_some())
    }

    /// Deletes a figure connector by case-insensitive name (`dellocon`).
    ///
    /// Returns `false` when no connector has the name.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle.
    pub fn delete_connector(
        &mut self,
        figure_id: LogicalFigureId,
        name: &str,
    ) -> Result<bool, LogicalError> {
        let figure = self.get_figure_mut(figure_id)?;
        let Some(slot) = with_canonical(name, |canonical| figure.connector_names.remove(canonical))
        else {
            return Ok(false);
        };
        figure.connector_order.retain(|ordered| *ordered != slot);
        Ok(figure
            .connectors
            .get_mut(slot)
            .and_then(Option::take)
            .is_some())
    }

    /// Deletes an instance by case-insensitive name (`delloins`).
    ///
    /// The model name leaves the figure's model list when no other instance uses it.
    /// Returns `false` when no instance has the name.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle.
    pub fn delete_instance(
        &mut self,
        figure_id: LogicalFigureId,
        name: &str,
    ) -> Result<bool, LogicalError> {
        let figure = self.get_figure_mut(figure_id)?;
        let removed = with_canonical(name, |canonical| {
            figure.instance_names.get(canonical).copied()
        })
        .and_then(|slot| figure.instances.get_mut(slot))
        .and_then(Option::take);
        let Some(instance) = removed else {
            return Ok(false);
        };
        figure.reindex_instance_name(&instance.name);
        if !figure
            .instances
            .iter()
            .flatten()
            .any(|other| other.model_name == instance.model_name)
        {
            figure
                .model_names
                .retain(|model| *model != instance.model_name);
        }
        Ok(true)
    }

    /// Deletes a transistor (`dellotrs`); returns `false` when it was already deleted.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidTransistor`] when the handle is foreign or its
    /// figure is stale.
    pub fn delete_transistor(&mut self, id: LogicalTransistorId) -> Result<bool, LogicalError> {
        self.take_element(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidTransistor,
            |figure| &mut figure.transistors,
        )
    }

    /// Deletes a capacitor, resistor, or inductor (`dellocap`, `dellores`, `delloself`);
    /// returns `false` when it was already deleted.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidPassive`] when the handle is foreign or its figure
    /// is stale.
    pub fn delete_passive(&mut self, id: LogicalPassiveId) -> Result<bool, LogicalError> {
        self.take_element(
            id.database,
            id.figure_index,
            id.index,
            LogicalError::InvalidPassive,
            |figure| &mut figure.passives,
        )
    }

    /// Renames a figure of the main list; its instances keep the old model name.
    ///
    /// A Rust-side editing helper: Alliance has no rename call.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign, stale, or model-list figure,
    /// [`LogicalError::EmptyName`], or [`LogicalError::DuplicateFigure`] (also when the new
    /// name equals the current one).
    pub fn rename_figure(
        &mut self,
        figure_id: LogicalFigureId,
        new_name: &str,
    ) -> Result<(), LogicalError> {
        if figure_id.database != self.id {
            return Err(LogicalError::InvalidFigure);
        }
        // Field-level borrows let the figure and the name index be edited together.
        let figure = self
            .figures
            .get_mut(figure_id.index)
            .and_then(Option::as_mut)
            .ok_or(LogicalError::InvalidFigure)?;
        if self.figure_names.get(&figure.name) != Some(&figure_id.index) {
            return Err(LogicalError::InvalidFigure);
        }
        let canonical = checked_figure_name(new_name, &self.figure_names)?;
        self.figure_names.remove(&figure.name);
        self.figure_names
            .insert(Arc::clone(&canonical), figure_id.index);
        figure.name = canonical;
        Ok(())
    }

    /// Renames a figure connector, keeping its position in the connector list.
    ///
    /// A Rust-side editing helper: Alliance has no rename call.
    ///
    /// # Errors
    /// Returns [`LogicalError::EmptyName`], [`LogicalError::InvalidConnector`], or
    /// [`LogicalError::DuplicateConnector`] (also when the new name equals the current one).
    pub fn rename_connector(
        &mut self,
        id: LogicalConnectorId,
        new_name: &str,
    ) -> Result<(), LogicalError> {
        let canonical = canonical_name(new_name)?;
        let figure =
            self.figure_for_mut(id.database, id.figure_index, LogicalError::InvalidConnector)?;
        let connector = figure
            .connectors
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(LogicalError::InvalidConnector)?;
        if figure.connector_names.contains_key(&canonical) {
            return Err(LogicalError::DuplicateConnector);
        }
        let old = mem::replace(&mut connector.name, Arc::clone(&canonical));
        figure.connector_names.remove(&old);
        figure.connector_names.insert(canonical, id.index);
        Ok(())
    }

    /// Renames an instance; the `*` name stays exempt from the uniqueness check.
    ///
    /// A Rust-side editing helper: Alliance has no rename call.
    ///
    /// # Errors
    /// Returns [`LogicalError::EmptyName`], [`LogicalError::InvalidInstance`], or
    /// [`LogicalError::DuplicateInstance`] (also when the new name equals the current one).
    pub fn rename_instance(
        &mut self,
        id: LogicalInstanceId,
        new_name: &str,
    ) -> Result<(), LogicalError> {
        let canonical = canonical_name(new_name)?;
        let figure =
            self.figure_for_mut(id.database, id.figure_index, LogicalError::InvalidInstance)?;
        let instance = figure
            .instances
            .get_mut(id.index)
            .and_then(Option::as_mut)
            .ok_or(LogicalError::InvalidInstance)?;
        if canonical.as_ref() != "*" && figure.instance_names.contains_key(&canonical) {
            return Err(LogicalError::DuplicateInstance);
        }
        let old = mem::replace(&mut instance.name, Arc::clone(&canonical));
        figure.reindex_instance_name(&old);
        figure.reindex_instance_name(&canonical);
        Ok(())
    }

    /// Returns the signal with an index, creating an unnamed internal one (`givelosig`).
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] or [`LogicalError::InvalidSignalIndex`].
    pub fn give_signal(
        &mut self,
        figure_id: LogicalFigureId,
        index: i64,
    ) -> Result<LogicalSignalId, LogicalError> {
        match self.get_signal_by_index(figure_id, index)? {
            Some(existing) => Ok(existing),
            None => self.create_signal(figure_id, index, &[], LogicalSignalType::Internal),
        }
    }

    /// Adds an alias in front of the signal's alias list.
    ///
    /// A Rust-side editing helper in the spirit of `addsigname`.
    ///
    /// # Errors
    /// Returns [`LogicalError::EmptyName`] or [`LogicalError::InvalidSignal`].
    pub fn add_signal_alias(
        &mut self,
        id: LogicalSignalId,
        name: &str,
    ) -> Result<(), LogicalError> {
        if name.is_empty() {
            return Err(LogicalError::EmptyName);
        }
        self.signal_mut(id)?.aliases.insert(0, namealloc(name));
        Ok(())
    }

    /// Removes an alias from a signal; returns `false` when it was not an alias.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for a foreign or stale handle.
    pub fn remove_signal_alias(
        &mut self,
        id: LogicalSignalId,
        name: &str,
    ) -> Result<bool, LogicalError> {
        let canonical = name.to_ascii_lowercase();
        let aliases = &mut self.signal_mut(id)?.aliases;
        Ok(aliases
            .iter()
            .position(|alias| alias.as_ref() == canonical)
            .map(|position| aliases.remove(position))
            .is_some())
    }

    /// Changes the internal/external classification of a signal.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for a foreign or stale handle.
    pub fn set_signal_type(
        &mut self,
        id: LogicalSignalId,
        signal_type: LogicalSignalType,
    ) -> Result<(), LogicalError> {
        self.signal_mut(id)?.signal_type = signal_type;
        Ok(())
    }

    /// Attaches a connector to a signal of its own figure, or detaches it.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] when the signal is foreign, stale, or from
    /// another figure, or [`LogicalError::InvalidConnector`].
    pub fn set_connector_signal(
        &mut self,
        id: LogicalConnectorId,
        signal: Option<LogicalSignalId>,
    ) -> Result<(), LogicalError> {
        if let Some(signal_id) = signal {
            let figure_id = LogicalFigureId {
                database: id.database,
                index: id.figure_index,
            };
            self.check_signal_in(figure_id, signal_id)?;
        }
        self.connector_mut(id)?.signal = signal;
        Ok(())
    }

    /// Returns the display name of a signal (`getsigname`).
    ///
    /// The alias with the fewest separators wins (the first one on ties; aliases with a
    /// thousand separators or more are ignored); a signal without a usable alias is named
    /// by its decimal index.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidSignal`] for a foreign or stale handle.
    pub fn get_signal_name(&self, id: LogicalSignalId) -> Result<String, LogicalError> {
        Ok(self.get_signal(id)?.display_name(self.separator))
    }

    /// Checks connector names in their current Alliance traversal order (`checkloconorder`).
    ///
    /// Scalar radicals may appear only once. Vector radicals must occupy one contiguous run,
    /// and their ASCII-digit indices must proceed by a constant step of `+1` or `-1`; a
    /// one-element vector is valid. An empty vector suffix is interpreted as zero, matching
    /// C's `atoi` behavior. Unlike C's undefined behavior for out-of-range `atoi` results or
    /// signed overflow, this method returns [`LogicalError::ConnectorVectorIndexOverflow`]
    /// when a value cannot be represented as an `i32`. This method does not reorder or mutate
    /// the figure.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle, or a typed
    /// connector-order error for duplicate/reappearing radicals, malformed indices, or an
    /// invalid vector sequence.
    pub fn check_connector_order(&self, figure_id: LogicalFigureId) -> Result<(), LogicalError> {
        let figure = self.get_figure(figure_id)?;
        let mut seen_radicals = HashMap::<&str, ConnectorRadicalKind>::new();
        let mut active_vector: Option<(&str, i32, Option<i32>)> = None;

        // The accessor reverses the stored order vector, matching C's linked-list traversal.
        for id in figure.get_connector_ids() {
            let connector = figure
                .connectors
                .get(id.index)
                .and_then(Option::as_ref)
                .ok_or(LogicalError::InvalidConnector)?;
            let name = connector.name.as_ref();
            let Some((radical, suffix)) = name.split_once(' ') else {
                if seen_radicals.contains_key(name) {
                    return Err(LogicalError::DuplicateConnectorRadical);
                }
                seen_radicals.insert(name, ConnectorRadicalKind::Scalar);
                active_vector = None;
                continue;
            };

            let index = connector_vector_index(suffix)?;
            match active_vector {
                Some((active_radical, previous_index, previous_step))
                    if active_radical == radical =>
                {
                    let step = previous_index
                        .checked_sub(index)
                        .ok_or(LogicalError::ConnectorVectorIndexOverflow)?;
                    let step = match previous_step {
                        Some(expected) if step != expected => {
                            return Err(LogicalError::InvalidConnectorVectorOrder);
                        }
                        Some(expected) => expected,
                        None if step == 1 || step == -1 => step,
                        None => return Err(LogicalError::InvalidConnectorVectorOrder),
                    };
                    active_vector = Some((radical, index, Some(step)));
                    continue;
                }
                _ => {}
            }

            if let Some(kind) = seen_radicals.get(radical).copied() {
                return Err(match kind {
                    ConnectorRadicalKind::Scalar => LogicalError::DuplicateConnectorRadical,
                    ConnectorRadicalKind::Vector => LogicalError::NonContiguousConnectorVector,
                });
            }
            seen_radicals.insert(radical, ConnectorRadicalKind::Vector);
            active_vector = Some((radical, index, None));
        }
        Ok(())
    }

    /// Sorts the connector list of a figure (`sortlocon`).
    ///
    /// Alliance orders connectors descending by natural comparison, which is the order
    /// of the traversal methods afterwards.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle.
    pub fn sort_connectors(&mut self, figure_id: LogicalFigureId) -> Result<(), LogicalError> {
        let figure = self.get_figure_mut(figure_id)?;
        let connectors = &figure.connectors;
        // Traversal walks the order vector backwards, so storing it ascending yields the
        // descending list that `connectorcmp` builds.
        figure.connector_order.sort_by(|left, right| {
            natural_cmp(
                connector_name(connectors, *left),
                connector_name(connectors, *right),
            )
        });
        Ok(())
    }

    /// Sorts the signal list of a figure by display name (`sortlosig`); unlike
    /// [`LogicalDatabase::sort_connectors`] the traversal order becomes ascending.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle.
    pub fn sort_signals(&mut self, figure_id: LogicalFigureId) -> Result<(), LogicalError> {
        let separator = self.separator;
        let figure = self.get_figure_mut(figure_id)?;
        let signals = &figure.signals;
        let mut keyed = figure
            .signal_order
            .iter()
            .map(|slot| {
                let key = signals
                    .get(*slot)
                    .and_then(Option::as_ref)
                    .map_or_else(String::new, |signal| signal.display_name(separator));
                (key, *slot)
            })
            .collect::<Vec<_>>();
        // Traversal walks the order vector backwards, so storing it descending yields the
        // ascending list that `signalcmp` builds.
        keyed.sort_by(|left, right| natural_cmp(&right.0, &left.0));
        figure.signal_order = keyed.into_iter().map(|(_, slot)| slot).collect();
        Ok(())
    }
}
