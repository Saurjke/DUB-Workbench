//! Shared exclusive execution state for both queues.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[derive(Debug, Default)]
pub(crate) struct Runner {
    busy: AtomicBool,
    cancelled: AtomicBool,
    paused: AtomicBool,
}

/// Owns the queue reservation until the blocking worker has finished.
#[derive(Debug)]
pub(crate) struct RunGuard(Arc<Runner>);

impl Runner {
    pub(crate) fn try_start(self: &Arc<Self>) -> Result<RunGuard, String> {
        if self.busy.swap(true, Ordering::SeqCst) {
            return Err("Очередь уже запущена".into());
        }
        self.cancelled.store(false, Ordering::SeqCst);
        self.paused.store(false, Ordering::SeqCst);
        Ok(RunGuard(Arc::clone(self)))
    }

    pub(crate) fn pause(&self, pause: bool) {
        self.paused.store(pause, Ordering::SeqCst);
    }

    pub(crate) fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}

impl RunGuard {
    pub(crate) fn wait_if_paused(&self) {
        while self.0.paused.load(Ordering::Relaxed) && !self.0.cancelled.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }

    pub(crate) fn cancellation(&self) -> &AtomicBool {
        &self.0.cancelled
    }
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        self.0.busy.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusive_queue_releases_and_resets_cancellation() {
        let runner = Arc::new(Runner::default());
        let first = runner.try_start().unwrap();
        assert!(runner.try_start().is_err());
        runner.pause(true);
        runner.cancel();
        first.wait_if_paused();
        assert!(first.cancellation().load(Ordering::Relaxed));
        drop(first);
        let second = runner.try_start().unwrap();
        assert!(!second.cancellation().load(Ordering::Relaxed));
        second.wait_if_paused();
    }
}
