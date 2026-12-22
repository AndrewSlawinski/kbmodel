//! A job the front-end can spawn, watch progress on, and cancel.
//!
//! Analysis is quick per layout, but a GUI must not freeze its event
//! loop over 258 layouts — or over generation, when that returns.
//! [`Job`] runs the work on a worker thread and reports over a
//! channel: [`JobEvent::Progress`] as items finish, then
//! [`JobEvent::Finished`] with the result — or [`JobEvent::Cancelled`]
//! when [`Job::cancel`] was observed by the work.
//!
//! The interface is deliberately executor-free: a GUI event loop
//! polls [`Job::try_recv`]; a synchronous caller blocks on
//! [`Job::wait`]. No async runtime, no dependencies — std threads
//! and std channels. (The pipeline's old fake-async is gone; this is
//! the real seam long runs cross.)

use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::sync::mpsc;
use std::thread::JoinHandle;

/// How far a job has got: `done` of `total` work items finished.
#[derive(Debug, Clone, Copy)]
pub struct Progress
{
    pub done: usize,
    pub total: usize,
}

/// What a job reports while it runs and when it ends.
#[derive(Debug)]
pub enum JobEvent<R>
{
    /// `Progress` — work items finished so far.
    Progress(Progress),

    /// The job finished; carries the result.
    Finished(R),

    /// The job was cancelled; there is no result.
    Cancelled,
}

/// A running job: drain it from an event loop with [`Job::try_recv`],
/// or block on [`Job::wait`]; ask it to stop with [`Job::cancel`].
///
/// [`Job::cancel`] is safe from any thread, any number of times; the
/// work observes it between items and ends with [`JobEvent::Cancelled`].
///
/// Dropping the job does *not* stop the worker — its sends fail on
/// the closed channel and it exits after its current run. Call
/// [`Job::cancel`] first when the result is no longer wanted.
pub struct Job<R>
{
    events: mpsc::Receiver<JobEvent<R>>,
    cancel: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl<R: Send + 'static> Job<R>
{
    /// Spawn `work` on a worker thread.
    ///
    /// `work` reports progress through the reporter — called as
    /// `report(done, total)` per finished item — and checks `cancel`
    /// between items. Returning `Some(result)` finishes the job with
    /// that result; returning `None` means the work observed
    /// cancellation and the job ends [`JobEvent::Cancelled`].
    pub fn spawn<F>(work: F) -> Self
    where
        F: FnOnce(&(dyn Fn(usize, usize) + Sync), &AtomicBool) -> Option<R> + Send + 'static,
    {
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));

        let worker = {
            let tx = tx.clone();
            let cancel = Arc::clone(&cancel);

            std::thread::spawn(move || {
                let report = |done: usize, total: usize| {
                    let _ = tx.send(JobEvent::Progress(Progress { done, total }));
                };

                match work(&report, &cancel)
                {
                    | Some(result) =>
                    {
                        let _ = tx.send(JobEvent::Finished(result));
                    },
                    | None =>
                    {
                        let _ = tx.send(JobEvent::Cancelled);
                    },
                }
            })
        };

        Self {
            events: rx,
            cancel,
            worker: Some(worker),
        }
    }

    /// Ask the job to stop. The worker notices between work items and
    /// ends with [`JobEvent::Cancelled`].
    pub fn cancel(&self)
    {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// The next event, if one is ready — poll this from an event loop.
    /// `None` means no event is ready *yet* (or the job ended and the
    /// channel drained; the last event seen tells which happened).
    pub fn try_recv(&self) -> Option<JobEvent<R>>
    {
        self.events.try_recv().ok()
    }

    /// Block until the job ends. `Some(result)` when it finished,
    /// `None` when it was cancelled. Joins the worker, so a panicking
    /// worker surfaces here rather than vanishing.
    pub fn wait(mut self) -> Option<R>
    {
        let outcome = loop
        {
            match self.events.recv()
            {
                | Ok(JobEvent::Finished(result)) => break Some(result),
                | Ok(JobEvent::Cancelled) => break None,
                | Ok(JobEvent::Progress(_)) => continue,
                | Err(_) => break None,
            }
        };

        if let Some(worker) = self.worker.take()
        {
            worker.join().expect("job worker panicked");
        }

        outcome
    }
}
