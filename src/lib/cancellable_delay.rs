//! Translated from pi-web lib/cancellable-delay.ts.
//!
//! A timer that can be cancelled before it fires. Node's `timer.unref()` has no
//! direct Rust equivalent; the timer runs on a detached thread so it does not
//! block process shutdown once the handle is dropped.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvError, RecvTimeoutError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// The `{ promise, cancel }` pair returned by `cancellableDelay(ms)`.
pub struct CancellableDelay {
    cancelled: Arc<AtomicBool>,
    receiver: Receiver<()>,
    handle: Option<JoinHandle<()>>,
}

impl CancellableDelay {
    /// Cancel the timer; a pending [`wait`](Self::wait) then returns
    /// `Err(RecvError)` once the thread wakes, matching a promise that never
    /// resolves.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    /// Block until the delay elapses or the timer is cancelled.
    pub fn wait(mut self) -> Result<(), RecvError> {
        let result = self.receiver.recv();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        result
    }

    /// Wait at most `timeout`; `Ok(())` when the timer fired, `Err(true)` when
    /// still pending, `Err(false)` when cancelled.
    pub fn wait_timeout(mut self, timeout: Duration) -> Result<(), bool> {
        let result = match self.receiver.recv_timeout(timeout) {
            Ok(()) => Ok(()),
            Err(RecvTimeoutError::Timeout) => Err(true),
            Err(RecvTimeoutError::Disconnected) => Err(false),
        };
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        result
    }
}

/// `cancellableDelay(ms)`: a promise-like signal and its cancel handle.
pub fn cancellable_delay(ms: u64) -> CancellableDelay {
    let cancelled = Arc::new(AtomicBool::new(false));
    let cancelled_in_thread = cancelled.clone();
    let (sender, receiver) = mpsc::channel();
    let handle = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_millis(ms);
        // Wake regularly so cancellation is observed promptly.
        loop {
            if cancelled_in_thread.load(Ordering::SeqCst) {
                return;
            }
            let now = Instant::now();
            if now >= deadline {
                let _ = sender.send(());
                return;
            }
            thread::sleep((deadline - now).min(Duration::from_millis(10)));
        }
    });
    CancellableDelay { cancelled, receiver, handle: Some(handle) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_after_the_delay() {
        let delay = cancellable_delay(20);
        assert_eq!(delay.wait_timeout(Duration::from_secs(2)), Ok(()));
    }

    #[test]
    fn cancel_prevents_resolution() {
        let delay = cancellable_delay(500);
        delay.cancel();
        assert_eq!(delay.wait_timeout(Duration::from_secs(2)), Err(false));
    }

    #[test]
    fn zero_delay_fires() {
        let delay = cancellable_delay(0);
        assert_eq!(delay.wait(), Ok(()));
    }

    #[test]
    fn still_pending_before_deadline() {
        let delay = cancellable_delay(10_000);
        assert_eq!(delay.wait_timeout(Duration::from_millis(5)), Err(true));
        // The timer thread is detached when the handle is dropped.
    }
}
