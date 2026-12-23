// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Decompiled function: sub_8379a0 at 0x8379a0 (9872B), crates/kr-net/src/client_manager.rs:326
// Source path: crates/kr-net/src/client_manager.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

use std::sync::{OnceLock, RwLock};

/// Global environment mode read under the config RwLock (`qword_32840F8` / `byte_32842CD`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetEnvConfig {
    pub host: Option<String>,
    pub env_mode: u8,
}

static NET_ENV_CONFIG: OnceLock<RwLock<NetEnvConfig>> = OnceLock::new();

/// Outer async state discriminant (`src[3552]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OuterConnectState {
    Start,
    Running(InnerConnectStep),
    Invalid(u8),
}

/// Inner future state discriminant (`src[888]`, cases `0..=6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InnerConnectStep {
    InitConfig,
    PanickedOrDone,
    Stage2,
    Stage3,
    Stage4,
    Stage5,
    Stage6,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientConnectPoll {
    Pending(InnerConnectStep),
    Ready,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientConnectError {
    AlreadyPolledAfterCompletion,
    InvalidState(u8),
    AllocationOverflow,
}

/// Hand-translated from Hex-Rays `sub_8379A0` (`0x8379a0`, 9872B, `client_manager.rs:326`),
/// wired to the ELF-pinned `ClientManagerFuture` layout (`outer_state` at `+3552`, `sub_state`
/// at `+888`, `initial_params`/`saved_params`/`active_params`, `is_local`/`is_dev_env`, `conuid_opt`).
pub fn sub_8379a0<FRead, FClear>(
    fut: &mut ClientManagerFuture,
    mut read_storage: FRead,
    mut clear_storage: FClear,
) -> Result<ClientConnectPoll, ClientConnectError>
where
    FRead: FnMut(&str) -> Option<String>,
    FClear: FnMut(&str),
{
    match fut.outer_state {
        0 => {
            fut.saved_params = fut.initial_params;
            fut.outer_state = 1;
            fut.sub_state = 0;
        }
        1 => match fut.sub_state {
            0 => {}
            1 => return Err(ClientConnectError::AlreadyPolledAfterCompletion),
            2 => return Ok(ClientConnectPoll::Pending(InnerConnectStep::Stage2)),
            3 => return Ok(ClientConnectPoll::Pending(InnerConnectStep::Stage3)),
            4 => return Ok(ClientConnectPoll::Pending(InnerConnectStep::Stage4)),
            5 => return Ok(ClientConnectPoll::Pending(InnerConnectStep::Stage5)),
            6 => return Ok(ClientConnectPoll::Pending(InnerConnectStep::Stage6)),
            raw => return Err(ClientConnectError::InvalidState(raw)),
        },
        raw => return Err(ClientConnectError::InvalidState(raw)),
    }

    // LABEL_6: copy saved_params into active_params and read global host/env mode under RwLock.
    fut.active_params = fut.saved_params;
    let lock = NET_ENV_CONFIG.get_or_init(|| {
        RwLock::new(NetEnvConfig {
            host: None,
            env_mode: 3,
        })
    });
    let (is_local, is_dev_env) = {
        let guard = lock.read().expect("net env config lock poisoned");
        let local = match guard.host.as_deref() {
            None => guard.env_mode != 3,
            Some(h) => h == "127.0.0.1" || h == "localhost",
        };
        (local, guard.env_mode != 3)
    };
    fut.is_local = is_local;
    fut.is_dev_env = is_dev_env;

    // Look up and consume persisted "conUID_" (7 bytes); `cap == usize::MAX` is `Option::None` niche.
    match read_storage("conUID_") {
        Some(uid) if !uid.is_empty() => {
            let mut uid = core::mem::ManuallyDrop::new(uid);
            fut.conuid_opt = RustString {
                cap: uid.capacity(),
                ptr: uid.as_mut_ptr(),
                len: uid.len(),
            };
            clear_storage("conUID_");
        }
        _ => {
            fut.conuid_opt = RustString {
                cap: usize::MAX,
                ptr: core::ptr::null_mut(),
                len: 0,
            };
        }
    }

    fut.sub_state = 2;
    Ok(ClientConnectPoll::Pending(InnerConnectStep::Stage2))
}

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::RustString;

/// Recovered `ClientManagerFuture` (`kr-net::client_manager`, kind: `struct`, confidence: `offset-inferred`, size: 3560 bytes).
/// Source: linux-x64 ELF sub_8379A0 (crates/kr-net/src/client_manager.rs:326)
/// Notes: Async state machine future (first arg src) in sub_8379A0; note active_params overlaps opt_token/host_str/path_str as enum/state union
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClientManagerFuture {
    pub initial_params: [u8; 240], // +0x0 (0)
    pub _pad_0: [u8; 8], // +0xf0
    pub saved_params: [u8; 240], // +0xf8 (248)
    pub active_params: [u8; 240], // +0x1e8 (488)
    // union overlap at +0x260 (608): opt_token (Option<String>)
    // union overlap at +0x278 (632): host_str (String)
    // union overlap at +0x290 (656): path_str (String)
    pub conuid_opt: RustString, // +0x2d8 (728) | Rust type: Option<String>
    pub _pad_1: [u8; 136], // +0x2f0
    pub sub_state: u8, // +0x378 (888)
    pub is_local: bool, // +0x379 (889)
    pub is_dev_env: bool, // +0x37a (890)
    pub _pad_2: [u8; 2661], // +0x37b
    pub outer_state: u8, // +0xde0 (3552)
    pub _pad_tail: [u8; 7], // +0xde1..+0xde8
}
const _: () = assert!(core::mem::size_of::<ClientManagerFuture>() == 3536 + core::mem::size_of::<usize>() * 3);

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x8407b0 | source=crates/kr-net/src/client_manager.rs:228 | blocks=219 | chunks=6
#[allow(dead_code)]
struct Locals8407B0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f64,
    a5: f64,
    n: i64,
    ptr: i64,
    result: i8,
    src: i64,
    v10: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v111: i128,
    v112: i128,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i128,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: f64,
    v16: f64,
    v17: i64,
    v18: u64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: u64,
    v24: u64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i128,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v41: i32,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i8,
    v48: i64,
    v49: i8,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i8,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: u64,
    v64: u64,
    v65: i32,
    v66: i8,
    v67: i64,
    v68: u32,
    v69: i64,
    v7: i64,
    v71: i64,
    v72: i64,
    v73: u64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i32,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i32,
    v85: f64,
    v86: i64,
    v87: u32,
    v88: i64,
    v89: i64,
    v9: i128,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i128,
    v94: i64,
    v95: i64,
    v96: i8,
    v98: i64,
    _ret: i8,
}

