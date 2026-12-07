use std::collections::HashMap;

use super::{
    LogicalConnectorId, LogicalDatabase, LogicalError, LogicalFigure, LogicalFigureId,
    LogicalFigureMode, LogicalInstanceId, LogicalPassiveId, LogicalPassiveKind,
    LogicalPassiveTerminal, LogicalSignalId, LogicalTransistorId, LogicalTransistorTerminal,
    live_items,
};

// Scan order of the transistor connectors in `lofigchain`.
const TRANSISTOR_SCAN: [LogicalTransistorTerminal; 4] = [
    LogicalTransistorTerminal::Grid,
    LogicalTransistorTerminal::Source,
    LogicalTransistorTerminal::Drain,
    LogicalTransistorTerminal::Bulk,
];

// Scan order of the analog elements in `lofigchain`.
const PASSIVE_SCAN: [LogicalPassiveKind; 3] = [
    LogicalPassiveKind::Capacitor,
    LogicalPassiveKind::Resistor,
    LogicalPassiveKind::Inductor,
];

/// One connector attached to a signal, as found in a `lofigchain` list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogicalConnectorRef {
    /// A connector of the figure itself.
    Figure(LogicalConnectorId),
    /// A connector of an instance, numbered like its terminals.
    Instance {
        /// The instance.
        instance: LogicalInstanceId,
        /// Index into the instance terminals.
        terminal: usize,
    },
    /// A connector of a transistor.
    Transistor {
        /// The transistor.
        transistor: LogicalTransistorId,
        /// The connector of the transistor.
        terminal: LogicalTransistorTerminal,
    },
    /// A connector of a capacitor, resistor, or inductor.
    Passive {
        /// The element.
        passive: LogicalPassiveId,
        /// The connector of the element.
        terminal: LogicalPassiveTerminal,
    },
}

/// Per-signal connector lists built by [`LogicalDatabase::build_signal_chains`]
/// (the `LOCON` chains that `lofigchain` stores in each signal's `PTYPE`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogicalSignalChains {
    signals: HashMap<LogicalSignalId, Vec<LogicalConnectorRef>>,
}

impl LogicalSignalChains {
    /// Returns the connectors attached to a signal in `lofigchain` order, or an empty
    /// slice for a signal without any.
    #[must_use]
    pub fn get(&self, signal: LogicalSignalId) -> &[LogicalConnectorRef] {
        self.signals.get(&signal).map_or(&[], Vec::as_slice)
    }
}

impl LogicalFigure {
    // Connectors in the order `lofigchain` scans them: figure, instances, transistors,
    // then capacitors, resistors and inductors.
    fn scan_connectors(&self) -> impl Iterator<Item = (LogicalSignalId, LogicalConnectorRef)> {
        let own = self.connector_order.iter().rev().filter_map(|slot| {
            self.connectors
                .get(*slot)
                .and_then(Option::as_ref)
                .and_then(|connector| connector.signal)
                .map(|signal| {
                    (
                        signal,
                        LogicalConnectorRef::Figure(self.connector_handle(*slot)),
                    )
                })
        });
        let instances = live_items(&self.instances).flat_map(|(slot, instance)| {
            let handle = self.instance_handle(slot);
            instance
                .terminals
                .iter()
                .enumerate()
                .map(move |(terminal, mapping)| {
                    (
                        mapping.signal,
                        LogicalConnectorRef::Instance {
                            instance: handle,
                            terminal,
                        },
                    )
                })
        });
        let transistors = live_items(&self.transistors).flat_map(|(slot, transistor)| {
            let handle = self.transistor_handle(slot);
            TRANSISTOR_SCAN.into_iter().filter_map(move |terminal| {
                transistor.get_signal(terminal).map(|signal| {
                    (
                        signal,
                        LogicalConnectorRef::Transistor {
                            transistor: handle,
                            terminal,
                        },
                    )
                })
            })
        });
        let passives = PASSIVE_SCAN.into_iter().flat_map(|kind| {
            live_items(&self.passives)
                .filter(move |(_, passive)| passive.get_kind() == kind)
                .flat_map(|(slot, passive)| {
                    let handle = self.passive_handle(slot);
                    [
                        LogicalPassiveTerminal::First,
                        LogicalPassiveTerminal::Second,
                    ]
                    .into_iter()
                    .map(move |terminal| {
                        (
                            passive.get_signal(terminal),
                            LogicalConnectorRef::Passive {
                                passive: handle,
                                terminal,
                            },
                        )
                    })
                })
        });
        own.chain(instances).chain(transistors).chain(passives)
    }
}

impl LogicalDatabase {
    /// Builds the connector list of every signal of a figure (`lofigchain`).
    ///
    /// A figure loaded in interface mode has no body, so its chains stay empty. Like the
    /// C lists, each chain holds the connectors in the reverse of scan order.
    ///
    /// # Errors
    /// Returns [`LogicalError::InvalidFigure`] for a foreign or stale handle.
    pub fn build_signal_chains(
        &self,
        figure_id: LogicalFigureId,
    ) -> Result<LogicalSignalChains, LogicalError> {
        let figure = self.get_figure(figure_id)?;
        let mut chains = LogicalSignalChains::default();
        if figure.mode != LogicalFigureMode::All {
            return Ok(chains);
        }
        for (signal, reference) in figure.scan_connectors() {
            chains.signals.entry(signal).or_default().push(reference);
        }
        for connectors in chains.signals.values_mut() {
            connectors.reverse();
        }
        Ok(chains)
    }
}
