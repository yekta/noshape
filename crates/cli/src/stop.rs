//! Ctrl+C, a `kill` or a closed terminal ends the CLI as before, but first takes back what would read as a crash at the
//! next opening: the marker of the feature being regenerated (`noshape_model::regen::crash_guard`).

/// Takes the markers back when the process is told to end.
pub fn install() {
    os::install();
}

#[cfg(unix)]
mod os {
    use std::sync::atomic::{AtomicI32, Ordering};

    const SIGHUP: i32 = 1;
    const SIGINT: i32 = 2;
    const SIGTERM: i32 = 15;
    const SIG_DFL: usize = 0;
    const SIG_IGN: usize = 1;

    static PIPE_WRITE: AtomicI32 = AtomicI32::new(-1);

    unsafe extern "C" {
        fn signal(sig: i32, handler: usize) -> usize;
        fn raise(sig: i32) -> i32;
        fn pipe(fds: *mut i32) -> i32;
        fn read(fd: i32, buf: *mut u8, n: usize) -> isize;
        fn write(fd: i32, buf: *const u8, n: usize) -> isize;
    }

    extern "C" fn on_signal(sig: i32) {
        let byte = sig as u8;
        unsafe { write(PIPE_WRITE.load(Ordering::SeqCst), &byte, 1) };
    }

    pub fn install() {
        let mut fds = [-1i32; 2];
        if unsafe { pipe(fds.as_mut_ptr()) } != 0 {
            return;
        }
        PIPE_WRITE.store(fds[1], Ordering::SeqCst);
        let read_fd = fds[0];
        let waiting = std::thread::Builder::new().name("stop-signals".into()).spawn(move || {
            let mut byte = 0u8;
            while unsafe { read(read_fd, &mut byte, 1) } != 1 {
                if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
                    return;
                }
            }
            noshape_ops::doc::leave_regeneration();
            unsafe {
                signal(byte as i32, SIG_DFL);
                raise(byte as i32);
            }
        });
        if waiting.is_err() {
            return;
        }
        for sig in [SIGHUP, SIGINT, SIGTERM] {
            // Started with the signal ignored (nohup, a background job): it stays ignored.
            if unsafe { signal(sig, on_signal as extern "C" fn(i32) as usize) } == SIG_IGN {
                unsafe { signal(sig, SIG_IGN) };
            }
        }
    }
}

#[cfg(windows)]
mod os {
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
    }

    /// Called on a thread of its own; 0 leaves the ending to Windows.
    unsafe extern "system" fn on_control(_event: u32) -> i32 {
        noshape_ops::doc::leave_regeneration();
        0
    }

    pub fn install() {
        unsafe { SetConsoleCtrlHandler(Some(on_control), 1) };
    }
}

#[cfg(not(any(unix, windows)))]
mod os {
    pub fn install() {}
}
