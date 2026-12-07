use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

use super::{
    LogicalDatabase, LogicalError, LogicalFigure, LogicalFigureId, LogicalInstance,
    LogicalInstanceTerminal, LogicalPassive, LogicalSignal, LogicalSignalId, LogicalSignalType,
    LogicalTransistor, live_items,
};
use super::{LogicalPassiveParams, LogicalTransistorSignals};
use crate::concord::mbk::logical::user::UserData;
use crate::concord::mbk::util::{InternedName, namealloc, with_canonical};

struct SignalSnapshot {
    handle: LogicalSignalId,
    aliases: Vec<InternedName>,
    signal_type: LogicalSignalType,
    connector_names: Vec<InternedName>,
}

#[derive(Clone)]
struct ParentSignalSnapshot {
    handle: LogicalSignalId,
    aliases: Vec<InternedName>,
    signal_type: LogicalSignalType,
}

struct ParentTerminalSnapshot {
    connector_name: InternedName,
    signal: ParentSignalSnapshot,
}

struct ResolvedSignal {
    handle: LogicalSignalId,
    aliases: Vec<InternedName>,
    connections: SignalConnections,
}

enum SignalConnections {
    Internal,
    Unconnected,
    Connected {
        parent_signals: Vec<ParentSignalSnapshot>,
        survivor: ParentSignalSnapshot,
    },
}

struct ModelSnapshot {
    id: LogicalFigureId,
    signals: Vec<SignalSnapshot>,
    instances: Vec<LogicalInstance>,
    transistors: Vec<LogicalTransistor>,
    passives: Vec<LogicalPassive>,
}

impl LogicalFigure {
    fn next_flattenable(&self, keep_models: &[&str]) -> Option<(usize, LogicalInstance)> {
        live_items(&self.instances)
            .find(|(_, instance)| {
                !keep_models
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(&instance.model_name))
            })
            .map(|(slot, instance)| (slot, instance.clone()))
    }

    // `key` is the lowercase instance name; a single lookup keeps the error path reachable.
    fn live_instance(&self, key: &str) -> Option<(usize, LogicalInstance)> {
        self.instance_names.get(key).copied().and_then(|slot| {
            self.instances
                .get(slot)
                .and_then(Option::as_ref)
                .map(|instance| (slot, instance.clone()))
        })
    }
}

impl LogicalDatabase {
    /// Flattens one named instance into its containing figure.
    ///
    /// Signal names are prefixed with the instance name when `concat` is true. Flattening
    /// copies the model's instances and elements, while clearing their user data.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale figure or model,
    /// [`LogicalError::InvalidInstance`] when the instance name is absent,
    /// [`LogicalError::InvalidSignal`] for stale signal references,
    /// [`LogicalError::ConnectorMismatch`] when an external model connector has no
    /// matching instance terminal, [`LogicalError::DuplicateInstance`] for a copied name
    /// collision when `concat` is false, [`LogicalError::RecursiveInstance`] for a cycle,
    /// or [`LogicalError::InvalidSignalIndex`] when no new positive signal index is
    /// available. A failure while allocating later signals can leave earlier signal
    /// mappings applied.
    pub fn flatten_instance(
        &mut self,
        figure_id: LogicalFigureId,
        instance_name: &str,
        concat: bool,
    ) -> Result<(), LogicalError> {
        let figure = self.get_figure(figure_id)?;
        let (slot, instance) =
            with_canonical(instance_name, |canonical| figure.live_instance(canonical))
                .ok_or(LogicalError::InvalidInstance)?;
        self.flatten_selected(figure_id, slot, instance, concat)
    }

    /// Flattens every instance in traversal order until the figure has no instances.
    ///
    /// # Errors
    /// Returns [`LogicalError`] for invalid handles, signal mappings, connector mismatch,
    /// duplicate names without concatenation, recursive instances, or exhausted signal
    /// indexes. See [`Self::flatten_instance`] for the specific variants.
    pub fn flatten_figure(
        &mut self,
        figure_id: LogicalFigureId,
        concat: bool,
    ) -> Result<(), LogicalError> {
        self.flatten_figure_recursive(figure_id, concat, &[])
    }

