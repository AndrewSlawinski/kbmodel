//! Tests for the job seam: a job completes with progress, can be
//! cancelled mid-work, blocks correctly on `wait` — and the rank job
//! matches the synchronous `rank_all` exactly.

use kbmodel_core::job::{
    Job,
    JobEvent,
};
use kbmodel_core::session::Session;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::Ordering;
use std::time::Duration;

fn static_dir() -> PathBuf
{
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../static")
}

/// Poll a rank job until it ends. Panics on Cancelled or on a job
/// that never ends. Returns (progress events, result).
fn drain_rank(job: &Job<Vec<(String, f32)>>) -> (Vec<(usize, usize)>, Vec<(String, f32)>)
{
    let mut progress = Vec::new();
    let mut spins = 0;

    loop
    {
        match job.try_recv()
        {
            | Some(JobEvent::Progress(p)) => progress.push((p.done, p.total)),
            | Some(JobEvent::Finished(r)) => return (progress, r),
            | Some(JobEvent::Cancelled) => panic!("job should not have been cancelled"),
            | None =>
            {
                std::thread::sleep(Duration::from_millis(1));

                spins += 1;
                assert!(spins < 60_000, "job never finished");
            },
        }
    }
}

#[test]
fn job_completes_with_a_result_through_wait()
{
    let job = Job::spawn(|_report, _cancel| {
        let mut sum = 0;

        for i in 1 ..= 10
        {
            std::thread::sleep(Duration::from_millis(1));
            sum += i;
        }

        Some(sum)
    });

    // wait() blocks through the progress events and yields the result.
    assert_eq!(job.wait(), Some(55));
}

#[test]
fn job_progress_and_finish_are_observable_by_polling()
{
    let job = Job::spawn(|report, _cancel| {
        let total = 8;

        for i in 1 ..= total
        {
            std::thread::sleep(Duration::from_millis(1));
            report(i, total);
        }

        Some(total * 2)
    });

    let mut progress = Vec::new();
    let mut result = None;

    for _ in 0 .. 60_000
    {
        match job.try_recv()
        {
            | Some(JobEvent::Progress(p)) => progress.push((p.done, p.total)),
            | Some(JobEvent::Finished(r)) =>
            {
                result = Some(r);
                break;
            },
            | Some(JobEvent::Cancelled) => panic!("job should not have been cancelled"),
            | None => std::thread::sleep(Duration::from_millis(1)),
        }
    }

    let result = result.expect("job must finish");

    assert_eq!(result, 16);
    assert_eq!(progress.len(), 8, "one progress event per item");

    for (i, (done, total)) in progress.iter().enumerate()
    {
        assert_eq!(*done, i + 1, "done counts must increase per item");
        assert_eq!(*total, 8, "total must be constant");
    }
}

#[test]
fn job_can_be_cancelled_mid_work()
{
    let job = Job::spawn(|report, cancel| {
        let total = 200;

        for i in 1 ..= total
        {
            if cancel.load(Ordering::Relaxed)
            {
                return None;
            }

            std::thread::sleep(Duration::from_millis(2));
            report(i, total);
        }

        Some(total)
    });

    // Let a few items finish, then cancel.
    std::thread::sleep(Duration::from_millis(20));
    job.cancel();

    let mut outcome = None;

    for _ in 0 .. 60_000
    {
        match job.try_recv()
        {
            | Some(JobEvent::Cancelled) =>
            {
                outcome = Some("cancelled");
                break;
            },
            | Some(JobEvent::Finished(_)) =>
            {
                outcome = Some("finished");
                break;
            },
            | Some(JobEvent::Progress(_)) =>
            {},
            | None => std::thread::sleep(Duration::from_millis(1)),
        }
    }

    assert_eq!(
        outcome,
        Some("cancelled"),
        "cancel must end the job without a result"
    );
}

#[test]
fn cancelled_rank_job_ends_cleanly()
{
    let session = Session::load(&static_dir(), "english").unwrap();
    let job = session.rank_job();

    // Cancel immediately: the worker checks the flag per item, so the
    // job must end — Cancelled if it noticed in time, Finished only
    // if it beat the flag. What must NOT happen is a hang or panic.
    job.cancel();

    let mut ended = false;

    for _ in 0 .. 60_000
    {
        match job.try_recv()
        {
            | Some(JobEvent::Cancelled) | Some(JobEvent::Finished(_)) =>
            {
                ended = true;
                break;
            },
            | Some(JobEvent::Progress(_)) =>
            {},
            | None => std::thread::sleep(Duration::from_millis(1)),
        }
    }

    assert!(ended, "a cancelled rank job must end");
}

#[test]
fn rank_job_matches_rank_all_and_reports_the_total()
{
    let session = Session::load(&static_dir(), "english").unwrap();

    let all = session.rank_all();

    assert!(!all.is_empty(), "the english layouts must rank");

    // rank_all is ordered by name, so ties are deterministic.
    let names: Vec<&String> = all.iter().map(|(n, _)| n).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted, "rank_all must be ordered by layout name");

    let job = session.rank_job();
    let (progress, ranked) = drain_rank(&job);

    // The job reproduces the synchronous ranking exactly — same
    // implementation, same results — and every layout reported
    // exactly one progress event (arrival order varies: events come
    // in completion order, so compare the done-value set).
    assert_eq!(ranked, all, "rank_job must match rank_all");
    assert!(
        progress.iter().all(|&(_, total)| total == all.len()),
        "progress total must be the layout count"
    );

    let mut dones: Vec<usize> = progress.iter().map(|&(done, _)| done).collect();
    dones.sort_unstable();
    assert_eq!(
        dones,
        (1 ..= all.len()).collect::<Vec<usize>>(),
        "every layout must report exactly one progress event"
    );
}