// split-helper 1/6 | addr=0x8407b0 | source=crates/kr-net/src/client_manager.rs:228 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8407b0_part0(l: &mut Locals8407B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a71d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4c9f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v25;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // core::panic::Location *v101;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v7 = l.a2;
            l.v116 = l.a1;
            l.v8 = ((l.a2.wrapping_add(1648_i64)) as i32);
            l.v95 = l.a2;
            return Some(if ((l.v8 as i64) != 0_i64) { 1 } else { 5 });
        }
        1 => {
            return Some(if ((l.v8 as i64) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            return Some(50);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v94 = l.a3;
            l.v86 = l.a2;
            l.v9 = ((l.a2.wrapping_add(8_i64)) as i128);
            let _ = ((l.a2.wrapping_add(40_i64)), (l.v9 as i64));
            l.v89 = (l.a2.wrapping_add(24_i64));
            l.v10 = (l.a2.wrapping_add(32_i64));
            l.v109 = (l.a2.wrapping_add(56_i64));
            let _ = ((l.v92.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v92.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v93 as i64), 0_i64);
            return Some(if (l.v10 != 0_i64) { 6 } else { 40 });
        }
        6 => {
            l.ptr = (40_i64.wrapping_mul(l.v10));
            l.v11 = 1_i64;
            l.v5 = 0_i64;
            l.v12 = 0_i64;
            return Some(7);
        }
        7 => {
            return Some(if ((l.v12.wrapping_add((l.v89.wrapping_add(16_i64)))) == -1_i64) { 8 } else { 13 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v12 = (l.v12 as i64).wrapping_add(40_i64);
            return Some(if (l.ptr == l.v12) { 10 } else { 12 });
        }
        10 => {
            return Some(41);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(7);
        }
        13 => {
            l.v13 = (l.v92.wrapping_add(0_i64));
            return Some(if (l.v5 != 0_i64) { 14 } else { 17 });
        }
        14 => {
            return Some(if ((l.v92.wrapping_add(0_i64)) == l.v5) { 15 } else { 16 });
        }
        15 => {
            let _ = sub_1a71d0(&[l.v92, l.v5, 1_i64, 1_i64, 1_i64, (l.v9 as i64), (l.a5 as i64)]);
            l.v11 = (l.v92.wrapping_add(1_i64));
            return Some(16);
        }
        16 => {
            let _ = ((l.v11.wrapping_add(l.v5)), 38_i64);
            l.v14 = (l.v5.wrapping_add(1_i64));
            let _ = ((l.v93 as i64), l.v14);
            l.v13 = (l.v92.wrapping_add(0_i64));
            return Some(18);
        }
        17 => {
            l.v14 = 0_i64;
            return Some(18);
        }
        18 => {
            let _ = sub_b4c9f0(&[l.v98, (l.v12.wrapping_add(l.v89)), (l.v12.wrapping_add((l.v89.wrapping_add(8_i64))))]);
            l.v17 = l.src;
            l.v18 = ((l.n.wrapping_add(0_i64)) as u64);
            return Some(if ((l.n.wrapping_add(0_i64)) > (l.v13.wrapping_add((l.v14.wrapping_neg())))) { 19 } else { 20 });
        }
        19 => {
            let _ = sub_1a71d0(&[l.v92, l.v14, (l.n.wrapping_add(0_i64)), 1_i64, 1_i64, (l.v15 as i64), (l.v16 as i64)]);
            l.v14 = (l.v93 as i64);
            return Some(24);
        }
        20 => {
            return Some(if ((l.n.wrapping_add(0_i64)) == 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(25);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            let _ = memcpy(&[((l.v92.wrapping_add(1_i64)).wrapping_add(l.v14)), l.v17, (l.v18 as i64)]);
            return Some(25);
        }
        25 => {
            l.v19 = ((l.v18 as i64).wrapping_add(l.v14));
            let _ = ((l.v93 as i64), l.v19);
            return Some(if (l.v98 != 0_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = free(&[l.v17]);
            return Some(27);
        }
        27 => {
            l.v20 = (l.v92.wrapping_add(0_i64));
            return Some(if ((l.v92.wrapping_add(0_i64)) == l.v19) { 28 } else { 29 });
        }
        28 => {
            let _ = sub_1a71d0(&[l.v92, l.v19, 1_i64, 1_i64, 1_i64, (l.v15 as i64), (l.v16 as i64)]);
            l.v20 = (l.v92.wrapping_add(0_i64));
            return Some(29);
        }
        29 => {
            l.v11 = (l.v92.wrapping_add(1_i64));
            let _ = (((l.v92.wrapping_add(1_i64)).wrapping_add(l.v19)), 61_i64);
            l.v21 = (l.v19.wrapping_add(1_i64));
            let _ = ((l.v93 as i64), l.v21);
            let _ = sub_b4c9f0(&[l.v98, (l.v12.wrapping_add((l.v89.wrapping_add(24_i64)))), (l.v12.wrapping_add((l.v89.wrapping_add(32_i64))))]);
            l.v22 = l.src;
            l.v23 = ((l.n.wrapping_add(0_i64)) as u64);
            return Some(if ((l.n.wrapping_add(0_i64)) > (l.v20.wrapping_sub(l.v21))) { 30 } else { 31 });
        }
        30 => {
            let _ = sub_1a71d0(&[l.v92, l.v21, (l.n.wrapping_add(0_i64)), 1_i64, 1_i64, (l.v9 as i64), (l.a5 as i64)]);
            l.v11 = (l.v92.wrapping_add(1_i64));
            l.v21 = (l.v93 as i64);
            return Some(35);
        }
        31 => {
            return Some(if ((l.n.wrapping_add(0_i64)) == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(36);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = memcpy(&[(l.v21.wrapping_add(l.v11)), l.v22, (l.v23 as i64)]);
            return Some(36);
        }
        36 => {
            l.v5 = (l.v21.wrapping_add((l.v23 as i64)));
            let _ = ((l.v93 as i64), l.v5);
            return Some(if (l.v98 != 0_i64) { 37 } else { 38 });
        }
        37 => {
            let _ = free(&[l.v22]);
            return Some(38);
        }
        38 => {
            return Some(9);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x8407b0 | source=crates/kr-net/src/client_manager.rs:228 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8407b0_part1(l: &mut Locals8407B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c9bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v7 = l.v95;
            l.v24 = ((l.v95.wrapping_add(5_i64)) as u64);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v109.wrapping_add(2_i64)), (l.v93 as i64));
            let _ = (0_i64, l.v92);
            return Some(if ((l.v7.wrapping_add(9_i64)) != 0_i64) { 42 } else { 43 });
        }
        42 => {
            l.v98 = l.v86;
            l.src = 0_i64;
            let _ = ((l.n.wrapping_add(0_i64)), (l.v24 as i64));
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v26 = 0_i64;
            return Some(44);
        }
        43 => {
            l.v98 = l.v86;
            l.src = 0_i64;
            let _ = ((l.n.wrapping_add(0_i64)), (l.v24 as i64));
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            l.v26 = 0_i64;
            return Some(44);
        }
        44 => {
            let _ = sub_30d440(&[l.v92, l.v26, l.v98]);
            let _ = ((l.v7.wrapping_add(12_i64)), (l.v93 as i64));
            let _ = ((l.v7.wrapping_add(5_i64)), l.v92);
            l.v27 = malloc(&[48_i64]);
            return Some(if (l.v27 == 0_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(46);
        }
        46 => {
            l.v28 = l.v27;
            l.v29 = malloc(&[15_i64]);
            return Some(if ((l.v29 == 0_i64) || ({ let _ = ({ l.v6 = l.v29; (l.v6 as i64) }); ({ let _ = qmemcpy(&[l.v29, ("accept-language".as_ptr() as i64), 15_i64]); (({ l.v30 = malloc(&[15_i64]); (l.v30 as i64) }) == 0_i64) }) })) { 47 } else { 49 });
        }
        47 => {
            let _ = sub_16c973(&[1_i64, 15_i64]);
            return Some(214);
        }
        48 => {
            return Some(49);
        }
        49 => {
            let _ = qmemcpy(&[l.v30, 0_i64, 0_i64, 15_i64]);
            let _ = (l.v28, 15_i64);
            let _ = ((l.v28.wrapping_add(1_i64)), l.v6);
            let _ = ((l.v28.wrapping_add(2_i64)), 15_i64);
            let _ = ((l.v28.wrapping_add(3_i64)), 15_i64);
            let _ = ((l.v28.wrapping_add(4_i64)), l.v30);
            let _ = ((l.v28.wrapping_add(5_i64)), 15_i64);
            let _ = ((l.v7.wrapping_add(13_i64)), 1_i64);
            let _ = ((l.v7.wrapping_add(14_i64)), l.v28);
            let _ = ((l.v7.wrapping_add(15_i64)), 1_i64);
            l.v31 = ((l.v7.wrapping_add(11_i64)) as i128);
            let _ = ((l.v7.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v7.wrapping_add(18_i64)), 72340172838076673_i64);
            let _ = ((l.v7.wrapping_add(19_i64)), (l.v31 as i64));
            let _ = ((l.v7.wrapping_add(21_i64)), (l.v7.wrapping_add(13_i64)));
            let _ = ((l.v7.wrapping_add(22_i64)), 0_i64);
            let _ = ((l.v7.wrapping_add(1640_i64)), 0_i64);
            l.a3 = l.v94;
            return Some(50);
        }
        50 => {
            l.v32 = (l.v7.wrapping_add(16_i64));
            let _ = sub_6c9bc0(&[l.v98, (l.v7.wrapping_add(16_i64)), l.a3]);
            l.v35 = l.v98;
            return Some(if (l.v98 == -2_i64) { 51 } else { 54 });
        }
        51 => {
            let _ = (l.v116, -2_i64);
            l.result = (3_i64 as i8);
            return Some(52);
        }
        52 => {
            let _ = ((l.v7.wrapping_add(1648_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v37 = l.src;
            l.v38 = l.v7;
            l.v39 = (l.n.wrapping_add(0_i64));
            l.ptr = (l.n.wrapping_add(1_i64));
            l.v5 = 0_i64;
            let _ = (0_i64, 0_i64);
            l.v87 = (l.v103 as u32);
            l.v41 = ((l.v38.wrapping_add(1640_i64)) as i32);
            l.v90 = l.src;
            return Some(if ((l.v41 as i64) == 3_i64) { 55 } else { 59 });
        }
        55 => {
            l.v43 = l.v95;
            let _ = sub_5e8e10(&[(l.v95.wrapping_add(27_i64))]);
            l.v37 = l.v90;
            l.v42 = 25_i64;
            return Some(if ((l.v43.wrapping_add(24_i64)) == 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(61);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(217);
        }
        59 => {
            return Some(if (((l.v41 as i64) != 0_i64) || ((l.v32 < 11_i64) || ({ let _ = ({ l.v42 = 17_i64; (l.v42 as i64) }); ((l.v95.wrapping_add(18_i64)) == 0_i64) }))) { 60 } else { 216 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if (l.v35 == -1_i64) { 62 } else { 102 });
        }
        62 => {
            return Some(if (l.v37 == (0_i64.wrapping_add(3_i64))) { 63 } else { 64 });
        }
        63 => {
            l.v5 = 13_i64;
            return Some(64);
        }
        64 => {
            l.v45 = 0_i64;
            l.v46 = l.ptr;
            return Some(if (l.v37 != (0_i64.wrapping_add(3_i64))) { 65 } else { 66 });
        }
        65 => {
            l.v45 = l.ptr;
            return Some(66);
        }
        66 => {
            return Some(if (l.v5 < 0_i64) { 67 } else { 68 });
        }
        67 => {
            let _ = sub_16c9a0(&[l.v33, l.v34, l.v37]);
            return Some(68);
        }
        68 => {
            return Some(if (l.v5 != 0_i64) { 69 } else { 96 });
        }
        69 => {
            l.v48 = malloc(&[l.v5]);
            return Some(if (l.v48 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(214);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v88 = l.v48;
            let _ = memcpy(&[l.v48, l.v45, l.v5]);
            l.v37 = l.v90;
            return Some(if (l.v90 > 3_i64) { 73 } else { 95 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(if (l.v39 != 0_i64) { 75 } else { 76 });
        }
        75 => {
            let _ = free(&[l.v46]);
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v52 = (l.v95.wrapping_add(14_i64));
            l.v53 = (l.v95.wrapping_add(15_i64));
            return Some(if (l.v53 != 0_i64) { 78 } else { 85 });
        }
        78 => {
            l.v54 = (l.v52.wrapping_add(4_i64));
            l.v6 = 0_i64;
            return Some(79);
        }
        79 => {
            return Some(if ((l.v54.wrapping_sub(4_i64)) != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x8407b0 | source=crates/kr-net/src/client_manager.rs:228 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8407b0_part2(l: &mut Locals8407B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1774c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c32c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[(l.v54.wrapping_sub(3_i64))]);
            return Some(81);
        }
        81 => {
            return Some(if ((l.v54.wrapping_sub(1_i64)) != 0_i64) { 82 } else { 83 });
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v54 = (l.v54 as i64).wrapping_add(6_i64);
            l.v53 = (l.v53 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v53 != 0_i64) { 79 } else { 84 });
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v7 = l.v95;
            return Some(if ((l.v95.wrapping_add(13_i64)) != 0_i64) { 86 } else { 87 });
        }
        86 => {
            let _ = free(&[l.v52]);
            return Some(87);
        }
        87 => {
            return Some(if ((l.v7.wrapping_add(10_i64)) != 0_i64) { 88 } else { 89 });
        }
        88 => {
            let _ = free(&[(l.v7.wrapping_add(11_i64))]);
            return Some(89);
        }
        89 => {
            l.v55 = (-1_i64 as i8);
            l.v56 = l.v5;
            return Some(if ((l.v7.wrapping_add(7_i64)) != 0_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(91);
        }
        91 => {
            let _ = free(&[(l.v7.wrapping_add(8_i64))]);
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v82 = l.v116;
            let _ = (l.v116, l.v5);
            let _ = ((l.v82.wrapping_add(1_i64)), l.v88);
            let _ = ((l.v82.wrapping_add(2_i64)), l.v56);
            let _ = ((l.v82.wrapping_add(24_i64)), (l.v55 as i64));
            let _ = ((l.v82.wrapping_add(25_i64)), l.v6);
            let _ = ((l.v82.wrapping_add(31_i64)), ((((l.v6 as u64) >> 48) as u8) as i64));
            let _ = ((l.v82.wrapping_add(29_i64)), ((((l.v6 as u64) >> 32) as u16) as i64));
            let _ = ((l.v82.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(5_i64)), (l.v118 as i64));
            l.result = (1_i64 as i8);
            return Some(52);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(97);
        }
        96 => {
            l.v88 = (0_i64.wrapping_add(1_i64));
            return Some(97);
        }
        97 => {
            return Some(if (l.v37 == (0_i64.wrapping_add(3_i64))) { 98 } else { 100 });
        }
        98 => {
            return Some(77);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(74);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v109 = l.v5;
            return Some(if (((l.v87 as i64).wrapping_sub(200_i64)) < 100_i64) { 103 } else { 150 });
        }
        103 => {
            l.v98 = l.v37;
            l.src = l.v39;
            let _ = (l.n, 0_i64);
            let _ = sub_6c32c0(&[l.v92, l.v98]);
            return Some(if ((((l.v92.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 104 } else { 117 });
        }
        104 => {
            l.v6 = (l.v92.wrapping_add(1_i64));
            l.v113 = 0_i64;
            l.v114 = 1_i64;
            l.v115 = 0_i64;
            let _ = ((l.v112 as i64), 1610612768_i64);
            let _ = ((l.v111 as i64), l.v113);
            let _ = (((l.v111 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(if (((l.v92.wrapping_add(1_i64)).wrapping_add(3_i64)) != 0_i64) { 105 } else { 106 });
        }
        105 => {
            l.v98 = (l.v92.wrapping_add(1_i64));
            l.src = 0_i64;
            let _ = ((l.n.wrapping_add(0_i64)), ((l.v92.wrapping_add(1_i64)).wrapping_add(24_i64)));
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = (0_i64, ({ let _ = (0_i64, [((l.v92.wrapping_add(1_i64)).wrapping_add(32_i64))]); 0_i64 }));
            let _ = (0_i64, 0_i64);
            l.v49 = (sub_34ccb0(&[l.v113, 0_i64, 0_i64, l.v98]) as i8);
            return Some(107);
        }
        106 => {
            l.v49 = (sub_1774c90(&[(l.v92.wrapping_add(1_i64)), (l.v111 as i64)]) as i8);
            return Some(107);
        }
        107 => {
            return Some(if ((l.v49 as i64) != 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v96 as i64), 0_i64, 0_i64]);
            return Some(109);
        }
        109 => {
            l.v5 = l.v113;
            l.v88 = l.v114;
            l.v44 = l.v115;
            return Some(if (l.v6 == 1_i64) { 110 } else { 113 });
        }
        110 => {
            l.v83 = ((l.v6.wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v83.wrapping_sub(2_i64)) >= 2_i64) && (l.v83 != 0_i64)) { 111 } else { 112 });
        }
        111 => {
            let _ = ((l.v6.wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(112);
        }
        112 => {
            return Some(116);
        }
        113 => {
            return Some(if ((l.v6 == 0_i64) && ((l.v6.wrapping_add(16_i64)) != 0_i64)) { 114 } else { 115 });
        }
        114 => {
            let _ = free(&[(l.v6.wrapping_add(8_i64))]);
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            let _ = free(&[l.v6]);
            l.v84 = ((((((l.v84 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i32);
            l.v94 = (((((l.v94 as i64) >> 32) << 32) | (((l.v84 as i64) as u32) as i64)));
            return Some(118);
        }
        117 => {
            l.v88 = (l.v92.wrapping_add(0_i64));
            l.v44 = (l.v92.wrapping_add(1_i64));
            l.v94 = (((((l.v94 as i64) >> 32) << 32) | (((l.v93 as i64) as u32) as i64)));
            l.v6 = (((((((((l.v93 as i64) as u64) >> 56) as u8) as i64).wrapping_shl((16_i64 as u32))) | ((l.v93 as i64).wrapping_add(5_i64))).wrapping_shl((32_i64 as u32))) | ((l.v93 as i64).wrapping_add(1_i64)));
            l.v5 = -1_i64;
            let _ = (0_i64, ((l.v93 as i64).wrapping_add(1_i64)));
            return Some(118);
        }
        118 => {
            l.v76 = l.v90;
            l.v91 = l.v44;
            return Some(if (l.v35 == 0_i64) { 119 } else { 147 });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x8407b0 | source=crates/kr-net/src/client_manager.rs:228 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8407b0_part3(l: &mut Locals8407B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c32c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v77 = l.ptr;
            return Some(if (0_i64 != 0_i64) { 121 } else { 128 });
        }
        121 => {
            l.v78 = (l.v109.wrapping_add(32_i64));
            return Some(122);
        }
        122 => {
            return Some(if ((l.v78.wrapping_sub(4_i64)) != 0_i64) { 123 } else { 124 });
        }
        123 => {
            let _ = free(&[(l.v78.wrapping_sub(3_i64))]);
            return Some(124);
        }
        124 => {
            return Some(if ((l.v78.wrapping_sub(1_i64)) != 0_i64) { 125 } else { 126 });
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v78 = (l.v78 as i64).wrapping_add(6_i64);
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            return Some(if (0_i64 != 0_i64) { 122 } else { 127 });
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if (l.v77 != 0_i64) { 129 } else { 130 });
        }
        129 => {
            let _ = free(&[l.v109]);
            return Some(130);
        }
        130 => {
            l.v79 = (l.v95.wrapping_add(14_i64));
            l.v80 = (l.v95.wrapping_add(15_i64));
            return Some(if (l.v80 != 0_i64) { 131 } else { 138 });
        }
        131 => {
            l.v81 = (l.v79.wrapping_add(4_i64));
            return Some(132);
        }
        132 => {
            return Some(if ((l.v81.wrapping_sub(4_i64)) != 0_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = free(&[(l.v81.wrapping_sub(3_i64))]);
            return Some(134);
        }
        134 => {
            return Some(if ((l.v81.wrapping_sub(1_i64)) != 0_i64) { 135 } else { 136 });
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v81 = (l.v81 as i64).wrapping_add(6_i64);
            l.v80 = (l.v80 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v80 != 0_i64) { 132 } else { 137 });
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v7 = l.v95;
            return Some(if ((l.v95.wrapping_add(13_i64)) != 0_i64) { 139 } else { 140 });
        }
        139 => {
            let _ = free(&[l.v79]);
            return Some(140);
        }
        140 => {
            l.v55 = (l.v94 as i8);
            let _ = (0_i64, 0_i64);
            return Some(if ((l.v7.wrapping_add(10_i64)) != 0_i64) { 141 } else { 142 });
        }
        141 => {
            let _ = free(&[(l.v7.wrapping_add(11_i64))]);
            return Some(142);
        }
        142 => {
            l.v56 = l.v91;
            return Some(if ((l.v7.wrapping_add(7_i64)) == 0_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(93);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(91);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            let _ = free(&[l.v76]);
            return Some(120);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v98 = l.v37;
            l.src = l.v39;
            let _ = (l.n, 0_i64);
            let _ = sub_6c32c0(&[l.v92, l.v98]);
            return Some(if ((((l.v92.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 151 } else { 165 });
        }
        151 => {
            l.v111 = ((((((l.v111 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i128);
            l.v50 = (l.v92.wrapping_add(1_i64));
            return Some(if ((l.v92.wrapping_add(1_i64)) == 1_i64) { 152 } else { 156 });
        }
        152 => {
            l.v57 = (((l.v92.wrapping_add(1_i64)).wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v57.wrapping_sub(2_i64)) >= 2_i64) && (l.v57 != 0_i64)) { 153 } else { 155 });
        }
        153 => {
            l.v51 = (l.v92.wrapping_add(1_i64));
            let _ = (((l.v92.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(158);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(160);
        }
        156 => {
            return Some(if (((l.v92.wrapping_add(1_i64)) == 0_i64) && (((l.v92.wrapping_add(1_i64)).wrapping_add(2_i64)) != 0_i64)) { 157 } else { 159 });
        }
        157 => {
            l.v51 = (l.v92.wrapping_add(1_i64));
            let _ = free(&[((l.v92.wrapping_add(1_i64)).wrapping_add(1_i64))]);
            return Some(158);
        }
        158 => {
            l.v50 = l.v51;
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x8407b0 | source=crates/kr-net/src/client_manager.rs:228 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8407b0_part4(l: &mut Locals8407B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_711ae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_841f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = free(&[l.v50]);
            l.v47 = ((l.v111 as i64) as i8);
            return Some(if ((l.v111 as i64) == 255_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(193);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(166);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v112 = ((l.v93 as i64) as i128);
            l.v111 = (l.v92 as i128);
            l.v47 = ((l.v92.wrapping_add(0_i64)) as i8);
            return Some(166);
        }
        166 => {
            return Some(if ((l.v47 as i64) == 5_i64) { 167 } else { 192 });
        }
        167 => {
            l.v58 = ((l.v111 as i64).wrapping_add(1_i64));
            return Some(if (((l.v111 as i64).wrapping_add(1_i64)) != 0_i64) { 168 } else { 191 });
        }
        168 => {
            let _ = (0_i64, (l.v112 as i64));
            return Some(169);
        }
        169 => {
            l.v59 = (l.v58.wrapping_add(360_i64));
            l.v94 = l.v58;
            l.v117 = (l.v58.wrapping_add(626_i64));
            l.v60 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v117))));
            l.v61 = -1_i64;
            return Some(170);
        }
        170 => {
            return Some(if (l.v60 == 0_i64) { 171 } else { 177 });
        }
        171 => {
            l.v61 = l.v117;
            return Some(172);
        }
        172 => {
            return Some(if (0_i64 == 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(193);
        }
        174 => {
            return Some(175);
        }
        175 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v58 = (l.v94.wrapping_add(((8_i64.wrapping_mul(l.v61)).wrapping_add(632_i64))));
            return Some(169);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v62 = (l.v59.wrapping_add(24_i64));
            l.v63 = ((l.v59.wrapping_add(16_i64)) as u64);
            l.v64 = (((l.v63 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v63 as i64) >= 5_i64) { 178 } else { 179 });
        }
        178 => {
            l.v63 = (5_i64 as u64);
            return Some(179);
        }
        179 => {
            l.v6 = ((l.v64 as i64).wrapping_neg());
            l.v65 = (memcmp(&[0_i64, (l.v59.wrapping_add(8_i64)), (l.v63 as i64)]) as i32);
            return Some(if ((l.v65 as i64) != 0_i64) { 180 } else { 181 });
        }
        180 => {
            l.v6 = (l.v65 as i64);
            return Some(181);
        }
        181 => {
            l.v66 = (((if (l.v6 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v6 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v61 = (l.v61 as i64).wrapping_add(1_i64) as i64;
            l.v60 = (l.v60 as i64).wrapping_sub(24_i64);
            l.v59 = l.v62;
            return Some(if ((l.v66 as i64) == 1_i64) { 170 } else { 182 });
        }
        182 => {
            return Some(if ((l.v66 as i64) != 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(172);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v67 = (32_i64.wrapping_mul(l.v61));
            return Some(if (((l.v94.wrapping_add(l.v67)) == 3_i64) && (((l.v94.wrapping_add((l.v67.wrapping_add(24_i64)))) == 15_i64) && (bcmp(&[(l.v67.wrapping_add((l.v94.wrapping_add(16_i64)))), 0_i64, 15_i64]) == 0_i64))) { 186 } else { 190 });
        }
        186 => {
            l.v68 = ((l.v87 as i64) as u32);
            return Some(if (0_i64 >= 3_i64) { 187 } else { 188 });
        }
        187 => {
            let _ = ((l.v92.wrapping_add(0_i64)), (l.v95.wrapping_add(5_i64)));
            let _ = ((l.v92.wrapping_add(1_i64)), 0_i64);
            l.v98 = 0_i64;
            l.src = (0_i64.wrapping_add(2_i64));
            let _ = ((l.n.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 22_i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_711ae0(&[0_i64, l.v92, 3_i64, l.v98]);
            return Some(188);
        }
        188 => {
            return Some(200);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v68 = ((l.v87 as i64) as u32);
            return Some(if (0_i64 != 0_i64) { 194 } else { 199 });
        }
        194 => {
            l.v113 = sub_841f20(&[(l.v87 as i64)]);
            l.v114 = l.v69;
            let _ = ((l.v92.wrapping_add(0_i64)), l.v113);
            let _ = ((l.v92.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v93 as i64), (l.v111 as i64));
            let _ = (((l.v93 as i64).wrapping_add(1_i64)), 0_i64);
            l.v103 = 1_i64;
            l.v104 = 0_i64;
            l.v105 = 22_i64;
            l.v107 = 0_i64;
            l.v108 = l.v92;
            l.v98 = 0_i64;
            l.src = 0_i64;
            let _ = ((l.n.wrapping_add(0_i64)), 22_i64);
            let _ = ((l.n.wrapping_add(1_i64)), 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, (0_i64.wrapping_add(3_i64)));
            l.v106 = 1035087118337_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 195 } else { 196 });
        }
        195 => {
            let _ = (0_i64, 0_i64);
            return Some(196);
        }
        196 => {
            l.v71 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 197 } else { 198 });
        }
        197 => {
            l.v71 = 0_i64;
            return Some(198);
        }
        198 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v71, l.v98]); 0_i64 });
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x8407b0 | source=crates/kr-net/src/client_manager.rs:228 | blocks=200..219
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8407b0_part5(l: &mut Locals8407B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8415c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_841f20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v72 = sub_841f20(&[(l.v68 as i64)]);
            l.v5 = (l.v73 as i64);
            return Some(if ((l.v73 as i64) == 0_i64) { 201 } else { 210 });
        }
        201 => {
            l.v88 = (0_i64.wrapping_add(1_i64));
            return Some(202);
        }
        202 => {
            l.v98 = (((((l.v98 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v94 = (((((l.v94 as i64) >> 32) << 32) | (((l.v111 as i64) as u32) as i64)));
            return Some(if ((l.v111 as i64) == 255_i64) { 203 } else { 204 });
        }
        203 => {
            l.v94 = (((((l.v94 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(205);
        }
        204 => {
            let _ = (0_i64, ((l.v111 as i64).wrapping_add(1_i64)));
            l.v6 = (((((((((l.v111 as i64) as u64) >> 56) as u8) as i64).wrapping_shl((16_i64 as u32))) | ((l.v111 as i64).wrapping_add(5_i64))).wrapping_shl((32_i64 as u32))) | ((l.v111 as i64).wrapping_add(1_i64)));
            l.v118 = ((l.v112 as i64) as i128);
            let _ = sub_5946b0(&[l.v98]);
            return Some(205);
        }
        205 => {
            l.v76 = l.v90;
            l.v91 = l.v5;
            return Some(if (l.v35 == 0_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(120);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(148);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v74 = l.v72;
            l.v75 = malloc(&[(l.v73 as i64)]);
            return Some(if (l.v75 != 0_i64) { 211 } else { 213 });
        }
        211 => {
            l.v88 = l.v75;
            let _ = memcpy(&[l.v75, l.v74, l.v5]);
            return Some(202);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v85 = (sub_16c973(&[1_i64, l.v5]) as f64);
            l._ret = (sub_8415c0(&[(l.v85 as i64)]) as i8);
            return None;
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            let _ = free(&[(l.v95.wrapping_add(l.v42))]);
            l.v37 = l.v90;
            return Some(61);
        }
        218 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8407b0 | size=3594B | source=crates/kr-net/src/client_manager.rs:228
// attributed_module=kr_net::client_manager | attr_crate=kr-net | attr_source=crates/kr-net/src/client_manager.rs:228 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8407b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64, mut a5: f64) -> i8 {
    let mut l = Locals8407B0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        n: 0_i64,
        ptr: 0_i64,
        result: 0_i8,
        src: 0_i64,
        v10: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i128,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0.0_f64,
        v16: 0.0_f64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_u64,
        v24: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v41: 0_i32,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i8,
        v48: 0_i64,
        v49: 0_i8,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i8,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_u64,
        v65: 0_i32,
        v66: 0_i8,
        v67: 0_i64,
        v68: 0_u32,
        v69: 0_i64,
        v7: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_u64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i32,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i32,
        v85: 0.0_f64,
        v86: 0_i64,
        v87: 0_u32,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i128,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i8,
        v98: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_8407b0_part0(&mut l, _pc),
            1 => sub_8407b0_part1(&mut l, _pc),
            2 => sub_8407b0_part2(&mut l, _pc),
            3 => sub_8407b0_part3(&mut l, _pc),
            4 => sub_8407b0_part4(&mut l, _pc),
            5 => sub_8407b0_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x83a8d0 | size=23944B | source=crates/kr-net/src/client_manager.rs:247
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_83a8d0(mut a1: i64, mut a2: i64) {
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v3 = a1;
    match (a2.wrapping_add(516_i64)) {
        0_i64 => { /* unrecovered variant at 0x83a8d0 */
            let _ = ((a2.wrapping_add(168_i64)), (a2.wrapping_add(160_i64)));
            let _ = memcpy(&[(a2.wrapping_add(176_i64)), a2, 160_i64]);
            let _ = sub_b70a60(&[v2, 0_i64, 10_i64]);
            let _ = JUMPOUT(&[8628556_i64]);
        }
        1_i64 => { /* unrecovered variant at 0x83a8d0 */
            let _ = JUMPOUT(&[8636019_i64]);
        }
        2_i64 => { /* unrecovered variant at 0x83a8d0 */
            let _ = JUMPOUT(&[8652240_i64]);
        }
        3_i64 => { /* unrecovered variant at 0x83a8d0 */
            let _ = JUMPOUT(&[8628621_i64]);
        }
        4_i64 => { /* unrecovered variant at 0x83a8d0 */
            let _ = JUMPOUT(&[8634062_i64]);
        }
        5_i64 => { /* unrecovered variant at 0x83a8d0 */
            if ((a2.wrapping_add(2649_i64)) != 0_i64) {
                if ((a2.wrapping_add(2649_i64)) == 3_i64) {
                    let _ = JUMPOUT(&[8638246_i64]);
                }
                let _ = JUMPOUT(&[8636031_i64]);
            }
            let _ = JUMPOUT(&[8628816_i64]);
        }
        6_i64 => { /* unrecovered variant at 0x83a8d0 */
            let _ = JUMPOUT(&[8647557_i64]);
        }
        7_i64 => { /* unrecovered variant at 0x83a8d0 */
            let _ = JUMPOUT(&[8628752_i64]);
        }
        8_i64 => { /* unrecovered variant at 0x83a8d0 */
            let _ = JUMPOUT(&[8650698_i64]);
        }
        _ => { /* unrecovered default arm at 0x83a8d0 */ }
    }
}

// split-locals | addr=0x83a030 | source=crates/kr-net/src/client_manager.rs:263 | blocks=94 | chunks=3
#[allow(dead_code)]
struct Locals83A030 {
    a1: i64,
    a2: i64,
    a3: i64,
    i: i64,
    ptr: i64,
    result: i8,
    v10: i64,
    v11: i64,
    v12: i16,
    v13: i64,
    v14: bool,
    v15: i64,
    v17: i64,
    v18: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i8,
    v31: i64,
    v33: i64,
    v34: i64,
    v36: i64,
    v37: i64,
    v38: i128,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    _ret: i8,
}

// split-helper 1/3 | addr=0x83a030 | source=crates/kr-net/src/client_manager.rs:263 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_83a030_part0(l: &mut Locals83A030, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c9bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if ((l.a2.wrapping_add(1576_i64)) != 0_i64) { 1 } else { 4 });
        }
        1 => {
            return Some(if ((l.a2.wrapping_add(1576_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            return Some(5);
        }
        4 => {
            l.v34 = l.a2;
            let _ = (0_i64, 0_i64);
            l.v5 = l.a3;
            let _ = sub_30d440(&[(l.v38 as i64), 0_i64, l.v34]);
            l.a3 = l.v5;
            let _ = ((l.a2.wrapping_add(24_i64)), l.v39);
            let _ = ((l.a2.wrapping_add(8_i64)), (l.v38 as i64));
            let _ = ((l.a2.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(40_i64)), 8_i64);
            let _ = ((l.a2.wrapping_add(48_i64)), 0_i64);
            l.v6 = (l.a2.wrapping_add(16_i64));
            l.v7 = (l.a2.wrapping_add(24_i64));
            let _ = ((l.a2.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(72_i64)), 72340172838076673_i64);
            let _ = ((l.a2.wrapping_add(80_i64)), l.v6);
            let _ = ((l.a2.wrapping_add(88_i64)), l.v7);
            let _ = ((l.a2.wrapping_add(96_i64)), (l.a2.wrapping_add(32_i64)));
            let _ = ((l.a2.wrapping_add(104_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(1568_i64)), 0_i64);
            return Some(5);
        }
        5 => {
            let _ = sub_6c9bc0(&[(l.v38 as i64), (l.a2.wrapping_add(56_i64)), l.a3]);
            l.v8 = (l.v38 as i64);
            return Some(if ((l.v38 as i64) == -2_i64) { 6 } else { 8 });
        }
        6 => {
            let _ = (l.a1, -2_i64);
            l.result = (3_i64 as i8);
            return Some(89);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v37 = l.a1;
            l.ptr = ((l.v38 as i64).wrapping_add(1_i64));
            l.v28 = l.v39;
            l.v10 = l.v40;
            l.v31 = l.v41;
            l.v11 = l.v42;
            l.v12 = (l.v43 as i16);
            return Some(if ((l.a2.wrapping_add(1568_i64)) == 3_i64) { 9 } else { 13 });
        }
        9 => {
            let _ = sub_5e8e10(&[(l.a2.wrapping_add(144_i64))]);
            l.v13 = 128_i64;
            return Some(if ((l.a2.wrapping_add(120_i64)) == 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(15);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(92);
        }
        13 => {
            return Some(if (((l.a2.wrapping_add(1568_i64)) != 0_i64) || (((l.a2.wrapping_add(56_i64)) < 11_i64) || ({ let _ = ({ l.v13 = 64_i64; (l.v13 as i64) }); ((l.a2.wrapping_add(72_i64)) == 0_i64) }))) { 14 } else { 91 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v14 = ((if (l.v8 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v33 = l.v10;
            l.v36 = l.v8;
            return Some(if (l.v8 == -1_i64) { 16 } else { 45 });
        }
        16 => {
            return Some(if (0_i64 > 1_i64) { 17 } else { 26 });
        }
        17 => {
            l.v17 = 13_i64;
            return Some(if (l.ptr != (0_i64.wrapping_add(3_i64))) { 18 } else { 19 });
        }
        18 => {
            l.v17 = l.v31;
            return Some(19);
        }
        19 => {
            l.v18 = 0_i64;
            return Some(if (l.ptr != (0_i64.wrapping_add(3_i64))) { 20 } else { 21 });
        }
        20 => {
            l.v18 = l.v10;
            return Some(21);
        }
        21 => {
            let _ = ((l.v49.wrapping_add(0_i64)), l.v18);
            let _ = ((l.v49.wrapping_add(1_i64)), l.v17);
            l.v34 = l.v49;
            let _ = (0_i64, 0_i64);
            l.v43 = 2_i64;
            l.v44 = 0_i64;
            l.v45 = 22_i64;
            l.v47 = 0_i64;
            l.v48 = l.v34;
            let _ = ((l.v38 as i64), 0_i64);
            let _ = (((l.v38 as i64).wrapping_add(1_i64)), 0_i64);
            l.v39 = 22_i64;
            l.v40 = 0_i64;
            l.v41 = 0_i64;
            l.v42 = 35_i64;
            l.v46 = 1159641169921_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 22 } else { 23 });
        }
        22 => {
            let _ = (0_i64, 0_i64);
            return Some(23);
        }
        23 => {
            l.v20 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 24 } else { 25 });
        }
        24 => {
            l.v20 = 0_i64;
            return Some(25);
        }
        25 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v20, (l.v38 as i64)]); 0_i64 });
            return Some(26);
        }
        26 => {
            return Some(if ((l.ptr == (0_i64.wrapping_add(3_i64))) || (l.v28 == 0_i64)) { 27 } else { 32 });
        }
        27 => {
            l.v29 = -1_i64;
            l.v30 = (1_i64 as i8);
            l.v22 = (l.a2.wrapping_add(40_i64));
            l.v23 = (l.a2.wrapping_add(48_i64));
            return Some(if (l.v23 == 0_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(70);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(37);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v29 = -1_i64;
            l.v21 = l.v10;
            return Some(33);
        }
        33 => {
            l.v30 = ((l.v14 as i64) as i8);
            let _ = free(&[l.v21]);
            l.v22 = (l.a2.wrapping_add(40_i64));
            l.v23 = (l.a2.wrapping_add(48_i64));
            return Some(if (l.v23 == 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(70);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v24 = (l.v22.wrapping_add(4_i64));
            return Some(38);
        }
        38 => {
            return Some(if ((l.v24.wrapping_sub(4_i64)) != 0_i64) { 39 } else { 40 });
        }
        39 => {
            let _ = free(&[(l.v24.wrapping_sub(3_i64))]);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x83a030 | source=crates/kr-net/src/client_manager.rs:263 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_83a030_part1(l: &mut Locals83A030, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b5a120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v24.wrapping_sub(1_i64)) != 0_i64) { 41 } else { 42 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v24 = (l.v24 as i64).wrapping_add(6_i64);
            l.v23 = (l.v23 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v23 != 0_i64) { 38 } else { 43 });
        }
        43 => {
            return Some(70);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if (((l.v12 as i64).wrapping_sub(200_i64)) > 99_i64) { 46 } else { 50 });
        }
        46 => {
            l.v30 = (1_i64 as i8);
            l.v29 = -1_i64;
            l.v22 = (l.a2.wrapping_add(40_i64));
            l.v23 = (l.a2.wrapping_add(48_i64));
            return Some(if (l.v23 != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(37);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(69);
        }
        50 => {
            let _ = sub_b5a120(&[l.v50, l.ptr]);
            l.v29 = (l.v50.wrapping_add(0_i64));
            return Some(if (l.v8 != 0_i64) { 51 } else { 52 });
        }
        51 => {
            let _ = free(&[l.ptr]);
            return Some(52);
        }
        52 => {
            return Some(if (l.v11 != 0_i64) { 53 } else { 62 });
        }
        53 => {
            l.v15 = (l.v31.wrapping_add(4_i64));
            l.i = l.v11;
            return Some(54);
        }
        54 => {
            return Some(if (l.i != 0_i64) { 55 } else { 61 });
        }
        55 => {
            return Some(if ((l.v15.wrapping_sub(4_i64)) != 0_i64) { 57 } else { 58 });
        }
        56 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as i64;
            return Some(54);
        }
        57 => {
            let _ = free(&[(l.v15.wrapping_sub(3_i64))]);
            return Some(58);
        }
        58 => {
            return Some(if ((l.v15.wrapping_sub(1_i64)) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v15 = (l.v15 as i64).wrapping_add(6_i64);
            return Some(54);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if (l.v10 != 0_i64) { 63 } else { 65 });
        }
        63 => {
            l.v21 = l.v31;
            return Some(33);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v30 = (0_i64 as i8);
            l.v22 = (l.a2.wrapping_add(40_i64));
            l.v23 = (l.a2.wrapping_add(48_i64));
            return Some(if (l.v23 != 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(37);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if ((l.a2.wrapping_add(32_i64)) != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[l.v22]);
            return Some(72);
        }
        72 => {
            l.v25 = l.v36;
            return Some(if ((l.a2.wrapping_add(8_i64)) != 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = free(&[(l.a2.wrapping_add(16_i64))]);
            return Some(74);
        }
        74 => {
            return Some(if (((if (l.v25 != -1_i64) { 1_i64 } else { 0_i64 }) & (l.v30 as i64)) != 0_i64) { 75 } else { 88 });
        }
        75 => {
            return Some(if (l.v25 != 0_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = free(&[l.ptr]);
            return Some(77);
        }
        77 => {
            return Some(if (l.v11 != 0_i64) { 78 } else { 85 });
        }
        78 => {
            l.v26 = (l.v31.wrapping_add(4_i64));
            return Some(79);
        }
        79 => {
            return Some(if ((l.v26.wrapping_sub(4_i64)) != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x83a030 | source=crates/kr-net/src/client_manager.rs:263 | blocks=80..94
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_83a030_part2(l: &mut Locals83A030, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[(l.v26.wrapping_sub(3_i64))]);
            return Some(81);
        }
        81 => {
            return Some(if ((l.v26.wrapping_sub(1_i64)) != 0_i64) { 82 } else { 83 });
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v26 = (l.v26 as i64).wrapping_add(6_i64);
            l.v11 = (l.v11 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v11 != 0_i64) { 79 } else { 84 });
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(if (l.v33 != 0_i64) { 86 } else { 87 });
        }
        86 => {
            let _ = free(&[l.v31]);
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v27 = l.v37;
            let _ = (l.v37, l.v29);
            let _ = ((l.v27.wrapping_add(1_i64)), (l.v50.wrapping_add(1_i64)));
            l.result = (1_i64 as i8);
            return Some(89);
        }
        89 => {
            let _ = ((l.a2.wrapping_add(1576_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            let _ = free(&[(l.a2.wrapping_add(l.v13))]);
            return Some(15);
        }
        93 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x83a030 | size=1273B | source=crates/kr-net/src/client_manager.rs:263
// attributed_module=kr_net::client_manager | attr_crate=kr-net | attr_source=crates/kr-net/src/client_manager.rs:263 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_83a030(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = Locals83A030 {
        a1,
        a2,
        a3,
        i: 0_i64,
        ptr: 0_i64,
        result: 0_i8,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i16,
        v13: 0_i64,
        v14: false,
        v15: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i8,
        v31: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i128,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_83a030_part0(&mut l, _pc),
            1 => sub_83a030_part1(&mut l, _pc),
            2 => sub_83a030_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x6c87d0 | source=crates/kr-net/src/client_manager.rs:426 | blocks=255 | chunks=7
#[allow(dead_code)]
struct Locals6C87D0 {
    a1: i64,
    a2: i64,
    a3: i64,
    p_ptr: i64,
    result: i8,
    v10: i32,
    v100: i8,
    v101: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v11: i8,
    v111: i64,
    v112: i128,
    v113: i64,
    v115: i64,
    v116: f64,
    v117: i128,
    v118: i64,
    v119: i64,
    v12: i8,
    v120: i128,
    v121: i128,
    v122: i64,
    v13: i8,
    v14: i64,
    v15: i32,
    v16: i32,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i128,
    v28: i128,
    v29: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i16,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: u64,
    v48: u64,
    v49: i64,
    v50: i32,
    v51: i8,
    v52: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i8,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i128,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i8,
    v82: i64,
    v83: i8,
    v84: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/7 | addr=0x6c87d0 | source=crates/kr-net/src/client_manager.rs:426 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c87d0_part0(l: &mut Locals6C87D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v102;
            // __m256i v103;
            // __m256i ptr;
            // __m256i v114;
            return Some(match (l.a2.wrapping_add(120_i64)) {
                0_i64 => 2, /* unrecovered variant at 0x6c87d0 */
                1_i64 => 4, /* unrecovered variant at 0x6c87d0 */
                2_i64 => 5, /* unrecovered variant at 0x6c87d0 */
                3_i64 => 7, /* unrecovered variant at 0x6c87d0 */
                4_i64 => 9, /* unrecovered variant at 0x6c87d0 */
                _ => 11, /* unrecovered default arm at 0x6c87d0 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v6 = l.a2;
            l.v7 = (l.a2.wrapping_add(8_i64));
            let _ = ((l.a2.wrapping_add(32_i64)), (l.a2.wrapping_add(16_i64)));
            return Some(11);
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(5);
        }
        5 => {
            return Some(49);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(56);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(122);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if (l.v7 != 0_i64) { 13 } else { 29 });
        }
        13 => {
            l.v8 = l.v7;
            l.v9 = (l.v6.wrapping_add(l.v7));
            l.v10 = ((l.v9.wrapping_sub(1_i64)) as i32);
            return Some(if ((l.v10 as i64) >= 0_i64) { 14 } else { 18 });
        }
        14 => {
            l.v7 = (l.v9.wrapping_sub((1_i64.wrapping_sub(l.v6))));
            return Some(if ((l.v10 as i64) != 47_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(30);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(28);
        }
        18 => {
            l.v11 = ((l.v9.wrapping_sub(2_i64)) as i8);
            return Some(if ((l.v11 as i64) >= -64_i64) { 19 } else { 20 });
        }
        19 => {
            l.v14 = (l.v9.wrapping_sub(2_i64));
            l.v16 = (((l.v11 as i64) & 31_i64) as i32);
            return Some(24);
        }
        20 => {
            l.v12 = ((l.v9.wrapping_sub(3_i64)) as i8);
            return Some(if ((l.v12 as i64) >= -64_i64) { 21 } else { 22 });
        }
        21 => {
            l.v14 = (l.v9.wrapping_sub(3_i64));
            l.v15 = (((l.v12 as i64) & 15_i64) as i32);
            return Some(23);
        }
        22 => {
            l.v13 = ((l.v9.wrapping_sub(4_i64)) as i8);
            l.v14 = (l.v9.wrapping_sub(4_i64));
            l.v15 = (((((l.v13 as i64) & 7_i64).wrapping_shl((6_i64 as u32))) | ((l.v12 as i64) & 63_i64)) as i32);
            return Some(23);
        }
        23 => {
            l.v16 = ((((l.v15 as i64).wrapping_shl((6_i64 as u32))) | ((l.v11 as i64) & 63_i64)) as i32);
            return Some(24);
        }
        24 => {
            l.v7 = (l.v14.wrapping_sub(l.v6));
            return Some(if ((((l.v16 as i64).wrapping_shl((6_i64 as u32))) | ((l.v10 as i64) & 63_i64)) != 47_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(30);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(12);
        }
        29 => {
            l.v8 = 0_i64;
            return Some(30);
        }
        30 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v6);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v8);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.a2.wrapping_add(64_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(48_i64)), 0_i64);
            l.v17 = malloc(&[48_i64]);
            return Some(if (l.v17 == 0_i64) { 31 } else { 32 });
        }
        31 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(32);
        }
        32 => {
            l.v18 = l.v17;
            l.v19 = malloc(&[12_i64]);
            return Some(if (l.v19 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            let _ = sub_16c973(&[1_i64, 12_i64]);
            return Some(37);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v20 = l.v19;
            let _ = qmemcpy(&[l.v19, ("Content-Type".as_ptr() as i64), 12_i64]);
            l.v21 = malloc(&[16_i64]);
            return Some(if (l.v21 == 0_i64) { 36 } else { 39 });
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = sub_16c973(&[1_i64, 16_i64]);
            return Some(41);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v22 = l.a1;
            let _ = (l.v21, 0_i64);
            let _ = (l.v18, 12_i64);
            let _ = ((l.v18.wrapping_add(1_i64)), l.v20);
            let _ = ((l.v18.wrapping_add(2_i64)), 12_i64);
            let _ = ((l.v18.wrapping_add(3_i64)), 16_i64);
            let _ = ((l.v18.wrapping_add(4_i64)), l.v21);
            let _ = ((l.v18.wrapping_add(5_i64)), 16_i64);
            let _ = ((l.a2.wrapping_add(72_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(80_i64)), l.v18);
            let _ = ((l.a2.wrapping_add(88_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v23 = malloc(&[8_i64]);
            return Some(if (l.v23 == 0_i64) { 40 } else { 43 });
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x6c87d0 | source=crates/kr-net/src/client_manager.rs:426 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c87d0_part1(l: &mut Locals6C87D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c9bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            let _ = sub_16c973(&[1_i64, 8_i64]);
            return Some(48);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = (l.v23, 7308604897285731189_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v23);
            let _ = ((0_i64.wrapping_add(2_i64)), 8_i64);
            l.v18 = (l.a2.wrapping_add(40_i64));
            return Some(if (l.v18 == 0_i64) { 44 } else { 46 });
        }
        44 => {
            l.v26 = 1_i64;
            return Some(51);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v24 = (l.a2.wrapping_add(32_i64));
            l.v25 = malloc(&[(l.a2.wrapping_add(40_i64))]);
            return Some(if (l.v25 == 0_i64) { 47 } else { 50 });
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = sub_16c973(&[1_i64, l.v18]);
            return Some(49);
        }
        49 => {
            let _ = BUG(&[]);
            return Some(50);
        }
        50 => {
            l.v26 = l.v25;
            let _ = memcpy(&[l.v25, l.v24, l.v18]);
            return Some(51);
        }
        51 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v18);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v26);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v18);
            let _ = sub_5944d0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.a1 = l.v22;
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 52 } else { 53 });
        }
        52 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(53);
        }
        53 => {
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[0_i64, 0_i64]) != 0_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v100 as i64), 0_i64, 0_i64]);
            return Some(55);
        }
        55 => {
            let _ = ((l.a2.wrapping_add(112_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(96_i64)), 0_i64);
            let _ = sub_5946b0(&[0_i64]);
            l.v27 = ((l.a2.wrapping_add(56_i64)) as i128);
            l.v28 = ((l.a2.wrapping_add(104_i64)) as i128);
            let _ = ((l.a2.wrapping_add(128_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(144_i64)), 144680345676153346_i64);
            let _ = ((l.a2.wrapping_add(152_i64)), (l.v27 as i64));
            let _ = ((l.a2.wrapping_add(168_i64)), (l.a2.wrapping_add(72_i64)));
            let _ = ((l.a2.wrapping_add(176_i64)), (l.v28 as i64));
            let _ = ((l.a2.wrapping_add(1640_i64)), 0_i64);
            return Some(56);
        }
        56 => {
            let _ = sub_6c9bc0(&[0_i64, (l.a2.wrapping_add(128_i64)), l.a3]);
            l.v29 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -2_i64) { 57 } else { 59 });
        }
        57 => {
            let _ = (l.a1, -2_i64);
            l.result = (3_i64 as i8);
            return Some(250);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v119 = l.a3;
            l.v99 = l.a1;
            l.v31 = (0_i64.wrapping_add(1_i64));
            l.v33 = (0_i64.wrapping_add(3_i64));
            l.v32 = (0_i64.wrapping_add(2_i64));
            l.v34 = l.v104;
            l.v120 = ((l.v104.wrapping_add(8_i64)) as i128);
            l.v35 = ((l.v104.wrapping_add(16_i64)) as i16);
            return Some(if ((l.a2.wrapping_add(1640_i64)) == 3_i64) { 60 } else { 64 });
        }
        60 => {
            l.v101 = (0_i64.wrapping_add(3_i64));
            l.v37 = (0_i64.wrapping_add(2_i64));
            l.v38 = l.v104;
            let _ = sub_5e8e10(&[(l.a2.wrapping_add(216_i64))]);
            l.v34 = l.v38;
            l.v32 = l.v37;
            l.v33 = l.v101;
            l.v36 = 200_i64;
            return Some(if ((l.a2.wrapping_add(192_i64)) == 0_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(66);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(253);
        }
        64 => {
            return Some(if (((l.a2.wrapping_add(1640_i64)) != 0_i64) || (((l.a2.wrapping_add(128_i64)) < 11_i64) || ({ let _ = ({ l.v36 = 136_i64; (l.v36 as i64) }); ((l.a2.wrapping_add(144_i64)) == 0_i64) }))) { 65 } else { 252 });
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if (l.v29 == -1_i64) { 67 } else { 82 });
        }
        67 => {
            return Some(if (0_i64 > 1_i64) { 68 } else { 77 });
        }
        68 => {
            return Some(if (l.v31 == 3_i64) { 69 } else { 70 });
        }
        69 => {
            l.v34 = (0_i64.wrapping_add(4_i64));
            return Some(70);
        }
        70 => {
            l.v52 = 0_i64;
            return Some(if (l.v31 != 3_i64) { 71 } else { 72 });
        }
        71 => {
            l.v52 = l.v33;
            return Some(72);
        }
        72 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v52);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v34);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v104.wrapping_add(16_i64)), 2_i64);
            l.v105 = 0_i64;
            l.v106 = 22_i64;
            l.v108 = 0_i64;
            l.p_ptr = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 22_i64);
            let _ = (l.v104, 0_i64);
            let _ = ((l.v104.wrapping_add(8_i64)), 35_i64);
            l.v107 = 1876900708353_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = (0_i64, 0_i64);
            return Some(74);
        }
        74 => {
            l.v54 = l.v33;
            l.v55 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 75 } else { 76 });
        }
        75 => {
            l.v55 = 0_i64;
            return Some(76);
        }
        76 => {
            l.v56 = l.v32;
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v55, 0_i64]); 0_i64 });
            l.v32 = l.v56;
            l.v33 = l.v54;
            return Some(77);
        }
        77 => {
            return Some(if ((l.v31 == 3_i64) || (l.v32 == 0_i64)) { 78 } else { 80 });
        }
        78 => {
            return Some(234);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x6c87d0 | source=crates/kr-net/src/client_manager.rs:426 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c87d0_part2(l: &mut Locals6C87D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b5a120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(232);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if (((l.v35 as i64).wrapping_sub(200_i64)) <= 99_i64) { 83 } else { 213 });
        }
        83 => {
            let _ = ((l.a2.wrapping_add(128_i64)), l.v29);
            let _ = ((l.a2.wrapping_add(136_i64)), l.v31);
            let _ = ((l.a2.wrapping_add(144_i64)), l.v32);
            let _ = ((l.a2.wrapping_add(152_i64)), l.v33);
            let _ = ((l.a2.wrapping_add(160_i64)), l.v34);
            let _ = ((l.a2.wrapping_add(168_i64)), (l.v120 as i64));
            let _ = sub_b5a120(&[(l.v116 as i64), l.v31]);
            l.v41 = (l.v117 as i64);
            let _ = (0_i64, (l.v117 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = (l.v104, (l.v117 as i64));
            let _ = sub_5f3650(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 84 } else { 199 });
        }
        84 => {
            l.v101 = l.v41;
            let _ = (0_i64, 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 85 } else { 192 });
        }
        85 => {
            l.v42 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 86 } else { 191 });
        }
        86 => {
            l.v115 = (0_i64.wrapping_add(2_i64));
            return Some(87);
        }
        87 => {
            l.v43 = (l.v42.wrapping_add(360_i64));
            l.v113 = l.v42;
            l.v118 = (l.v42.wrapping_add(626_i64));
            l.v44 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v118))));
            l.v45 = -1_i64;
            return Some(88);
        }
        88 => {
            return Some(if (l.v44 == 0_i64) { 89 } else { 95 });
        }
        89 => {
            l.v45 = l.v118;
            return Some(90);
        }
        90 => {
            return Some(if (l.v115 == 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(193);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v115 = (l.v115 as i64).wrapping_sub(1_i64) as i64;
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v42 = (l.v113.wrapping_add(((8_i64.wrapping_mul(l.v45)).wrapping_add(632_i64))));
            return Some(87);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v46 = (l.v43.wrapping_add(24_i64));
            l.v47 = ((l.v43.wrapping_add(16_i64)) as u64);
            l.v48 = (((l.v47 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v47 as i64) >= 4_i64) { 96 } else { 97 });
        }
        96 => {
            l.v47 = (4_i64 as u64);
            return Some(97);
        }
        97 => {
            l.v49 = ((l.v48 as i64).wrapping_neg());
            l.v50 = (memcmp(&[0_i64, (l.v43.wrapping_add(8_i64)), (l.v47 as i64)]) as i32);
            return Some(if ((l.v50 as i64) != 0_i64) { 98 } else { 99 });
        }
        98 => {
            l.v49 = (l.v50 as i64);
            return Some(99);
        }
        99 => {
            l.v51 = (((if (l.v49 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v49 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v45 = (l.v45 as i64).wrapping_add(1_i64) as i64;
            l.v44 = (l.v44 as i64).wrapping_sub(24_i64);
            l.v43 = l.v46;
            return Some(if ((l.v51 as i64) == 1_i64) { 88 } else { 100 });
        }
        100 => {
            return Some(if ((l.v51 as i64) != 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(90);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v64 = (l.v113.wrapping_add((32_i64.wrapping_mul(l.v45))));
            l.v65 = (l.v64 as i8);
            l.a1 = l.v99;
            return Some(match l.v64 {
                0_i64 => 105, /* unrecovered variant at 0x6c87d0 */
                1_i64 => 107, /* unrecovered variant at 0x6c87d0 */
                2_i64 => 109, /* unrecovered variant at 0x6c87d0 */
                3_i64 => 111, /* unrecovered variant at 0x6c87d0 */
                4_i64 => 112, /* unrecovered variant at 0x6c87d0 */
                5_i64 => 113, /* unrecovered variant at 0x6c87d0 */
                _ => 119, /* unrecovered default arm at 0x6c87d0 */
            });
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(119);
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v64.wrapping_add(1_i64)));
            return Some(119);
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v64.wrapping_add(8_i64)));
            return Some(119);
        }
        110 => {
            return Some(111);
        }
        111 => {
            let _ = JUMPOUT(&[7115213_i64]);
            return Some(112);
        }
        112 => {
            let _ = JUMPOUT(&[7115175_i64]);
            return Some(113);
        }
        113 => {
            return Some(if ((l.v64.wrapping_add(24_i64)) != 0_i64) { 114 } else { 117 });
        }
        114 => {
            l.v67 = (l.v64.wrapping_add(8_i64));
            return Some(if (l.v67 == 0_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(116);
        }
        116 => {
            let _ = sub_613350(&[0_i64, l.v67, (l.v64.wrapping_add(16_i64))]);
            return Some(118);
        }
        117 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(118);
        }
        118 => {
            let _ = ((0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = JUMPOUT(&[7115308_i64]);
            return Some(119);
        }
        119 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v65 as i64));
            let _ = sub_5946b0(&[0_i64]);
            return Some(if ((l.v116 as i64) != ((0.0_f64).to_bits() as i64)) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x6c87d0 | source=crates/kr-net/src/client_manager.rs:426 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c87d0_part3(l: &mut Locals6C87D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c9eb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = free(&[l.v101]);
            return Some(121);
        }
        121 => {
            let _ = ((l.a2.wrapping_add(184_i64)), sub_b68290(&[l.v70, l.v71, l.v68, l.v69, l.v72]));
            l.v73 = (0_i64 as i128);
            let _ = ((l.a2.wrapping_add(208_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(192_i64)), (l.v73 as i64));
            let _ = ((l.a2.wrapping_add(232_i64)), 0_i64);
            l.a3 = l.v119;
            return Some(122);
        }
        122 => {
            let _ = sub_6c9eb0(&[0_i64, (l.a2.wrapping_add(192_i64)), l.a3]);
            l.v79 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -2_i64) { 123 } else { 125 });
        }
        123 => {
            let _ = (l.a1, -2_i64);
            l.result = (4_i64 as i8);
            return Some(250);
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v121 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(if ((l.a2.wrapping_add(232_i64)) == 3_i64) { 126 } else { 137 });
        }
        126 => {
            l.v80 = (l.a2.wrapping_add(224_i64));
            let _ = ((l.v80.wrapping_add(96_i64)), 1_i64);
            l.v81 = ((l.v80.wrapping_add(64_i64)) as i8);
            let _ = ((l.v80.wrapping_add(64_i64)), 1_i64);
            return Some(if ((l.v81 as i64) == 0_i64) { 127 } else { 130 });
        }
        127 => {
            l.v82 = (l.v80.wrapping_add(48_i64));
            l.v76 = (l.v80.wrapping_add(56_i64));
            let _ = ((l.v80.wrapping_add(48_i64)), 0_i64);
            l.v75 = (l.v80.wrapping_add(64_i64));
            let _ = ((l.v80.wrapping_add(64_i64)), 0_i64);
            return Some(if (l.v82 != 0_i64) { 128 } else { 129 });
        }
        128 => {
            let _ = ({ let _ = l.v76; ({ let _ = l.v77; ({ let _ = l.v74; l.v75 }) }) });
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v83 = ((l.v80.wrapping_add(88_i64)) as i8);
            let _ = ((l.v80.wrapping_add(88_i64)), 1_i64);
            return Some(if ((l.v83 as i64) == 0_i64) { 131 } else { 134 });
        }
        131 => {
            l.v84 = (l.v80.wrapping_add(72_i64));
            l.v76 = (l.v80.wrapping_add(80_i64));
            let _ = ((l.v80.wrapping_add(72_i64)), 0_i64);
            l.v75 = (l.v80.wrapping_add(88_i64));
            let _ = ((l.v80.wrapping_add(88_i64)), 0_i64);
            return Some(if (l.v84 != 0_i64) { 132 } else { 133 });
        }
        132 => {
            let _ = ({ let _ = l.v76; ({ let _ = l.v77; ({ let _ = l.v74; l.v75 }) }) });
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(224_i64))]) == 0_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = sub_b20bc0(&[(l.a2.wrapping_add(224_i64))]);
            return Some(136);
        }
        136 => {
            return Some(140);
        }
        137 => {
            return Some(if ((l.a2.wrapping_add(232_i64)) == 0_i64) { 138 } else { 139 });
        }
        138 => {
            let _ = sub_5946b0(&[(l.a2.wrapping_add(192_i64))]);
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(if (l.v79 != -1_i64) { 141 } else { 175 });
        }
        141 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v121 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v79);
            return Some(if (0_i64 > 2_i64) { 142 } else { 147 });
        }
        142 => {
            l.v116 = ((sub_b68290(&[l.v76, l.v77, l.v74, l.v75, l.v78]).wrapping_sub((l.a2.wrapping_add(184_i64)))) as f64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v116 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v104.wrapping_add(16_i64)), 3_i64);
            l.v105 = 0_i64;
            l.v106 = 22_i64;
            l.v108 = 0_i64;
            l.p_ptr = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 22_i64);
            let _ = (l.v104, 0_i64);
            let _ = ((l.v104.wrapping_add(8_i64)), 35_i64);
            l.v107 = 1906965479425_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 143 } else { 144 });
        }
        143 => {
            let _ = (0_i64, 0_i64);
            return Some(144);
        }
        144 => {
            l.v86 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 145 } else { 146 });
        }
        145 => {
            l.v86 = 0_i64;
            return Some(146);
        }
        146 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v86, 0_i64]); 0_i64 });
            return Some(147);
        }
        147 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v122, 0_i64, 0_i64]);
            l.v87 = (l.v122.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 148 } else { 149 });
        }
        148 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(149);
        }
        149 => {
            l.v99 = l.a1;
            return Some(if ((l.a2.wrapping_add(128_i64)) != 0_i64) { 150 } else { 151 });
        }
        150 => {
            let _ = free(&[(l.a2.wrapping_add(136_i64))]);
            return Some(151);
        }
        151 => {
            l.v88 = (l.a2.wrapping_add(160_i64));
            l.v89 = (l.a2.wrapping_add(168_i64));
            return Some(if (l.v89 != 0_i64) { 152 } else { 159 });
        }
        152 => {
            l.v90 = (l.v88.wrapping_add(4_i64));
            return Some(153);
        }
        153 => {
            return Some(if ((l.v90.wrapping_sub(4_i64)) != 0_i64) { 154 } else { 155 });
        }
        154 => {
            let _ = free(&[(l.v90.wrapping_sub(3_i64))]);
            return Some(155);
        }
        155 => {
            return Some(if ((l.v90.wrapping_sub(1_i64)) != 0_i64) { 156 } else { 157 });
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v90 = (l.v90 as i64).wrapping_add(6_i64);
            l.v89 = (l.v89 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v89 != 0_i64) { 153 } else { 158 });
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(if ((l.a2.wrapping_add(152_i64)) != 0_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0x6c87d0 | source=crates/kr-net/src/client_manager.rs:426 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c87d0_part4(l: &mut Locals6C87D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = free(&[l.v88]);
            return Some(161);
        }
        161 => {
            return Some(if ((l.a2.wrapping_add(96_i64)) != 0_i64) { 162 } else { 163 });
        }
        162 => {
            let _ = free(&[(l.a2.wrapping_add(104_i64))]);
            return Some(163);
        }
        163 => {
            l.v96 = (l.a2.wrapping_add(80_i64));
            l.v97 = (l.a2.wrapping_add(88_i64));
            return Some(if (l.v97 != 0_i64) { 164 } else { 171 });
        }
        164 => {
            l.v98 = (l.v96.wrapping_add(4_i64));
            return Some(165);
        }
        165 => {
            return Some(if ((l.v98.wrapping_sub(4_i64)) != 0_i64) { 166 } else { 167 });
        }
        166 => {
            let _ = free(&[(l.v98.wrapping_sub(3_i64))]);
            return Some(167);
        }
        167 => {
            return Some(if ((l.v98.wrapping_sub(1_i64)) != 0_i64) { 168 } else { 169 });
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v98 = (l.v98 as i64).wrapping_add(6_i64);
            l.v97 = (l.v97 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v97 != 0_i64) { 165 } else { 170 });
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(if ((l.a2.wrapping_add(72_i64)) != 0_i64) { 172 } else { 173 });
        }
        172 => {
            let _ = free(&[l.v96]);
            return Some(173);
        }
        173 => {
            return Some(247);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v99 = l.a1;
            return Some(if ((l.a2.wrapping_add(128_i64)) != 0_i64) { 177 } else { 178 });
        }
        177 => {
            let _ = free(&[(l.a2.wrapping_add(136_i64))]);
            return Some(178);
        }
        178 => {
            l.v59 = (l.a2.wrapping_add(160_i64));
            l.v91 = (l.a2.wrapping_add(168_i64));
            return Some(if (l.v91 != 0_i64) { 179 } else { 186 });
        }
        179 => {
            l.v92 = (l.v59.wrapping_add(4_i64));
            return Some(180);
        }
        180 => {
            return Some(if ((l.v92.wrapping_sub(4_i64)) != 0_i64) { 181 } else { 182 });
        }
        181 => {
            let _ = free(&[(l.v92.wrapping_sub(3_i64))]);
            return Some(182);
        }
        182 => {
            return Some(if ((l.v92.wrapping_sub(1_i64)) != 0_i64) { 183 } else { 184 });
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v92 = (l.v92 as i64).wrapping_add(6_i64);
            l.v91 = (l.v91 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v91 != 0_i64) { 180 } else { 185 });
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(if ((l.a2.wrapping_add(152_i64)) == 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(234);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(231);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            let _ = sub_5946b0(&[0_i64]);
            l.a1 = l.v99;
            l.v41 = l.v101;
            return Some(if ((l.v116 as i64) == ((0.0_f64).to_bits() as i64)) { 194 } else { 196 });
        }
        194 => {
            return Some(176);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            let _ = free(&[l.v41]);
            return Some(176);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v62 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 1_i64) { 200 } else { 204 });
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x6c87d0 | source=crates/kr-net/src/client_manager.rs:426 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c87d0_part5(l: &mut Locals6C87D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v66 = (((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64)) & 3_i64);
            l.a1 = l.v99;
            return Some(if (((l.v66.wrapping_sub(2_i64)) >= 2_i64) && (l.v66 != 0_i64)) { 201 } else { 203 });
        }
        201 => {
            l.v63 = (0_i64.wrapping_add(1_i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(206);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(208);
        }
        204 => {
            l.a1 = l.v99;
            return Some(if (((0_i64.wrapping_add(1_i64)) == 0_i64) && (((0_i64.wrapping_add(1_i64)).wrapping_add(16_i64)) != 0_i64)) { 205 } else { 207 });
        }
        205 => {
            l.v63 = (0_i64.wrapping_add(1_i64));
            let _ = free(&[((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64))]);
            return Some(206);
        }
        206 => {
            l.v62 = l.v63;
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            let _ = free(&[l.v62]);
            return Some(if ((l.v116 as i64) == ((0.0_f64).to_bits() as i64)) { 209 } else { 211 });
        }
        209 => {
            return Some(176);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(197);
        }
        212 => {
            return Some(213);
        }
        213 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v29);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v31);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v32);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v33);
            l.v111 = l.v34;
            l.v112 = ((l.v120 as i64) as i128);
            return Some(if (0_i64 > 1_i64) { 214 } else { 219 });
        }
        214 => {
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v112 as i64).wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v104.wrapping_add(16_i64)), 2_i64);
            l.v105 = 0_i64;
            l.v106 = 22_i64;
            l.v108 = 0_i64;
            l.p_ptr = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 22_i64);
            let _ = (l.v104, 0_i64);
            let _ = ((l.v104.wrapping_add(8_i64)), 35_i64);
            l.v107 = 1859720839169_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 215 } else { 216 });
        }
        215 => {
            let _ = (0_i64, 0_i64);
            return Some(216);
        }
        216 => {
            l.v58 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 217 } else { 218 });
        }
        217 => {
            l.v58 = 0_i64;
            return Some(218);
        }
        218 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v58, 0_i64]); 0_i64 });
            l.v29 = (0_i64.wrapping_add(0_i64));
            return Some(219);
        }
        219 => {
            return Some(if (l.v29 != 0_i64) { 220 } else { 221 });
        }
        220 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(221);
        }
        221 => {
            l.v59 = l.v111;
            l.v60 = (l.v112 as i64);
            return Some(if ((l.v112 as i64) != 0_i64) { 222 } else { 229 });
        }
        222 => {
            l.v61 = (l.v111.wrapping_add(32_i64));
            return Some(223);
        }
        223 => {
            return Some(if ((l.v61.wrapping_sub(4_i64)) != 0_i64) { 224 } else { 225 });
        }
        224 => {
            let _ = free(&[(l.v61.wrapping_sub(3_i64))]);
            return Some(225);
        }
        225 => {
            return Some(if ((l.v61.wrapping_sub(1_i64)) != 0_i64) { 226 } else { 227 });
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v61 = (l.v61 as i64).wrapping_add(6_i64);
            l.v60 = (l.v60 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v60 != 0_i64) { 223 } else { 228 });
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 230 } else { 233 });
        }
        230 => {
            return Some(231);
        }
        231 => {
            l.v33 = l.v59;
            return Some(232);
        }
        232 => {
            let _ = free(&[l.v33]);
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(if ((l.a2.wrapping_add(96_i64)) != 0_i64) { 235 } else { 236 });
        }
        235 => {
            let _ = free(&[(l.a2.wrapping_add(104_i64))]);
            return Some(236);
        }
        236 => {
            l.v93 = (l.a2.wrapping_add(80_i64));
            l.v94 = (l.a2.wrapping_add(88_i64));
            return Some(if (l.v94 != 0_i64) { 237 } else { 244 });
        }
        237 => {
            l.v95 = (l.v93.wrapping_add(4_i64));
            return Some(238);
        }
        238 => {
            return Some(if ((l.v95.wrapping_sub(4_i64)) != 0_i64) { 239 } else { 240 });
        }
        239 => {
            let _ = free(&[(l.v95.wrapping_sub(3_i64))]);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x6c87d0 | source=crates/kr-net/src/client_manager.rs:426 | blocks=240..255
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c87d0_part6(l: &mut Locals6C87D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if ((l.v95.wrapping_sub(1_i64)) != 0_i64) { 241 } else { 242 });
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v95 = (l.v95 as i64).wrapping_add(6_i64);
            l.v94 = (l.v94 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v94 != 0_i64) { 238 } else { 243 });
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(if ((l.a2.wrapping_add(72_i64)) != 0_i64) { 245 } else { 246 });
        }
        245 => {
            let _ = free(&[l.v93]);
            return Some(246);
        }
        246 => {
            l.v87 = -1_i64;
            return Some(247);
        }
        247 => {
            return Some(if ((l.a2.wrapping_add(48_i64)) != 0_i64) { 248 } else { 249 });
        }
        248 => {
            let _ = free(&[(l.a2.wrapping_add(56_i64))]);
            return Some(249);
        }
        249 => {
            let _ = (l.v99, l.v87);
            let _ = ((l.v99.wrapping_add(1_i64)), (l.v122.wrapping_add(1_i64)));
            l.result = (1_i64 as i8);
            return Some(250);
        }
        250 => {
            let _ = ((l.a2.wrapping_add(120_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(253);
        }
        253 => {
            l.v101 = l.v33;
            l.v39 = l.v32;
            l.v40 = l.v34;
            let _ = free(&[(l.a2.wrapping_add(l.v36))]);
            l.v34 = l.v40;
            l.v32 = l.v39;
            l.v33 = l.v101;
            return Some(66);
        }
        254 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6c87d0 | size=4053B | source=crates/kr-net/src/client_manager.rs:426
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6c87d0(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = Locals6C87D0 {
        a1,
        a2,
        a3,
        p_ptr: 0_i64,
        result: 0_i8,
        v10: 0_i32,
        v100: 0_i8,
        v101: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v11: 0_i8,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i64,
        v115: 0_i64,
        v116: 0.0_f64,
        v117: 0_i128,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i8,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i64,
        v13: 0_i8,
        v14: 0_i64,
        v15: 0_i32,
        v16: 0_i32,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_i128,
        v29: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i16,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_u64,
        v48: 0_u64,
        v49: 0_i64,
        v50: 0_i32,
        v51: 0_i8,
        v52: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i8,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i8,
        v82: 0_i64,
        v83: 0_i8,
        v84: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6c87d0_part0(&mut l, _pc),
            1 => sub_6c87d0_part1(&mut l, _pc),
            2 => sub_6c87d0_part2(&mut l, _pc),
            3 => sub_6c87d0_part3(&mut l, _pc),
            4 => sub_6c87d0_part4(&mut l, _pc),
            5 => sub_6c87d0_part5(&mut l, _pc),
            6 => sub_6c87d0_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x6c9eb0 | source=crates/kr-net/src/client_manager.rs:449 | blocks=159 | chunks=4
#[allow(dead_code)]
struct Locals6C9EB0 {
    a1: i64,
    a2: i64,
    a3: i64,
    ptr: i64,
    result: i8,
    v10: u64,
    v11: i128,
    v12: i128,
    v13: i128,
    v14: i128,
    v15: i64,
    v16: i64,
    v17: i32,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i128,
    v26: i128,
    v27: i128,
    v28: i64,
    v29: i8,
    v30: u64,
    v31: i64,
    v32: u64,
    v33: u8,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: u8,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: u8,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: u8,
    v48: i64,
    v5: i64,
    v50: i64,
    v51: i8,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i8,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: f64,
    v62: i64,
    v63: i64,
    v64: i64,
    v66: i64,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: u128,
    v70: i128,
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i64,
    v76: i64,
    v77: i8,
    v78: i128,
    v79: i128,
    v8: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/4 | addr=0x6c9eb0 | source=crates/kr-net/src/client_manager.rs:449 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c9eb0_part0(l: &mut Locals6C9EB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1831930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1832060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18465d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a2.wrapping_add(40_i64)) != 0_i64) { 1 } else { 8 });
        }
        1 => {
            return Some(if ((l.a2.wrapping_add(40_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            l.v5 = (l.a2.wrapping_add(32_i64));
            return Some(if ((l.v5.wrapping_add(96_i64)) != 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(64);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(55);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v63 = l.a3;
            l.v6 = malloc(&[104_i64]);
            return Some(if (l.v6 == 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = sub_16c986(&[8_i64, 104_i64]);
            return Some(10);
        }
        10 => {
            l.v5 = l.v6;
            let _ = (l.v6, 1_i64);
            let _ = ((l.v6.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v6.wrapping_add(2_i64)), -2_i64);
            let _ = ((l.v6.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v6.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v6.wrapping_add(64_i64)), 0_i64);
            let _ = ((l.v6.wrapping_add(9_i64)), 0_i64);
            let _ = ((l.v6.wrapping_add(88_i64)), 0_i64);
            let _ = ((l.v6.wrapping_add(96_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v6]) <= 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(12);
        }
        12 => {
            let _ = BUG(&[]);
            return Some(13);
        }
        13 => {
            let _ = ((l.v7 as i64), malloc(&[3_i64]));
            return Some(if ((l.v7 as i64) != 0_i64) { 14 } else { 157 });
        }
        14 => {
            let _ = (((l.v7 as i64).wrapping_add(2_i64)), 119_i64);
            let _ = ((l.v7 as i64), 28528_i64);
            l.v75 = 0_i64;
            let _ = ((l.v76.wrapping_add(0_i64)), 3_i64);
            let _ = ((l.v76.wrapping_add(1_i64)), (l.v7 as i64));
            let _ = ((l.v76.wrapping_add(2_i64)), 3_i64);
            l.v77 = (0_i64 as i8);
            l.v68 = (_mm_loadu_si128(&[(l.a2.wrapping_add(16_i64))]) as i128);
            l.v67 = (_mm_loadu_si128(&[l.a2]) as i128);
            return Some(if (0_i64 != 0_i64) { 15 } else { 94 });
        }
        15 => {
            l.v10 = ((0_i64.wrapping_sub(1_i64)) as u64);
            return Some(16);
        }
        16 => {
            l.v18 = 0_i64;
            return Some(17);
        }
        17 => {
            return Some(if (l.v18 == -1_i64) { 18 } else { 19 });
        }
        18 => {
            let _ = sub_224dc0(&[l.v9, l.v76, ((l.v7 as i64).wrapping_add(1_i64)), l.v8]);
            return Some(19);
        }
        19 => {
            l.v9 = (l.v18.wrapping_add(1_i64));
            l.v19 = l.v18;
            l.v18 = _InterlockedCompareExchange64(&[0_i64, (l.v18.wrapping_add(1_i64)), l.v18]);
            return Some(if (l.v19 != l.v18) { 17 } else { 20 });
        }
        20 => {
            l.v62 = l.a1;
            l.v20 = sub_1831930(&[l.v9, l.v76]);
            l.v64 = l.v20;
            let _ = sub_18465d0(&[(l.v78 as i64), l.v64]);
            l.v21 = malloc(&[48_i64]);
            return Some(if (l.v21 == 0_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(22);
        }
        22 => {
            l.v22 = l.v21;
            let _ = (l.v21, 1_i64);
            let _ = ((l.v21.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v21.wrapping_add(1_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v21]) > 0_i64) { 23 } else { 92 });
        }
        23 => {
            l.v74 = ((l.v68 as i64) as i128);
            l.v73 = ((l.v67 as i64) as i128);
            l.v71 = ((l.v78 as i64) as i128);
            l.v72 = ((l.v79 as i64) as i128);
            l.v23 = malloc(&[80_i64]);
            return Some(if (l.v23 == 0_i64) { 24 } else { 25 });
        }
        24 => {
            let _ = sub_16c986(&[8_i64, 80_i64]);
            return Some(25);
        }
        25 => {
            l.v24 = l.v23;
            l.v25 = (_mm_load_si128(&[(l.v71 as i64)]) as i128);
            l.v26 = (_mm_load_si128(&[(l.v72 as i64)]) as i128);
            l.v27 = (_mm_load_si128(&[(l.v73 as i64)]) as i128);
            let _ = ((l.v23.wrapping_add(3_i64)), (l.v74 as i64));
            let _ = ((l.v23.wrapping_add(2_i64)), (l.v27 as i64));
            let _ = ((l.v23.wrapping_add(1_i64)), (l.v26 as i64));
            let _ = (l.v23, (l.v25 as i64));
            let _ = ((l.v23.wrapping_add(8_i64)), l.v5);
            let _ = ((l.v23.wrapping_add(9_i64)), l.v22);
            return Some(if (_InterlockedIncrement64(&[l.v20]) > 0_i64) { 26 } else { 91 });
        }
        26 => {
            l.v28 = malloc(&[24_i64]);
            return Some(if (l.v28 == 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_16c986(&[8_i64, 24_i64]);
            return Some(28);
        }
        28 => {
            let _ = (l.v28, l.v20);
            let _ = ((l.v28.wrapping_add(1_i64)), l.v24);
            let _ = ((l.v28.wrapping_add(2_i64)), 0_i64);
            l.v29 = (sub_1832060(&[(l.v10 as i64), l.v28]) as i8);
            l.v32 = ((l.v30 as i64) as u64);
            return Some(if (((l.v29 as i64) & 1_i64) != 0_i64) { 29 } else { 47 });
        }
        29 => {
            return Some(if (_InterlockedDecrement64(&[l.v22]) == 0_i64) { 30 } else { 31 });
        }
        30 => {
            let _ = sub_1c801d0(&[l.v22]);
            return Some(31);
        }
        31 => {
            return Some(if (_InterlockedDecrement64(&[l.v20]) == 0_i64) { 32 } else { 33 });
        }
        32 => {
            let _ = sub_182f2d0(&[l.v20]);
            return Some(33);
        }
        33 => {
            return Some(if (((((l.v32 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v32 as i64) & 3_i64) != 0_i64)) { 34 } else { 35 });
        }
        34 => {
            let _ = ((l.v32 as i64).wrapping_sub(1_i64));
            return Some(35);
        }
        35 => {
            let _ = ((l.v5.wrapping_add(96_i64)), 1_i64);
            l.v33 = ((l.v5.wrapping_add(64_i64)) as u8);
            let _ = ((l.v5.wrapping_add(64_i64)), 1_i64);
            return Some(if ((l.v33 as i64) == 0_i64) { 36 } else { 39 });
        }
        36 => {
            l.v34 = (l.v5.wrapping_add(6_i64));
            l.v35 = (l.v5.wrapping_add(7_i64));
            let _ = ((l.v5.wrapping_add(6_i64)), 0_i64);
            l.v36 = (l.v5.wrapping_add(64_i64));
            let _ = ((l.v5.wrapping_add(64_i64)), 0_i64);
            return Some(if (l.v34 != 0_i64) { 37 } else { 38 });
        }
        37 => {
            let _ = ({ let _ = l.v35; ({ let _ = l.v31; ({ let _ = (l.v30 as i64); l.v36 }) }) });
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v37 = ((l.v5.wrapping_add(88_i64)) as u8);
            let _ = ((l.v5.wrapping_add(88_i64)), 1_i64);
            return Some(if ((l.v37 as i64) == 0_i64) { 40 } else { 43 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x6c9eb0 | source=crates/kr-net/src/client_manager.rs:449 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c9eb0_part1(l: &mut Locals6C9EB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let pthread_detach = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c801d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v38 = (l.v5.wrapping_add(9_i64));
            l.v39 = (l.v5.wrapping_add(10_i64));
            let _ = ((l.v5.wrapping_add(9_i64)), 0_i64);
            l.v40 = (l.v5.wrapping_add(88_i64));
            let _ = ((l.v5.wrapping_add(88_i64)), 0_i64);
            return Some(if (l.v38 != 0_i64) { 41 } else { 42 });
        }
        41 => {
            let _ = ({ let _ = l.v39; ({ let _ = l.v31; ({ let _ = (l.v30 as i64); l.v40 }) }) });
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v41 = -1_i64;
            l.a1 = l.v62;
            return Some(if (_InterlockedDecrement64(&[l.v5]) == 0_i64) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_b20bc0(&[l.v5]);
            return Some(45);
        }
        45 => {
            return Some(85);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = pthread_detach(&[(l.v30 as i64)]);
            return Some(if (_InterlockedDecrement64(&[l.v20]) == 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = sub_182f2d0(&[l.v20]);
            return Some(49);
        }
        49 => {
            return Some(if (_InterlockedDecrement64(&[l.v22]) == 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = sub_1c801d0(&[l.v22]);
            return Some(51);
        }
        51 => {
            let _ = ((l.a2.wrapping_add(32_i64)), l.v5);
            l.a3 = l.v63;
            l.a1 = l.v62;
            return Some(if ((l.v5.wrapping_add(96_i64)) != 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(64);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v42 = (l.a3.wrapping_add(8_i64));
            l.v43 = ((l.v5.wrapping_add(64_i64)) as u8);
            let _ = ((l.v5.wrapping_add(64_i64)), 1_i64);
            return Some(if ((l.v43 as i64) != 0_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = l.a3;
            return Some(63);
        }
        57 => {
            l.v44 = (l.v5.wrapping_add(6_i64));
            return Some(if (l.v44 != 0_i64) { 58 } else { 59 });
        }
        58 => {
            l.v45 = l.v42;
            l.v46 = l.a3;
            let _ = (l.v5.wrapping_add(7_i64));
            l.a3 = l.v46;
            l.v42 = l.v45;
            return Some(59);
        }
        59 => {
            let _ = ((l.v5.wrapping_add(6_i64)), l.v42);
            let _ = ((l.v5.wrapping_add(7_i64)), l.a3);
            let _ = ((l.v5.wrapping_add(64_i64)), 0_i64);
            return Some(if ((l.v5.wrapping_add(96_i64)) == 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(88);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v47 = ((l.v5.wrapping_add(40_i64)) as u8);
            let _ = ((l.v5.wrapping_add(40_i64)), 1_i64);
            l.v48 = -2_i64;
            return Some(if ((l.v47 as i64) != 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(72);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v48 = (l.v5.wrapping_add(2_i64));
            let _ = ((l.v5.wrapping_add(2_i64)), -2_i64);
            return Some(if (l.v48 == -2_i64) { 68 } else { 70 });
        }
        68 => {
            let _ = ((l.v5.wrapping_add(40_i64)), 0_i64);
            l.v48 = -2_i64;
            return Some(72);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v78 = (_mm_loadu_si128(&[(l.v5.wrapping_add(24_i64))]) as i128);
            let _ = ((l.v5.wrapping_add(40_i64)), 0_i64);
            return Some(if (l.v48 != -3_i64) { 71 } else { 87 });
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v69 = (_mm_load_si128(&[(l.v78 as i64)]) as i128);
            l.v50 = (l.a2.wrapping_add(32_i64));
            let _ = ((l.v50.wrapping_add(96_i64)), 1_i64);
            l.v51 = ((l.v50.wrapping_add(64_i64)) as i8);
            let _ = ((l.v50.wrapping_add(64_i64)), 1_i64);
            return Some(if ((l.v51 as i64) == 0_i64) { 73 } else { 76 });
        }
        73 => {
            l.v52 = (l.v50.wrapping_add(48_i64));
            l.v53 = (l.v50.wrapping_add(56_i64));
            let _ = ((l.v50.wrapping_add(48_i64)), 0_i64);
            l.v54 = (l.v50.wrapping_add(64_i64));
            let _ = ((l.v50.wrapping_add(64_i64)), 0_i64);
            return Some(if (l.v52 != 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = ({ let _ = l.v53; ({ let _ = l.a2; ({ let _ = l.a3; l.v54 }) }) });
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v55 = ((l.v50.wrapping_add(88_i64)) as i8);
            let _ = ((l.v50.wrapping_add(88_i64)), 1_i64);
            return Some(if ((l.v55 as i64) == 0_i64) { 77 } else { 80 });
        }
        77 => {
            l.v56 = (l.v50.wrapping_add(72_i64));
            l.v57 = (l.v50.wrapping_add(80_i64));
            let _ = ((l.v50.wrapping_add(72_i64)), 0_i64);
            l.v58 = (l.v50.wrapping_add(88_i64));
            let _ = ((l.v50.wrapping_add(88_i64)), 0_i64);
            return Some(if (l.v56 != 0_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = ({ let _ = l.v57; ({ let _ = l.a2; ({ let _ = l.a3; l.v58 }) }) });
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x6c9eb0 | source=crates/kr-net/src/client_manager.rs:449 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c9eb0_part2(l: &mut Locals6C9EB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b20bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(32_i64))]) == 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = sub_b20bc0(&[(l.a2.wrapping_add(32_i64))]);
            return Some(82);
        }
        82 => {
            l.v41 = -1_i64;
            return Some(if (l.v48 != -2_i64) { 83 } else { 84 });
        }
        83 => {
            l.v70 = (_mm_load_si128(&[(l.v69 as i64)]) as i128);
            l.v41 = l.v48;
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            let _ = (l.a1, l.v41);
            let _ = ((l.a1.wrapping_add(8_i64)), _mm_load_si128(&[(l.v70 as i64)]));
            l.result = (1_i64 as i8);
            return Some(89);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = (l.a1, -2_i64);
            l.result = (3_i64 as i8);
            return Some(89);
        }
        89 => {
            let _ = ((l.a2.wrapping_add(40_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(12);
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = strcpy(&[(l.v78 as i64), ("RUST_MIN_STACK".as_ptr() as i64)]);
            l.v11 = (_mm_loadl_epi64(&[(l.v78 as i64)]) as i128);
            l.v12 = (_mm_xor_si128(&[-1_i64, _mm_cmpeq_epi8(&[_mm_unpacklo_epi8(&[(l.v11 as i64), (l.v11 as i64)]), 0_i64])]) as i128);
            l.v13 = (_mm_loadl_epi64(&[((l.v78 as i64).wrapping_add(1_i64))]) as i128);
            l.v14 = (_mm_slli_epi16(&[_mm_unpackhi_epi64(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_shuffle_epi32(&[_mm_unpacklo_epi8(&[(l.v13 as i64), (l.v13 as i64)]), 68_i64]), 0_i64]), _mm_shuffle_epi32(&[(l.v12 as i64), 68_i64])]), (l.v12 as i64)]), 15_i64]) as i128);
            return Some(if ((_mm_movemask_epi8(&[_mm_packs_epi16(&[(l.v14 as i64), (l.v14 as i64)])]) == 255_i64) && (((l.v78 as i64).wrapping_add(13_i64)) != 0_i64)) { 95 } else { 152 });
        }
        95 => {
            let _ = sub_182f320(&[l.v64, (l.v78 as i64)]);
            l.v15 = l.v64;
            l.v16 = l.ptr;
            return Some(if (l.v64 != -2_i64) { 96 } else { 151 });
        }
        96 => {
            return Some(if (l.v64 != -1_i64) { 97 } else { 148 });
        }
        97 => {
            let _ = sub_34ea90(&[(l.v78 as i64), l.ptr, l.v66]);
            return Some(if (((l.v78 as i64).wrapping_add(0_i64)) != 1_i64) { 98 } else { 142 });
        }
        98 => {
            l.v8 = ((l.v79 as i64).wrapping_add(0_i64));
            return Some(if (((l.v79 as i64).wrapping_add(0_i64)) != 0_i64) { 99 } else { 141 });
        }
        99 => {
            return Some(if (((l.v79 as i64).wrapping_add(0_i64)) != 1_i64) { 100 } else { 137 });
        }
        100 => {
            l.v17 = ((((((l.v17 as i64) >> 8) << 8) | ((((l.v78 as i64).wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(101);
        }
        101 => {
            l.v9 = (if ((l.v17 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            let _ = (((l.v7 as i64).wrapping_add(1_i64)), (((l.v79 as i64).wrapping_add(0_i64)).wrapping_sub(l.v9)));
            l.v59 = (l.v9.wrapping_add(((l.v78 as i64).wrapping_add(1_i64))));
            return Some(if ((((l.v79 as i64).wrapping_add(0_i64)).wrapping_sub(l.v9)) >= 17_i64) { 102 } else { 114 });
        }
        102 => {
            l.v8 = (l.v9.wrapping_sub(((l.v79 as i64).wrapping_add(0_i64))));
            l.v10 = (0_i64 as u64);
            l.v9 = 10_i64;
            l.v60 = 0_i64;
            return Some(103);
        }
        103 => {
            return Some(if ((l.v60.wrapping_add(l.v8)) != 0_i64) { 104 } else { 113 });
        }
        104 => {
            l.v7 = ((10_i64.wrapping_mul((l.v10 as i64))) as u128);
            return Some(if (is_mul_ok(&[10_i64, (l.v10 as i64)]) != 0_i64) { 105 } else { 111 });
        }
        105 => {
            let _ = (((l.v7 as i64).wrapping_add(1_i64)), ((l.v59.wrapping_add(l.v60)).wrapping_sub(48_i64)));
            l.v10 = ((((l.v7 as i64).wrapping_add(1_i64)).wrapping_add((l.v7 as i64))) as u64);
            l.v7 = ((((((l.v7 as i64) >> 8) << 8) | (((if (((l.v7 as i64).wrapping_add(1_i64)) as u64).overflowing_add((l.v7 as i64) as u64).1 { 1_i64 } else { 0_i64 }) as u8) as i64))) as u128);
            return Some(if (DWORD2(&[(l.v7 as i64)]) <= 9_i64) { 106 } else { 110 });
        }
        106 => {
            l.v60 = (l.v60 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v7 as i64) == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(103);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(143);
        }
        112 => {
            return Some(103);
        }
        113 => {
            return Some(130);
        }
        114 => {
            return Some(if (((l.v7 as i64).wrapping_add(1_i64)) == 0_i64) { 115 } else { 120 });
        }
        115 => {
            l.v10 = (0_i64 as u64);
            return Some(if (l.v15 == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(135);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(133);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x6c9eb0 | source=crates/kr-net/src/client_manager.rs:449 | blocks=120..159
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_6c9eb0_part3(l: &mut Locals6C9EB0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_6ca620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v8 = (l.v9.wrapping_sub(((l.v79 as i64).wrapping_add(0_i64))));
            l.v10 = (0_i64 as u64);
            let _ = ((l.v7 as i64), 0_i64);
            return Some(121);
        }
        121 => {
            return Some(if true { 122 } else { 129 });
        }
        122 => {
            let _ = (((l.v7 as i64).wrapping_add(1_i64)), ((l.v59.wrapping_add((l.v7 as i64))).wrapping_sub(48_i64)));
            return Some(if (DWORD2(&[(l.v7 as i64)]) > 9_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(129);
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v9 = (5_i64.wrapping_mul((l.v10 as i64)));
            l.v10 = ((DWORD2(&[(l.v7 as i64)]).wrapping_add((10_i64.wrapping_mul((l.v10 as i64))))) as u64);
            let _ = ((l.v7 as i64), ((l.v7 as i64).wrapping_add(1_i64)));
            let _ = (((l.v7 as i64).wrapping_add(1_i64)), ((l.v7 as i64).wrapping_add(l.v8)));
            return Some(if (((l.v7 as i64).wrapping_add(l.v8)) == 0_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(131);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(121);
        }
        129 => {
            l.v10 = (2097152_i64 as u64);
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if (l.v15 != 0_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(133);
        }
        133 => {
            let _ = free(&[l.v16]);
            return Some(134);
        }
        134 => {
            return Some(135);
        }
        135 => {
            let _ = (0_i64, ((l.v10 as i64).wrapping_add(1_i64)));
            return Some(16);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v17 = (((l.v78 as i64).wrapping_add(1_i64)) as i32);
            return Some(if (((l.v17 as i64) != 43_i64) && ((l.v17 as i64) != 45_i64)) { 138 } else { 140 });
        }
        138 => {
            return Some(101);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v10 = (2097152_i64 as u64);
            return Some(if (l.v15 == 0_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(135);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(133);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v10 = (2097152_i64 as u64);
            return Some(135);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(153);
        }
        152 => {
            l.v16 = 0_i64;
            return Some(153);
        }
        153 => {
            l.v8 = ((l.v16 & 3_i64).wrapping_sub(2_i64));
            return Some(if ((l.v8 >= 2_i64) && ((l.v16 & 3_i64) != 0_i64)) { 154 } else { 155 });
        }
        154 => {
            let _ = (l.v16.wrapping_sub(1_i64));
            return Some(155);
        }
        155 => {
            return Some(149);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v61 = (sub_16c973(&[1_i64, 3_i64]) as f64);
            l._ret = (sub_6ca620(&[(l.v61 as i64)]) as i8);
            return None;
        }
        158 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6c9eb0 | size=1899B | source=crates/kr-net/src/client_manager.rs:449
// attributed_module=kr_net::client_manager | attr_crate=kr-net | attr_source=crates/kr-net/src/client_manager.rs:449 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6c9eb0(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = Locals6C9EB0 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        result: 0_i8,
        v10: 0_u64,
        v11: 0_i128,
        v12: 0_i128,
        v13: 0_i128,
        v14: 0_i128,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i32,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i8,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_u8,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u8,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u8,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_u8,
        v48: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i8,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i8,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0.0_f64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_u128,
        v70: 0_i128,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i8,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6c9eb0_part0(&mut l, _pc),
            1 => sub_6c9eb0_part1(&mut l, _pc),
            2 => sub_6c9eb0_part2(&mut l, _pc),
            3 => sub_6c9eb0_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x83a530 | size=921B | source=crates/kr-net/src/client_manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_83a530(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i64, mut a8: i64, mut a9: i64) -> i64 {
    let mut src: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: u64 = 0_u64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v34: u64 = 0_u64;
    let mut v38: i64 = 0_i64;
    let mut v39: i128 = 0_i128;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i128 = 0_i128;
    let mut v43: i64 = 0_i64;
    let mut v44: u64 = 0_u64;
    let mut v45: i64 = 0_i64;
    let mut v46: u64 = 0_u64;
    let mut v47: i128 = 0_i128;
    let mut v48: i64 = 0_i64;
    let mut v49: u64 = 0_u64;
    let mut v50: i64 = 0_i64;
    let mut v51: u64 = 0_u64;
    let mut v52: i128 = 0_i128;
    let mut v53: i64 = 0_i64;
    let mut v54: u64 = 0_u64;
    let mut v55: i64 = 0_i64;
    let mut v56: u64 = 0_u64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_61dfc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_83a8d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4ccf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v9 = (a5 as u64);
                v10 = a2;
                v12 = (-1_i64 as u64);
                _pc = if (a5 == -1_i64) { 1 } else { 5 };
            }
            1 => {
                v13 = (-1_i64 as u64);
                v16 = a2;
                _pc = if (a2 != -1_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 13;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 26;
            }
            5 => {
                v13 = ((a5.wrapping_add(2_i64)) as u64);
                _pc = if ((v13 as i64) != 0_i64) { 6 } else { 22 };
            }
            6 => {
                v14 = ((a5.wrapping_add(1_i64)) as u64);
                v15 = malloc(&[(a5.wrapping_add(2_i64))]);
                _pc = if (v15 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                let _ = sub_16c973(&[1_i64, (v13 as i64)]);
                _pc = 20;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v31 = v15;
                let _ = memcpy(&[v15, (v14 as i64), (v13 as i64)]);
                v16 = v10;
                _pc = if (v10 == -1_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 27;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v12 = ((v16.wrapping_add(2_i64)) as u64);
                _pc = if ((v12 as i64) == 0_i64) { 14 } else { 16 };
            }
            14 => {
                v30 = 1_i64;
                v12 = (0_i64 as u64);
                _pc = 27;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v14 = ((v16.wrapping_add(1_i64)) as u64);
                v17 = malloc(&[(v16.wrapping_add(2_i64))]);
                _pc = if (v17 != 0_i64) { 17 } else { 19 };
            }
            17 => {
                v30 = v17;
                let _ = memcpy(&[v17, (v14 as i64), (v12 as i64)]);
                _pc = 27;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                let _ = sub_16c973(&[1_i64, (v12 as i64)]);
                _pc = 40;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v31 = 1_i64;
                v13 = (0_i64 as u64);
                v16 = a2;
                _pc = if (a2 != -1_i64) { 23 } else { 25 };
            }
            23 => {
                _pc = 13;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v34 = ((v9 as i64) as u64);
                v18 = (v10.wrapping_add(1_i64));
                v14 = (-1_i64 as u64);
                v32 = v10;
                _pc = if (v18 == -1_i64) { 28 } else { 32 };
            }
            28 => {
                v9 = (-1_i64 as u64);
                v21 = (v10.wrapping_add(2_i64));
                _pc = if (v21 == -1_i64) { 29 } else { 31 };
            }
            29 => {
                _pc = 52;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = 46;
            }
            32 => {
                v9 = ((v18.wrapping_add(2_i64)) as u64);
                _pc = if ((v9 as i64) != 0_i64) { 33 } else { 42 };
            }
            33 => {
                v19 = (v18.wrapping_add(1_i64));
                v20 = malloc(&[(v18.wrapping_add(2_i64))]);
                _pc = if (v20 != 0_i64) { 34 } else { 39 };
            }
            34 => {
                v29 = v20;
                let _ = memcpy(&[v20, v19, (v9 as i64)]);
                v10 = v32;
                v21 = (v32.wrapping_add(2_i64));
                _pc = if (v21 == -1_i64) { 35 } else { 37 };
            }
            35 => {
                _pc = 52;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = 47;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                let _ = sub_16c973(&[1_i64, (v9 as i64)]);
                _pc = 55;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                v29 = 1_i64;
                v9 = (0_i64 as u64);
                v21 = (v10.wrapping_add(2_i64));
                _pc = if (v21 == -1_i64) { 43 } else { 45 };
            }
            43 => {
                _pc = 52;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                v14 = ((v21.wrapping_add(2_i64)) as u64);
                _pc = if ((v14 as i64) == 0_i64) { 48 } else { 50 };
            }
            48 => {
                v10 = (0_i64.wrapping_add(1_i64));
                v14 = (0_i64 as u64);
                _pc = 52;
            }
            49 => {
                _pc = 50;
            }
            50 => {
                src = (v21.wrapping_add(1_i64));
                v22 = malloc(&[(v14 as i64)]);
                _pc = if (v22 != 0_i64) { 51 } else { 54 };
            }
            51 => {
                v10 = v22;
                let _ = memcpy(&[v22, src, (v14 as i64)]);
                _pc = 52;
            }
            52 => {
                let _ = ((v41.wrapping_add(0_i64)), (v13 as i64));
                let _ = ((v41.wrapping_add(1_i64)), v31);
                let _ = ((v41.wrapping_add(2_i64)), (v13 as i64));
                v23 = (a6 as i128);
                v43 = (a6.wrapping_add(2_i64));
                v42 = ((v23 as i64) as i128);
                v44 = ((v12 as i64) as u64);
                v45 = v30;
                v46 = ((v12 as i64) as u64);
                v24 = (a7 as i128);
                v48 = (a7.wrapping_add(2_i64));
                v47 = ((v24 as i64) as i128);
                v49 = ((v9 as i64) as u64);
                v50 = v29;
                v51 = ((v9 as i64) as u64);
                v52 = (a8 as i128);
                v53 = (a8.wrapping_add(2_i64));
                v54 = ((v14 as i64) as u64);
                v55 = v10;
                v56 = ((v14 as i64) as u64);
                let _ = sub_b4ccf0(&[(a1.wrapping_add(72_i64)), (a3.wrapping_add(8_i64)), (a3.wrapping_add(16_i64)), (a4.wrapping_add(1_i64)), (a4.wrapping_add(2_i64)), v41, (v32.wrapping_add(3_i64))]);
                v38 = (a3.wrapping_add(16_i64));
                v40 = (a4.wrapping_add(2_i64));
                v39 = (a4 as i128);
                let _ = (a1, a3);
                let _ = ((a1.wrapping_add(32_i64)), ((v39 as i64).wrapping_add(1_i64)));
                let _ = ((a1.wrapping_add(40_i64)), v40);
                let _ = ((a1.wrapping_add(16_i64)), v38);
                let _ = ((a1.wrapping_add(24_i64)), (v39 as i64));
                let _ = ((a1.wrapping_add(48_i64)), -1_i64);
                let _ = ((a1.wrapping_add(96_i64)), (v34 as i64));
                let _ = ((a1.wrapping_add(112_i64)), ((v34 as i64).wrapping_add(16_i64)));
                let _ = ((a1.wrapping_add(120_i64)), a9);
                let _ = ((a1.wrapping_add(136_i64)), (a9.wrapping_add(1_i64)));
                let _ = ((a1.wrapping_add(152_i64)), 2_i64);
                let _ = ((a1.wrapping_add(160_i64)), 0_i64);
                return sub_61dfc0(&[v41]);
            }
            53 => {
                _pc = 54;
            }
            54 => {
                _pc = 55;
            }
            55 => {
                let _ = sub_16c973(&[1_i64, (v14 as i64)]);
                return sub_83a8d0(&[v27, v28, v26]);
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x840660 | size=334B | source=crates/kr-net/src/client_manager.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_840660(mut a1: i64, mut a2: i64) -> i64 {
    use self::format_inner_17776f0 as sub_17776f0;
    unsafe {
        let opt_tag = a1 as *const u8;
        let fmt_ptr = a2 as *const u8;
        type WriteStrFn = unsafe extern "C" fn(i64, *const u8, i64) -> u8;

        if *opt_tag != 0xFF {
            let v5 = (fmt_ptr as *const i64).read_unaligned();
            let v6 = (fmt_ptr.add(8) as *const i64).read_unaligned();
            let v7: WriteStrFn =
                core::mem::transmute(((v6 as *const u8).add(24) as *const usize).read_unaligned());
            let v2: u32 = 1;
            if v7(v5, b"Some".as_ptr(), 4) == 0 {
                let flags_byte = *(fmt_ptr.add(18) as *const i8);
                if flags_byte < 0 {
                    if v7(v5, b"(\n".as_ptr(), 2) != 0 {
                        return v2 as i64;
                    }
                    let mut on_newline: u8 = 1;
                    let mut pad_state = [v5, v6, (&mut on_newline as *mut u8) as i64];
                    let pad_vtable: [usize; 4] = [0, 0, 0, pad_write_str_840660 as *const () as usize];
                    let mut pad_fmt = [
                        pad_state.as_mut_ptr() as i64,
                        pad_vtable.as_ptr() as i64,
                        (fmt_ptr.add(16) as *const i64).read_unaligned(),
                    ];
                    let pad_fmt_ptr = pad_fmt.as_mut_ptr() as i64;
                    let pad_ws: WriteStrFn = core::mem::transmute(pad_vtable[3]);
                    if sub_17776f0(a1, pad_fmt_ptr) != 0
                        || pad_ws(pad_state.as_mut_ptr() as i64, b",\n".as_ptr(), 2) != 0
                    {
                        return v2 as i64;
                    }
                    return v7(v5, b")".as_ptr(), 1) as i64;
                } else {
                    if v7(v5, b"(".as_ptr(), 1) != 0 || sub_17776f0(a1, a2) != 0 {
                        return v2 as i64;
                    }
                    let v5_after = (fmt_ptr as *const i64).read_unaligned();
                    let v6_after = (fmt_ptr.add(8) as *const i64).read_unaligned();
                    let ws_after: WriteStrFn = core::mem::transmute(
                        ((v6_after as *const u8).add(24) as *const usize).read_unaligned(),
                    );
                    return ws_after(v5_after, b")".as_ptr(), 1) as i64;
                }
            }
            return v2 as i64;
        }
        let data = (fmt_ptr as *const i64).read_unaligned();
        let vtable = (fmt_ptr.add(8) as *const i64).read_unaligned() as *const u8;
        let ws_none: WriteStrFn =
            core::mem::transmute((vtable.add(24) as *const usize).read_unaligned());
        ws_none(data, b"None".as_ptr(), 4) as i64
    }
}

unsafe extern "C" fn pad_write_str_840660(state_ptr: i64, ptr: *const u8, len: i64) -> u8 {
    let state = state_ptr as *const i64;
    let inner_data = *state.add(0);
    let inner_vtable = *state.add(1) as *const u8;
    let on_newline = *state.add(2) as *mut u8;
    type WriteStrFn = unsafe extern "C" fn(i64, *const u8, i64) -> u8;
    let write_str: WriteStrFn = core::mem::transmute((inner_vtable.add(24) as *const usize).read_unaligned());
    let bytes = core::slice::from_raw_parts(ptr, len.max(0) as usize);
    for chunk in bytes.split_inclusive(|&b| b == b'\n') {
        if *on_newline != 0 && write_str(inner_data, b"    ".as_ptr(), 4) != 0 {
            return 1;
        }
        if write_str(inner_data, chunk.as_ptr(), chunk.len() as i64) != 0 {
            return 1;
        }
        *on_newline = if chunk.last() == Some(&b'\n') { 1 } else { 0 };
    }
    0
}

// External callee sub_17776F0 (inner T::fmt) is not in bodies.tar.gz.
unsafe fn format_inner_17776f0(val_ptr: i64, fmt_ptr: i64) -> i64 {
    let fmt = fmt_ptr as *const u8;
    let data = (fmt as *const i64).read_unaligned();
    let vtable = (fmt.add(8) as *const i64).read_unaligned() as *const u8;
    type WriteStrFn = unsafe extern "C" fn(i64, *const u8, i64) -> u8;
    let write_str: WriteStrFn = core::mem::transmute((vtable.add(24) as *const usize).read_unaligned());
    let s = format!("{:#x}", *(val_ptr as *const u8));
    write_str(data, s.as_ptr(), s.len() as i64) as i64
}

#[cfg(test)]
mod lifted_client_manager_tests {
    use super::sub_840660;

    unsafe extern "C" fn buf_write_str(data: i64, ptr: *const u8, len: i64) -> u8 {
        let out = &mut *(data as *mut String);
        let bytes = core::slice::from_raw_parts(ptr, len as usize);
        if let Ok(s) = core::str::from_utf8(bytes) {
            out.push_str(s);
            0
        } else {
            1
        }
    }

    fn run_debug_option(tag_and_val: &[u8], alternate: bool) -> (i64, String) {
        let mut out = String::new();
        let vtable: [usize; 4] = [0, 0, 0, buf_write_str as *const () as usize];
        let mut flags: u64 = 0;
        if alternate {
            // byte offset +2 in flags => fmt + 18 has sign bit set (0x80).
            flags = 0x80u64 << 16;
        }
        let fmt: [i64; 3] = [
            (&mut out as *mut String) as i64,
            vtable.as_ptr() as i64,
            flags as i64,
        ];
        let rc = sub_840660(tag_and_val.as_ptr() as i64, fmt.as_ptr() as i64);
        (rc, out)
    }

    #[test]
    fn test_840660_none() {
        let (rc, s) = run_debug_option(&[0xFF], false);
        assert_eq!(rc, 0);
        assert_eq!(s, "None");
    }

    #[test]
    fn test_840660_some_compact() {
        let (rc, s) = run_debug_option(&[0x2A], false);
        assert_eq!(rc, 0);
        assert_eq!(s, "Some(0x2a)");
    }

    #[test]
    fn test_840660_some_alternate() {
        let (rc, s) = run_debug_option(&[0x07], true);
        assert_eq!(rc, 0);
        assert_eq!(s, "Some(\n    0x7,\n)");
    }
}
