//! The log contract from ADR 0003: records, offsets, and the append/read API.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Offset(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub value: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LogError {
    OffsetOutOfRange { requested: Offset, next: Offset },
}

impl std::fmt::Display for LogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogError::OffsetOutOfRange { requested, next } => write!(
                f,
                "offset {} is out of range: the next offset is {}",
                requested.0, next.0,
            ),
        }
    }
}

impl std::error::Error for LogError {}

pub trait Log {
    fn append(&mut self, record: Record) -> Result<Offset, LogError>;

    /// `Ok(None)` when `offset == next_offset()` (caught up); `Err` when past it.
    fn read(&self, offset: Offset) -> Result<Option<Record>, LogError>;

    fn next_offset(&self) -> Offset;
}

#[derive(Debug, Default)]
pub struct MemLog {
    records: Vec<Record>,
}

impl MemLog {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Log for MemLog {
    fn append(&mut self, record: Record) -> Result<Offset, LogError> {
        let offset = self.next_offset();
        self.records.push(record);
        Ok(offset)
    }

    fn read(&self, offset: Offset) -> Result<Option<Record>, LogError> {
        let next = self.next_offset();
        if offset > next {
            return Err(LogError::OffsetOutOfRange {
                requested: offset,
                next,
            });
        }
        Ok(self.records.get(offset.0 as usize).cloned())
    }

    fn next_offset(&self) -> Offset {
        Offset(self.records.len() as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(value: &[u8]) -> Record {
        Record {
            value: value.to_vec(),
        }
    }

    #[test]
    fn appends_to_an_empty_log_return_offsets_0_to_k() {
        let mut log = MemLog::new();
        let mut offsets = Vec::new();
        for i in 0..5u8 {
            offsets.push(log.append(record(&[i])).unwrap());
        }

        let expected: Vec<Offset> = (0..5).map(Offset).collect();
        assert_eq!(offsets, expected);
        assert_eq!(log.next_offset(), Offset(5));
    }

    #[test]
    fn read_at_the_next_offset_returns_none() {
        let mut log = MemLog::new();
        log.append(record(b"a")).unwrap();

        assert_eq!(log.read(Offset(1)), Ok(None));
    }

    #[test]
    fn read_past_the_next_offset_returns_out_of_range() {
        let mut log = MemLog::new();
        log.append(record(b"a")).unwrap();

        assert_eq!(
            log.read(Offset(2)),
            Err(LogError::OffsetOutOfRange {
                requested: Offset(2),
                next: Offset(1)
            })
        );
    }

    #[test]
    fn a_record_reads_the_same_after_more_appends() {
        let mut log = MemLog::new();
        let offset = log.append(record(b"first")).unwrap();
        let before = log.read(offset).unwrap();

        log.append(record(b"second")).unwrap();
        log.append(record(b"third")).unwrap();

        assert_eq!(before, Some(record(b"first")));
        assert_eq!(log.read(offset).unwrap(), before);
    }
}
