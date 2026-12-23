//! Cross-platform integrity and anti-debugger checks for Linux, Windows, macOS, and WASM.
//!
//! Matches the desktop platform checks present in `linux-x64/krunker`, `windows-x64/krunker.exe`,
//! `macos-x86_64/krunker`, and `macos-arm64/krunker`.

use serde::{Deserialize, Serialize};

/// Numeric platform finding IDs (distinct from browser rule IDs `28..=52`).
pub const FINDING_DEBUGGER_ATTACHED: u32 = 1001;
pub const FINDING_INJECTED_LIBRARY_ENV: u32 = 1002;
pub const FINDING_SUSPICIOUS_MEMORY_MAP: u32 = 1003;

/// Single finding emitted by native platform integrity checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformFinding {
    pub id: u32,
    pub code: String,
    pub detail: String,
}

/// Summary of a desktop/browser platform integrity sweep.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformCheckReport {
    pub platform: &'static str,
    pub debugger_detected: bool,
    pub findings: Vec<PlatformFinding>,
}

impl PlatformCheckReport {
    pub fn is_clean(&self) -> bool {
        !self.debugger_detected && self.findings.is_empty()
    }
}

/// Parse `TracerPid:` from Linux `/proc/self/status` contents.
///
/// Exposed on all targets so parsing is unit-tested everywhere.
pub fn parse_proc_status_tracer_pid(status_contents: &str) -> Option<u32> {
    for line in status_contents.lines() {
        if let Some(rest) = line.strip_prefix("TracerPid:") {
            return rest.trim().parse::<u32>().ok();
        }
    }
    None
}

/// Scan Linux `/proc/self/maps` contents for suspicious executable mappings:
/// - anonymous `memfd:` executable regions
/// - `(deleted)` shared-object executable mappings
/// - known cheat/injection libraries (`frida`, `libhook`, `cheatengine`)
///
/// Exposed on all targets so scanning is unit-tested everywhere.
pub fn scan_proc_maps_suspicious(maps_contents: &str) -> Vec<String> {
    let mut hits = Vec::new();
    for line in maps_contents.lines() {
        let mut fields = line.split_whitespace();
        let _addr = fields.next();
        let Some(perms) = fields.next() else {
            continue;
        };
        if !perms.contains('x') {
            continue;
        }
        // Skip offset, dev, inode to reach the optional pathname.
        let _offset = fields.next();
        let _dev = fields.next();
        let _inode = fields.next();
        let path = fields.collect::<Vec<_>>().join(" ");
        if path.is_empty() {
            continue;
        }
        let lower = path.to_ascii_lowercase();
        let suspicious = lower.starts_with("/memfd:")
            || lower.contains("memfd:")
            || (lower.contains(".so") && lower.ends_with("(deleted)"))
            || lower.contains("frida")
            || lower.contains("libhook")
            || lower.contains("cheatengine");
        if suspicious {
            hits.push(path);
        }
    }
    hits
}

/// Check whether a process debugger is currently attached on this platform.
pub fn is_debugger_present() -> bool {
    #[cfg(target_os = "linux")]
    {
        linux_impl::is_tracer_attached()
    }
    #[cfg(target_os = "windows")]
    {
        windows_impl::is_debugger_present_win32()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::is_p_traced()
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        false
    }
}

/// Run all platform integrity checks for the current OS / target architecture.
pub fn run_platform_checks() -> PlatformCheckReport {
    #[cfg(target_os = "linux")]
    {
        linux_impl::run_checks()
    }
    #[cfg(target_os = "windows")]
    {
        windows_impl::run_checks()
    }
    #[cfg(target_os = "macos")]
    {
        macos_impl::run_checks()
    }
    #[cfg(target_arch = "wasm32")]
    {
        PlatformCheckReport {
            platform: "wasm32",
            debugger_detected: false,
            findings: Vec::new(),
        }
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "windows",
        target_os = "macos",
        target_arch = "wasm32"
    )))]
    {
        PlatformCheckReport {
            platform: "unknown",
            debugger_detected: false,
            findings: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// Linux: /proc/self/status TracerPid, /proc/self/maps scan, LD_PRELOAD
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
mod linux_impl {
    use super::*;

    pub fn is_tracer_attached() -> bool {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| parse_proc_status_tracer_pid(&s))
            .is_some_and(|pid| pid != 0)
    }

    pub fn run_checks() -> PlatformCheckReport {
        let mut findings = Vec::new();
        let mut debugger_detected = false;

        if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
            if let Some(pid) = parse_proc_status_tracer_pid(&status) {
                if pid != 0 {
                    debugger_detected = true;
                    findings.push(PlatformFinding {
                        id: FINDING_DEBUGGER_ATTACHED,
                        code: "linux_tracer_pid".to_owned(),
                        detail: format!("TracerPid={pid}"),
                    });
                }
            }
        }

        if let Ok(preload) = std::env::var("LD_PRELOAD") {
            let trimmed = preload.trim();
            if !trimmed.is_empty() {
                findings.push(PlatformFinding {
                    id: FINDING_INJECTED_LIBRARY_ENV,
                    code: "linux_ld_preload".to_owned(),
                    detail: trimmed.to_owned(),
                });
            }
        }

        if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
            for hit in scan_proc_maps_suspicious(&maps) {
                findings.push(PlatformFinding {
                    id: FINDING_SUSPICIOUS_MEMORY_MAP,
                    code: "linux_proc_maps".to_owned(),
                    detail: hit,
                });
            }
        }

        PlatformCheckReport {
            platform: "linux",
            debugger_detected,
            findings,
        }
    }
}