    /// Recursively flattens instances except models named in `keep_models`.
    ///
    /// The retained model list is rebuilt from the remaining instances, newest first.
    /// `keep_models` replaces Alliance's process-global catalog lookup. As with
    /// [`Self::flatten_instance`], instances' user data is not copied.
    ///
    /// # Errors
    /// Returns [`LogicalError`] for invalid handles, signal mappings, connector mismatch,
    /// duplicate names without concatenation, recursive instances, or exhausted signal
    /// indexes. See [`Self::flatten_instance`] for the specific variants.
    pub fn flatten_figure_recursive(
        &mut self,
        figure_id: LogicalFigureId,
        concat: bool,
        keep_models: &[&str],
    ) -> Result<(), LogicalError> {
        loop {
            let figure = self.get_figure_mut(figure_id)?;
            let Some((slot, instance)) = figure.next_flattenable(keep_models) else {
                figure.model_names.clear();
                for (_, retained_instance) in live_items(&figure.instances) {
                    if !figure.model_names.contains(&retained_instance.model_name) {
                        figure
                            .model_names
                            .insert(0, retained_instance.model_name.clone());
                    }
                }
                return Ok(());
            };
            self.flatten_selected(figure_id, slot, instance, concat)?;
        }
    }

    // Parent and model are fetched together so no lookup can fail after the first one succeeded.
    fn figure_pair_mut(
        &mut self,
        parent_id: LogicalFigureId,
        model_id: LogicalFigureId,
    ) -> Result<(&mut LogicalFigure, &LogicalFigure), LogicalError> {
        match self
            .figures
            .get_disjoint_mut([parent_id.index, model_id.index])
        {
            Ok([Some(parent), Some(model)]) if parent.id == parent_id && model.id == model_id => {
                Ok((parent, model))
            }
            _ => Err(LogicalError::InvalidFigure),
        }
    }

    fn flatten_selected(
        &mut self,
        figure_id: LogicalFigureId,
        instance_slot: usize,
        mut instance: LogicalInstance,
        concat: bool,
    ) -> Result<(), LogicalError> {
        if instance.model == figure_id {
            return Err(LogicalError::RecursiveInstance);
        }
        let separator = self.separator;
        let (parent_mut, model) = self.figure_pair_mut(figure_id, instance.model)?;
        let parent_terminals = snapshot_parent_terminals(parent_mut, &instance.terminals)?;
        let snapshot = ModelSnapshot {
            id: model.id,

            signals: model
                .signal_order
                .iter()
                .rev()
                .filter_map(|slot| {
                    model
                        .signals
                        .get(*slot)
                        .and_then(Option::as_ref)
                        .map(|signal| SignalSnapshot {
                            handle: model.signal_handle(*slot),
                            aliases: signal.aliases.clone(),
                            signal_type: signal.signal_type,
                            connector_names: model
                                .connector_order
                                .iter()
                                .filter_map(|connector_slot| {
                                    model
                                        .connectors
                                        .get(*connector_slot)
                                        .and_then(Option::as_ref)
                                        .filter(|connector| {
                                            connector.signal == Some(model.signal_handle(*slot))
                                        })
                                        .map(|connector| Arc::clone(&connector.name))
                                })
                                .collect(),
                        })
                })
                .collect(),
            instances: model.instances.iter().flatten().cloned().collect(),
            transistors: model.transistors.iter().flatten().cloned().collect(),
            passives: model.passives.iter().flatten().cloned().collect(),
        };
        validate_model_signal_references(&snapshot)?;
        let mut resolved_signals = resolve_model_signals(&snapshot.signals, &parent_terminals)?;
        if !concat {
            for child in &snapshot.instances {
                if child.name.as_ref() != "*"
                    && live_items(&parent_mut.instances).any(|(slot, existing)| {
                        slot != instance_slot && existing.name == child.name
                    })
                {
                    return Err(LogicalError::DuplicateInstance);
                }
            }
        }
        let mut signal_mappings: Vec<SignalMappings> = Vec::with_capacity(snapshot.signals.len());
        let mut next_signal_index = parent_mut
            .signals
            .iter()
            .flatten()
            .map(|signal| signal.index)
            .fold(0, i64::max)
            .checked_add(1);

        while let Some(model_signal) = resolved_signals.pop_front() {
            let alias_names = model_signal
                .aliases
                .iter()
                .map(|alias| flatten_name(&instance.name, alias, separator, concat))
                .collect::<Vec<_>>();
            let new_signal = match model_signal.connections {
                SignalConnections::Internal | SignalConnections::Unconnected => add_signal(
                    parent_mut,
                    &mut next_signal_index,
                    alias_names,
                    LogicalSignalType::Internal,
                )?,
                SignalConnections::Connected {
                    parent_signals,
                    mut survivor,
                } => {
                    let mut merged_aliases = alias_names;
                    for parent_connection in &parent_signals {
                        if parent_connection.handle != survivor.handle {
                            merged_aliases.extend(parent_connection.aliases.iter().cloned());
                        }
                    }
                    merged_aliases.extend(survivor.aliases.iter().cloned());
                    let merged_type = if parent_signals
                        .iter()
                        .any(|connection| connection.signal_type == LogicalSignalType::External)
                    {
                        LogicalSignalType::External
                    } else {
                        LogicalSignalType::Internal
                    };
                    survivor.aliases = merged_aliases;
                    survivor.signal_type = merged_type;
                    // Preflight snapshots guarantee the survivor is still live; it is never removed below.
                    parent_mut
                        .signals
                        .get_mut(survivor.handle.index)
                        .and_then(Option::as_mut)
                        .iter_mut()
                        .for_each(|signal_record| {
                            signal_record.aliases.clone_from(&survivor.aliases);
                            signal_record.signal_type = survivor.signal_type;
                        });
                    update_pending_signal_references(
                        &mut resolved_signals,
                        survivor.handle,
                        &survivor,
                    );
                    for old_signal in parent_signals
                        .iter()
                        .map(|signal| signal.handle)
                        .filter(|signal| *signal != survivor.handle)
                    {
                        replace_signal(parent_mut, old_signal, survivor.handle);
                        replace_instance_signals(
                            &mut instance.terminals,
                            old_signal,
                            survivor.handle,
                        );
                        for mapping in &mut signal_mappings {
                            if mapping.parent == old_signal {
                                mapping.parent = survivor.handle;
                            }
                        }
                        remove_signal(parent_mut, old_signal.index);
                        update_pending_signal_references(
                            &mut resolved_signals,
                            old_signal,
                            &survivor,
                        );
                    }
                    survivor.handle
                }
            };
            signal_mappings.push(SignalMappings {
                model: model_signal.handle,
                parent: new_signal,
            });
        }

        remove_instance(parent_mut, instance_slot, &instance);
        append_model_instances(
            parent_mut,
            snapshot.instances,
            &signal_mappings,
            &instance.name,
            separator,
            concat,
        );
        append_model_transistors(
            parent_mut,
            snapshot.transistors,
            &signal_mappings,
            &instance.name,
            separator,
            concat,
        );
        append_model_passives(
            parent_mut,
            snapshot.passives,
            &signal_mappings,
            &instance.name,
            separator,
            concat,
        );
        for copied_child in
            live_items(&parent_mut.instances).map(|(_, copied_child)| &copied_child.model_name)
        {
            if !parent_mut.model_names.contains(copied_child) {
                parent_mut.model_names.insert(0, copied_child.clone());
            }
        }

        Ok(())
    }
}

