use std::error::Error;
use std::fmt;
use std::num::NonZeroUsize;

use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

/// The threads that drawing may use. Several canvases can share one pool at the same time.
#[derive(Debug)]
pub struct ThreadPool {
    threads: rayon::ThreadPool,
}

/// The system did not start the threads.
#[derive(Debug)]
pub struct ThreadPoolError(rayon::ThreadPoolBuildError);

impl ThreadPool {
    /// Starts the threads. They stop when the pool is dropped.
    ///
    /// # Errors
    ///
    /// When the system does not start that many threads.
    pub fn new(threads: NonZeroUsize) -> Result<Self, ThreadPoolError> {
        let builder = rayon::ThreadPoolBuilder::new().num_threads(threads.get());
        let threads = builder.build().map_err(ThreadPoolError)?;
        Ok(Self { threads })
    }

    pub(super) fn map<T: Sync, R: Send>(
        &self,
        items: &[T],
        job: impl Fn(&T) -> R + Sync + Send,
    ) -> Vec<R> {
        self.threads
            .install(|| items.par_iter().with_max_len(1).map(job).collect())
    }
}

impl fmt::Display for ThreadPoolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the threads did not start: {}", self.0)
    }
}

impl Error for ThreadPoolError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}
