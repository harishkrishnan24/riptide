//! Riptide's engine: the system under test.
//!
//! The log core (records, offsets, segments, index, fsync, crash recovery) and
//! Raft replication live here. The engine does not depend on the harness. The
//! harness reaches in through trait seams, and the workspace's dependency graph
//! makes the compiler enforce that direction.

#[cfg(test)]
mod tests {
    #[test]
    fn workspace_builds_and_tests_run() {
        assert_eq!(2 + 2, 4);
    }
}
