//! The group of a run: the program metaspec started and what it starts, stopped together.
//!
//! On Unix the child leads a process group of its own (`process_group(0)`), and the group is
//! signalled with `kill(2)` on its negative id. On Windows the child is put in a job object right
//! after it started, and the job is terminated; Windows has no request to end that a process may
//! answer, so [`Group::terminate`] ends the job as [`Group::kill`] does. A process the child
//! started before it was put in the job is outside it. When no job can be made, the child alone
//! is ended.

use std::process::{Child, Command};

/// The group of one run.
pub struct Group {
    #[cfg(unix)]
    leader: i32,
    #[cfg(windows)]
    job: windows::Handle,
}

impl Group {
    /// Makes `command` start its program in a group of its own.
    pub fn isolate(command: &mut Command) -> &mut Command {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0)
        }
        #[cfg(not(unix))]
        {
            command
        }
    }

    /// The group of `child`, started from a command [`Group::isolate`] prepared.
    pub fn of(child: &Child) -> Group {
        Group {
            #[cfg(unix)]
            leader: child.id() as i32,
            #[cfg(windows)]
            job: windows::Handle::of(child),
        }
    }

    /// Asks every process of the group to end: SIGTERM on Unix; on Windows the job is ended.
    pub fn terminate(&self) {
        #[cfg(unix)]
        self.signal(libc::SIGTERM);
        #[cfg(windows)]
        self.job.terminate();
    }

    /// Ends every process of the group: SIGKILL on Unix; on Windows the job is ended.
    pub fn kill(&self) {
        #[cfg(unix)]
        self.signal(libc::SIGKILL);
        #[cfg(windows)]
        self.job.terminate();
    }

    #[cfg(unix)]
    fn signal(&self, signal: libc::c_int) {
        // SAFETY: kill(2) with a negative pid signals the process group the child led; it
        // touches no memory of this process. A group without processes left answers ESRCH, which
        // is ignored.
        unsafe {
            libc::kill(-self.leader, signal);
        }
    }
}

#[cfg(windows)]
mod windows {
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, TerminateJobObject,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};

    /// The exit code of a process the job ended.
    const ENDED: u32 = 1;

    /// A job object holding the child, or, when none could be made, a handle to end the child.
    pub(super) enum Handle {
        Job(HANDLE),
        Process(HANDLE),
        None,
    }

    impl Handle {
        pub(super) fn of(child: &Child) -> Handle {
            // SAFETY: each call is given handles this function owns or the live child's handle,
            // which `child` keeps open; a handle made here is closed on drop.
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if !job.is_null() {
                    if AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE) != 0 {
                        return Handle::Job(job);
                    }
                    CloseHandle(job);
                }
                let process = OpenProcess(PROCESS_TERMINATE, 0, child.id());
                if process.is_null() {
                    Handle::None
                } else {
                    Handle::Process(process)
                }
            }
        }

        pub(super) fn terminate(&self) {
            // SAFETY: the handles are open until drop. Ending a job or process that has ended
            // already fails, which is ignored.
            unsafe {
                match self {
                    Handle::Job(job) => {
                        TerminateJobObject(*job, ENDED);
                    }
                    Handle::Process(process) => {
                        TerminateProcess(*process, ENDED);
                    }
                    Handle::None => {}
                }
            }
        }
    }

    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: the handle was made by `of` and is closed once.
            unsafe {
                match self {
                    Handle::Job(handle) | Handle::Process(handle) => {
                        CloseHandle(*handle);
                    }
                    Handle::None => {}
                }
            }
        }
    }
}
