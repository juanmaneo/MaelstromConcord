use std::collections::BTreeMap;

use super::{
    LogicalConnectorId, LogicalDatabase, LogicalError, LogicalFigureId, LogicalInstanceId,
    LogicalPassiveId, LogicalSignalId, LogicalTransistorId,
};

/// Application-specific data attached to an object, keyed like Alliance `ptype` types.
pub(super) type UserData = BTreeMap<i64, LogicalUserValue>;

/// Safe replacement for the `void *DATA` of an Alliance `ptype` user record.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogicalUserValue {
    /// A plain integer payload.
    Integer(i64),
    /// A text payload.
    Text(String),
    /// A list of names (an Alliance `chain_list` of strings).
    Names(Vec<String>),
}

/// Any logical object that can carry user data (the `USER` field of each record).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogicalObject {
    /// A figure (`lofig_list`).
    Figure(LogicalFigureId),
    /// A signal (`losig_list`).
    Signal(LogicalSignalId),
    /// A figure connector (`locon_list`).
    Connector(LogicalConnectorId),
    /// An instance (`loins_list`).
    Instance(LogicalInstanceId),
    /// A transistor (`lotrs_list`).
    Transistor(LogicalTransistorId),
    /// A capacitor, resistor, or inductor.
    Passive(LogicalPassiveId),
}

impl LogicalDatabase {
    fn user_data(&self, object: LogicalObject) -> Result<&UserData, LogicalError> {
        match object {
            LogicalObject::Figure(id) => self.get_figure(id).map(|figure| &figure.user),
            LogicalObject::Signal(id) => self.get_signal(id).map(|signal| &signal.user),
            LogicalObject::Connector(id) => self.get_connector(id).map(|connector| &connector.user),
            LogicalObject::Instance(id) => self.get_instance(id).map(|instance| &instance.user),
            LogicalObject::Transistor(id) => {
                self.get_transistor(id).map(|transistor| &transistor.user)
            }
            LogicalObject::Passive(id) => self.get_passive(id).map(|passive| &passive.user),
        }
    }

    fn user_data_mut(&mut self, object: LogicalObject) -> Result<&mut UserData, LogicalError> {
        match object {
            LogicalObject::Figure(id) => self.get_figure_mut(id).map(|figure| &mut figure.user),
            LogicalObject::Signal(id) => self.signal_mut(id).map(|signal| &mut signal.user),
            LogicalObject::Connector(id) => {
                self.connector_mut(id).map(|connector| &mut connector.user)
            }
            LogicalObject::Instance(id) => self.instance_mut(id).map(|instance| &mut instance.user),
            LogicalObject::Transistor(id) => self
                .transistor_mut(id)
                .map(|transistor| &mut transistor.user),
            LogicalObject::Passive(id) => self.passive_mut(id).map(|passive| &mut passive.user),
        }
    }

    /// Stores user data under a `ptype`-style key and returns the value it replaced.
    ///
    /// Replaces `addptype`/`getptype` pairs; the data is dropped with its object, which
    /// subsumes the `del*user` declarations.
    ///
    /// # Errors
    /// Returns the object kind's invalid-handle error for a foreign or stale handle.
    pub fn set_user_value(
        &mut self,
        object: LogicalObject,
        key: i64,
        value: LogicalUserValue,
    ) -> Result<Option<LogicalUserValue>, LogicalError> {
        Ok(self.user_data_mut(object)?.insert(key, value))
    }

    /// Returns the user data stored under a key (`getptype`).
    ///
    /// # Errors
    /// Returns the object kind's invalid-handle error for a foreign or stale handle.
    pub fn get_user_value(
        &self,
        object: LogicalObject,
        key: i64,
    ) -> Result<Option<&LogicalUserValue>, LogicalError> {
        Ok(self.user_data(object)?.get(&key))
    }

    /// Removes and returns the user data stored under a key (`delptype`).
    ///
    /// # Errors
    /// Returns the object kind's invalid-handle error for a foreign or stale handle.
    pub fn remove_user_value(
        &mut self,
        object: LogicalObject,
        key: i64,
    ) -> Result<Option<LogicalUserValue>, LogicalError> {
        Ok(self.user_data_mut(object)?.remove(&key))
    }
}