fn snapshot_parent_terminals(
    figure: &LogicalFigure,
    terminals: &[LogicalInstanceTerminal],
) -> Result<Vec<ParentTerminalSnapshot>, LogicalError> {
    terminals
        .iter()
        .map(|terminal| {
            let signal_id = terminal.signal;
            let signal = figure
                .signals
                .get(signal_id.index)
                .and_then(Option::as_ref)
                .filter(|_| {
                    signal_id.database == figure.id.database
                        && signal_id.figure_index == figure.id.index
                })
                .ok_or(LogicalError::InvalidSignal)?;
            Ok(ParentTerminalSnapshot {
                connector_name: terminal.connector_name.clone(),
                signal: ParentSignalSnapshot {
                    handle: signal_id,
                    aliases: signal.aliases.clone(),
                    signal_type: signal.signal_type,
                },
            })
        })
        .collect()
}

fn resolve_model_signals(
    model_signals: &[SignalSnapshot],
    parent_terminals: &[ParentTerminalSnapshot],
) -> Result<VecDeque<ResolvedSignal>, LogicalError> {
    model_signals
        .iter()
        .map(|model_signal_snapshot| {
            let connections = match model_signal_snapshot.signal_type {
                LogicalSignalType::Internal => SignalConnections::Internal,
                LogicalSignalType::External => {
                    let mut parent_signals: Vec<ParentSignalSnapshot> = Vec::new();
                    for connector_name in &model_signal_snapshot.connector_names {
                        let parent_terminal = parent_terminals
                            .iter()
                            .find(|candidate| candidate.connector_name == *connector_name)
                            .ok_or(LogicalError::ConnectorMismatch)?;
                        if !parent_signals.iter().any(|existing_connection| {
                            existing_connection.handle == parent_terminal.signal.handle
                        }) {
                            parent_signals.push(parent_terminal.signal.clone());
                        }
                    }
                    match parent_signals.last().cloned() {
                        Some(survivor) => SignalConnections::Connected {
                            parent_signals,
                            survivor,
                        },
                        None => SignalConnections::Unconnected,
                    }
                }
            };
            Ok(ResolvedSignal {
                handle: model_signal_snapshot.handle,
                aliases: model_signal_snapshot.aliases.clone(),
                connections,
            })
        })
        .collect()
}

