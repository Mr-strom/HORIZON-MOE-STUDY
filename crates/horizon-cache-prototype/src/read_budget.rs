//! One precharged allowance shared across hash verification and every store/run.
use crate::Error;
use std::sync::atomic::{AtomicU64, Ordering};
pub const FILE_BYTES: u64 = 1_048_576;
pub const READ_LIMIT: u64 = 8_388_608;
pub struct ReadBudget {
    limit: u64,
    submitted: AtomicU64,
    completed: AtomicU64,
    calls: AtomicU64,
}
impl ReadBudget {
    pub fn new(limit: u64) -> Self {
        Self {
            limit,
            submitted: AtomicU64::new(0),
            completed: AtomicU64::new(0),
            calls: AtomicU64::new(0),
        }
    }
    pub fn charge(&self, bytes: usize) -> Result<(), Error> {
        self.submitted
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                n.checked_add(bytes as u64).filter(|v| *v <= self.limit)
            })
            .map_err(|_| Error::ReadBudget)?;
        self.calls.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
    pub fn finish(&self, bytes: usize) {
        self.completed.fetch_add(bytes as u64, Ordering::AcqRel);
    }
    pub fn submitted(&self) -> u64 {
        self.submitted.load(Ordering::Acquire)
    }
    pub fn completed(&self) -> u64 {
        self.completed.load(Ordering::Acquire)
    }
    pub fn calls(&self) -> u64 {
        self.calls.load(Ordering::Acquire)
    }
}
/// Trusted testable read loop: charges each submitted length, including short/error attempts.
pub fn read_exact_counted(
    mut offset: u64,
    buf: &mut [u8],
    budget: &ReadBudget,
    mut read: impl FnMut(&mut [u8], u64) -> Result<usize, Error>,
) -> Result<(), Error> {
    let mut done = 0;
    while done < buf.len() {
        let end = (done + 4096).min(buf.len());
        budget.charge(end - done)?;
        let n = read(&mut buf[done..end], offset)?;
        if n > end - done {
            return Err(Error::Io);
        }
        budget.finish(n);
        if n == 0 {
            return Err(Error::Io);
        }
        done += n;
        offset = offset.checked_add(n as u64).ok_or(Error::Io)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_budget_never_refunds_cancel_or_error() {
        let b = ReadBudget::new(8);
        b.charge(4).unwrap();
        b.finish(2);
        b.charge(4).unwrap();
        assert_eq!(b.charge(1), Err(Error::ReadBudget));
        assert_eq!(b.submitted(), 8);
        assert_eq!(b.completed(), 2);
    }
    #[test]
    fn concurrent_reservations_cannot_exceed_budget() {
        let b = std::sync::Arc::new(ReadBudget::new(100));
        let mut handles = Vec::new();
        for _ in 0..4 {
            let b = b.clone();
            handles.push(std::thread::spawn(move || {
                for _ in 0..100 {
                    let _ = b.charge(1);
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(b.submitted(), 100);
    }
    #[test]
    fn partial_reads_are_recharged_and_content_preserved() {
        let b = ReadBudget::new(20);
        let mut buf = [0; 4];
        read_exact_counted(7, &mut buf, &b, |out, offset| {
            out[0] = offset as u8;
            Ok(1)
        })
        .unwrap();
        assert_eq!(buf, [7, 8, 9, 10]);
        assert_eq!(b.completed(), 4);
        assert_eq!(b.submitted(), 10);
    }
    #[test]
    fn eof_error_and_read_limit_fail_without_retry_expansion() {
        let b = ReadBudget::new(4);
        let mut buf = [0; 4];
        assert_eq!(
            read_exact_counted(0, &mut buf, &b, |_, _| Ok(0)),
            Err(Error::Io)
        );
        assert_eq!(b.submitted(), 4);
        assert_eq!(b.completed(), 0);
        assert_eq!(
            read_exact_counted(0, &mut buf, &b, |_, _| panic!("must not issue read")),
            Err(Error::ReadBudget)
        );
    }
    #[test]
    fn offsets_and_counts_cannot_overflow() {
        let b = ReadBudget::new(u64::MAX);
        b.charge(1).unwrap();
        assert!(b.charge(usize::MAX).is_err());
        let b = ReadBudget::new(8);
        let mut buf = [0; 2];
        assert_eq!(
            read_exact_counted(u64::MAX, &mut buf, &b, |_, _| Ok(1)),
            Err(Error::Io)
        );
    }
}
