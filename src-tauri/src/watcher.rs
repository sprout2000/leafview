use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::Duration,
};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

/// Delay to coalesce the burst of events emitted for one change.
const DELAY: Duration = Duration::from_millis(200);

/// Watches one directory at a time and calls `on_change` (debounced) when
/// files in it are added, removed, renamed or written.
#[derive(Default)]
pub struct DirWatcher {
    current: Option<(PathBuf, RecommendedWatcher)>,
}

impl DirWatcher {
    pub fn watch(
        &mut self,
        dir: &Path,
        on_change: impl Fn(&Path) + Send + 'static,
    ) -> notify::Result<()> {
        if self.current.as_ref().is_some_and(|(path, _)| path == dir) {
            return Ok(());
        }
        self.close();

        let (sender, receiver) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
            // Ignore reads: showing an image must not trigger an update.
            if !matches!(&event, Ok(event) if matches!(event.kind, EventKind::Access(_))) {
                let _ = sender.send(());
            }
        })?;
        watcher.watch(dir, RecursiveMode::NonRecursive)?;

        // Ends when the watcher, which owns the sender, is dropped.
        let path = dir.to_path_buf();
        thread::spawn(move || {
            while receiver.recv().is_ok() {
                loop {
                    match receiver.recv_timeout(DELAY) {
                        Ok(()) => continue,
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
                on_change(&path);
            }
        });

        self.current = Some((dir.to_path_buf(), watcher));
        Ok(())
    }

    pub fn close(&mut self) {
        self.current = None;
    }
}
