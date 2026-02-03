use std::sync::Arc;

use tokio::{
    runtime::{self, Runtime},
    sync::Semaphore,
    task::JoinHandle,
};

/// A small wrapper around the tokio runtime supporting multithreading with max concurrency limits
///
/// ```rust
/// use tokio_thread_pool::ThreadPool;
///
/// // Create a pool with default settings
/// let my_pool = ThreadPool::new(
///   None, // optional max task concurrency (usize),
///   None, // optional max number of threads defaulting to the number of CPU cores on the system (usize),
///   None, // an optional tokio runtime that you provide with your own custom settings (tokio::Runtime)
/// );
///
/// // Create a pool with a limit on task concurrency
/// let my_pool = ThreadPool::new(Some(10), None, None); // maximimum of ten concurrent tasks running at once
///
/// // Create a pool with a limit on spawned threads
/// let my_pool = ThreadPool::new(None, Some(4), None); // maximimum of four threads for task allocation
///
/// // Create a pool with your own runtime provided
/// let my_pool = ThreadPool::new(
///   None,
///   None,
///   Some(tokio::runtime::Builder::new_multi_thread().build().unwrap())
/// );
///
/// // Spawn async tasks
/// let handle = my_pool.spawn(async move || {}); // return any value
/// // Spawn sync tasks
/// let handle = my_pool.spawn_blocking(move || {}); // return any value
///
/// // Get result
/// let result = handle.await;
/// ```
pub struct ThreadPool {
    pub pool: Runtime,
    semaphore: Arc<Semaphore>,
}

impl ThreadPool {
    /// Constructs a new ThreadPool instance
    ///
    /// #### Arguments
    ///
    /// `max_concurrency` (`Option<usize>`): optional max task concurrency
    ///
    /// `max_threads` (`Option<usize>`): optional max number of threads defaulting to the number of CPU cores on the system
    ///
    /// `pool_override` (`Option<tokio::Runtime>`): an optional tokio runtime that you provide with your own custom settings
    ///
    /// ```rust
    /// // Create a pool with default settings
    /// let my_pool = ThreadPool::new(None, None, None);
    ///
    /// // Create a pool with a limit on task concurrency
    /// let my_pool = ThreadPool::new(Some(10), None, None); // maximimum of ten concurrent tasks running at once
    ///
    /// // Create a pool with a limit on spawned threads
    /// let my_pool = ThreadPool::new(None, Some(4), None); // maximimum of four threads for task allocation
    ///
    /// // Create a pool with your own runtime provided
    /// let my_pool = ThreadPool::new(
    ///   None,
    ///   None,
    ///   Some(tokio::runtime::Builder::new_multi_thread().build().unwrap())
    /// );
    /// ```
    pub fn new(
        max_concurrency: Option<usize>,
        max_threads: Option<usize>,
        pool_override: Option<Runtime>,
    ) -> ThreadPool {
        let pool = pool_override.unwrap_or(ThreadPool::create_pool(max_threads));
        let semaphore = Arc::new(Semaphore::new(
            max_concurrency.unwrap_or(Semaphore::MAX_PERMITS),
        ));
        ThreadPool { pool, semaphore }
    }

    /// Spawns an async task and returns its `Handler<T>`
    ///
    /// #### Arguments
    ///
    /// `task` (`(Fn() -> T)`): The task to execute inside of the thread pool
    ///
    /// ```rust
    /// // Create a pool with default settings
    /// let my_pool = ThreadPool::new(None, None, None);
    ///
    /// let my_handle = my_pool.spawn(async move || {});
    ///
    /// let result = my_handle.await;
    /// ```
    pub fn spawn<T: Send + 'static, F: (Fn() -> T) + 'static + Send>(
        &mut self,
        task: F,
    ) -> JoinHandle<T> {
        let concurrecy = self.semaphore.clone();
        self.pool.spawn(async move {
            let _ticket = concurrecy.acquire().await.unwrap();
            task()
        })
    }

    /// Spawns a synchronous task and returns its `Handler<T>`
    ///
    /// #### Arguments
    ///
    /// `task` (`(Fn() -> T)`): The task to execute inside of the thread pool
    ///
    /// ```rust
    /// // Create a pool with default settings
    /// let my_pool = ThreadPool::new(None, None, None);
    ///
    /// let my_handle = my_pool.spawn_blocking(async move || {});
    ///
    /// let result = my_handle.await;
    /// ```
    pub fn spawn_blocking<T: Send + 'static, F: (Fn() -> T) + 'static + Send>(
        &mut self,
        task: F,
    ) -> JoinHandle<T> {
        self.pool.spawn_blocking(task)
    }

    fn create_pool(threads: Option<usize>) -> Runtime {
        let mut pool = runtime::Builder::new_multi_thread();
        pool.enable_all();
        match threads {
            Some(size) => pool.worker_threads(size),
            None => &pool,
        };
        pool.build().unwrap()
    }
}