fn update_pending_signal_references(
    pending: &mut VecDeque<ResolvedSignal>,
    old_signal: LogicalSignalId,
    survivor: &ParentSignalSnapshot,
) {
    for pending_model_signal in pending {
        if let SignalConnections::Connected {
            parent_signals,
            survivor: pending_survivor,
        } = &mut pending_model_signal.connections
        {
            for parent_connection in parent_signals.iter_mut() {
                if parent_connection.handle == old_signal
                    || parent_connection.handle == survivor.handle
                {
                    *parent_connection = survivor.clone();
                }
            }
            let mut seen = HashSet::with_capacity(parent_signals.len());
            parent_signals.retain(|candidate_connection| seen.insert(candidate_connection.handle));
            if pending_survivor.handle == old_signal || pending_survivor.handle == survivor.handle {
                *pending_survivor = survivor.clone();
            }
        }
    }
}

struct SignalMappings {
    model: LogicalSignalId,
    parent: LogicalSignalId,
}

// Model names are already canonical, so without concatenation the shared allocation is reused.
fn flatten_name(
    instance: &str,
    name: &InternedName,
    separator: char,
    concat: bool,
) -> InternedName {
    if concat {
        namealloc(&format!("{instance}{separator}{name}"))
    } else {
        Arc::clone(name)
    }
}

fn add_signal(
    figure: &mut LogicalFigure,
    next_index: &mut Option<i64>,
    aliases: Vec<InternedName>,
    signal_type: LogicalSignalType,
) -> Result<LogicalSignalId, LogicalError> {
    let index = (*next_index).ok_or(LogicalError::InvalidSignalIndex)?;
    *next_index = index.checked_add(1);
    let slot = figure.signals.len();
    figure.signals.push(Some(LogicalSignal {
        index,
        aliases,
        signal_type,
        user: UserData::new(),
    }));
    figure.signal_indexes.insert(index, slot);
    figure.signal_order.push(slot);
    Ok(figure.signal_handle(slot))
}

fn validate_model_signal_references(model: &ModelSnapshot) -> Result<(), LogicalError> {
    for instance in &model.instances {
        for terminal in &instance.terminals {
            validate_model_signal(model, terminal.signal)?;
        }
    }
    for transistor in &model.transistors {
        validate_model_signal(model, transistor.signals.grid)?;
        validate_model_signal(model, transistor.signals.source)?;
        validate_model_signal(model, transistor.signals.drain)?;
        if let Some(bulk) = transistor.signals.bulk {
            validate_model_signal(model, bulk)?;
        }
    }
    for passive in &model.passives {
        validate_model_signal(model, passive.params.first)?;
        validate_model_signal(model, passive.params.second)?;
    }
    Ok(())
}

fn validate_model_signal(
    model: &ModelSnapshot,
    signal: LogicalSignalId,
) -> Result<(), LogicalError> {
    if signal.database == model.id.database
        && signal.figure_index == model.id.index
        && model
            .signals
            .iter()
            .any(|candidate| candidate.handle == signal)
    {
        Ok(())
    } else {
        Err(LogicalError::InvalidSignal)
    }
}

fn replace_instance_signals(
    terminals: &mut [LogicalInstanceTerminal],
    old: LogicalSignalId,
    new: LogicalSignalId,
) {
    for terminal in terminals {
        if terminal.signal == old {
            terminal.signal = new;
        }
    }
}

fn replace_signal(figure: &mut LogicalFigure, old: LogicalSignalId, new: LogicalSignalId) {
    for connector in figure.connectors.iter_mut().flatten() {
        if connector.signal == Some(old) {
            connector.signal = Some(new);
        }
    }
    for instance in figure.instances.iter_mut().flatten() {
        for terminal in &mut instance.terminals {
            if terminal.signal == old {
                terminal.signal = new;
            }
        }
    }
    for transistor in figure.transistors.iter_mut().flatten() {
        remap_transistor_signals(&mut transistor.signals, old, new);
    }
    for passive in figure.passives.iter_mut().flatten() {
        remap_passive_signals(&mut passive.params, old, new);
    }
}

