use std::collections::{HashMap, HashSet, VecDeque};
use std::io;
use std::process::{Child, ExitStatus};

/// The process identifier of a child managed by [`MbkChildRegistry`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct MbkChildId(u32);

impl MbkChildId {
    /// Creates an ID from an operating-system process identifier.
    ///
    /// This allows marking a PID for auto-acknowledgement before its [`Child`] handle is tracked.
    #[must_use]
    pub const fn from_pid(pid: u32) -> Self {
        Self(pid)
    }

    /// Returns the operating-system process identifier.
    #[must_use]
    pub const fn pid(self) -> u32 {
        self.0
    }
}

/// Returned when a child with the same still-running PID is already registered.
#[derive(Debug)]
pub struct MbkTrackChildError {
    child: Child,
}

impl MbkTrackChildError {
    /// Returns the PID of the child that could not be registered.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Recovers the original child process so the caller can manage it another way.
    #[must_use]
    pub fn into_child(self) -> Child {
        self.child
    }
}

struct CompletedChild {
    id: MbkChildId,
    status: ExitStatus,
}

/// Owns child processes and provides Alliance-style wait and automatic-acknowledgement behavior.
///
/// Unlike Alliance's process-global `SIGCHLD` handler, this registry only observes children passed
/// to [`track`](Self::track). Call [`poll`](Self::poll) to collect completed processes into the
/// status queue, or use [`wait`](Self::wait) for a particular child. Blocking on an unknown or
/// auto-acknowledged PID returns `None` instead of sleeping forever.
///
/// Dropping the registry kills and reaps any still-running children it owns. Children whose exit
/// statuses were collected have already been reaped; queued statuses are simply discarded.
#[derive(Default)]
pub struct MbkChildRegistry {
    running: HashMap<MbkChildId, Child>,
    completed: VecDeque<CompletedChild>,
    auto_acknowledged: HashSet<MbkChildId>,
}

impl MbkChildRegistry {
    /// Creates an empty registry, equivalent to Alliance's child-list initialization functions.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers ownership of a spawned child and returns its process identifier.
    ///
    /// If that PID is already registered as running, the error retains the original `Child` so
    /// it can still be waited on or managed by the caller.
    pub fn track(&mut self, child: Child) -> Result<MbkChildId, MbkTrackChildError> {
        let id = MbkChildId(child.id());
        if self.running.contains_key(&id) {
            return Err(MbkTrackChildError { child });
        }
        self.running.insert(id, child);
        Ok(id)
    }

    /// Waits for a tracked child, returning its exit status when it has terminated.
    ///
    /// When `blocking` is false, this is equivalent to Alliance `mbkwaitpid` with a mode other
    /// than `1`; when true, it waits for this tracked child. A status already collected by
    /// [`poll`](Self::poll) is removed from the shared completion queue and returned first.
    /// Unknown and auto-acknowledged IDs return `Ok(None)`, including for a blocking request.
    pub fn wait(&mut self, id: MbkChildId, blocking: bool) -> io::Result<Option<ExitStatus>> {
        if let Some(index) = self
            .completed
            .iter()
            .position(|completed| completed.id == id)
        {
            return Ok(self
                .completed
                .remove(index)
                .map(|completed| completed.status));
        }
        if self.auto_acknowledged.contains(&id) {
            return Ok(None);
        }
        let Some(child) = self.running.get_mut(&id) else {
            return Ok(None);
        };

        let status = if blocking {
            Some(child.wait()?)
        } else {
            child.try_wait()?
        };
        if let Some(status) = status {
            self.running.remove(&id);
            if self.auto_acknowledged.remove(&id) {
                Ok(None)
            } else {
                Ok(Some(status))
            }
        } else {
            Ok(None)
        }
    }

    /// Polls tracked children, queuing statuses for completed children not marked auto-ack.
    ///
    /// Returns the number of statuses newly added to the completion queue. As with Alliance's
    /// handler, auto-acknowledged children are reaped without exposing a status.
    pub fn poll(&mut self) -> io::Result<usize> {
        let ids: Vec<_> = self.running.keys().copied().collect();
        let mut queued = 0;
        for id in ids {
            let status = self
                .running
                .get_mut(&id)
                .expect("child ID came from the running map")
                .try_wait()?;
            if let Some(status) = status {
                self.running.remove(&id);
                if !self.auto_acknowledged.remove(&id) {
                    self.completed.push_back(CompletedChild { id, status });
                    queued += 1;
                }
            }
        }
        Ok(queued)
    }