// ---------------------------------------------------------------------------
// Windows: kernel32!IsDebuggerPresent + environment/module integrity checks
// ---------------------------------------------------------------------------

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::*;

    #[link(name = "kernel32")]
    extern "system" {
        fn IsDebuggerPresent() -> i32;
    }

    pub fn is_debugger_present_win32() -> bool {
        // SAFETY: `IsDebuggerPresent` takes no parameters and reads PEB->BeingDebugged.
        unsafe { IsDebuggerPresent() != 0 }
    }

    pub fn run_checks() -> PlatformCheckReport {
        let mut findings = Vec::new();
        let debugger_detected = is_debugger_present_win32();

        if debugger_detected {
            findings.push(PlatformFinding {
                id: FINDING_DEBUGGER_ATTACHED,
                code: "windows_is_debugger_present".to_owned(),
                detail: "IsDebuggerPresent()!=0".to_owned(),
            });
        }

        for var in ["COR_ENABLE_PROFILING", "CORECLR_ENABLE_PROFILING", "APPINIT_DLLS"] {
            if let Ok(val) = std::env::var(var) {
                let trimmed = val.trim();
                if !trimmed.is_empty() && trimmed != "0" {
                    findings.push(PlatformFinding {
                        id: FINDING_INJECTED_LIBRARY_ENV,
                        code: "windows_injection_env".to_owned(),
                        detail: format!("{var}={trimmed}"),
                    });
                }
            }
        }

        PlatformCheckReport {
            platform: "windows",
            debugger_detected,
            findings,
        }
    }
}

// ---------------------------------------------------------------------------
// macOS: sysctl CTL_KERN/KERN_PROC/KERN_PROC_PID P_TRACED + DYLD_INSERT_LIBRARIES
// ---------------------------------------------------------------------------

#[cfg(target_os = "macos")]
mod macos_impl {
    use super::*;

    const P_TRACED: i32 = 0x0000_0800;

    pub fn is_p_traced() -> bool {
        let mut mib: [libc::c_int; 4] = [
            libc::CTL_KERN,
            libc::KERN_PROC,
            libc::KERN_PROC_PID,
            // SAFETY: `getpid` is always safe.
            unsafe { libc::getpid() },
        ];
        let mut info: libc::kinfo_proc = unsafe { core::mem::zeroed() };
        let mut size = core::mem::size_of::<libc::kinfo_proc>();
        // SAFETY: `mib` has 4 valid elements and `info` is properly sized and aligned.
        let rc = unsafe {
            libc::sysctl(
                mib.as_mut_ptr(),
                mib.len() as libc::c_uint,
                (&mut info as *mut libc::kinfo_proc).cast(),
                &mut size,
                core::ptr::null_mut(),
                0,
            )
        };
        if rc != 0 {
            return false;
        }
        (info.kp_proc.p_flag & P_TRACED) != 0
    }

    pub fn run_checks() -> PlatformCheckReport {
        let mut findings = Vec::new();
        let debugger_detected = is_p_traced();

        if debugger_detected {
            findings.push(PlatformFinding {
                id: FINDING_DEBUGGER_ATTACHED,
                code: "macos_p_traced".to_owned(),
                detail: "sysctl(KERN_PROC_PID) P_TRACED".to_owned(),
            });
        }

        if let Ok(dyld) = std::env::var("DYLD_INSERT_LIBRARIES") {
            let trimmed = dyld.trim();
            if !trimmed.is_empty() {
                findings.push(PlatformFinding {
                    id: FINDING_INJECTED_LIBRARY_ENV,
                    code: "macos_dyld_insert_libraries".to_owned(),
                    detail: trimmed.to_owned(),
                });
            }
        }

        PlatformCheckReport {
            platform: "macos",
            debugger_detected,
            findings,
        }
    }
}
