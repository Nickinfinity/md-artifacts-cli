//! Where log lines go. Never stdout: it carries protocol bytes in `serve`.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

/// Pattern: Port (log output). Takes one finished line; a failing write drops it, because a
/// log problem must not take the process down.
///
/// # Examples
/// ```
/// use mda::debug::sink::{LogSink, StderrLogSink};
/// let sink: Box<dyn LogSink> = Box::new(StderrLogSink);
/// sink.write("");
/// ```
pub trait LogSink: Send + Sync {
    /// Write `line` plus a newline.
    fn write(&self, line: &str);
}

/// Pattern: Adapter (LogSink over stderr).
///
/// # Examples
/// ```
/// use mda::debug::sink::{LogSink, StderrLogSink};
/// StderrLogSink.write("");
/// ```
#[derive(Debug, Clone, Copy)]
pub struct StderrLogSink;

impl LogSink for StderrLogSink {
    fn write(&self, line: &str) {
        let _ = writeln!(std::io::stderr(), "{line}");
    }
}

/// Pattern: Adapter (LogSink over an append-only file, mode 0600 on unix).
///
/// # Examples
/// ```
/// use mda::debug::sink::{FileLogSink, LogSink};
/// let dir = std::env::temp_dir().join(format!("mda-sink-doc-{}", std::process::id()));
/// std::fs::create_dir_all(&dir).unwrap();
/// let path = dir.join("log.txt");
/// FileLogSink::new(&path).unwrap().write("hello");
/// assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello\n");
/// std::fs::remove_dir_all(&dir).unwrap();
/// ```
#[derive(Debug)]
pub struct FileLogSink(Mutex<File>);

impl FileLogSink {
    /// Open (create, append) `path`.
    pub fn new(path: &Path) -> std::io::Result<Self> {
        let mut o = OpenOptions::new();
        o.create(true).append(true);
        // Trace logs can hold secrets. ponytail: mode applies on creation only; an existing
        // file keeps its mode — chmod it too if that ever matters.
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        Ok(Self(Mutex::new(o.open(path)?)))
    }
}

impl LogSink for FileLogSink {
    fn write(&self, line: &str) {
        let mut f = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = writeln!(f, "{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_sink_writes_one_line_per_record() {
        let dir = std::env::temp_dir().join(format!("mda-sink-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("log.txt");
        let sink = FileLogSink::new(&path).unwrap();
        sink.write("one");
        sink.write("two");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "one\ntwo\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