    /// Marks a child for automatic acknowledgement when it terminates.
    ///
    /// If a status is already queued, the first queued status for that PID is discarded, matching
    /// `mbksetautoackchld`. An unknown PID is retained so a subsequently tracked child with that
    /// PID is auto-acknowledged, as in Alliance's PID list.
    pub fn set_auto_ack(&mut self, id: MbkChildId) {
        if let Some(index) = self
            .completed
            .iter()
            .position(|completed| completed.id == id)
        {
            self.completed.remove(index);
        } else {
            self.auto_acknowledged.insert(id);
        }
    }

    /// Returns the number of completion statuses currently waiting to be collected.
    #[must_use]
    pub fn queued_statuses(&self) -> usize {
        self.completed.len()
    }

    /// Returns the number of child handles still owned by the registry.
    #[must_use]
    pub fn running_children(&self) -> usize {
        self.running.len()
    }
}

impl Drop for MbkChildRegistry {
    fn drop(&mut self) {
        for (_, mut child) in self.running.drain() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::{MbkChildId, MbkChildRegistry};
    use std::process::{Child, Command};
    use std::thread;
    use std::time::Duration;

    fn shell_child(script: &str) -> Child {
        Command::new("sh")
            .args(["-c", script])
            .spawn()
            .expect("spawn shell child")
    }

    fn poll_until_queued(registry: &mut MbkChildRegistry) {
        for _ in 0..100 {
            if registry.poll().expect("poll children") > 0 {
                return;
            }
            thread::sleep(Duration::from_millis(1));
        }
        panic!("child did not finish within the test timeout");
    }

    fn poll_until_reaped_without_queueing(registry: &mut MbkChildRegistry) {
        for _ in 0..500 {
            assert_eq!(
                registry.poll().expect("poll children"),
                0,
                "auto-acknowledged child must never be queued"
            );
            if registry.running_children() == 0 {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("auto-acknowledged child was not reaped within the test timeout");
    }

    #[test]
    fn wait_supports_nonblocking_and_blocking_modes() {
        let mut registry = MbkChildRegistry::new();
        let id = registry.track(shell_child("sleep 0.05; exit 17")).unwrap();

        assert_eq!(registry.wait(id, false).unwrap(), None);
        assert_eq!(registry.wait(id, true).unwrap().unwrap().code(), Some(17));
        assert_eq!(registry.running_children(), 0);
        assert_eq!(registry.wait(id, false).unwrap(), None);
    }

    #[test]
    fn poll_queues_status_until_wait_collects_it() {
        let mut registry = MbkChildRegistry::new();
        let id = registry.track(shell_child("exit 23")).unwrap();

        poll_until_queued(&mut registry);
        assert_eq!(registry.queued_statuses(), 1);
        assert_eq!(registry.wait(id, false).unwrap().unwrap().code(), Some(23));
        assert_eq!(registry.queued_statuses(), 0);
    }

    #[test]
    fn auto_ack_discards_a_queued_status() {
        let mut registry = MbkChildRegistry::new();
        let id = registry.track(shell_child("exit 5")).unwrap();
        poll_until_queued(&mut registry);

        registry.set_auto_ack(id);
        assert_eq!(registry.queued_statuses(), 0);
        assert_eq!(registry.wait(id, false).unwrap(), None);
    }

    #[test]
    fn auto_ack_reaps_without_queueing_and_unknown_wait_does_not_block() {
        let mut registry = MbkChildRegistry::new();
        let child = shell_child("sleep 0.02; exit 9");
        let id = registry.track(child).unwrap();
        registry.set_auto_ack(id);

        assert_eq!(registry.wait(id, true).unwrap(), None);
        poll_until_reaped_without_queueing(&mut registry);
        assert_eq!(registry.running_children(), 0);
        assert_eq!(registry.queued_statuses(), 0);
        assert_eq!(
            registry.wait(MbkChildId::from_pid(u32::MAX), true).unwrap(),
            None
        );
    }
}
