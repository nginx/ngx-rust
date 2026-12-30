/// The type of a process.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum NgxProcess {
    /// The single process used in `master_process off` mode.
    /// This process type is also used during the initial configuration load
    /// before the process becomes a master.
    Single,
    /// The master process, which reads the NGINX configuration, creates cycles,
    /// and starts and controls child processes.
    Master,
    /// The signaller process, invoked by `nginx -s <signal>`.
    Signaller,
    /// The worker process, which handles client connections.
    ///
    /// The field is the worker number in the cycle on Unix. On Windows, it is always 0.
    Worker(usize),
    /// The helper process (e.g. cache manager or cache loader).
    /// Not used on Windows.
    Helper,
    /// An unexpected type of a process.
    Unknown(usize),
}

/// Returns the type of the current process.
///
/// The master process can be reported as [NgxProcess::Single] while loading the initial
/// configuration.
pub fn ngx_process() -> NgxProcess {
    // SAFETY: the ngx_process and ngx_worker statics can be modified when starting the server,
    // finalizing the initial configuration cycle or forking an additional process.
    //
    // Spawning threads from master is not supported, and in all the remaining cases concurrent
    // writes are not observable from a module code or module-created threads.
    match unsafe { nginx_sys::ngx_process } {
        nginx_sys::NGX_PROCESS_SINGLE => NgxProcess::Single,
        nginx_sys::NGX_PROCESS_MASTER => NgxProcess::Master,
        nginx_sys::NGX_PROCESS_SIGNALLER => NgxProcess::Signaller,
        nginx_sys::NGX_PROCESS_WORKER => NgxProcess::Worker(unsafe { nginx_sys::ngx_worker }),
        #[cfg(not(windows))]
        nginx_sys::NGX_PROCESS_HELPER => NgxProcess::Helper,
        x => NgxProcess::Unknown(x),
    }
}