// Callers pass a slot they just validated as live, so the removal needs no fallible branch.
fn remove_signal(figure: &mut LogicalFigure, slot: usize) {
    figure
        .signal_indexes
        .retain(|_, candidate| *candidate != slot);
    figure.signals.get_mut(slot).and_then(Option::take);
    figure.signal_order.retain(|candidate| *candidate != slot);
}

fn remove_instance(figure: &mut LogicalFigure, slot: usize, instance: &LogicalInstance) {
    figure.instances.get_mut(slot).and_then(Option::take);
    let newest = figure.instances.iter().rposition(|candidate| {
        candidate
            .as_ref()
            .is_some_and(|value| value.name == instance.name)
    });
    if let Some(newest_slot) = newest {
        figure
            .instance_names
            .insert(instance.name.clone(), newest_slot);
    } else {
        figure.instance_names.remove(&instance.name);
    }
    if !figure
        .instances
        .iter()
        .flatten()
        .any(|candidate| candidate.model_name == instance.model_name)
    {
        figure
            .model_names
            .retain(|model_name| *model_name != instance.model_name);
    }
}

fn append_model_instances(
    figure: &mut LogicalFigure,
    mut instances: Vec<LogicalInstance>,
    mappings: &[SignalMappings],
    instance_name: &str,
    separator: char,
    concat: bool,
) {
    for mut instance in instances.drain(..) {
        instance.name = flatten_name(instance_name, &instance.name, separator, concat);
        instance.user = UserData::new();
        remap_instance_terminals(&mut instance.terminals, mappings);
        let slot = figure.instances.len();
        figure.instance_names.insert(instance.name.clone(), slot);
        figure.instances.push(Some(instance));
    }
}

fn append_model_transistors(
    figure: &mut LogicalFigure,
    mut transistors: Vec<LogicalTransistor>,
    mappings: &[SignalMappings],
    instance_name: &str,
    separator: char,
    concat: bool,
) {
    for mut transistor in transistors.drain(..) {
        transistor.name = flatten_name(instance_name, &transistor.name, separator, concat);
        transistor.user = UserData::new();
        remap_transistor_mappings(&mut transistor.signals, mappings);
        figure.transistors.push(Some(transistor));
    }
}

fn append_model_passives(
    figure: &mut LogicalFigure,
    mut passives: Vec<LogicalPassive>,
    mappings: &[SignalMappings],
    instance_name: &str,
    separator: char,
    concat: bool,
) {
    for mut passive in passives.drain(..) {
        passive.name = flatten_name(instance_name, &passive.name, separator, concat);
        passive.user = UserData::new();
        remap_passive_mappings(&mut passive.params, mappings);
        figure.passives.push(Some(passive));
    }
}

fn remap_instance_terminals(
    terminals: &mut [LogicalInstanceTerminal],
    mappings: &[SignalMappings],
) {
    for terminal in terminals {
        for mapping in mappings {
            if terminal.signal == mapping.model {
                terminal.signal = mapping.parent;
            }
        }
    }
}

fn remap_transistor_mappings(signals: &mut LogicalTransistorSignals, mappings: &[SignalMappings]) {
    for mapping in mappings {
        remap_transistor_signals(signals, mapping.model, mapping.parent);
    }
}

fn remap_transistor_signals(
    signals: &mut LogicalTransistorSignals,
    old: LogicalSignalId,
    new: LogicalSignalId,
) {
    if signals.grid == old {
        signals.grid = new;
    }
    if signals.source == old {
        signals.source = new;
    }
    if signals.drain == old {
        signals.drain = new;
    }
    if signals.bulk == Some(old) {
        signals.bulk = Some(new);
    }
}

fn remap_passive_mappings(params: &mut LogicalPassiveParams, mappings: &[SignalMappings]) {
    for mapping in mappings {
        remap_passive_signals(params, mapping.model, mapping.parent);
    }
}

fn remap_passive_signals(
    params: &mut LogicalPassiveParams,
    old: LogicalSignalId,
    new: LogicalSignalId,
) {
    if params.first == old {
        params.first = new;
    }
    if params.second == old {
        params.second = new;
    }
}
