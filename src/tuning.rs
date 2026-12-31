//! Keeps memory use down. Graphics libraries read these variables when they
//! start, so they are set before GTK does, and removed again from every program
//! we launch.

use std::{path::Path, process::Command, sync::OnceLock};

const MESA_EGL: &str = "/usr/share/glvnd/egl_vendor.d/50_mesa.json";

struct Applied {
    low_memory: bool,
    variables: Vec<&'static str>,
}

static APPLIED: OnceLock<Applied> = OnceLock::new();

/// Must be called first thing in `main`, while there is only one thread.
pub fn apply(low_memory: bool) {
    APPLIED.get_or_init(|| {
        let mut wanted = vec![("GSK_RENDERER", if low_memory { "cairo" } else { "gl" })];
        if low_memory {
            wanted.push(("GDK_DEBUG", "gl-disable"));
        }
        // Without the NVIDIA driver loaded, its libraries would only be probed
        // and then sit in memory.
        if !Path::new("/proc/driver/nvidia").exists() && Path::new(MESA_EGL).exists() {
            wanted.push(("__EGL_VENDOR_LIBRARY_FILENAMES", MESA_EGL));
        }
        let mut variables = Vec::new();
        for (name, value) in wanted {
            // A value chosen by the user wins.
            if std::env::var_os(name).is_none() {
                // SAFETY: called before any thread is started.
                unsafe { std::env::set_var(name, value) };
                variables.push(name);
            }
        }
        // Fewer malloc arenas: we have many threads that allocate very little.
        #[cfg(target_env = "gnu")]
        // SAFETY: only changes an allocator setting.
        unsafe {
            libc::mallopt(libc::M_ARENA_MAX, 2);
        }
        Applied { low_memory, variables }
    });
}

pub fn low_memory() -> bool {
    APPLIED.get().is_some_and(|applied| applied.low_memory)
}

/// Gives a program we are about to start the environment we were given.
pub fn clean(command: &mut Command) -> &mut Command {
    for name in APPLIED.get().into_iter().flat_map(|applied| &applied.variables) {
        command.env_remove(name);
    }
    command
}
