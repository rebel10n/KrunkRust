// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Decompiled function: sub_b7e0e0 at 0xb7e0e0 (2084B), crates/kr-protocol/src/demo.rs:484
// Source path: crates/kr-protocol/src/demo.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

/// Hand-translated from Hex-Rays `sub_B7E0E0` (`0xb7e0e0`, 2084B, `demo.rs:484`),
/// wired to the ELF-pinned `DemoPlayer`, `DemoFrame`, `DemoEvent`, and `RustVec` layouts.
/// Seeks demo playback from `keyframe_idx` up to `target_time`, emitting the keyframe
/// state, all important packets, and at most the 3 most recent `"k"` (`0x6b`) state
/// packets into `out_packets`, then updates `player.current_time` and `player.current_frame_idx`.
pub fn sub_b7e0e0<FImportant, FSynth, FKeyframe, FPush>(
    player: &mut DemoPlayer,
    keyframe_idx: usize,
    out_packets: &mut RustVec,
    target_time: f64,
    mut is_important_packet: FImportant,
    mut build_synthetic_k: FSynth,
    mut emit_keyframe: FKeyframe,
    mut push_packet: FPush,
) where
    FImportant: FnMut(&[u8]) -> bool,
    FSynth: FnMut(&[u8], f64) -> Vec<DemoEvent>,
    FKeyframe: FnMut(&[u8], &DemoFrame, &mut RustVec),
    FPush: FnMut(&mut RustVec, &[u8], &[DemoEvent]),
{
    let frames_len = player.frames_len;
    if keyframe_idx >= frames_len {
        panic!(
            "demo keyframe index {} out of bounds for frames_len {}",
            keyframe_idx, frames_len
        );
    }

    let frames_ptr = player.frames_ptr;
    if frames_ptr.is_null() {
        return;
    }

    // SAFETY: Caller provides a valid `DemoPlayer` whose `frames_ptr` has at least `frames_len` entries.
    let keyframe = unsafe { &*frames_ptr.add(keyframe_idx) };
    if keyframe.kind != 2 {
        return;
    }

    let roster: &[u8] = if !player.roster_ptr.is_null() && player.roster_len > 0 {
        // SAFETY: Caller guarantees `roster_ptr` is valid for `roster_len` bytes.
        unsafe { core::slice::from_raw_parts(player.roster_ptr, player.roster_len) }
    } else {
        &[]
    };
    emit_keyframe(roster, keyframe, out_packets);

    let mut recent_k: Vec<(Vec<u8>, Vec<DemoEvent>)> = Vec::new();
    let start_idx = keyframe_idx + 1;
    let mut cursor = start_idx;

    while cursor < frames_len {
        // SAFETY: `cursor < frames_len` bounds check above.
        let frame = unsafe { &*frames_ptr.add(cursor) };
        if frame.timestamp > target_time {
            break;
        }

        let payload: &[u8] = if !frame.payload_ptr.is_null() && frame.payload_len > 0 {
            // SAFETY: Caller guarantees `payload_ptr` is valid for `payload_len` bytes.
            unsafe { core::slice::from_raw_parts(frame.payload_ptr, frame.payload_len) }
        } else {
            &[]
        };
        let events: &[DemoEvent] = if !frame.events_ptr.is_null() && frame.events_len > 0 {
            // SAFETY: Caller guarantees `events_ptr` is valid for `events_len` items.
            unsafe { core::slice::from_raw_parts(frame.events_ptr, frame.events_len) }
        } else {
            &[]
        };

        if frame.kind == 0 {
            if is_important_packet(payload) {
                push_packet(out_packets, payload, events);
            } else if payload.len() == 1 && payload[0] == b'k' && !player.skip_keyframe {
                if recent_k.len() >= 3 {
                    recent_k.remove(0);
                }
                recent_k.push((vec![b'k'], events.to_vec()));
            }
        } else if frame.kind == 1 {
            let synth_events = build_synthetic_k(payload, frame.delta_time);
            if recent_k.len() >= 3 {
                recent_k.remove(0);
            }
            recent_k.push((vec![b'k'], synth_events));
        }

        cursor += 1;
    }

    for (pkt_payload, pkt_events) in &recent_k {
        push_packet(out_packets, pkt_payload, pkt_events);
    }

    player.current_time = target_time;
    player.current_frame_idx = cursor;
}

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::RustVec;

/// 40-byte decoded demo event element referenced by `DemoFrame::events_ptr`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DemoEvent {
    pub raw: [u8; 40],
}
const _: () = assert!(core::mem::size_of::<DemoEvent>() == 40);

/// Recovered `DemoFrame` (`kr-protocol::demo`, kind: `struct`, confidence: `offset-inferred`, size: 72 bytes).
/// Source: linux-x64 ELF sub_B7E0E0 (crates/kr-protocol/src/demo.rs:484)
/// Notes: 72-byte demo timeline frame record indexed as frames.ptr + 72 * idx in sub_B7E0E0; kind 0=raw, 1=delta, 2=keyframe
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DemoFrame {
    pub kind: u64, // +0x0 (0)
    pub payload_cap: usize, // +0x8 (8)
    pub payload_ptr: *const u8, // +0x10 (16)
    pub payload_len: usize, // +0x18 (24)
    pub events_cap: usize, // +0x20 (32)
    pub events_ptr: *const DemoEvent, // +0x28 (40)
    pub events_len: usize, // +0x30 (48)
    pub timestamp: f64, // +0x38 (56)
    pub delta_time: f64, // +0x40 (64)
}
const _: () = assert!(core::mem::size_of::<DemoFrame>() == 24 + core::mem::size_of::<usize>() * 6);

/// Recovered `DemoOutputPacket` (`kr-protocol::demo`, kind: `struct`, confidence: `offset-inferred`, size: 48 bytes).
/// Source: linux-x64 ELF sub_B7E0E0 (crates/kr-protocol/src/demo.rs:484)
/// Notes: 48-byte output packet appended to out_packets (a3) in sub_B7E0E0; each DemoEvent is 40 bytes
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DemoOutputPacket {
    pub data: RustVec, // +0x0 (0) | Rust type: Vec<u8>
    pub events: RustVec, // +0x18 (24) | Rust type: Vec<DemoEvent>
}
const _: () = assert!(core::mem::size_of::<DemoOutputPacket>() == core::mem::size_of::<usize>() * 6);

/// Recovered `DemoPlayer` (`kr-protocol::demo`, kind: `struct`, confidence: `offset-inferred`, size: 304 bytes).
/// Source: linux-x64 ELF sub_B7E0E0 (crates/kr-protocol/src/demo.rs:484)
/// Notes: First argument (a1) to sub_B7E0E0; fields outside listed offsets are unreferenced in sub_B7E0E0
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DemoPlayer {
    pub _pad_0: [u8; 112], // +0x0
    pub frames_cap: usize, // +0x70 (112)
    pub frames_ptr: *mut DemoFrame, // +0x78 (120)
    pub frames_len: usize, // +0x80 (128)
    pub _pad_1: [u8; 32], // +0x88
    pub roster_ptr: *const u8, // +0xa8 (168)
    pub roster_len: usize, // +0xb0 (176)
    pub _pad_2: [u8; 24], // +0xb8
    pub skip_keyframe: bool, // +0xd0 (208)
    pub _pad_3: [u8; 71], // +0xd1
    pub current_time: f64, // +0x118 (280)
    pub _pad_4: [u8; 8], // +0x120
    pub current_frame_idx: usize, // +0x128 (296)
}
const _: () = assert!(core::mem::size_of::<DemoPlayer>() == 272 + core::mem::size_of::<usize>() * 4);

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=1130 | chunks=29
#[allow(dead_code)]
struct Locals605AE0 {
    a1: i64,
    a2: i64,
    a3: i32,
    a4: i64,
    a5: i64,
    a6: f64,
    dest: i64,
    desta: i64,
    destb: i64,
    destc: i64,
    i: i64,
    n: i64,
    p_src: i64,
    ptr: i64,
    s2: i64,
    s2b: f64,
    s2c: f64,
    s2d: f64,
    s2e: f64,
    s2f: f64,
    s2g: f64,
    size: f64,
    src: i128,
    v10: u64,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: bool,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: f64,
    v116: f64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: i64,
    v122: u64,
    v123: u64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i128,
    v134: i128,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: f64,
    v14: i64,
    v140: i128,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: f64,
    v145: i128,
    v146: i128,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: f64,
    v153: f64,
    v154: i64,
    v155: i32,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i32,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: f64,
    v17: i64,
    v170: u64,
    v171: f64,
    v172: i128,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i128,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i128,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: f64,
    v201: i64,
    v202: u64,
    v203: u64,
    v204: i128,
    v207: i32,
    v208: u64,
    v21: i64,
    v210: i64,
    v211: u64,
    v212: u64,
    v213: i64,
    v214: u64,
    v215: i64,
    v216: u8,
    v217: i64,
    v218: u64,
    v219: u64,
    v22: i64,
    v220: u64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: u64,
    v225: i64,
    v226: u64,
    v227: i64,
    v228: u64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: f64,
    v250: i64,
    v251: i64,
    v252: i128,
    v253: i128,
    v254: u64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: u64,
    v260: u64,
    v261: i64,
    v262: i64,
    v263: i32,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i128,
    v269: i64,
    v27: u64,
    v270: i64,
    v271: f64,
    v272: i64,
    v273: i64,
    v274: i8,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i32,
    v28: f64,
    v280: i64,
    v281: u64,
    v282: i64,
    v283: u64,
    v284: i128,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: u64,
    v29: i128,
    v290: i64,
    v291: u64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: u64,
    v297: u64,
    v298: i64,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i128,
    v307: i64,
    v308: i128,
    v309: i128,
    v31: i128,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i128,
    v315: i128,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v329: i128,
    v33: i64,
    v330: f64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i128,
    v335: i128,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i128,
    v342: f64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i128,
    v348: i128,
    v349: i64,
    v35: i64,
    v350: f64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v36: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: i64,
    v375: i8,
    v376: i64,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: u64,
    v382: i8,
    v383: f64,
    v384: i64,
    v385: f64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i128,
    v391: u64,
    v392: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: f64,
    v40: i64,
    v400: f64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v409: i64,
    v41: bool,
    v410: i64,
    v411: i8,
    v412: i64,
    v413: i64,
    v414: u64,
    v415: u64,
    v416: u64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: f64,
    v422: i64,
    v423: i64,
    v424: u64,
    v425: i64,
    v426: u64,
    v427: i64,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i128,
    v434: i64,
    v435: i64,
    v436: i128,
    v437: i64,
    v438: i128,
    v439: i64,
    v44: i64,
    v440: i128,
    v441: i64,
    v442: i128,
    v443: i64,
    v444: i128,
    v445: i64,
    v446: i128,
    v447: i128,
    v448: i8,
    v449: i64,
    v45: i64,
    v450: i128,
    v451: i64,
    v453: i64,
    v455: i64,
    v457: i128,
    v458: f64,
    v459: f64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i128,
    v465: i128,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i128,
    v47: i64,
    v470: i128,
    v471: i64,
    v472: i64,
    v473: i8,
    v474: f64,
    v475: i64,
    v476: u64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i64,
    v49: f64,
    v50: i64,
    v51: i64,
    v52: bool,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: f64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: f64,
    v64: u64,
    v65: u64,
    v66: i128,
    v67: i64,
    v68: i64,
    v69: i64,
    v70: f64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v82: i64,
    v84: i64,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: u64,
    v91: f64,
    v92: u64,
    v93: u32,
    v94: u64,
    v95: f64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part0(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // _BOOL8 s2a;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            l.v478 = l.a5;
            l.v477 = l.a4;
            l.v8 = l.a2;
            l.v479 = l.a1;
            return Some(if ((l.a2.wrapping_add(368_i64)) == -2_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(433);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v9 = (l.a2.wrapping_add(360_i64));
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v10 = ((l.v9.wrapping_add(16_i64)) as u64);
            return Some(if (_InterlockedCompareExchange(&[(l.v9.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 4 } else { 5 });
        }
        4 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = sub_220730(&[(0_i64.wrapping_add(16_i64))]);
            return Some(5);
        }
        5 => {
            let _ = ((l.v457 as i64), -9223372036854775803_i64);
            l.v6 = 9223372036854775807_i64;
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 6 } else { 11 });
        }
        6 => {
            l.v11 = (0_i64 != 0_i64);
            return Some(if ((l.v9.wrapping_add(20_i64)) == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(15);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v432 as i64), (l.v9.wrapping_add(16_i64)));
            let _ = (BYTE8(&[(l.v432 as i64)]), (l.v11 as i64));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(11);
        }
        11 => {
            l.v11 = ((if sub_220540(&[]) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v9.wrapping_add(20_i64)) != 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(10);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v458 = ((((((l.v458 as i64) >> 32) << 32) | (((l.a3 as i64) as u32) as i64))) as f64);
            // field: DemoFrame::payload_len (usize @ +24)
            l.v12 = ((l.v9.wrapping_add(24_i64)) as u64);
            // field: DemoFrame::events_cap (usize @ +32)
            l.v13 = (l.v9.wrapping_add(32_i64));
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v14 = (l.v9.wrapping_add(40_i64));
            // field: DemoFrame::events_len (usize @ +48)
            l.v15 = (l.v9.wrapping_add(48_i64));
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.v9.wrapping_add(24_i64)), 2_i64);
            return Some(if ((l.v12 as i64) == 2_i64) { 16 } else { 22 });
        }
        16 => {
            return Some(if ((!((l.v11 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 17 } else { 18 });
        }
        17 => {
            let _ = ((l.v9.wrapping_add(20_i64)), 1_i64);
            return Some(18);
        }
        18 => {
            l.a3 = ((((((l.a3 as i64) >> 8) << 8) | (((((l.v458 as i64) as u8) as i64) as u8) as i64))) as i32);
            return Some(if (_InterlockedExchange(&[(l.v10 as i64), 0_i64]) == 2_i64) { 19 } else { 20 });
        }
        19 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = syscall(&[0_i64, (l.v9.wrapping_add(16_i64)), 129_i64, 1_i64]);
            return Some(20);
        }
        20 => {
            return Some(433);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v398 = l.v14;
            l.v419 = l.v13;
            return Some(if ((!((l.v11 as i64) != 0_i64)) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (!(sub_220540(&[]) != 0_i64)))) { 23 } else { 24 });
        }
        23 => {
            let _ = ((l.v9.wrapping_add(20_i64)), 1_i64);
            return Some(24);
        }
        24 => {
            return Some(if (_InterlockedExchange(&[(l.v10 as i64), 0_i64]) != 2_i64) { 25 } else { 31 });
        }
        25 => {
            return Some(if ((l.v8.wrapping_add(368_i64)) != -1_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(35);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v414 = (-1_i64 as u64);
            return Some(43);
        }
        30 => {
            return Some(31);
        }
        31 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = syscall(&[0_i64, (l.v9.wrapping_add(16_i64)), 129_i64, 1_i64]);
            return Some(if ((l.v8.wrapping_add(368_i64)) == -1_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(29);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v10 = ((l.v8.wrapping_add(384_i64)) as u64);
            l.v414 = ((l.v10 as i64) as u64);
            return Some(if ((l.v10 as i64) != 0_i64) { 36 } else { 41 });
        }
        36 => {
            l.v16 = (l.v8.wrapping_add(376_i64));
            l.v17 = malloc(&[0_i64]);
            return Some(if (l.v17 == 0_i64) { 37 } else { 40 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(378);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part1(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b73790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d1aef5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v417 = l.v17;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(42);
        }
        41 => {
            l.v417 = (0_i64.wrapping_add(1_i64));
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if (_InterlockedDecrement64(&[(l.v8.wrapping_add(360_i64))]) == 0_i64) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_d1aef5(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(360_i64))]); 0_i64 })]);
            return Some(45);
        }
        45 => {
            return Some(if ((l.v8.wrapping_add(368_i64)) > 0_i64) { 46 } else { 47 });
        }
        46 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(376_i64))]); 0_i64 })]);
            return Some(47);
        }
        47 => {
            let _ = ((l.v8.wrapping_add(368_i64)), -2_i64);
            return Some(if (((l.v12 as i64) & 1_i64) != 0_i64) { 48 } else { 50 });
        }
        48 => {
            l.v18 = l.v398;
            l.v6 = l.v419;
            return Some(421);
        }
        49 => {
            return Some(50);
        }
        50 => {
            let _ = ((l.v475.wrapping_add(0_i64)), l.v398);
            let _ = ((l.v475.wrapping_add(1_i64)), l.v15);
            l.v476 = (0_i64 as u64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (l.v434, 0_i64);
            l.v435 = (0_i64.wrapping_add(1_i64));
            l.v436 = (0_i64 as i128);
            l.v437 = (0_i64.wrapping_add(1_i64));
            l.v438 = (0_i64 as i128);
            l.v439 = 0_i64;
            l.v440 = (0_i64 as i128);
            l.v441 = 0_i64;
            l.v448 = (0_i64 as i8);
            let _ = ((l.v432 as i64), 0_i64);
            l.v442 = (0_i64 as i128);
            l.v443 = 0_i64;
            l.v444 = (0_i64 as i128);
            l.v445 = 0_i64;
            l.v446 = (0_i64 as i128);
            l.v447 = (0_i64 as i128);
            l.v459 = (((0.0_f64).to_bits() as i64) as f64);
            l.v460 = 0_i64;
            l.v461 = 0_i64;
            return Some(if (l.v15 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            l.v20 = 0_i64;
            return Some(376);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v409 = 0_i64;
            l.v19 = -9223372036854775801_i64;
            l.v20 = 0_i64;
            l.v382 = (0_i64 as i8);
            return Some(54);
        }
        54 => {
            return Some(if true { 55 } else { 369 });
        }
        55 => {
            let _ = sub_b73790(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v468.wrapping_add(0_i64)) == -2_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(369);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v451 = (l.v470 as i64);
            l.v450 = ((l.v469 as i64) as i128);
            let _ = (l.v449, l.v468);
            return Some(if (((l.v468.wrapping_add(0_i64)) != l.v19) || (((l.v450 as i64).wrapping_add(1_i64)) == 0_i64)) { 59 } else { 61 });
        }
        59 => {
            return Some(365);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v12 = ((l.v450 as i64) as u64);
            return Some(if (((l.v450 as i64) != -1_i64) || (((l.v450 as i64).wrapping_add(24_i64)) != 4_i64)) { 62 } else { 99 });
        }
        62 => {
            l.v26 = (((l.v450 as i64) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v26 as i64) {
                0_i64 => 64, /* unrecovered variant at 0x605ae0 */
                _ => 95, /* unrecovered default arm at 0x605ae0 */
            });
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v28 = (((l.v450 as i64).wrapping_add(8_i64)) as f64);
            return Some(if (((l.v450 as i64).wrapping_add(1_i64)) != 1_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(81);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(97);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v28 = (((l.v450 as i64).wrapping_add(8_i64)) as f64);
            return Some(if (((l.v450 as i64).wrapping_add(1_i64)) != 1_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(81);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(97);
        }
        73 => {
            return Some(74);
        }
        74 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v27 = (((l.v450 as i64).wrapping_add(16_i64)) as u64);
            return Some(if (((l.v450 as i64).wrapping_add(8_i64)) != 0_i64) { 75 } else { 79 });
        }
        75 => {
            l.v28 = ((l.v27 as i64) as f64);
            return Some(if (((l.v450 as i64).wrapping_add(1_i64)) != 1_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(81);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(93);
        }
        79 => {
            l.v29 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v27 as i64), 0_i64]), 0_i64]) as i128);
            l.v28 = (((_mm_unpackhi_pd(&[(l.v29 as i64), (l.v29 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v29 as i64).wrapping_add(0_i64)))) as f64);
            return Some(if (((l.v450 as i64).wrapping_add(1_i64)) != 1_i64) { 80 } else { 92 });
        }
        _ => None,
    }
}

// split-helper 3/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part2(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ac1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b73790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if (((l.v450 as i64).wrapping_add(40_i64)) == -9223372036854775802_i64) { 82 } else { 90 });
        }
        82 => {
            l.v421 = ((l.v28 as i64) as f64);
            // field: DemoFrame::timestamp (f64 @ +56)
            let _ = (l.v462, ((l.v450 as i64).wrapping_add(56_i64)));
            let _ = ((l.v462.wrapping_add(2_i64)), 0_i64);
            let _ = sub_b73790(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.src as i64) == -2_i64) { 83 } else { 86 });
        }
        83 => {
            return Some(if ((((l.src as i64).wrapping_add(1_i64)) <= 1_i64) && (((((l.v465 as i64) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && (((l.v465 as i64) & 3_i64) != 0_i64))) { 84 } else { 85 });
        }
        84 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(85);
        }
        85 => {
            return Some(89);
        }
        86 => {
            let _ = ((l.v470 as i64), l.v466);
            l.v469 = ((l.v465 as i64) as i128);
            let _ = (l.v468, (l.src as i64));
            return Some(if (l.v20 == (l.v459 as i64)) { 87 } else { 88 });
        }
        87 => {
            let _ = sub_1ac1c0(&[0_i64]);
            l.v409 = l.v460;
            return Some(88);
        }
        88 => {
            l.v30 = (48_i64.wrapping_mul(l.v20));
            let _ = ((l.v409.wrapping_add(l.v30)), (l.v421 as i64));
            l.v31 = ((l.v469 as i64) as i128);
            let _ = ((l.v409.wrapping_add((l.v30.wrapping_add(8_i64)))), l.v468);
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.v409.wrapping_add((l.v30.wrapping_add(24_i64)))), (l.v31 as i64));
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            let _ = ((l.v409.wrapping_add((l.v30.wrapping_add(40_i64)))), (l.v470 as i64));
            l.v461 = 0_i64;
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(365);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(97);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(97);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(365);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if ((((l.v450 as i64).wrapping_add(16_i64)) != 1869440356_i64) || (((l.v450 as i64).wrapping_add(1_i64)) == 1_i64)) { 100 } else { 102 });
        }
        100 => {
            return Some(365);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v374 = l.v19;
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v32 = ((l.v450 as i64).wrapping_add(40_i64));
            return Some(if (l.v32 != -9223372036854775800_i64) { 103 } else { 108 });
        }
        103 => {
            l.v34 = 4_i64;
            return Some(if (((l.v382 as i64) & 1_i64) == 0_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(142);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(143);
        }
        107 => {
            return Some(108);
        }
        108 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v33 = ((l.v450 as i64).wrapping_add(64_i64));
            return Some(if (l.v33 == 0_i64) { 109 } else { 114 });
        }
        109 => {
            l.v34 = 4_i64;
            return Some(if (((l.v382 as i64) & 1_i64) == 0_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(142);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(364);
        }
        113 => {
            return Some(114);
        }
        114 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v19 = ((l.v450 as i64).wrapping_add(56_i64));
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v422 = ((l.v450 as i64).wrapping_add(64_i64));
            l.v6 = (80_i64.wrapping_mul(l.v33));
            l.v10 = (0_i64 as u64);
            return Some(115);
        }
        115 => {
            return Some(if (((l.v19.wrapping_add((l.v10 as i64))) == -1_i64) && (((l.v19.wrapping_add(((l.v10 as i64).wrapping_add(24_i64)))) == 6_i64) && (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v19.wrapping_add(((l.v10 as i64).wrapping_add(16_i64))))]); 0_i64 }), 0_i64, 0_i64]) == 0_i64))) { 116 } else { 127 });
        }
        116 => {
            l.v15 = (0_i64.wrapping_add(2_i64));
            l.v344 = malloc(&[0_i64]);
            return Some(if (l.v344 != 0_i64) { 117 } else { 122 });
        }
        117 => {
            l.v18 = l.v344;
            let _ = qmemcpy(&[l.v344, ("not a v4 demo (v3 single document)".as_ptr() as i64), 34_i64]);
            let _ = sub_b749a0(&[0_i64]);
            l.v72 = l.v460;
            return Some(if (l.v20 == 0_i64) { 118 } else { 120 });
        }
        118 => {
            return Some(382);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part3(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        120 => {
            return Some(652);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(124);
        }
        124 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(125);
        }
        125 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(257);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v10 = ((l.v10 as i64).wrapping_add(80_i64) as u64);
            return Some(if (l.v6 != (l.v10 as i64)) { 115 } else { 128 });
        }
        128 => {
            l.v35 = l.v422;
            return Some(if (((l.v382 as i64) & 1_i64) != 0_i64) { 129 } else { 131 });
        }
        129 => {
            return Some(145);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(if ((l.v19 != -1_i64) || (((l.v19.wrapping_add(24_i64)) != 1_i64) || ((l.v19.wrapping_add(16_i64)) != 118_i64))) { 133 } else { 137 });
        }
        133 => {
            l.v19 = (l.v19 as i64).wrapping_add(80_i64);
            l.v6 = (l.v6 as i64).wrapping_sub(80_i64);
            return Some(if (l.v6 == 0_i64) { 134 } else { 136 });
        }
        134 => {
            l.v34 = 4_i64;
            return Some(142);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(132);
        }
        137 => {
            l.v34 = 4_i64;
            return Some(if ((l.v19.wrapping_add(40_i64)) == -9223372036854775806_i64) { 138 } else { 141 });
        }
        138 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v34 = (l.v19.wrapping_add(56_i64));
            return Some(if (((l.v19.wrapping_add(48_i64)) == 0_i64) && (l.v34 < 0_i64)) { 139 } else { 140 });
        }
        139 => {
            l.v34 = 4_i64;
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(142);
        }
        142 => {
            let _ = (((l.v446 as i64).wrapping_add(1_i64)), l.v34);
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v32 = ((l.v12 as i64).wrapping_add(40_i64));
            return Some(143);
        }
        143 => {
            return Some(if (l.v32 == -9223372036854775800_i64) { 144 } else { 363 });
        }
        144 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v19 = ((l.v12 as i64).wrapping_add(56_i64));
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v35 = ((l.v12 as i64).wrapping_add(64_i64));
            return Some(145);
        }
        145 => {
            l.v382 = (1_i64 as i8);
            return Some(if (l.v35 == 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(274);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v36 = (80_i64.wrapping_mul(l.v35));
            return Some(149);
        }
        149 => {
            return Some(if ((l.v19 != -1_i64) || (((l.v19.wrapping_add(24_i64)) != 4_i64) || ((l.v19.wrapping_add(16_i64)) != 1635018093_i64))) { 150 } else { 154 });
        }
        150 => {
            l.v19 = (l.v19 as i64).wrapping_add(80_i64);
            l.v36 = (l.v36 as i64).wrapping_sub(80_i64);
            return Some(if (l.v36 == 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(274);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(149);
        }
        154 => {
            return Some(if ((l.v434.wrapping_add(0_i64)) == 0_i64) { 155 } else { 259 });
        }
        155 => {
            l.v37 = -1_i64;
            return Some(if ((l.v19.wrapping_add(40_i64)) != -9223372036854775800_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(169);
        }
        157 => {
            return Some(158);
        }
        158 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v38 = (l.v19.wrapping_add(64_i64));
            return Some(if (l.v38 == 0_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(169);
        }
        _ => None,
    }
}

// split-helper 5/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part4(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            let _ = ((l.v39 as i64), (l.v19.wrapping_add(56_i64)));
            l.v40 = (80_i64.wrapping_mul(l.v38));
            l.v24 = 7306086830756946279_i64;
            return Some(162);
        }
        162 => {
            return Some(if (((l.v39 as i64) != -1_i64) || ((((l.v39 as i64).wrapping_add(24_i64)) != 8_i64) || (((l.v39 as i64).wrapping_add(16_i64)) != 7306086830756946279_i64))) { 163 } else { 167 });
        }
        163 => {
            let _ = ((l.v39 as i64), ((l.v39 as i64).wrapping_add(80_i64)));
            l.v40 = (l.v40 as i64).wrapping_sub(80_i64);
            return Some(if (l.v40 == 0_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(169);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(162);
        }
        167 => {
            return Some(if (((l.v39 as i64).wrapping_add(40_i64)) != -1_i64) { 168 } else { 247 });
        }
        168 => {
            return Some(169);
        }
        169 => {
            l.v41 = ((if (l.v37 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v37 == -1_i64) { 170 } else { 171 });
        }
        170 => {
            l.v37 = 0_i64;
            return Some(171);
        }
        171 => {
            l.v42 = l.dest;
            return Some(if ((l.v41 as i64) != 0_i64) { 172 } else { 173 });
        }
        172 => {
            l.v42 = (0_i64.wrapping_add(1_i64));
            return Some(173);
        }
        173 => {
            l.v43 = l.n;
            return Some(if ((l.v41 as i64) != 0_i64) { 174 } else { 175 });
        }
        174 => {
            l.v43 = 0_i64;
            return Some(175);
        }
        175 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 176 } else { 177 });
        }
        176 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(177);
        }
        177 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v37);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v42);
            let _ = ((l.v434.wrapping_add(0_i64)), l.v43);
            l.v423 = -1_i64;
            return Some(if ((l.v19.wrapping_add(40_i64)) != -9223372036854775800_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(191);
        }
        179 => {
            return Some(180);
        }
        180 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v44 = (l.v19.wrapping_add(64_i64));
            return Some(if (l.v44 == 0_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(191);
        }
        182 => {
            return Some(183);
        }
        183 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v45 = (l.v19.wrapping_add(56_i64));
            l.v46 = (80_i64.wrapping_mul(l.v44));
            return Some(184);
        }
        184 => {
            return Some(if ((l.v45 != -1_i64) || (((l.v45.wrapping_add(24_i64)) != 3_i64) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v45.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64))) { 185 } else { 189 });
        }
        185 => {
            l.v45 = (l.v45 as i64).wrapping_add(80_i64);
            l.v46 = (l.v46 as i64).wrapping_sub(80_i64);
            return Some(if (l.v46 == 0_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(191);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(184);
        }
        189 => {
            return Some(if ((l.v45.wrapping_add(40_i64)) != -1_i64) { 190 } else { 235 });
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v47 = l.v423;
            return Some(if (l.v423 == -1_i64) { 192 } else { 193 });
        }
        192 => {
            l.v47 = 0_i64;
            return Some(193);
        }
        193 => {
            l.v48 = l.v378;
            return Some(if (l.v423 == -1_i64) { 194 } else { 195 });
        }
        194 => {
            l.v48 = (0_i64.wrapping_add(1_i64));
            return Some(195);
        }
        195 => {
            l.v49 = ((l.size as i64) as f64);
            return Some(if (l.v423 == -1_i64) { 196 } else { 197 });
        }
        196 => {
            l.v49 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(197);
        }
        197 => {
            return Some(if ((l.v434.wrapping_add(1_i64)) != 0_i64) { 198 } else { 199 });
        }
        198 => {
            let _ = free(&[0_i64]);
            return Some(199);
        }
        199 => {
            let _ = ((l.v434.wrapping_add(1_i64)), l.v47);
            l.v435 = l.v48;
            let _ = ((l.v436 as i64), (l.v49 as i64));
            l.v12 = (-1_i64 as u64);
            return Some(if ((l.v19.wrapping_add(40_i64)) != -9223372036854775800_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part5(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(213);
        }
        201 => {
            return Some(202);
        }
        202 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v50 = (l.v19.wrapping_add(64_i64));
            return Some(if (l.v50 == 0_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(213);
        }
        204 => {
            return Some(205);
        }
        205 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            let _ = ((l.v39 as i64), (l.v19.wrapping_add(56_i64)));
            l.v51 = (80_i64.wrapping_mul(l.v50));
            return Some(206);
        }
        206 => {
            return Some(if (((l.v39 as i64) != -1_i64) || ((((l.v39 as i64).wrapping_add(24_i64)) != 4_i64) || (((l.v39 as i64).wrapping_add(16_i64)) != 1701080941_i64))) { 207 } else { 211 });
        }
        207 => {
            let _ = ((l.v39 as i64), ((l.v39 as i64).wrapping_add(80_i64)));
            l.v51 = (l.v51 as i64).wrapping_sub(80_i64);
            return Some(if (l.v51 == 0_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(213);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(206);
        }
        211 => {
            return Some(if (((l.v39 as i64).wrapping_add(40_i64)) != -1_i64) { 212 } else { 223 });
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v52 = ((if ((l.v12 as i64) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v12 as i64) == -1_i64) { 214 } else { 215 });
        }
        214 => {
            l.v12 = (0_i64 as u64);
            return Some(215);
        }
        215 => {
            l.v10 = (l.v402 as u64);
            return Some(if ((l.v52 as i64) != 0_i64) { 216 } else { 217 });
        }
        216 => {
            l.v10 = (1_i64 as u64);
            return Some(217);
        }
        217 => {
            l.v53 = l.v351;
            return Some(if ((l.v52 as i64) != 0_i64) { 218 } else { 219 });
        }
        218 => {
            l.v53 = 0_i64;
            return Some(219);
        }
        219 => {
            return Some(if (((l.v436 as i64).wrapping_add(1_i64)) != 0_i64) { 220 } else { 221 });
        }
        220 => {
            let _ = free(&[0_i64]);
            return Some(221);
        }
        221 => {
            let _ = (((l.v436 as i64).wrapping_add(1_i64)), (l.v12 as i64));
            l.v437 = (l.v10 as i64);
            let _ = ((l.v438 as i64), l.v53);
            return Some(260);
        }
        222 => {
            return Some(223);
        }
        223 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            let _ = (((l.v39 as i64).wrapping_add(1_i64)), ((l.v39 as i64).wrapping_add(64_i64)));
            l.v351 = ((l.v39 as i64).wrapping_add(1_i64));
            return Some(if ((l.v39 as i64) >= 0_i64) { 224 } else { 233 });
        }
        224 => {
            return Some(if (((l.v39 as i64).wrapping_add(1_i64)) == 0_i64) { 225 } else { 227 });
        }
        225 => {
            l.v402 = (0_i64.wrapping_add(1_i64));
            l.v351 = 0_i64;
            l.v12 = (0_i64 as u64);
            return Some(213);
        }
        226 => {
            return Some(227);
        }
        227 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v12 = (((l.v39 as i64).wrapping_add(56_i64)) as u64);
            l.v402 = sub_308640(&[({ let _ = (0_i64, [((l.v39 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(if (l.v402 != 0_i64) { 228 } else { 230 });
        }
        228 => {
            l.v69 = (l.v12 as i64);
            l.v12 = (l.v351 as u64);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(213);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1127);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v39 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            return Some(235);
        }
        235 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v68 = (l.v45.wrapping_add(64_i64));
            l.size = (l.v68 as f64);
            return Some(if (l.v68 < 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(234);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(if (l.v68 == ((0.0_f64).to_bits() as i64)) { 239 } else { 241 });
        }
        239 => {
            l.v378 = (0_i64.wrapping_add(1_i64));
            l.size = (((0.0_f64).to_bits() as i64) as f64);
            l.v423 = 0_i64;
            return Some(191);
        }
        _ => None,
    }
}

// split-helper 7/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part6(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v12 = ((l.v45.wrapping_add(56_i64)) as u64);
            l.v378 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v378 != 0_i64) { 242 } else { 244 });
        }
        242 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v423 = (l.size as i64);
            return Some(191);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(231);
        }
        246 => {
            return Some(247);
        }
        247 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            let _ = (((l.v39 as i64).wrapping_add(1_i64)), ((l.v39 as i64).wrapping_add(64_i64)));
            l.n = ((l.v39 as i64).wrapping_add(1_i64));
            return Some(if ((l.v39 as i64) < 0_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(234);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(if (((l.v39 as i64).wrapping_add(1_i64)) == 0_i64) { 251 } else { 253 });
        }
        251 => {
            l.dest = (0_i64.wrapping_add(1_i64));
            l.n = 0_i64;
            l.v37 = 0_i64;
            return Some(169);
        }
        252 => {
            return Some(253);
        }
        253 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v12 = (((l.v39 as i64).wrapping_add(56_i64)) as u64);
            l.dest = sub_308640(&[({ let _ = (0_i64, [((l.v39 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(if (l.dest != 0_i64) { 254 } else { 256 });
        }
        254 => {
            l.v67 = (l.v12 as i64);
            l.v37 = l.n;
            let _ = memcpy(&[l.dest, 0_i64, l.n]);
            return Some(169);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(245);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(if ((l.v19.wrapping_add(40_i64)) != -9223372036854775800_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(274);
        }
        262 => {
            return Some(263);
        }
        263 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v54 = (l.v19.wrapping_add(64_i64));
            return Some(if (l.v54 == 0_i64) { 264 } else { 266 });
        }
        264 => {
            return Some(274);
        }
        265 => {
            return Some(266);
        }
        266 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v12 = ((l.v19.wrapping_add(56_i64)) as u64);
            l.v55 = (80_i64.wrapping_mul(l.v54));
            return Some(267);
        }
        267 => {
            return Some(if (((l.v12 as i64) != -1_i64) || ((((l.v12 as i64).wrapping_add(24_i64)) != 5_i64) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v12 as i64).wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64))) { 268 } else { 272 });
        }
        268 => {
            l.v12 = ((l.v12 as i64).wrapping_add(80_i64) as u64);
            l.v55 = (l.v55 as i64).wrapping_sub(80_i64);
            return Some(if (l.v55 == 0_i64) { 269 } else { 271 });
        }
        269 => {
            return Some(274);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(267);
        }
        272 => {
            return Some(if ((((l.v12 as i64).wrapping_add(40_i64)) != l.v374) || (({ l.v56 = ((l.v12 as i64).wrapping_add(64_i64)); (l.v56 as i64) }) == 0_i64)) { 273 } else { 276 });
        }
        273 => {
            return Some(274);
        }
        274 => {
            l.v19 = l.v374;
            return Some(365);
        }
        275 => {
            return Some(276);
        }
        276 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v10 = (((l.v12 as i64).wrapping_add(56_i64)) as u64);
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v424 = (((l.v10 as i64).wrapping_add((40_i64.wrapping_mul(l.v56)))) as u64);
            l.v386 = (l.v440 as i64);
            l.v371 = (56_i64.wrapping_mul((l.v440 as i64)));
            return Some(277);
        }
        277 => {
            l.v367 = l.v439;
            return Some(278);
        }
        278 => {
            return Some(if true { 279 } else { 362 });
        }
        279 => {
            l.v19 = (l.v10 as i64);
            l.v10 = ((l.v10 as i64).wrapping_add(40_i64) as u64);
            return Some(if (l.v19 == -9223372036854775800_i64) { 280 } else { 357 });
        }
        _ => None,
    }
}

// split-helper 8/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part7(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            // field: DemoFrame::payload_len (usize @ +24)
            l.v57 = (l.v19.wrapping_add(24_i64));
            return Some(if (l.v57 != 0_i64) { 281 } else { 356 });
        }
        281 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v58 = ((l.v19.wrapping_add(16_i64)) as f64);
            l.v12 = ((80_i64.wrapping_mul(l.v57)) as u64);
            l.v353 = (80_i64.wrapping_mul(l.v57));
            l.v400 = ((l.v58 as i64) as f64);
            return Some(282);
        }
        282 => {
            return Some(if (((l.v58 as i64) != -1_i64) || ((((l.v58 as i64).wrapping_add(24_i64)) != 5_i64) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v58 as i64).wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64))) { 283 } else { 287 });
        }
        283 => {
            let _ = ((l.v58 as i64), 80_i64);
            l.v12 = ((l.v12 as i64).wrapping_sub(80_i64) as u64);
            return Some(if ((l.v12 as i64) == 0_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(358);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(282);
        }
        287 => {
            return Some(if (((l.v58 as i64).wrapping_add(40_i64)) == -1_i64) { 288 } else { 355 });
        }
        288 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.s2 = ((l.v58 as i64).wrapping_add(56_i64));
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v6 = ((l.v58 as i64).wrapping_add(64_i64));
            return Some(if (l.v386 == 0_i64) { 289 } else { 348 });
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(if (l.v6 < 0_i64) { 291 } else { 293 });
        }
        291 => {
            return Some(234);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(if (l.v6 == 0_i64) { 294 } else { 296 });
        }
        294 => {
            l.v353 = (l.v353 as i64).wrapping_add((l.v400 as i64));
            l.v12 = (1_i64 as u64);
            return Some(307);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v59 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v59 == 0_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(125);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v12 = (l.v59 as u64);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v19 != -9223372036854775800_i64) || (({ l.v60 = (l.v19.wrapping_add(24_i64)); (l.v60 as i64) }) == 0_i64)) { 300 } else { 306 });
        }
        300 => {
            let _ = (0_i64, 0_i64);
            return Some(301);
        }
        301 => {
            l.v61 = 0_i64;
            return Some(if (l.v386 == ((l.v438 as i64).wrapping_add(1_i64))) { 302 } else { 304 });
        }
        302 => {
            return Some(341);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(343);
        }
        305 => {
            return Some(306);
        }
        306 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v400 = ((l.v19.wrapping_add(16_i64)) as f64);
            l.v353 = ((l.v400 as i64).wrapping_add((80_i64.wrapping_mul(l.v60))));
            return Some(307);
        }
        307 => {
            l.v63 = ((l.v400 as i64) as f64);
            return Some(308);
        }
        308 => {
            return Some(if (((l.v63 as i64) != -1_i64) || ((((l.v63 as i64).wrapping_add(24_i64)) != 10_i64) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v63 as i64).wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64))) { 309 } else { 313 });
        }
        309 => {
            let _ = ((l.v63 as i64), 80_i64);
            return Some(if ((l.v63 as i64) == l.v353) { 310 } else { 312 });
        }
        310 => {
            return Some(315);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(308);
        }
        313 => {
            return Some(if (((l.v63 as i64).wrapping_add(40_i64)) != -9223372036854775806_i64) { 314 } else { 317 });
        }
        314 => {
            return Some(315);
        }
        315 => {
            let _ = (0_i64, 0_i64);
            return Some(320);
        }
        316 => {
            return Some(317);
        }
        317 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v428 = ((l.v63 as i64).wrapping_add(56_i64));
            let _ = (0_i64, 1_i64);
            return Some(if (((l.v63 as i64).wrapping_add(48_i64)) == 0_i64) { 318 } else { 319 });
        }
        318 => {
            let _ = (0_i64, (if (l.v428 >= 0_i64) { 1_i64 } else { 0_i64 }));
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part8(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ac150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(if (((l.v400 as i64) != -1_i64) || ((((l.v400 as i64).wrapping_add(24_i64)) != 8_i64) || (((l.v400 as i64).wrapping_add(16_i64)) != 8308424866645042799_i64))) { 322 } else { 326 });
        }
        322 => {
            let _ = ((l.v400 as i64), 80_i64);
            return Some(if ((l.v400 as i64) == l.v353) { 323 } else { 325 });
        }
        323 => {
            return Some(301);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(321);
        }
        326 => {
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v64 = ((((l.v400 as i64).wrapping_add(40_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v64 as i64) == 4_i64) { 327 } else { 329 });
        }
        327 => {
            // field: DemoFrame::events_len (usize @ +48)
            l.v400 = (((l.v400 as i64).wrapping_add(48_i64)) as f64);
            return Some(339);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(if ((l.v64 as i64) == 3_i64) { 330 } else { 332 });
        }
        330 => {
            // field: DemoFrame::events_len (usize @ +48)
            l.v400 = (((l.v400 as i64).wrapping_add(48_i64)) as f64);
            return Some(339);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(if ((l.v64 as i64) != 2_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(301);
        }
        334 => {
            return Some(335);
        }
        335 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v65 = (((l.v400 as i64).wrapping_add(56_i64)) as u64);
            return Some(if (((l.v400 as i64).wrapping_add(48_i64)) != 0_i64) { 336 } else { 337 });
        }
        336 => {
            l.v400 = ((l.v65 as i64) as f64);
            return Some(338);
        }
        337 => {
            l.v66 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v65 as i64), 0_i64]), 0_i64]) as i128);
            l.v400 = (((_mm_unpackhi_pd(&[(l.v66 as i64), (l.v66 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v66 as i64).wrapping_add(0_i64)))) as f64);
            return Some(338);
        }
        338 => {
            return Some(339);
        }
        339 => {
            l.v61 = 1_i64;
            return Some(if (l.v386 == ((l.v438 as i64).wrapping_add(1_i64))) { 340 } else { 342 });
        }
        340 => {
            return Some(341);
        }
        341 => {
            let _ = sub_1ac150(&[(0_i64.wrapping_add(8_i64))]);
            l.v367 = l.v439;
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v62 = (56_i64.wrapping_mul(l.v386));
            let _ = ((l.v367.wrapping_add(l.v62)), 0_i64);
            let _ = ((l.v367.wrapping_add((l.v62.wrapping_add(8_i64)))), l.v428);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v367.wrapping_add((l.v62.wrapping_add(16_i64)))), l.v61);
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.v367.wrapping_add((l.v62.wrapping_add(24_i64)))), (l.v400 as i64));
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v367.wrapping_add((l.v62.wrapping_add(32_i64)))), l.v6);
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            let _ = ((l.v367.wrapping_add((l.v62.wrapping_add(40_i64)))), (l.v12 as i64));
            // field: DemoFrame::events_len (usize @ +48)
            let _ = ((l.v367.wrapping_add((l.v62.wrapping_add(48_i64)))), l.v6);
            l.v386 = (l.v386.wrapping_add(1_i64));
            let _ = ((l.v440 as i64), l.v386);
            l.v371 = (l.v371 as i64).wrapping_add(56_i64);
            return Some(if ((l.v10 as i64) == (l.v424 as i64)) { 344 } else { 346 });
        }
        344 => {
            return Some(274);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(277);
        }
        347 => {
            return Some(348);
        }
        348 => {
            l.v12 = (0_i64 as u64);
            return Some(349);
        }
        349 => {
            return Some(if (((l.v367.wrapping_add(((l.v12 as i64).wrapping_add(48_i64)))) != l.v6) || (bcmp(&[(0_i64.wrapping_add(((l.v12 as i64).wrapping_add(40_i64)))), l.s2, 0_i64]) != 0_i64)) { 350 } else { 354 });
        }
        350 => {
            l.v12 = ((l.v12 as i64).wrapping_add(56_i64) as u64);
            return Some(if (l.v371 == (l.v12 as i64)) { 351 } else { 353 });
        }
        351 => {
            return Some(290);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(349);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(if ((l.v10 as i64) == (l.v424 as i64)) { 359 } else { 361 });
        }
        359 => {
            return Some(274);
        }
        _ => None,
    }
}

// split-helper 10/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part9(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(278);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(364);
        }
        364 => {
            l.v382 = (1_i64 as i8);
            l.v19 = l.v374;
            return Some(365);
        }
        365 => {
            let _ = sub_b749a0(&[0_i64]);
            return Some(if ((l.v476 as i64) >= l.v15) { 366 } else { 368 });
        }
        366 => {
            return Some(374);
        }
        367 => {
            return Some(368);
        }
        368 => {
            return Some(54);
        }
        369 => {
            l.v22 = (l.v468.wrapping_add(1_i64));
            return Some(if ((l.v468.wrapping_add(1_i64)) <= (0_i64.wrapping_add(1_i64))) { 370 } else { 373 });
        }
        370 => {
            l.v22 = ((l.v469 as i64) & 3_i64);
            l.v21 = (l.v22.wrapping_sub(2_i64));
            return Some(if ((l.v21 >= 2_i64) && (((l.v469 as i64) & 3_i64) != 0_i64)) { 371 } else { 372 });
        }
        371 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(if (((l.v382 as i64) & 1_i64) == 0_i64) { 375 } else { 656 });
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v15 = (0_i64.wrapping_add(1_i64));
            l.v71 = malloc(&[0_i64]);
            return Some(if (l.v71 == 0_i64) { 377 } else { 380 });
        }
        377 => {
            return Some(378);
        }
        378 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(379);
        }
        379 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(380);
        }
        380 => {
            l.v18 = l.v71;
            let _ = qmemcpy(&[l.v71, ("not a demo".as_ptr() as i64), 10_i64]);
            l.v72 = l.v460;
            return Some(if (l.v20 == 0_i64) { 381 } else { 651 });
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(if ((l.v459 as i64) != ((0.0_f64).to_bits() as i64)) { 383 } else { 384 });
        }
        383 => {
            let _ = free(&[0_i64]);
            return Some(384);
        }
        384 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 385 } else { 386 });
        }
        385 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(386);
        }
        386 => {
            return Some(if ((l.v434.wrapping_add(1_i64)) != 0_i64) { 387 } else { 388 });
        }
        387 => {
            let _ = free(&[0_i64]);
            return Some(388);
        }
        388 => {
            return Some(if (((l.v436 as i64).wrapping_add(1_i64)) != 0_i64) { 389 } else { 390 });
        }
        389 => {
            let _ = free(&[0_i64]);
            return Some(390);
        }
        390 => {
            l.v74 = l.v439;
            l.v75 = (l.v440 as i64);
            return Some(if ((l.v440 as i64) != 0_i64) { 391 } else { 396 });
        }
        391 => {
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v76 = (l.v439.wrapping_add(40_i64));
            return Some(392);
        }
        392 => {
            return Some(if ((l.v76.wrapping_sub(1_i64)) != 0_i64) { 393 } else { 394 });
        }
        393 => {
            let _ = free(&[0_i64]);
            return Some(394);
        }
        394 => {
            l.v76 = (l.v76 as i64).wrapping_add(7_i64);
            l.v75 = (l.v75 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v75 != 0_i64) { 392 } else { 395 });
        }
        395 => {
            return Some(396);
        }
        396 => {
            return Some(if (((l.v438 as i64).wrapping_add(1_i64)) != 0_i64) { 397 } else { 398 });
        }
        397 => {
            let _ = free(&[0_i64]);
            return Some(398);
        }
        398 => {
            l.v77 = l.v441;
            l.v78 = (l.v442 as i64);
            l.v8 = l.a2;
            return Some(if ((l.v442 as i64) != 0_i64) { 399 } else { 402 });
        }
        399 => {
            l.v79 = l.v441;
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part10(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_609e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7ea60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9dfe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = sub_b7ea60(&[0_i64]);
            l.v79 = (l.v79 as i64).wrapping_add(72_i64);
            l.v78 = (l.v78 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v78 != 0_i64) { 400 } else { 401 });
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(if (((l.v440 as i64).wrapping_add(1_i64)) != 0_i64) { 403 } else { 404 });
        }
        403 => {
            let _ = free(&[0_i64]);
            return Some(404);
        }
        404 => {
            return Some(if (((l.v442 as i64).wrapping_add(1_i64)) != 0_i64) { 405 } else { 406 });
        }
        405 => {
            let _ = free(&[0_i64]);
            return Some(406);
        }
        406 => {
            l.v80 = (0_i64.wrapping_add(2_i64));
            return Some(if (((l.v444 as i64).wrapping_add(1_i64)) != 0_i64) { 407 } else { 408 });
        }
        407 => {
            let _ = free(&[0_i64]);
            return Some(408);
        }
        408 => {
            l.v6 = l.v15;
            return Some(409);
        }
        409 => {
            return Some(if (l.v419 != 0_i64) { 410 } else { 411 });
        }
        410 => {
            let _ = free(&[0_i64]);
            return Some(411);
        }
        411 => {
            return Some(if (l.v80 != (0_i64.wrapping_add(2_i64))) { 412 } else { 420 });
        }
        412 => {
            let _ = ((l.v468.wrapping_add(0_i64)), l.v80);
            let _ = ((l.v468.wrapping_add(1_i64)), l.v6);
            let _ = ((l.v469 as i64), l.v18);
            let _ = (((l.v469 as i64).wrapping_add(1_i64)), l.v15);
            let _ = memcpy(&[0_i64, (l.src as i64), 0_i64]);
            return Some(if (0_i64 >= 3_i64) { 413 } else { 418 });
        }
        413 => {
            let _ = ((l.v475.wrapping_add(0_i64)), l.v471);
            l.v459 = (({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v474 as i64).wrapping_div(_d) } }) as f64);
            let _ = ((l.v462.wrapping_add(0_i64)), l.v472);
            let _ = ((l.v449.wrapping_add(0_i64)), (l.v473 as i64));
            let _ = ((l.v449.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v450 as i64), l.v475);
            let _ = (((l.v450 as i64).wrapping_add(1_i64)), 0_i64);
            l.v451 = (l.v459 as i64);
            let _ = (0_i64, 0_i64);
            l.v453 = l.v462;
            let _ = (0_i64, 0_i64);
            l.v455 = l.v468;
            let _ = (0_i64, 0_i64);
            l.v435 = (0_i64.wrapping_add(3_i64));
            let _ = ((l.v436 as i64), 0_i64);
            let _ = (((l.v436 as i64).wrapping_add(1_i64)), 18_i64);
            let _ = ((l.v438 as i64), 0_i64);
            let _ = (((l.v438 as i64).wrapping_add(1_i64)), l.v449);
            let _ = ((l.v432 as i64), 0_i64);
            let _ = (((l.v432 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v434.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v434.wrapping_add(1_i64)), (0_i64.wrapping_add(6_i64)));
            l.v437 = 442381631489_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 414 } else { 415 });
        }
        414 => {
            let _ = (0_i64, 0_i64);
            return Some(415);
        }
        415 => {
            l.v84 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 416 } else { 417 });
        }
        416 => {
            l.v84 = 0_i64;
            return Some(417);
        }
        417 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            l.v80 = (l.v468.wrapping_add(0_i64));
            l.v6 = (l.v468.wrapping_add(1_i64));
            return Some(418);
        }
        418 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_609e30(&[0_i64]);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v8.wrapping_add(216_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(232_i64)), l.v80);
            let _ = ((l.v8.wrapping_add(240_i64)), l.v6);
            let _ = ((l.v8.wrapping_add(248_i64)), 3_i64);
            let _ = ((l.v85 as i64), 0_i64);
            let _ = (((l.v85 as i64).wrapping_add(1_i64)), ((1.0_f64).to_bits() as i64));
            // field: DemoPlayer::current_time (f64 @ +280)
            let _ = ((l.v8.wrapping_add(280_i64)), (l.v85 as i64));
            // field: DemoPlayer::current_frame_idx (usize @ +296)
            let _ = ((l.v8.wrapping_add(296_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(302_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(392_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(400_i64)), 5_i64);
            return Some(430);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(421);
        }
        421 => {
            let _ = ((l.v468.wrapping_add(0_i64)), l.v6);
            let _ = ((l.v468.wrapping_add(1_i64)), l.v18);
            let _ = ((l.v469 as i64), l.v15);
            return Some(if (0_i64 > 1_i64) { 422 } else { 427 });
        }
        422 => {
            let _ = ((l.v449.wrapping_add(0_i64)), l.v468);
            let _ = ((l.v449.wrapping_add(1_i64)), 0_i64);
            l.v435 = (0_i64.wrapping_add(2_i64));
            let _ = ((l.v436 as i64), 0_i64);
            let _ = (((l.v436 as i64).wrapping_add(1_i64)), 18_i64);
            let _ = ((l.v438 as i64), 0_i64);
            let _ = (((l.v438 as i64).wrapping_add(1_i64)), l.v449);
            let _ = ((l.v432 as i64), 0_i64);
            let _ = (((l.v432 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v434.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v434.wrapping_add(1_i64)), (0_i64.wrapping_add(6_i64)));
            l.v437 = 463856467969_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 423 } else { 424 });
        }
        423 => {
            let _ = (0_i64, 0_i64);
            return Some(424);
        }
        424 => {
            l.v82 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 425 } else { 426 });
        }
        425 => {
            l.v82 = 0_i64;
            return Some(426);
        }
        426 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(427);
        }
        427 => {
            let _ = ((l.v8.wrapping_add(392_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(400_i64)), 5_i64);
            return Some(if ((l.v8.wrapping_add(312_i64)) != 0_i64) { 428 } else { 429 });
        }
        428 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(320_i64))]); 0_i64 })]);
            return Some(429);
        }
        429 => {
            let _ = ((l.v8.wrapping_add(328_i64)), (l.v469 as i64));
            let _ = ((l.v8.wrapping_add(312_i64)), l.v468);
            return Some(430);
        }
        430 => {
            l.a3 = ((((((l.a3 as i64) >> 8) << 8) | (((((l.v458 as i64) as u8) as i64) as u8) as i64))) as i32);
            return Some(if (((l.v414 as i64).wrapping_sub(1_i64)) <= -3_i64) { 431 } else { 432 });
        }
        431 => {
            let _ = free(&[0_i64]);
            return Some(432);
        }
        432 => {
            return Some(433);
        }
        433 => {
            l.v458 = (sub_b68380(&[]) as f64);
            let _ = qmemcpy(&[l.v462, (l.v8.wrapping_add(336_i64)), 0_i64]);
            let _ = ((l.v8.wrapping_add(336_i64)), 0_i64);
            let _ = ((l.v8.wrapping_add(344_i64)), 8_i64);
            let _ = ((l.v8.wrapping_add(352_i64)), 0_i64);
            return Some(if (l.v8 == 2_i64) { 434 } else { 458 });
        }
        434 => {
            l.v10 = ((l.v462.wrapping_add(2_i64)) as u64);
            l.v86 = (l.v462.wrapping_add(1_i64));
            return Some(if ((l.v462.wrapping_add(2_i64)) != 0_i64) { 435 } else { 444 });
        }
        435 => {
            return Some(436);
        }
        436 => {
            l.v87 = malloc(&[(0_i64.wrapping_mul((l.v10 as i64)))]);
            return Some(if (l.v87 != 0_i64) { 437 } else { 441 });
        }
        437 => {
            l.v88 = l.v87;
            l.v89 = 0_i64;
            l.v90 = ((l.v10 as i64) as u64);
            return Some(438);
        }
        438 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = sub_b9dfe0(&[0_i64, (0_i64.wrapping_add(((2_i64.wrapping_mul(l.v89)).wrapping_add(8_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(l.v89)).wrapping_add(16_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(l.v89)).wrapping_add(32_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(l.v89)).wrapping_add(40_i64)))), 0_i64]);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v88.wrapping_add((l.v89.wrapping_add(16_i64)))), (l.ptr.wrapping_add(0_i64)));
            let _ = ((l.v88.wrapping_add(l.v89)), (l.v432 as i64));
            l.v89 = (l.v89 as i64).wrapping_add(24_i64);
            l.v90 = (l.v90 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v90 as i64) != 0_i64) { 438 } else { 439 });
        }
        439 => {
            l.v8 = l.a2;
            return Some(446);
        }
        _ => None,
    }
}

// split-helper 12/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part11(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1ac1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_609f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7dd90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7ea60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul((l.v10 as i64)))]);
            return Some(442);
        }
        442 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(38);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v88 = 8_i64;
            return Some(446);
        }
        446 => {
            l.v340 = l.v479;
            let _ = (l.v479, (l.v10 as i64));
            let _ = ((l.v340.wrapping_add(1_i64)), l.v88);
            let _ = ((l.v340.wrapping_add(2_i64)), (l.v10 as i64));
            let _ = ((l.v8.wrapping_add(416_i64)), (l.v10 as i64));
            let _ = (((l.v341 as i64).wrapping_add(0_i64)), (sub_b68380(&[]).wrapping_sub((l.v458 as i64))));
            l.v342 = ((_mm_cmpunord_sd(&[(l.v341 as i64), (l.v341 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v8.wrapping_add(424_i64)), (((l.v342 as i64) & (l.v8.wrapping_add(424_i64))) | ((!(l.v342 as i64)) & fmax(&[(l.v8.wrapping_add(424_i64)), ((l.v341 as i64).wrapping_add(0_i64))]))));
            return Some(if (l.v8 != 2_i64) { 447 } else { 448 });
        }
        447 => {
            let _ = ((l.v8.wrapping_add(432_i64)), (((l.v341 as i64).wrapping_add(0_i64)).wrapping_add((l.v8.wrapping_add(432_i64)))));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(440_i64))]); 0_i64 });
            return Some(448);
        }
        448 => {
            return Some(if ((l.v10 as i64) != 0_i64) { 449 } else { 454 });
        }
        449 => {
            // field: DemoFrame::payload_len (usize @ +24)
            l.v343 = (l.v86.wrapping_add(24_i64));
            return Some(450);
        }
        450 => {
            return Some(if ((l.v343.wrapping_sub(3_i64)) != 0_i64) { 451 } else { 452 });
        }
        451 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v343.wrapping_sub(2_i64))]); 0_i64 })]);
            return Some(452);
        }
        452 => {
            let _ = sub_609f90(&[0_i64]);
            l.v343 = (l.v343 as i64).wrapping_add(6_i64);
            l.v10 = (l.v10 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v10 as i64) != 0_i64) { 450 } else { 453 });
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(if ((l.v462.wrapping_add(0_i64)) != 0_i64) { 455 } else { 456 });
        }
        455 => {
            let _ = free(&[0_i64]);
            return Some(456);
        }
        456 => {
            return None;
        }
        457 => {
            return Some(458);
        }
        458 => {
            l.v91 = (((l.a6 as i64).wrapping_sub((l.v8.wrapping_add(408_i64)))) as f64);
            let _ = ((l.v8.wrapping_add(408_i64)), (l.a6 as i64));
            let _ = ((l.src as i64), 0_i64);
            let _ = (((l.src as i64).wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v465 as i64), 0_i64);
            let _ = (BYTE8(&[(l.v465 as i64)]), 0_i64);
            l.v92 = ((l.v8.wrapping_add(248_i64)) as u64);
            return Some(if ((l.v92 as i64) <= 2_i64) { 459 } else { 551 });
        }
        459 => {
            l.v93 = ((l.v8.wrapping_add(272_i64)) as u32);
            return Some(if (((if ((l.v93 as i64) >= 2_i64) { 1_i64 } else { 0_i64 }) & (l.a3 as i64)) != 0_i64) { 460 } else { 533 });
        }
        460 => {
            return Some(if ((l.v92 as i64) != 0_i64) { 461 } else { 512 });
        }
        461 => {
            return Some(if ((l.v92 as i64) == 2_i64) { 462 } else { 482 });
        }
        462 => {
            l.v10 = ((l.v8.wrapping_add(256_i64)) as u64);
            // field: DemoPlayer::frames_len (usize @ +128)
            l.v94 = ((l.v8.wrapping_add(128_i64)) as u64);
            return Some(if ((l.v10 as i64) >= (l.v94 as i64)) { 463 } else { 465 });
        }
        463 => {
            return Some(379);
        }
        464 => {
            return Some(465);
        }
        465 => {
            l.v394 = (l.v8.wrapping_add(264_i64));
            // field: DemoPlayer::frames_ptr (*mut DemoFrame @ +120)
            let _ = sub_b7dd90(&[0_i64, (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(120_i64))]); 0_i64 }).wrapping_add((72_i64.wrapping_mul((l.v10 as i64)))))]);
            return Some(if ((l.v432 as i64) == 2_i64) { 466 } else { 479 });
        }
        466 => {
            l.v310 = ((l.v432 as i64).wrapping_add(1_i64));
            l.v311 = (l.ptr.wrapping_add(0_i64));
            l.v312 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_b7f3f0(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            let _ = sub_1ac1c0(&[0_i64]);
            l.v313 = ((l.src as i64).wrapping_add(1_i64));
            l.v314 = (l.v468 as i128);
            l.v315 = ((l.v469 as i64) as i128);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((((l.src as i64).wrapping_add(1_i64)).wrapping_add(32_i64)), (l.v470 as i64));
            let _ = ((l.v313.wrapping_add(1_i64)), (l.v315 as i64));
            let _ = (l.v313, (l.v314 as i64));
            let _ = ((l.v465 as i64), 1_i64);
            return Some(if (l.v312 != 0_i64) { 467 } else { 470 });
        }
        467 => {
            l.v316 = l.v311;
            return Some(468);
        }
        468 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v316 = (l.v316 as i64).wrapping_add(40_i64);
            l.v312 = (l.v312 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v312 != 0_i64) { 468 } else { 469 });
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(if (l.v310 != 0_i64) { 471 } else { 472 });
        }
        471 => {
            let _ = free(&[0_i64]);
            return Some(472);
        }
        472 => {
            l.v317 = (l.v434.wrapping_add(1_i64));
            l.v318 = l.v435;
            l.v8 = l.a2;
            return Some(if (l.v435 != 0_i64) { 473 } else { 476 });
        }
        473 => {
            l.v319 = (l.v434.wrapping_add(1_i64));
            return Some(474);
        }
        474 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v319 = (l.v319 as i64).wrapping_add(40_i64);
            l.v318 = (l.v318 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v318 != 0_i64) { 474 } else { 475 });
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(if ((l.v434.wrapping_add(0_i64)) != 0_i64) { 477 } else { 478 });
        }
        477 => {
            let _ = free(&[0_i64]);
            return Some(478);
        }
        478 => {
            return Some(480);
        }
        479 => {
            let _ = sub_b7ea60(&[0_i64]);
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part12(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let kr_protocol_demo_seek = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1ac1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7dd90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7eb70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(304_i64))]); 0_i64 });
            let _ = (BYTE8(&[(l.v465 as i64)]), 1_i64);
            let _ = kr_protocol_demo_seek(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = ((l.v8.wrapping_add(248_i64)), 5_i64);
            return Some(535);
        }
        481 => {
            return Some(482);
        }
        482 => {
            // field: DemoPlayer::frames_len (usize @ +128)
            l.v296 = ((l.v8.wrapping_add(128_i64)) as u64);
            // field: DemoPlayer::current_frame_idx (usize @ +296)
            l.v297 = ((l.v8.wrapping_add(296_i64)) as u64);
            return Some(if ((l.v297 as i64) > (l.v296 as i64)) { 483 } else { 484 });
        }
        483 => {
            let _ = sub_172550(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(484);
        }
        484 => {
            // field: DemoPlayer::frames_ptr (*mut DemoFrame @ +120)
            l.v298 = (l.v8.wrapping_add(120_i64));
            l.v299 = (72_i64.wrapping_mul((l.v297 as i64)));
            return Some(485);
        }
        485 => {
            return Some(if (l.v299 == 0_i64) { 486 } else { 488 });
        }
        486 => {
            return Some(510);
        }
        487 => {
            return Some(488);
        }
        488 => {
            l.v297 = (l.v297 as i64).wrapping_sub(1_i64) as u64;
            l.v41 = ((if ((l.v298.wrapping_add((l.v299.wrapping_sub(72_i64)))) == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v299 = (l.v299 as i64).wrapping_sub(72_i64);
            return Some(if (!((l.v41 as i64) != 0_i64)) { 485 } else { 489 });
        }
        489 => {
            return Some(if ((l.v297 as i64) >= (l.v296 as i64)) { 490 } else { 491 });
        }
        490 => {
            // field: DemoPlayer::frames_len (usize @ +128)
            let _ = sub_172658(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(128_i64))]); 0_i64 }), 0_i64]);
            return Some(491);
        }
        491 => {
            return Some(if ((l.v298.wrapping_add((72_i64.wrapping_mul((l.v297 as i64))))) != 2_i64) { 492 } else { 494 });
        }
        492 => {
            return Some(510);
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v300 = (l.v298.wrapping_add((72_i64.wrapping_mul((l.v297 as i64)))));
            // field: DemoFrame::payload_len (usize @ +24)
            l.v301 = (l.v300.wrapping_add(24_i64));
            return Some(if (l.v301 == 0_i64) { 495 } else { 497 });
        }
        495 => {
            return Some(510);
        }
        496 => {
            return Some(497);
        }
        497 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v12 = ((l.v300.wrapping_add(16_i64)) as u64);
            l.v19 = (40_i64.wrapping_mul(l.v301));
            l.v302 = sub_308640(&[(0_i64.wrapping_mul(l.v301)), 0_i64]);
            return Some(if (l.v302 == 0_i64) { 498 } else { 500 });
        }
        498 => {
            return Some(947);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l.v303 = l.v302;
            l.v304 = 0_i64;
            l.v305 = 0_i64;
            return Some(501);
        }
        501 => {
            return Some(if (l.v19 == l.v304) { 502 } else { 504 });
        }
        502 => {
            return Some(505);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v305 = (l.v305 as i64).wrapping_add(1_i64) as i64;
            let _ = sub_613a90(&[0_i64, (0_i64.wrapping_add(l.v304))]);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v303.wrapping_add((l.v304.wrapping_add(32_i64)))), (l.v434.wrapping_add(0_i64)));
            l.v306 = ((l.v432 as i64) as i128);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v303.wrapping_add((l.v304.wrapping_add(16_i64)))), l.ptr);
            let _ = ((l.v303.wrapping_add(l.v304)), (l.v306 as i64));
            l.v304 = (l.v304 as i64).wrapping_add(40_i64);
            return Some(if (l.v301 != l.v305) { 501 } else { 505 });
        }
        505 => {
            l.v8 = l.a2;
            return Some(if (l.v301 != -1_i64) { 506 } else { 509 });
        }
        506 => {
            let _ = sub_b7f3f0(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_1ac1c0(&[0_i64]);
            l.v346 = ((l.src as i64).wrapping_add(1_i64));
            l.v347 = ((l.v432 as i64) as i128);
            l.v348 = (l.ptr as i128);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((((l.src as i64).wrapping_add(1_i64)).wrapping_add(32_i64)), l.v434);
            let _ = ((l.v346.wrapping_add(1_i64)), (l.v348 as i64));
            let _ = (l.v346, (l.v347 as i64));
            let _ = ((l.v465 as i64), 1_i64);
            l.v349 = l.v303;
            return Some(507);
        }
        507 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v349 = (l.v349 as i64).wrapping_add(40_i64);
            l.v301 = (l.v301 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v301 != 0_i64) { 507 } else { 508 });
        }
        508 => {
            let _ = free(&[0_i64]);
            return Some(511);
        }
        509 => {
            return Some(510);
        }
        510 => {
            let _ = sub_b7f3f0(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_1ac1c0(&[0_i64]);
            l.v307 = ((l.src as i64).wrapping_add(1_i64));
            l.v308 = ((l.v432 as i64) as i128);
            l.v309 = (l.ptr as i128);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((((l.src as i64).wrapping_add(1_i64)).wrapping_add(32_i64)), l.v434);
            let _ = ((l.v307.wrapping_add(1_i64)), (l.v309 as i64));
            let _ = (l.v307, (l.v308 as i64));
            let _ = ((l.v465 as i64), 1_i64);
            return Some(511);
        }
        511 => {
            return Some(532);
        }
        512 => {
            // field: DemoPlayer::current_frame_idx (usize @ +296)
            l.v122 = (((l.v8.wrapping_add(296_i64)).wrapping_sub(1_i64)) as u64);
            // field: DemoPlayer::frames_len (usize @ +128)
            l.v123 = ((l.v8.wrapping_add(128_i64)) as u64);
            return Some(if ((l.v122 as i64) >= (l.v123 as i64)) { 513 } else { 514 });
        }
        513 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(514);
        }
        514 => {
            // field: DemoPlayer::frames_ptr (*mut DemoFrame @ +120)
            let _ = sub_b7dd90(&[0_i64, (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(120_i64))]); 0_i64 }).wrapping_add((72_i64.wrapping_mul((l.v122 as i64)))))]);
            return Some(if ((l.v432 as i64) == 2_i64) { 515 } else { 530 });
        }
        515 => {
            l.v397 = ((l.v432 as i64).wrapping_add(1_i64));
            l.v124 = (l.ptr.wrapping_add(0_i64));
            l.v125 = (l.ptr.wrapping_add(1_i64));
            l.v126 = (l.v434.wrapping_add(0_i64));
            l.v127 = l.v8;
            l.v128 = (l.v434.wrapping_add(1_i64));
            l.v129 = l.v435;
            // field: DemoPlayer::roster_ptr (*const u8 @ +168)
            let _ = sub_b7eb70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v127.wrapping_add(168_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v127.wrapping_add(176_i64))]); 0_i64 }), (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = sub_b7f3f0(&[0_i64, 0_i64, 0_i64]);
            l.v130 = (l.v465 as i64);
            return Some(if ((l.v465 as i64) == (l.src as i64)) { 516 } else { 517 });
        }
        516 => {
            let _ = sub_1ac1c0(&[0_i64]);
            return Some(517);
        }
        517 => {
            l.v131 = ((l.src as i64).wrapping_add(1_i64));
            l.v132 = (48_i64.wrapping_mul(l.v130));
            l.v133 = (l.v468 as i128);
            l.v134 = ((l.v469 as i64) as i128);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((((l.src as i64).wrapping_add(1_i64)).wrapping_add((l.v132.wrapping_add(32_i64)))), (l.v470 as i64));
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v131.wrapping_add((l.v132.wrapping_add(16_i64)))), (l.v134 as i64));
            let _ = ((l.v131.wrapping_add(l.v132)), (l.v133 as i64));
            let _ = ((l.v465 as i64), (l.v130.wrapping_add(1_i64)));
            return Some(if (l.v129 != 0_i64) { 518 } else { 521 });
        }
        518 => {
            l.v135 = l.v128;
            return Some(519);
        }
        519 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v135 = (l.v135 as i64).wrapping_add(40_i64);
            l.v129 = (l.v129 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v129 != 0_i64) { 519 } else { 520 });
        }
        _ => None,
    }
}

// split-helper 14/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part13(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7ea60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            return Some(if (l.v126 != 0_i64) { 522 } else { 523 });
        }
        522 => {
            let _ = free(&[0_i64]);
            return Some(523);
        }
        523 => {
            return Some(if (l.v125 != 0_i64) { 524 } else { 527 });
        }
        524 => {
            l.v136 = l.v124;
            return Some(525);
        }
        525 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v136 = (l.v136 as i64).wrapping_add(40_i64);
            l.v125 = (l.v125 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v125 != 0_i64) { 525 } else { 526 });
        }
        526 => {
            return Some(527);
        }
        527 => {
            l.v8 = l.a2;
            return Some(if (l.v397 != 0_i64) { 528 } else { 529 });
        }
        528 => {
            let _ = free(&[0_i64]);
            return Some(529);
        }
        529 => {
            return Some(531);
        }
        530 => {
            let _ = sub_b7ea60(&[0_i64]);
            return Some(531);
        }
        531 => {
            let _ = ((l.v8.wrapping_add(308_i64)), 1_i64);
            return Some(532);
        }
        532 => {
            let _ = ((l.v8.wrapping_add(248_i64)), 5_i64);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(304_i64))]); 0_i64 });
            let _ = (BYTE8(&[(l.v465 as i64)]), 1_i64);
            return Some(534);
        }
        533 => {
            let _ = ((l.v8.wrapping_add(272_i64)), ((l.v93 as i64).wrapping_add(1_i64)));
            return Some(534);
        }
        534 => {
            return Some(535);
        }
        535 => {
            l.v140 = ((l.src as i64) as i128);
            l.v469 = ((l.v465 as i64) as i128);
            return Some(536);
        }
        536 => {
            let _ = (l.v468, (l.v140 as i64));
            return Some(537);
        }
        537 => {
            l.v336 = (l.v468.wrapping_add(0_i64));
            l.v337 = (l.v468.wrapping_add(1_i64));
            l.v338 = (l.v469 as i64);
            l.v339 = (l.v462.wrapping_add(2_i64));
            return Some(if ((l.v469 as i64) > ((l.v462.wrapping_add(0_i64)).wrapping_sub((l.v462.wrapping_add(2_i64))))) { 538 } else { 539 });
        }
        538 => {
            let _ = sub_18ae00(&[0_i64, (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64, 0_i64]);
            l.v339 = (l.v462.wrapping_add(2_i64));
            return Some(543);
        }
        539 => {
            return Some(if ((l.v469 as i64) == 0_i64) { 540 } else { 542 });
        }
        540 => {
            return Some(544);
        }
        541 => {
            return Some(542);
        }
        542 => {
            return Some(543);
        }
        543 => {
            // field: DemoFrame::events_len (usize @ +48)
            let _ = memcpy(&[((0_i64.wrapping_add(1_i64)).wrapping_add((48_i64.wrapping_mul(l.v339)))), 0_i64, (0_i64.wrapping_mul(l.v338))]);
            return Some(544);
        }
        544 => {
            return Some(if (l.v336 != 0_i64) { 545 } else { 546 });
        }
        545 => {
            let _ = free(&[0_i64]);
            return Some(546);
        }
        546 => {
            l.v10 = ((l.v339.wrapping_add(l.v338)) as u64);
            l.v86 = (l.v462.wrapping_add(1_i64));
            return Some(if ((l.v10 as i64) != 0_i64) { 547 } else { 549 });
        }
        547 => {
            return Some(436);
        }
        548 => {
            return Some(549);
        }
        549 => {
            return Some(445);
        }
        550 => {
            return Some(551);
        }
        551 => {
            return Some(if (((l.v92 as i64) == 5_i64) && ((l.v8.wrapping_add(308_i64)) != 0_i64)) { 552 } else { 649 });
        }
        552 => {
            // field: DemoPlayer::current_time (f64 @ +280)
            l.v95 = (((fmin(&[((250.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.v91 as i64)])]).wrapping_mul((l.v8.wrapping_add(288_i64)))).wrapping_add((l.v8.wrapping_add(280_i64)))) as f64);
            // field: DemoPlayer::current_time (f64 @ +280)
            let _ = ((l.v8.wrapping_add(280_i64)), (l.v95 as i64));
            l.v96 = (l.v8.wrapping_add(152_i64));
            return Some(if (l.v96 != 0_i64) { 553 } else { 567 });
        }
        553 => {
            l.v97 = (16_i64.wrapping_mul(l.v96));
            l.v98 = (l.v8.wrapping_add(144_i64));
            return Some(554);
        }
        554 => {
            return Some(if (l.v97 != 0_i64) { 555 } else { 559 });
        }
        555 => {
            l.v99 = l.v98;
            l.v98 = (l.v98 as i64).wrapping_add(2_i64);
            l.v97 = (l.v97 as i64).wrapping_sub(16_i64);
            return Some(if (((l.v95 as i64) >= l.v99) && ((l.v99.wrapping_add(1_i64)) >= (l.v95 as i64))) { 556 } else { 558 });
        }
        556 => {
            return Some(568);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(554);
        }
        559 => {
            l.v137 = (16_i64.wrapping_mul(l.v96));
            l.v138 = 0_i64;
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part14(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ac1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8aa5e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b74aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7d910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7dd90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7e910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7ea60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7ee00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7efc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(if (l.v137 != l.v138) { 561 } else { 565 });
        }
        561 => {
            l.v139 = (((l.v8.wrapping_add(144_i64)).wrapping_add(l.v138)) as f64);
            l.v138 = (l.v138 as i64).wrapping_add(16_i64);
            return Some(if ((l.v139 as i64) > (l.v95 as i64)) { 562 } else { 564 });
        }
        562 => {
            let _ = sub_b7d910(&[0_i64, 0_i64, 0_i64]);
            return Some(537);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(560);
        }
        565 => {
            return Some(647);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(568);
        }
        568 => {
            // field: DemoPlayer::current_frame_idx (usize @ +296)
            l.v100 = ((l.v8.wrapping_add(296_i64)) as u64);
            // field: DemoPlayer::frames_len (usize @ +128)
            let _ = ((l.v457 as i64), (l.v8.wrapping_add(128_i64)));
            return Some(if ((l.v100 as i64) < (l.v457 as i64)) { 569 } else { 644 });
        }
        569 => {
            // field: DemoPlayer::frames_ptr (*mut DemoFrame @ +120)
            l.v101 = (l.v8.wrapping_add(120_i64));
            // field: DemoPlayer::skip_keyframe (bool @ +208)
            l.v375 = ((l.v8.wrapping_add(208_i64)) as i8);
            l.v102 = 8_i64;
            l.v420 = 0_i64;
            l.v10 = ((l.v432 as i64) as u64);
            l.v418 = l.v101;
            l.v399 = ((l.v95 as i64) as f64);
            return Some(570);
        }
        570 => {
            return Some(571);
        }
        571 => {
            return Some(if true { 572 } else { 632 });
        }
        572 => {
            return Some(573);
        }
        573 => {
            return Some(if true { 574 } else { 584 });
        }
        574 => {
            return Some(if ((l.v95 as i64) < (l.v101.wrapping_add(((72_i64.wrapping_mul((l.v100 as i64))).wrapping_add(56_i64))))) { 575 } else { 577 });
        }
        575 => {
            return Some(645);
        }
        576 => {
            return Some(577);
        }
        577 => {
            l.v103 = (l.v101.wrapping_add((72_i64.wrapping_mul((l.v100 as i64)))));
            l.v395 = (l.v103.wrapping_add(8_i64));
            l.v415 = ((l.v103.wrapping_add(7_i64)) as u64);
            let _ = sub_b7dd90(&[0_i64, 0_i64]);
            let _ = ((l.v436 as i64), (l.v415 as i64));
            let _ = (((l.v436 as i64).wrapping_add(1_i64)), l.v395);
            // field: DemoPlayer::current_frame_idx (usize @ +296)
            let _ = ((l.v8.wrapping_add(296_i64)), 0_i64);
            return Some(if ((l.v432 as i64) != 2_i64) { 578 } else { 580 });
        }
        578 => {
            return Some(584);
        }
        579 => {
            return Some(580);
        }
        580 => {
            let _ = sub_b7ea60(&[0_i64]);
            l.v95 = ((l.v399 as i64) as f64);
            return Some(if ((l.v100 as i64) >= (l.v457 as i64)) { 581 } else { 583 });
        }
        581 => {
            return Some(645);
        }
        582 => {
            return Some(583);
        }
        583 => {
            return Some(573);
        }
        584 => {
            return Some(if ((l.v432 as i64) == 1_i64) { 585 } else { 594 });
        }
        585 => {
            l.v104 = ((l.v432 as i64).wrapping_add(1_i64));
            l.v105 = (l.ptr.wrapping_add(0_i64));
            l.v106 = (l.ptr.wrapping_add(1_i64));
            l.v107 = malloc(&[0_i64]);
            return Some(if (l.v107 == 0_i64) { 586 } else { 588 });
        }
        586 => {
            return Some(442);
        }
        587 => {
            return Some(588);
        }
        588 => {
            l.v108 = l.v107;
            let _ = (l.v107, 107_i64);
            let _ = sub_b7efc0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v109 = l.v420;
            return Some(if (l.v420 == (l.src as i64)) { 589 } else { 590 });
        }
        589 => {
            let _ = sub_1ac1c0(&[0_i64]);
            l.v102 = ((l.src as i64).wrapping_add(1_i64));
            return Some(590);
        }
        590 => {
            l.v110 = (48_i64.wrapping_mul(l.v420));
            let _ = ((l.v102.wrapping_add(l.v110)), 1_i64);
            let _ = ((l.v102.wrapping_add((l.v110.wrapping_add(8_i64)))), l.v108);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v102.wrapping_add((l.v110.wrapping_add(16_i64)))), 1_i64);
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.v102.wrapping_add((l.v110.wrapping_add(24_i64)))), l.v468);
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            let _ = ((l.v102.wrapping_add((l.v110.wrapping_add(40_i64)))), (l.v469 as i64));
            l.v420 = (l.v420 as i64).wrapping_add(1_i64) as i64;
            let _ = ((l.v465 as i64), (l.v109.wrapping_add(1_i64)));
            l.v8 = l.a2;
            return Some(if (l.v104 != 0_i64) { 591 } else { 592 });
        }
        591 => {
            let _ = free(&[0_i64]);
            return Some(592);
        }
        592 => {
            return Some(641);
        }
        593 => {
            return Some(594);
        }
        594 => {
            l.v416 = (((l.v432 as i64).wrapping_add(1_i64)) as u64);
            l.v111 = (l.ptr.wrapping_add(1_i64));
            l.v112 = (l.v434.wrapping_add(0_i64));
            l.v113 = (l.v434.wrapping_add(1_i64));
            l.v114 = l.v435;
            l.v396 = (l.ptr.wrapping_add(0_i64));
            return Some(if (sub_b7ee00(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]) == 0_i64) { 595 } else { 620 });
        }
        595 => {
            return Some(if (l.v111 == 0_i64) { 596 } else { 608 });
        }
        596 => {
            l.v95 = ((l.v399 as i64) as f64);
            return Some(if (l.v396 == 1953066601_i64) { 597 } else { 603 });
        }
        597 => {
            let _ = sub_8aa5e0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v8 = l.a2;
            let _ = sub_b7e910(&[0_i64, l.a2, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(if (l.v420 == (l.src as i64)) { 598 } else { 599 });
        }
        598 => {
            let _ = sub_1ac1c0(&[0_i64]);
            return Some(599);
        }
        599 => {
            l.v332 = ((l.src as i64).wrapping_add(1_i64));
            l.v333 = (48_i64.wrapping_mul(l.v420));
            l.v334 = (l.v468 as i128);
            l.v335 = ((l.v469 as i64) as i128);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((((l.src as i64).wrapping_add(1_i64)).wrapping_add((l.v333.wrapping_add(32_i64)))), (l.v470 as i64));
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v332.wrapping_add((l.v333.wrapping_add(16_i64)))), (l.v335 as i64));
            let _ = ((l.v332.wrapping_add(l.v333)), (l.v334 as i64));
            let _ = ((l.v465 as i64), (l.v420.wrapping_add(1_i64)));
            let _ = ((l.a2.wrapping_add(248_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(272_i64)), 0_i64);
            let _ = sub_b74aa0(&[0_i64]);
            let _ = sub_b74aa0(&[0_i64]);
            return Some(if ((l.v416 as i64) != 0_i64) { 600 } else { 601 });
        }
        _ => None,
    }
}

// split-helper 16/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part15(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ac1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b774a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            let _ = free(&[0_i64]);
            return Some(601);
        }
        601 => {
            // field: DemoPlayer::frames_len (usize @ +128)
            let _ = ((l.v457 as i64), (l.a2.wrapping_add(128_i64)));
            // field: DemoPlayer::current_frame_idx (usize @ +296)
            l.v100 = ((l.a2.wrapping_add(296_i64)) as u64);
            return Some(645);
        }
        602 => {
            return Some(603);
        }
        603 => {
            return Some(604);
        }
        604 => {
            l.v120 = l.v420;
            return Some(if (l.v420 == (l.src as i64)) { 605 } else { 606 });
        }
        605 => {
            let _ = sub_1ac1c0(&[0_i64]);
            l.v95 = ((l.v399 as i64) as f64);
            return Some(606);
        }
        606 => {
            l.v102 = ((l.src as i64).wrapping_add(1_i64));
            l.v121 = (48_i64.wrapping_mul(l.v420));
            let _ = ((((l.src as i64).wrapping_add(1_i64)).wrapping_add(l.v121)), (l.v416 as i64));
            let _ = ((l.v102.wrapping_add((l.v121.wrapping_add(8_i64)))), l.v396);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v102.wrapping_add((l.v121.wrapping_add(16_i64)))), l.v111);
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.v102.wrapping_add((l.v121.wrapping_add(24_i64)))), l.v434);
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            let _ = ((l.v102.wrapping_add((l.v121.wrapping_add(40_i64)))), l.v435);
            l.v420 = (l.v420 as i64).wrapping_add(1_i64) as i64;
            let _ = ((l.v465 as i64), (l.v120.wrapping_add(1_i64)));
            l.v8 = l.a2;
            return Some(642);
        }
        607 => {
            return Some(608);
        }
        608 => {
            l.v95 = ((l.v399 as i64) as f64);
            return Some(if (l.v111 != (0_i64.wrapping_add(1_i64))) { 609 } else { 611 });
        }
        609 => {
            return Some(604);
        }
        610 => {
            return Some(611);
        }
        611 => {
            return Some(if ((l.v396 != 107_i64) || ((l.v375 as i64) == 0_i64)) { 612 } else { 619 });
        }
        612 => {
            l.v95 = ((l.v399 as i64) as f64);
            return Some(if (l.v396 != 52_i64) { 613 } else { 615 });
        }
        613 => {
            return Some(604);
        }
        614 => {
            return Some(615);
        }
        615 => {
            return Some(if (l.v114 > 4_i64) { 616 } else { 618 });
        }
        616 => {
            return Some(632);
        }
        617 => {
            return Some(618);
        }
        618 => {
            return Some(619);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(if (l.v114 != 0_i64) { 621 } else { 623 });
        }
        621 => {
            return Some(634);
        }
        622 => {
            return Some(623);
        }
        623 => {
            return Some(624);
        }
        624 => {
            return Some(if (l.v112 != 0_i64) { 625 } else { 626 });
        }
        625 => {
            let _ = free(&[0_i64]);
            return Some(626);
        }
        626 => {
            l.v101 = l.v418;
            l.v10 = ((l.v432 as i64) as u64);
            return Some(if ((l.v416 as i64) != 0_i64) { 627 } else { 628 });
        }
        627 => {
            let _ = free(&[0_i64]);
            return Some(628);
        }
        628 => {
            l.v8 = l.a2;
            l.v95 = ((l.v399 as i64) as f64);
            return Some(if ((l.v100 as i64) >= (l.v457 as i64)) { 629 } else { 631 });
        }
        629 => {
            return Some(645);
        }
        630 => {
            return Some(631);
        }
        631 => {
            return Some(571);
        }
        632 => {
            return Some(if (((l.v113.wrapping_add(20_i64)) != -9223372036854775806_i64) || ((((l.v113.wrapping_add(168_i64)) | (if ((l.v113.wrapping_add(22_i64)) >= 0_i64) { 1_i64 } else { 0_i64 })) & (l.v477 & (if (l.v478 == (l.v113.wrapping_add(22_i64))) { 1_i64 } else { 0_i64 }))) != 1_i64)) { 633 } else { 638 });
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v117 = l.v113;
            return Some(635);
        }
        635 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v117 = (l.v117 as i64).wrapping_add(40_i64);
            l.v114 = (l.v114 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v114 != 0_i64) { 635 } else { 636 });
        }
        636 => {
            return Some(624);
        }
        637 => {
            return Some(638);
        }
        638 => {
            let _ = sub_b774a0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v118 = l.v420;
            return Some(if (l.v420 == (l.src as i64)) { 639 } else { 640 });
        }
        639 => {
            let _ = sub_1ac1c0(&[0_i64]);
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part16(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b74aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v102 = ((l.src as i64).wrapping_add(1_i64));
            l.v119 = (48_i64.wrapping_mul(l.v420));
            let _ = ((((l.src as i64).wrapping_add(1_i64)).wrapping_add(l.v119)), (l.v416 as i64));
            let _ = ((l.v102.wrapping_add((l.v119.wrapping_add(8_i64)))), l.v396);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v102.wrapping_add((l.v119.wrapping_add(16_i64)))), 1_i64);
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.v102.wrapping_add((l.v119.wrapping_add(24_i64)))), l.v468);
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            let _ = ((l.v102.wrapping_add((l.v119.wrapping_add(40_i64)))), (l.v469 as i64));
            l.v420 = (l.v420 as i64).wrapping_add(1_i64) as i64;
            let _ = ((l.v465 as i64), (l.v118.wrapping_add(1_i64)));
            let _ = sub_b74aa0(&[0_i64]);
            l.v8 = l.a2;
            return Some(641);
        }
        641 => {
            l.v95 = ((l.v399 as i64) as f64);
            return Some(642);
        }
        642 => {
            l.v101 = l.v418;
            l.v10 = ((l.v432 as i64) as u64);
            return Some(if ((l.v100 as i64) < (l.v457 as i64)) { 570 } else { 643 });
        }
        643 => {
            return Some(644);
        }
        644 => {
            return Some(645);
        }
        645 => {
            return Some(if ((l.v100 as i64) >= (l.v457 as i64)) { 646 } else { 648 });
        }
        646 => {
            return Some(647);
        }
        647 => {
            let _ = ((l.v8.wrapping_add(308_i64)), 256_i64);
            return Some(648);
        }
        648 => {
            return Some(649);
        }
        649 => {
            l.v140 = ((l.src as i64) as i128);
            l.v469 = ((l.v465 as i64) as i128);
            return Some(536);
        }
        650 => {
            return Some(651);
        }
        651 => {
            return Some(652);
        }
        652 => {
            l.v73 = (l.v72.wrapping_add(8_i64));
            return Some(653);
        }
        653 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v73 = (l.v73 as i64).wrapping_add(48_i64);
            l.v20 = (l.v20 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v20 != 0_i64) { 653 } else { 654 });
        }
        654 => {
            return Some(382);
        }
        655 => {
            return Some(656);
        }
        656 => {
            return Some(if (l.v20 != 0_i64) { 657 } else { 658 });
        }
        657 => {
            l.v70 = (l.v460 as f64);
            return Some(659);
        }
        658 => {
            l.v70 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(659);
        }
        659 => {
            let _ = (((l.v447 as i64).wrapping_add(1_i64)), (l.v70 as i64));
            l.v376 = l.v19;
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 660 } else { 661 });
        }
        660 => {
            let _ = ((l.v39 as i64), __readfsqword(&[4294967272_i64]));
            let _ = (((l.v39 as i64).wrapping_add(1_i64)), __readfsqword(&[4294967280_i64]));
            return Some(662);
        }
        661 => {
            let _ = ((l.v39 as i64), sub_1846ab0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]));
            let _ = __writefsqword(&[4294967280_i64, ((l.v39 as i64).wrapping_add(1_i64))]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(662);
        }
        662 => {
            l.v383 = ((l.v459 as i64) as f64);
            l.v24 = l.v460;
            // field: DemoFrame::events_len (usize @ +48)
            l.v141 = (l.v460.wrapping_add((48_i64.wrapping_mul(l.v20))));
            let _ = __writefsqword(&[4294967272_i64, ((l.v39 as i64).wrapping_add(1_i64))]);
            let _ = (l.v468, 0_i64);
            l.v469 = (0_i64 as i128);
            l.v470 = ((l.v39 as i64) as i128);
            l.v6 = l.v460;
            l.v410 = l.v460;
            return Some(if (l.v20 == 0_i64) { 663 } else { 905 });
        }
        663 => {
            return Some(664);
        }
        664 => {
            return Some(if (l.v141 != l.v6) { 665 } else { 668 });
        }
        665 => {
            l.v19 = ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v141.wrapping_sub(l.v6)).wrapping_div(_d) } });
            l.v199 = (l.v6.wrapping_add(8_i64));
            return Some(666);
        }
        666 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v199 = (l.v199 as i64).wrapping_add(48_i64);
            l.v19 = (l.v19 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v19 != 0_i64) { 666 } else { 667 });
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(669);
        }
        669 => {
            return Some(if ((l.v383 as i64) != ((0.0_f64).to_bits() as i64)) { 670 } else { 671 });
        }
        670 => {
            let _ = free(&[0_i64]);
            return Some(671);
        }
        671 => {
            l.v200 = (((0.0_f64).to_bits() as i64) as f64);
            l.v411 = (1_i64 as i8);
            return Some(if ((l.v442 as i64) == 0_i64) { 672 } else { 674 });
        }
        672 => {
            return Some(716);
        }
        673 => {
            return Some(674);
        }
        674 => {
            l.v6 = l.v441;
            l.v141 = (l.v441.wrapping_add((72_i64.wrapping_mul((l.v442 as i64)))));
            l.n = ((l.v469 as i64).wrapping_add(1_i64));
            l.destc = ((l.v470 as i64) ^ 7816392313619706465_i64);
            l.v201 = ((((l.v470 as i64).wrapping_add(1_i64)) ^ 7237128888997146477_i64).wrapping_add(((l.v470 as i64) ^ 8317987319222330741_i64)));
            l.v351 = ((l.v201 as u64).rotate_left(32_i64 as u32) as i64);
            let _ = ((l.size as i64), (l.v201 ^ (((((l.v470 as i64).wrapping_add(1_i64)) ^ 7237128888997146477_i64) as u64).rotate_left(13_i64 as u32) as i64)));
            l.v380 = ((((l.size as i64) as u64).rotate_left(17_i64 as u32) as i64) as u64);
            l.v425 = (l.v468.wrapping_add(0_i64));
            l.v391 = ((l.v468.wrapping_add(1_i64)) as u64);
            l.v404 = (((l.v470 as i64).wrapping_add(1_i64)) ^ 8387220255154660723_i64);
            l.v202 = (-9223372036854775806_i64 as u64);
            return Some(675);
        }
        675 => {
            return Some(if ((l.v6 == 0_i64) && (((l.v6.wrapping_add(24_i64)) == 2_i64) && (((l.v6.wrapping_add(16_i64)) == 26723_i64) && ((l.v6.wrapping_add(48_i64)) >= 7_i64)))) { 676 } else { 712 });
        }
        676 => {
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v215 = (l.v6.wrapping_add(40_i64));
            return Some(if (((l.v215.wrapping_add(240_i64)) == (l.v202 as i64)) && (({ let _ = ({ l.v216 = ((l.v215.wrapping_add(248_i64)) as u8); (l.v216 as i64) }); ({ let _ = ({ l.v217 = (l.v215.wrapping_add(256_i64)); (l.v217 as i64) }); ((((l.v216 as i64) ^ 1_i64) & (if (l.v217 < 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) }) }) && (l.n != 0_i64))) { 677 } else { 701 });
        }
        677 => {
            l.v218 = ((l.destc.wrapping_add((l.v404 ^ l.v217))) as u64);
            l.v219 = (((l.v218 as i64) ^ (((l.v404 ^ l.v217) as u64).rotate_left(16_i64 as u32) as i64)) as u64);
            l.v220 = (((l.v219 as i64).wrapping_add(l.v351)) as u64);
            l.v221 = (l.v217 ^ ((l.v219 as i64).wrapping_add(l.v351)));
            l.v222 = ((l.size as i64).wrapping_add((l.v218 as i64)));
            l.v223 = ((l.v222 as u64).rotate_left(32_i64 as u32) as i64);
            let _ = (0_i64, (((l.v219 as i64) as u64).rotate_left(21_i64 as u32) as i64));
            l.v224 = (((l.v380 as i64) ^ l.v222) as u64);
            l.v225 = (0_i64 ^ ((l.v220 as i64) ^ 576460752303423488_i64));
            l.v226 = (((l.v224 as i64).wrapping_add(l.v221)) as u64);
            l.v227 = (l.v225.wrapping_add(l.v223));
            l.v228 = (((l.v226 as i64) ^ (((l.v224 as i64) as u64).rotate_left(13_i64 as u32) as i64)) as u64);
            l.v229 = (l.v227 ^ ((l.v225 as u64).rotate_left(16_i64 as u32) as i64));
            l.v230 = ((l.v228 as i64).wrapping_add(l.v227));
            l.v231 = (l.v229.wrapping_add((((l.v226 as i64) as u64).rotate_left(32_i64 as u32) as i64)));
            l.v232 = (l.v230 ^ (((l.v228 as i64) as u64).rotate_left(17_i64 as u32) as i64));
            l.v233 = (l.v231 ^ ((l.v229 as u64).rotate_left(21_i64 as u32) as i64));
            l.v234 = (l.v232.wrapping_add((l.v231 ^ 576460752303423488_i64)));
            l.v235 = (l.v233.wrapping_add((((l.v230 as u64).rotate_left(32_i64 as u32) as i64) ^ 255_i64)));
            l.v236 = (l.v234 ^ ((l.v232 as u64).rotate_left(13_i64 as u32) as i64));
            l.v237 = (l.v235 ^ ((l.v233 as u64).rotate_left(16_i64 as u32) as i64));
            l.v238 = (l.v236.wrapping_add(l.v235));
            l.v239 = (l.v237.wrapping_add(((l.v234 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v240 = (l.v238 ^ ((l.v236 as u64).rotate_left(17_i64 as u32) as i64));
            l.v241 = (l.v239 ^ ((l.v237 as u64).rotate_left(21_i64 as u32) as i64));
            l.v242 = (l.v240.wrapping_add(l.v239));
            l.v243 = (l.v241.wrapping_add(((l.v238 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v244 = (l.v242 ^ ((l.v240 as u64).rotate_left(13_i64 as u32) as i64));
            l.v245 = (l.v243 ^ ((l.v241 as u64).rotate_left(16_i64 as u32) as i64));
            l.v246 = (l.v244.wrapping_add(l.v243));
            l.v247 = (l.v245.wrapping_add(((l.v242 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v248 = (l.v246 ^ ((l.v244 as u64).rotate_left(17_i64 as u32) as i64));
            l.v249 = (l.v247 ^ ((l.v245 as u64).rotate_left(21_i64 as u32) as i64));
            l.v250 = (l.v249.wrapping_add(((l.v246 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v251 = ((l.v248.wrapping_add(l.v247)) ^ ((l.v248 as u64).rotate_left(13_i64 as u32) as i64));
            l.v208 = (((l.v251.wrapping_add(l.v250)) ^ ((((l.v250 ^ ((l.v249 as u64).rotate_left(16_i64 as u32) as i64)) as u64).rotate_left(21_i64 as u32) as i64) ^ (((l.v251 as u64).rotate_left(17_i64 as u32) as i64) ^ (((l.v251.wrapping_add(l.v250)) as u64).rotate_left(32_i64 as u32) as i64)))) as u64);
            l.v252 = (_mm_cvtsi32_si128(&[((l.v208 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v253 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v252 as i64), (l.v252 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(678);
        }
        678 => {
            return Some(if true { 679 } else { 688 });
        }
        679 => {
            l.v203 = (((l.v391 as i64) & (l.v208 as i64)) as u64);
            l.v204 = (_mm_loadu_si128(&[(l.v425.wrapping_add((l.v203 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v204 as i64), (l.v253 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 681 } else { 683 });
        }
        _ => None,
    }
}

// split-helper 18/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part17(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(678);
        }
        681 => {
            return Some(688);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v204 as i64), -1_i64])]) != 0_i64) { 685 } else { 687 });
        }
        685 => {
            return Some(702);
        }
        686 => {
            return Some(687);
        }
        687 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v208 = ((l.i.wrapping_add(((l.v203 as i64).wrapping_add(16_i64)))) as u64);
            return Some(678);
        }
        688 => {
            return Some(689);
        }
        689 => {
            return Some(if true { 690 } else { 697 });
        }
        690 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (16_i64.wrapping_mul(((l.v391 as i64) & ((l.v203 as i64).wrapping_add(0_i64))))));
            return Some(if (l.v217 == (l.v425.wrapping_add(((0_i64.wrapping_neg()).wrapping_sub(16_i64))))) { 691 } else { 693 });
        }
        691 => {
            return Some(697);
        }
        692 => {
            return Some(693);
        }
        693 => {
            l.v207 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v207 = ((((((l.v207 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v207 as i64));
            return Some(if ((l.v207 as i64) == 0_i64) { 694 } else { 696 });
        }
        694 => {
            return Some(684);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(689);
        }
        697 => {
            let _ = ((l.v462.wrapping_add(0_i64)), (l.v425.wrapping_add(((0_i64.wrapping_neg()).wrapping_sub(8_i64)))));
            let _ = ((l.v449.wrapping_add(0_i64)), l.v462);
            let _ = ((l.v449.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v19 = ((l.src as i64).wrapping_add(1_i64));
            l.v384 = (l.src as i64);
            l.v210 = (l.v465 as i64);
            // field: DemoFrame::events_len (usize @ +48)
            l.v211 = ((l.v6.wrapping_add(48_i64)) as u64);
            return Some(if ((l.v211 as i64) < 2_i64) { 698 } else { 700 });
        }
        698 => {
            return Some(699);
        }
        699 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(700);
        }
        700 => {
            return Some(709);
        }
        701 => {
            return Some(702);
        }
        702 => {
            // field: DemoFrame::events_len (usize @ +48)
            l.v254 = ((l.v6.wrapping_add(48_i64)) as u64);
            l.v255 = malloc(&[0_i64]);
            return Some(if (l.v255 == 0_i64) { 703 } else { 705 });
        }
        703 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(947);
        }
        704 => {
            return Some(705);
        }
        705 => {
            l.v19 = l.v255;
            let _ = ((l.v255.wrapping_add(2_i64)), 29285_i64);
            let _ = (l.v255, 2036427856_i64);
            l.v384 = 6_i64;
            l.v210 = 6_i64;
            l.v211 = ((l.v254 as i64) as u64);
            return Some(if ((l.v254 as i64) < 2_i64) { 706 } else { 708 });
        }
        706 => {
            return Some(699);
        }
        707 => {
            return Some(708);
        }
        708 => {
            return Some(709);
        }
        709 => {
            l.v212 = ((l.v202 as i64) as u64);
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v213 = (l.v6.wrapping_add(40_i64));
            let _ = sub_b749a0(&[(0_i64.wrapping_add(5_i64))]);
            let _ = ((l.v213.wrapping_add(5_i64)), -1_i64);
            let _ = ((l.v213.wrapping_add(6_i64)), l.v384);
            let _ = ((l.v213.wrapping_add(7_i64)), l.v19);
            let _ = ((l.v213.wrapping_add(8_i64)), l.v210);
            // field: DemoFrame::events_len (usize @ +48)
            l.v214 = ((l.v6.wrapping_add(48_i64)) as u64);
            return Some(if ((l.v214 as i64) <= 6_i64) { 710 } else { 711 });
        }
        710 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(711);
        }
        711 => {
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v12 = ((l.v6.wrapping_add(40_i64)) as u64);
            let _ = sub_b749a0(&[(0_i64.wrapping_add(240_i64))]);
            l.v202 = ((l.v212 as i64) as u64);
            let _ = (((l.v12 as i64).wrapping_add(240_i64)), (l.v212 as i64));
            let _ = (((l.v12 as i64).wrapping_add(248_i64)), 0_i64);
            l.v200 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(712);
        }
        712 => {
            l.v6 = (l.v6 as i64).wrapping_add(72_i64);
            return Some(if (l.v6 != l.v141) { 675 } else { 713 });
        }
        713 => {
            return Some(if ((l.v442 as i64) != 0_i64) { 714 } else { 715 });
        }
        714 => {
            l.v256 = (72_i64.wrapping_mul((l.v442 as i64)));
            l.v200 = ((l.v441.wrapping_add(((9_i64.wrapping_mul((l.v442 as i64))).wrapping_sub(2_i64)))) as f64);
            l.v411 = (0_i64 as i8);
            return Some(717);
        }
        715 => {
            return Some(716);
        }
        716 => {
            l.v256 = 0_i64;
            return Some(717);
        }
        717 => {
            l.v385 = ((l.v200 as i64) as f64);
            l.v257 = l.v439;
            l.v258 = (l.v440 as i64);
            l.v259 = (56_i64.wrapping_mul((l.v440 as i64)));
            let _ = ((l.v447 as i64), (l.v200 as i64));
            l.v260 = ((l.v414 as i64) as u64);
            l.v261 = l.v417;
            return Some(if (((l.v414 as i64) != -1_i64) && (l.v417 != 0_i64)) { 718 } else { 889 });
        }
        718 => {
            return Some(if ((l.v440 as i64) == 0_i64) { 719 } else { 722 });
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part18(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v264 = 0_i64;
            l.v8 = l.a2;
            return Some(735);
        }
        721 => {
            return Some(722);
        }
        722 => {
            l.v141 = (56_i64.wrapping_mul((l.v440 as i64)));
            l.v262 = l.v439;
            return Some(723);
        }
        723 => {
            return Some(if true { 724 } else { 733 });
        }
        724 => {
            return Some(if ((l.v262.wrapping_add(6_i64)) == (l.v260 as i64)) { 725 } else { 729 });
        }
        725 => {
            l.v263 = (bcmp(&[({ let _ = (0_i64, [(l.v262.wrapping_add(5_i64))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.v261 = l.v417;
            l.v260 = ((l.v414 as i64) as u64);
            return Some(if ((l.v263 as i64) == 0_i64) { 726 } else { 728 });
        }
        726 => {
            return Some(733);
        }
        727 => {
            return Some(728);
        }
        728 => {
            return Some(729);
        }
        729 => {
            l.v262 = (l.v262 as i64).wrapping_add(56_i64);
            l.v141 = (l.v141 as i64).wrapping_sub(56_i64);
            return Some(if (l.v141 == 0_i64) { 730 } else { 732 });
        }
        730 => {
            return Some(890);
        }
        731 => {
            return Some(732);
        }
        732 => {
            return Some(723);
        }
        733 => {
            return Some(if (l.v262 != 0_i64) { 734 } else { 888 });
        }
        734 => {
            l.v141 = (l.v262.wrapping_add(1_i64));
            l.v264 = 1_i64;
            l.v8 = l.a2;
            return Some(735);
        }
        735 => {
            let _ = ((l.v432 as i64), l.v264);
            let _ = (((l.v432 as i64).wrapping_add(1_i64)), l.v141);
            l.v266 = malloc(&[0_i64]);
            return Some(if (l.v266 == 0_i64) { 736 } else { 738 });
        }
        736 => {
            return Some(873);
        }
        737 => {
            return Some(738);
        }
        738 => {
            l.v267 = l.v266;
            let _ = (l.v266, 0_i64);
            l.v268 = ((l.v385 as i64) as i128);
            let _ = ((l.v266.wrapping_add(1_i64)), (l.v385 as i64));
            l.v269 = 1_i64;
            return Some(if (((l.v264 ^ 1_i64) | (if ((l.v385 as i64) <= ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) != 0_i64) { 739 } else { 741 });
        }
        739 => {
            return Some(881);
        }
        740 => {
            return Some(741);
        }
        741 => {
            let _ = ((l.v449.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v449.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v450 as i64), 0_i64);
            return Some(if ((l.v411 as i64) != 0_i64) { 742 } else { 744 });
        }
        742 => {
            return Some(881);
        }
        743 => {
            return Some(744);
        }
        744 => {
            l.v271 = ((l.v385 as i64) as f64);
            l.v272 = l.v441;
            l.v273 = (l.v441.wrapping_add(l.v256));
            l.v274 = (1_i64 as i8);
            l.v275 = 0_i64;
            l.v276 = 0_i64;
            let _ = ((l.v457 as i64), ((l.v457 as i64).wrapping_sub(3_i64)));
            l.v277 = 0_i64;
            return Some(745);
        }
        745 => {
            return Some(if true { 746 } else { 887 });
        }
        746 => {
            return Some(747);
        }
        747 => {
            return Some(if true { 748 } else { 775 });
        }
        748 => {
            l.v278 = l.v272;
            l.v272 = (l.v272 as i64).wrapping_add(72_i64);
            return Some(if (l.v278 == 0_i64) { 749 } else { 751 });
        }
        749 => {
            return Some(775);
        }
        750 => {
            return Some(751);
        }
        751 => {
            return Some(if (l.v278 == 1_i64) { 752 } else { 754 });
        }
        752 => {
            return Some(831);
        }
        753 => {
            return Some(754);
        }
        754 => {
            l.v289 = ((l.v278.wrapping_add(6_i64)) as u64);
            return Some(if ((l.v289 as i64) < 2_i64) { 755 } else { 757 });
        }
        755 => {
            return Some(809);
        }
        756 => {
            return Some(757);
        }
        757 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v290 = ((l.v278.wrapping_add(5_i64)).wrapping_add(56_i64));
            l.v291 = (1_i64 as u64);
            return Some(758);
        }
        758 => {
            return Some(if (((l.v290.wrapping_sub(2_i64)) != (l.v457 as i64)) || ((l.v290 != l.v141) || (((l.v290.wrapping_sub(8_i64)) | (if (l.v290 >= 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64))) { 759 } else { 763 });
        }
        759 => {
            l.v291 = ((l.v291 as i64).wrapping_add(53_i64) as u64);
            l.v290 = (l.v290 as i64).wrapping_add(265_i64);
            return Some(if ((l.v291 as i64) >= (l.v289 as i64)) { 760 } else { 762 });
        }
        _ => None,
    }
}

// split-helper 20/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part19(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1abc80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(809);
        }
        761 => {
            return Some(762);
        }
        762 => {
            return Some(758);
        }
        763 => {
            l.v284 = ((l.v278.wrapping_add(7_i64)) as i128);
            return Some(if (((l.v274 as i64) & 1_i64) != 0_i64) { 764 } else { 766 });
        }
        764 => {
            return Some(824);
        }
        765 => {
            return Some(766);
        }
        766 => {
            l.v274 = (0_i64 as i8);
            return Some(if (l.v277 == 1_i64) { 767 } else { 769 });
        }
        767 => {
            return Some(790);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(770);
        }
        770 => {
            l.v292 = 0_i64;
            return Some(771);
        }
        771 => {
            l.v277 = l.v292;
            l.v268 = ((l.v284 as i64) as i128);
            return Some(if (l.v272 == l.v273) { 772 } else { 774 });
        }
        772 => {
            return Some(833);
        }
        773 => {
            return Some(774);
        }
        774 => {
            return Some(747);
        }
        775 => {
            return Some(if ((l.v278.wrapping_add(3_i64)) != 1_i64) { 776 } else { 778 });
        }
        776 => {
            return Some(831);
        }
        777 => {
            return Some(778);
        }
        778 => {
            l.v279 = ((l.v278.wrapping_add(2_i64)) as i32);
            return Some(if ((l.v279 as i64) == 51_i64) { 779 } else { 798 });
        }
        779 => {
            return Some(if ((l.v278.wrapping_add(6_i64)) == 0_i64) { 780 } else { 782 });
        }
        780 => {
            return Some(831);
        }
        781 => {
            return Some(782);
        }
        782 => {
            l.v287 = (l.v278.wrapping_add(5_i64));
            return Some(if (l.v287 != (l.v457 as i64)) { 783 } else { 785 });
        }
        783 => {
            return Some(831);
        }
        784 => {
            return Some(785);
        }
        785 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v288 = (l.v287.wrapping_add(16_i64));
            return Some(if ((l.v288 != l.v141) || (((l.v287.wrapping_add(8_i64)) | (if (l.v288 >= 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64)) { 786 } else { 788 });
        }
        786 => {
            return Some(831);
        }
        787 => {
            return Some(788);
        }
        788 => {
            l.v274 = (0_i64 as i8);
            l.v284 = ((l.v278.wrapping_add(7_i64)) as i128);
            return Some(if (l.v277 == 1_i64) { 789 } else { 796 });
        }
        789 => {
            return Some(790);
        }
        790 => {
            return Some(if ((l.v284 as i64) > (l.v268 as i64)) { 791 } else { 794 });
        }
        791 => {
            return Some(if (l.v276 == (l.v449.wrapping_add(0_i64))) { 792 } else { 793 });
        }
        792 => {
            l.v412 = l.v276;
            l.v392 = (l.v268 as i64);
            l.v426 = ((l.v284 as i64) as u64);
            let _ = sub_1abc80(&[0_i64, 0_i64]);
            l.v284 = ((l.v426 as i64) as i128);
            let _ = ((l.v268 as i64), l.v392);
            l.v276 = l.v412;
            l.v271 = ((l.v385 as i64) as f64);
            l.v275 = (l.v449.wrapping_add(1_i64));
            return Some(793);
        }
        793 => {
            l.v293 = (16_i64.wrapping_mul(l.v276));
            let _ = ((l.v275.wrapping_add(l.v293)), (l.v268 as i64));
            let _ = ((l.v275.wrapping_add((l.v293.wrapping_add(8_i64)))), (l.v284 as i64));
            l.v276 = (l.v276.wrapping_add(1_i64));
            let _ = ((l.v450 as i64), l.v276);
            return Some(794);
        }
        794 => {
            return Some(770);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(770);
        }
        797 => {
            return Some(798);
        }
        798 => {
            return Some(if ((l.v279 as i64) == 50_i64) { 799 } else { 814 });
        }
        799 => {
            return Some(if ((l.v278.wrapping_add(6_i64)) == 0_i64) { 800 } else { 802 });
        }
        _ => None,
    }
}

// split-helper 21/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part20(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1abc80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(831);
        }
        801 => {
            return Some(802);
        }
        802 => {
            l.v285 = (l.v278.wrapping_add(5_i64));
            return Some(if (l.v285 != (l.v457 as i64)) { 803 } else { 805 });
        }
        803 => {
            return Some(831);
        }
        804 => {
            return Some(805);
        }
        805 => {
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v286 = (l.v285.wrapping_add(16_i64));
            return Some(if ((l.v286 != l.v141) || (((l.v285.wrapping_add(8_i64)) | (if (l.v286 >= 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64)) { 806 } else { 808 });
        }
        806 => {
            return Some(831);
        }
        807 => {
            return Some(808);
        }
        808 => {
            return Some(809);
        }
        809 => {
            l.v284 = ((l.v278.wrapping_add(7_i64)) as i128);
            return Some(if (l.v277 == 1_i64) { 810 } else { 812 });
        }
        810 => {
            return Some(790);
        }
        811 => {
            return Some(812);
        }
        812 => {
            return Some(770);
        }
        813 => {
            return Some(814);
        }
        814 => {
            return Some(if (((l.v279 as i64) == 48_i64) && ((l.v278.wrapping_add(6_i64)) != 0_i64)) { 815 } else { 830 });
        }
        815 => {
            l.v280 = (l.v278.wrapping_add(5_i64));
            return Some(if (l.v280 == l.v376) { 816 } else { 829 });
        }
        816 => {
            l.v281 = ((l.v280.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v281 as i64) >= 2_i64) { 817 } else { 828 });
        }
        817 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v282 = ((l.v280.wrapping_add(2_i64)).wrapping_add(56_i64));
            l.v283 = (1_i64 as u64);
            return Some(818);
        }
        818 => {
            return Some(if (((l.v282.wrapping_sub(2_i64)) != (l.v457 as i64)) || ((l.v282 != l.v141) || (((l.v282.wrapping_sub(8_i64)) | (if (l.v282 >= 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64))) { 819 } else { 823 });
        }
        819 => {
            l.v283 = ((l.v283 as i64).wrapping_add(53_i64) as u64);
            l.v282 = (l.v282 as i64).wrapping_add(265_i64);
            return Some(if ((l.v283 as i64) >= (l.v281 as i64)) { 820 } else { 822 });
        }
        820 => {
            return Some(831);
        }
        821 => {
            return Some(822);
        }
        822 => {
            return Some(818);
        }
        823 => {
            l.v284 = ((l.v278.wrapping_add(7_i64)) as i128);
            return Some(824);
        }
        824 => {
            l.v274 = (1_i64 as i8);
            l.v292 = 1_i64;
            return Some(if (l.v277 == 1_i64) { 825 } else { 826 });
        }
        825 => {
            l.v284 = ((l.v268 as i64) as i128);
            return Some(826);
        }
        826 => {
            return Some(771);
        }
        827 => {
            return Some(828);
        }
        828 => {
            return Some(829);
        }
        829 => {
            return Some(830);
        }
        830 => {
            return Some(831);
        }
        831 => {
            return Some(if (l.v272 == l.v273) { 832 } else { 886 });
        }
        832 => {
            let _ = ((l.v284 as i64), (l.v268 as i64));
            l.v292 = l.v277;
            return Some(833);
        }
        833 => {
            return Some(if (l.v292 == 1_i64) { 834 } else { 839 });
        }
        834 => {
            l.v269 = 1_i64;
            return Some(if ((l.v271 as i64) > (l.v284 as i64)) { 835 } else { 838 });
        }
        835 => {
            return Some(if (l.v276 == (l.v449.wrapping_add(0_i64))) { 836 } else { 837 });
        }
        836 => {
            l.v345 = l.v276;
            l.v427 = (l.v284 as i64);
            let _ = sub_1abc80(&[0_i64, 0_i64]);
            let _ = ((l.v284 as i64), l.v427);
            l.v276 = l.v345;
            l.v271 = ((l.v385 as i64) as f64);
            return Some(837);
        }
        837 => {
            l.v294 = (l.v449.wrapping_add(1_i64));
            l.v295 = (16_i64.wrapping_mul(l.v276));
            let _ = (((l.v449.wrapping_add(1_i64)).wrapping_add(l.v295)), (l.v284 as i64));
            let _ = ((l.v294.wrapping_add((l.v295.wrapping_add(8_i64)))), (l.v271 as i64));
            l.v276 = (l.v276.wrapping_add(1_i64));
            let _ = ((l.v450 as i64), l.v276);
            return Some(838);
        }
        838 => {
            return Some(840);
        }
        839 => {
            l.v269 = 1_i64;
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part21(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abc80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(if (l.v276 != 0_i64) { 841 } else { 874 });
        }
        841 => {
            l.v320 = l.v276;
            l.v321 = malloc(&[0_i64]);
            return Some(if (l.v321 != 0_i64) { 842 } else { 872 });
        }
        842 => {
            l.v322 = l.v321;
            l.v323 = (l.v449.wrapping_add(1_i64));
            let _ = (l.v321, (l.v449.wrapping_add(1_i64)));
            let _ = ((l.src as i64), 1_i64);
            let _ = (((l.src as i64).wrapping_add(1_i64)), l.v321);
            let _ = ((l.v465 as i64), 1_i64);
            l.v270 = 1_i64;
            return Some(if (l.v320 == (0_i64.wrapping_add(1_i64))) { 843 } else { 844 });
        }
        843 => {
            l.v324 = 1_i64;
            return Some(861);
        }
        844 => {
            l.v325 = (16_i64.wrapping_mul(l.v320));
            l.v326 = 1_i64;
            l.v327 = 16_i64;
            l.p_src = (l.src as i64);
            return Some(845);
        }
        845 => {
            return Some(846);
        }
        846 => {
            return Some(if true { 847 } else { 856 });
        }
        847 => {
            return Some(if (l.v326 == 0_i64) { 848 } else { 849 });
        }
        848 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(849);
        }
        849 => {
            l.v329 = ((l.v323.wrapping_add(l.v327)) as i128);
            l.v330 = (((l.v322.wrapping_add((l.v326.wrapping_sub(1_i64)))).wrapping_add(1_i64)) as f64);
            return Some(if (((l.v323.wrapping_add(l.v327)).wrapping_sub((l.v330 as i64))) >= ((10000.0_f64).to_bits() as i64)) { 850 } else { 852 });
        }
        850 => {
            return Some(856);
        }
        851 => {
            return Some(852);
        }
        852 => {
            let _ = (((l.v322.wrapping_add((l.v326.wrapping_sub(1_i64)))).wrapping_add(1_i64)), ((l.v329 as i64).wrapping_add(1_i64)));
            l.v327 = (l.v327 as i64).wrapping_add(16_i64);
            return Some(if (l.v325 == l.v327) { 853 } else { 855 });
        }
        853 => {
            return Some(860);
        }
        854 => {
            return Some(855);
        }
        855 => {
            return Some(846);
        }
        856 => {
            return Some(if (l.v326 == (l.src as i64)) { 857 } else { 858 });
        }
        857 => {
            l.v331 = l.p_src;
            l.v413 = l.v325;
            l.v457 = ((l.v323.wrapping_add(l.v327)) as i128);
            let _ = sub_1abc80(&[0_i64, 0_i64]);
            l.v329 = ((l.v457 as i64) as i128);
            l.p_src = l.v331;
            l.v325 = l.v413;
            l.v322 = ((l.src as i64).wrapping_add(1_i64));
            return Some(858);
        }
        858 => {
            let _ = ((l.v322.wrapping_add(0_i64)), (l.v329 as i64));
            let _ = ((l.v465 as i64), l.v326);
            l.v327 = (l.v327 as i64).wrapping_add(16_i64);
            return Some(if (l.v325 != l.v327) { 845 } else { 859 });
        }
        859 => {
            return Some(860);
        }
        860 => {
            l.v322 = ((l.src as i64).wrapping_add(1_i64));
            l.v324 = (l.src as i64);
            l.v270 = (l.v465 as i64);
            l.v8 = l.a2;
            return Some(861);
        }
        861 => {
            return Some(if ((l.v449.wrapping_add(0_i64)) != 0_i64) { 862 } else { 863 });
        }
        862 => {
            let _ = free(&[0_i64]);
            return Some(863);
        }
        863 => {
            let _ = free(&[0_i64]);
            l.v267 = l.v322;
            l.v269 = l.v324;
            return Some(if (((l.v442 as i64).wrapping_add(1_i64)) == 0_i64) { 864 } else { 869 });
        }
        864 => {
            return Some(865);
        }
        865 => {
            let _ = (((l.v442 as i64).wrapping_add(1_i64)), l.v269);
            l.v443 = l.v267;
            let _ = ((l.v444 as i64), l.v270);
            l.v6 = ((l.v432 as i64).wrapping_add(1_i64));
            l.v80 = (l.v432 as i64);
            l.v18 = (l.ptr.wrapping_add(0_i64));
            l.v15 = (l.ptr.wrapping_add(1_i64));
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((l.v468.wrapping_add(1_i64)) != 0_i64) && ((17_i64.wrapping_mul((l.v468.wrapping_add(1_i64)))) != -33_i64)) { 866 } else { 867 });
        }
        866 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_sub(((16_i64.wrapping_mul((l.v468.wrapping_add(1_i64)))).wrapping_sub(16_i64))))]);
            return Some(867);
        }
        867 => {
            return Some(409);
        }
        868 => {
            return Some(869);
        }
        869 => {
            return Some(870);
        }
        870 => {
            let _ = free(&[0_i64]);
            return Some(865);
        }
        871 => {
            return Some(872);
        }
        872 => {
            return Some(873);
        }
        873 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(874);
        }
        874 => {
            return Some(if ((l.v449.wrapping_add(0_i64)) != 0_i64) { 875 } else { 880 });
        }
        875 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            l.v270 = 1_i64;
            return Some(if (((l.v442 as i64).wrapping_add(1_i64)) == 0_i64) { 876 } else { 878 });
        }
        876 => {
            return Some(865);
        }
        877 => {
            return Some(878);
        }
        878 => {
            return Some(870);
        }
        879 => {
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part22(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(881);
        }
        881 => {
            l.v270 = 1_i64;
            return Some(if (((l.v442 as i64).wrapping_add(1_i64)) == 0_i64) { 882 } else { 884 });
        }
        882 => {
            return Some(865);
        }
        883 => {
            return Some(884);
        }
        884 => {
            return Some(870);
        }
        885 => {
            return Some(886);
        }
        886 => {
            return Some(745);
        }
        887 => {
            return Some(888);
        }
        888 => {
            return Some(889);
        }
        889 => {
            return Some(890);
        }
        890 => {
            return Some(if (l.v258 != 0_i64) { 891 } else { 903 });
        }
        891 => {
            l.v264 = 0_i64;
            l.v8 = l.a2;
            return Some(892);
        }
        892 => {
            return Some(if true { 893 } else { 900 });
        }
        893 => {
            l.v265 = l.v257;
            return Some(if (l.v257 == 1_i64) { 894 } else { 896 });
        }
        894 => {
            return Some(900);
        }
        895 => {
            return Some(896);
        }
        896 => {
            l.v257 = (l.v257 as i64).wrapping_add(14_i64);
            l.v259 = (l.v259 as i64).wrapping_sub(56_i64);
            return Some(if (l.v259 == 0_i64) { 897 } else { 899 });
        }
        897 => {
            return Some(901);
        }
        898 => {
            return Some(899);
        }
        899 => {
            return Some(892);
        }
        900 => {
            l.v264 = 1_i64;
            return Some(901);
        }
        901 => {
            l.v141 = (l.v265.wrapping_add(1_i64));
            return Some(735);
        }
        902 => {
            return Some(903);
        }
        903 => {
            return Some(720);
        }
        904 => {
            return Some(905);
        }
        905 => {
            l.v6 = l.v460;
            return Some(906);
        }
        906 => {
            return Some(if (2_i64 != 0_i64) { 907 } else { 1123 });
        }
        907 => {
            l.v6 = (l.v6 as i64).wrapping_add(48_i64);
            return Some(908);
        }
        908 => {
            return Some(if true { 909 } else { 920 });
        }
        909 => {
            l.v142 = (l.v6.wrapping_sub(40_i64));
            return Some(if (l.v142 == -2_i64) { 910 } else { 912 });
        }
        910 => {
            return Some(664);
        }
        911 => {
            return Some(912);
        }
        912 => {
            l.v143 = (l.v6.wrapping_sub(48_i64));
            l.v144 = ((l.v6.wrapping_sub(48_i64)) as f64);
            let _ = ((l.v462.wrapping_add(0_i64)), (l.v6.wrapping_sub(40_i64)));
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v145 = (((l.v6.wrapping_sub(48_i64)).wrapping_add(16_i64)) as i128);
            // field: DemoFrame::events_cap (usize @ +32)
            l.v146 = (((l.v6.wrapping_sub(48_i64)).wrapping_add(32_i64)) as i128);
            l.v463 = ((l.v146 as i64) as i128);
            let _ = ((l.v462.wrapping_add(1_i64)), (l.v145 as i64));
            return Some(if (l.v142 == l.v376) { 913 } else { 915 });
        }
        913 => {
            return Some(920);
        }
        914 => {
            return Some(915);
        }
        915 => {
            let _ = sub_b749a0(&[0_i64]);
            return Some(916);
        }
        916 => {
            l.v6 = (l.v6 as i64).wrapping_add(48_i64);
            // field: DemoFrame::events_len (usize @ +48)
            l.v19 = (l.v143.wrapping_add(48_i64));
            return Some(if (l.v19 == l.v141) { 917 } else { 919 });
        }
        917 => {
            return Some(669);
        }
        918 => {
            return Some(919);
        }
        919 => {
            return Some(908);
        }
        _ => None,
    }
}

// split-helper 24/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part23(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_b772b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9d4c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9d9d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            l.v147 = (l.v462.wrapping_add(1_i64));
            l.v23 = (l.v462.wrapping_add(2_i64));
            l.v12 = ((l.v463 as i64) as u64);
            return Some(if ((l.v463 as i64) == 0_i64) { 921 } else { 925 });
        }
        921 => {
            return Some(if ((l.v462.wrapping_add(1_i64)) != 0_i64) { 922 } else { 923 });
        }
        922 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(923);
        }
        923 => {
            return Some(916);
        }
        924 => {
            return Some(925);
        }
        925 => {
            l.v148 = (l.v462.wrapping_add(2_i64));
            l.size = ((l.v144 as i64) as f64);
            return Some(if ((l.v462.wrapping_add(2_i64)) <= -9223372036854775799_i64) { 926 } else { 934 });
        }
        926 => {
            l.n = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v148 == -9223372036854775806_i64) { 927 } else { 931 });
        }
        927 => {
            l.v149 = ((l.v462.wrapping_add(2_i64)).wrapping_add(2_i64));
            return Some(if ((l.v149 >= 0_i64) || (((l.v462.wrapping_add(2_i64)).wrapping_add(8_i64)) != 0_i64)) { 928 } else { 930 });
        }
        928 => {
            l.v168 = (l.v462.wrapping_add(2_i64));
            let _ = sub_b772b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v23 = l.v168;
            l.n = ((l.src as i64).wrapping_add(1_i64));
            l.v401 = (l.src as i64);
            l.v19 = (l.v465 as i64);
            return Some(943);
        }
        929 => {
            return Some(930);
        }
        930 => {
            return Some(931);
        }
        931 => {
            return Some(932);
        }
        932 => {
            l.v19 = 0_i64;
            l.v401 = 0_i64;
            return Some(943);
        }
        933 => {
            return Some(934);
        }
        934 => {
            l.n = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v148 != -1_i64) { 935 } else { 937 });
        }
        935 => {
            return Some(932);
        }
        936 => {
            return Some(937);
        }
        937 => {
            l.v19 = ((l.v462.wrapping_add(2_i64)).wrapping_add(3_i64));
            return Some(if (l.v19 < 0_i64) { 938 } else { 940 });
        }
        938 => {
            return Some(234);
        }
        939 => {
            return Some(940);
        }
        940 => {
            l.desta = (l.v462.wrapping_add(2_i64));
            return Some(if (l.v19 == 0_i64) { 941 } else { 1121 });
        }
        941 => {
            l.v19 = 0_i64;
            l.v401 = 0_i64;
            return Some(942);
        }
        942 => {
            l.v23 = l.desta;
            return Some(943);
        }
        943 => {
            l.v351 = l.v19;
            l.v150 = ((8_i64.wrapping_mul((l.v12 as i64))).wrapping_sub(8_i64));
            l.v19 = (5_i64.wrapping_mul(l.v150));
            l.v403 = ((l.v12 as i64).wrapping_sub(1_i64));
            l.destb = l.v23;
            return Some(if ((l.v12 as i64) == 1_i64) { 944 } else { 945 });
        }
        944 => {
            l.v151 = 0_i64;
            return Some(951);
        }
        945 => {
            l.v151 = malloc(&[(0_i64.wrapping_mul(l.v150))]);
            l.v23 = l.destb;
            return Some(if (l.v151 == 0_i64) { 946 } else { 950 });
        }
        946 => {
            return Some(947);
        }
        947 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(948);
        }
        948 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(123);
        }
        949 => {
            return Some(950);
        }
        950 => {
            return Some(951);
        }
        951 => {
            l.v379 = l.v151;
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add(40_i64)), 0_i64]);
            l.v152 = ((l.size as i64) as f64);
            l.v153 = (((l.size as i64).wrapping_sub(((l.v447 as i64).wrapping_add(1_i64)))) as f64);
            l.v154 = l.v351;
            l.v19 = l.v376;
            return Some(match l.v351 {
                1_i64 => 953, /* unrecovered variant at 0x605ae0 */
                2_i64 => 957, /* unrecovered variant at 0x605ae0 */
                3_i64 => 1005, /* unrecovered variant at 0x605ae0 */
                5_i64 => 1055, /* unrecovered variant at 0x605ae0 */
                _ => 1115, /* unrecovered default arm at 0x605ae0 */
            });
        }
        952 => {
            return Some(953);
        }
        953 => {
            return Some(if (((l.v12 as i64) != 1_i64) && ((l.n == 48_i64) && (l.v379 == l.v376))) { 954 } else { 955 });
        }
        954 => {
            l.s2e = (((l.size as i64).wrapping_sub(((l.v447 as i64).wrapping_add(1_i64)))) as f64);
            let _ = sub_b9d4c0(&[(0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = sub_b9d9d0(&[(0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(8_i64))]);
            l.v154 = l.v351;
            l.v153 = ((l.s2e as i64) as f64);
            l.v152 = ((l.size as i64) as f64);
            return Some(955);
        }
        955 => {
            return Some(1116);
        }
        956 => {
            return Some(957);
        }
        957 => {
            return Some(if (l.n != 29791_i64) { 958 } else { 960 });
        }
        958 => {
            return Some(1116);
        }
        959 => {
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part24(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abf90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            l.v448 = (1_i64 as i8);
            l.v156 = 1_i64;
            l.v157 = 8_i64;
            return Some(if ((l.v12 as i64) <= 2_i64) { 961 } else { 962 });
        }
        961 => {
            l.v163 = 0_i64;
            l.v158 = l.v379;
            return Some(1003);
        }
        962 => {
            l.v158 = l.v379;
            return Some(if ((l.v379.wrapping_add(5_i64)) == l.v376) { 963 } else { 1001 });
        }
        963 => {
            l.s2c = (((l.size as i64).wrapping_sub(((l.v447 as i64).wrapping_add(1_i64)))) as f64);
            l.v159 = (l.v379.wrapping_add(8_i64));
            return Some(if (l.v159 != 0_i64) { 964 } else { 1000 });
        }
        964 => {
            l.v12 = ((l.v379.wrapping_add(7_i64)) as u64);
            l.v19 = (l.v379.wrapping_add(8_i64));
            l.v351 = (8_i64.wrapping_mul(l.v159));
            l.v160 = sub_308640(&[(0_i64.wrapping_mul(l.v159)), 0_i64]);
            return Some(if (l.v160 == 0_i64) { 965 } else { 967 });
        }
        965 => {
            return Some(124);
        }
        966 => {
            return Some(967);
        }
        967 => {
            l.v157 = l.v160;
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            l.v161 = ((l.v12 as i64).wrapping_add(16_i64));
            l.v162 = 0_i64;
            l.v163 = l.v19;
            return Some(968);
        }
        968 => {
            let _ = ((l.v170 as i64), ((l.v161.wrapping_sub(2_i64)).wrapping_neg()));
            return Some(if ((l.v170 as i64) == 4_i64) { 969 } else { 970 });
        }
        969 => {
            l.v169 = ((l.v161.wrapping_sub(1_i64)) as f64);
            return Some(979);
        }
        970 => {
            return Some(if ((l.v170 as i64) == 3_i64) { 971 } else { 972 });
        }
        971 => {
            l.v169 = ((l.v161.wrapping_sub(2_i64)) as f64);
            return Some(978);
        }
        972 => {
            l.v169 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v170 as i64) == 2_i64) { 973 } else { 977 });
        }
        973 => {
            l.v171 = (l.v161 as f64);
            return Some(if ((l.v161.wrapping_sub(8_i64)) != 0_i64) { 974 } else { 975 });
        }
        974 => {
            l.v169 = ((((l.v171 as i64) as i32) as i64) as f64);
            return Some(976);
        }
        975 => {
            l.v172 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v171 as i64), 0_i64]), 0_i64]) as i128);
            l.v169 = (((_mm_unpackhi_pd(&[(l.v172 as i64), (l.v172 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v172 as i64).wrapping_add(0_i64)))) as f64);
            return Some(976);
        }
        976 => {
            return Some(977);
        }
        977 => {
            return Some(978);
        }
        978 => {
            return Some(979);
        }
        979 => {
            let _ = ((l.v157.wrapping_add((8_i64.wrapping_mul(0_i64)))), (l.v169 as i64));
            l.v161 = (l.v161 as i64).wrapping_add(5_i64);
            return Some(if (l.v19 != l.v162) { 968 } else { 980 });
        }
        980 => {
            l.v152 = ((l.size as i64) as f64);
            l.v158 = l.v379;
            l.v153 = ((l.s2c as i64) as f64);
            l.v19 = l.v353;
            l.v188 = l.v371;
            l.v156 = 1_i64;
            return Some(981);
        }
        981 => {
            l.v192 = (l.v442 as i64);
            return Some(if ((l.v442 as i64) == ((l.v440 as i64).wrapping_add(1_i64))) { 982 } else { 983 });
        }
        982 => {
            l.v389 = l.v157;
            l.s2g = ((l.v153 as i64) as f64);
            l.v373 = l.v188;
            l.v351 = l.v163;
            l.v358 = l.v156;
            let _ = sub_1abf90(&[(0_i64.wrapping_add(8_i64))]);
            l.v156 = l.v358;
            l.v163 = l.v351;
            l.v157 = l.v389;
            l.v188 = l.v373;
            l.v153 = ((l.s2g as i64) as f64);
            l.v158 = l.v379;
            l.v152 = ((l.size as i64) as f64);
            return Some(983);
        }
        983 => {
            l.v193 = l.v441;
            l.v194 = (9_i64.wrapping_mul(l.v192));
            let _ = ((l.v441.wrapping_add(l.v194)), l.v156);
            let _ = ((l.v193.wrapping_add((l.v194.wrapping_add(1_i64)))), l.v163);
            let _ = ((l.v193.wrapping_add((l.v194.wrapping_add(2_i64)))), l.v157);
            let _ = ((l.v193.wrapping_add((l.v194.wrapping_add(3_i64)))), l.v163);
            let _ = ((l.v193.wrapping_add((l.v194.wrapping_add(4_i64)))), l.v19);
            let _ = ((l.v193.wrapping_add((l.v194.wrapping_add(5_i64)))), l.v367);
            let _ = ((l.v193.wrapping_add((l.v194.wrapping_add(6_i64)))), l.v188);
            let _ = ((l.v193.wrapping_add((l.v194.wrapping_add(7_i64)))), (l.v153 as i64));
            let _ = ((l.v193.wrapping_add((l.v194.wrapping_add(8_i64)))), (l.v152 as i64));
            let _ = ((l.v442 as i64), (l.v192.wrapping_add(1_i64)));
            l.v195 = l.v403;
            return Some(if (l.v403 != 0_i64) { 984 } else { 987 });
        }
        984 => {
            l.v372 = l.v188;
            l.v357 = l.v19;
            l.v19 = l.v158;
            return Some(985);
        }
        985 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v19 = (l.v19 as i64).wrapping_add(40_i64);
            l.v195 = (l.v195 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v195 != 0_i64) { 985 } else { 986 });
        }
        986 => {
            let _ = free(&[0_i64]);
            l.v186 = l.v357;
            l.v187 = l.v367;
            l.v188 = l.v372;
            return Some(988);
        }
        987 => {
            l.v186 = l.v19;
            l.v187 = l.v367;
            return Some(988);
        }
        988 => {
            return Some(989);
        }
        989 => {
            l.v371 = l.v188;
            return Some(if (l.v401 != 0_i64) { 990 } else { 991 });
        }
        990 => {
            l.v196 = l.v186;
            l.v19 = l.v187;
            let _ = free(&[0_i64]);
            l.v353 = l.v196;
            l.v367 = l.v19;
            return Some(992);
        }
        991 => {
            l.v353 = l.v186;
            l.v367 = l.v187;
            return Some(992);
        }
        992 => {
            return Some(993);
        }
        993 => {
            l.v12 = (l.destb as u64);
            let _ = sub_b749a0(&[0_i64]);
            return Some(if (l.v147 != 0_i64) { 994 } else { 995 });
        }
        994 => {
            let _ = free(&[0_i64]);
            return Some(995);
        }
        995 => {
            return Some(if (l.v6 == l.v141) { 996 } else { 998 });
        }
        996 => {
            return Some(669);
        }
        997 => {
            return Some(998);
        }
        998 => {
            return Some(906);
        }
        999 => {
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part25(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            l.v163 = 0_i64;
            l.v152 = ((l.size as i64) as f64);
            l.v153 = (((l.size as i64).wrapping_sub(((l.v447 as i64).wrapping_add(1_i64)))) as f64);
            return Some(1002);
        }
        1001 => {
            l.v163 = 0_i64;
            return Some(1002);
        }
        1002 => {
            return Some(1003);
        }
        1003 => {
            l.v19 = l.v353;
            l.v188 = l.v371;
            return Some(981);
        }
        1004 => {
            return Some(1005);
        }
        1005 => {
            l.s2b = (((l.size as i64).wrapping_sub(((l.v447 as i64).wrapping_add(1_i64)))) as f64);
            l.v155 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            l.v154 = l.v351;
            l.v153 = ((l.s2b as i64) as f64);
            l.v152 = ((l.size as i64) as f64);
            return Some(if ((l.v155 as i64) != 0_i64) { 1006 } else { 1008 });
        }
        1006 => {
            return Some(1116);
        }
        1007 => {
            return Some(1008);
        }
        1008 => {
            return Some(if ((l.v12 as i64) == 1_i64) { 1009 } else { 1010 });
        }
        1009 => {
            let _ = ((l.src as i64), -9223372036854775808_i64);
            l.v450 = ((l.v465 as i64) as i128);
            l.v451 = l.v466;
            let _ = (l.v449, __PAIR128__(&[((l.src as i64).wrapping_add(1_i64)), -9223372036854775808_i64]));
            return Some(1011);
        }
        1010 => {
            let _ = sub_613a90(&[0_i64, 0_i64]);
            let _ = ((l.src as i64), -9223372036854775808_i64);
            let _ = sub_b749a0(&[0_i64]);
            return Some(1011);
        }
        1011 => {
            l.v173 = 8_i64;
            return Some(if (((l.v449.wrapping_add(0_i64)) == -9223372036854775800_i64) && (((l.v450 as i64).wrapping_add(1_i64)) != 0_i64)) { 1012 } else { 1052 });
        }
        1012 => {
            l.v174 = (l.v450 as i64);
            l.v175 = (80_i64.wrapping_mul(((l.v450 as i64).wrapping_add(1_i64))));
            l.v176 = (80_i64.wrapping_mul(((l.v450 as i64).wrapping_add(1_i64))));
            l.v177 = (l.v450 as i64);
            return Some(1013);
        }
        1013 => {
            return Some(if ((l.v177 != -1_i64) || (((l.v177.wrapping_add(24_i64)) != 4_i64) || ((l.v177.wrapping_add(16_i64)) != 1953066601_i64))) { 1014 } else { 1018 });
        }
        1014 => {
            l.v177 = (l.v177 as i64).wrapping_add(80_i64);
            l.v176 = (l.v176 as i64).wrapping_sub(80_i64);
            return Some(if (l.v176 == 0_i64) { 1015 } else { 1017 });
        }
        1015 => {
            l.v387 = 0_i64;
            l.v351 = 0_i64;
            return Some(1033);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            return Some(1013);
        }
        1018 => {
            l.v387 = 0_i64;
            return Some(if ((l.v177.wrapping_add(40_i64)) != l.v376) { 1019 } else { 1021 });
        }
        1019 => {
            l.v351 = 0_i64;
            return Some(1033);
        }
        1020 => {
            return Some(1021);
        }
        1021 => {
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v351 = (l.v177.wrapping_add(64_i64));
            return Some(if (l.v351 == 0_i64) { 1022 } else { 1024 });
        }
        1022 => {
            l.v351 = 0_i64;
            return Some(1033);
        }
        1023 => {
            return Some(1024);
        }
        1024 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v429 = (l.v177.wrapping_add(56_i64));
            l.v371 = (40_i64.wrapping_mul(l.v351));
            l.v387 = sub_308640(&[(0_i64.wrapping_mul(l.v351)), 0_i64]);
            return Some(if (l.v387 == 0_i64) { 1025 } else { 1027 });
        }
        1025 => {
            return Some(1129);
        }
        1026 => {
            return Some(1027);
        }
        1027 => {
            l.v178 = 0_i64;
            l.v179 = 0_i64;
            return Some(1028);
        }
        1028 => {
            return Some(if (l.v371 == l.v178) { 1029 } else { 1031 });
        }
        1029 => {
            return Some(1032);
        }
        1030 => {
            return Some(1031);
        }
        1031 => {
            l.v354 = (l.v179.wrapping_add(1_i64));
            l.v368 = l.v178;
            let _ = sub_613a90(&[0_i64, (0_i64.wrapping_add(l.v178))]);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v387.wrapping_add((l.v368.wrapping_add(32_i64)))), l.v466);
            l.v180 = ((l.src as i64) as i128);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v387.wrapping_add((l.v368.wrapping_add(16_i64)))), (l.v465 as i64));
            let _ = ((l.v387.wrapping_add(l.v368)), (l.v180 as i64));
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            l.v178 = (l.v368.wrapping_add(40_i64));
            l.v179 = l.v354;
            return Some(if (l.v351 != l.v354) { 1028 } else { 1032 });
        }
        1032 => {
            return Some(1033);
        }
        1033 => {
            return Some(1034);
        }
        1034 => {
            return Some(if ((l.v174 != -1_i64) || (((l.v174.wrapping_add(24_i64)) != 6_i64) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v174.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64))) { 1035 } else { 1039 });
        }
        1035 => {
            l.v174 = (l.v174 as i64).wrapping_add(80_i64);
            l.v175 = (l.v175 as i64).wrapping_sub(80_i64);
            return Some(if (l.v175 == 0_i64) { 1036 } else { 1038 });
        }
        1036 => {
            return Some(1050);
        }
        1037 => {
            return Some(1038);
        }
        1038 => {
            return Some(1034);
        }
        1039 => {
            return Some(if (((l.v174.wrapping_add(40_i64)) == l.v376) && (({ l.v356 = (l.v174.wrapping_add(64_i64)); (l.v356 as i64) }) != 0_i64)) { 1040 } else { 1049 });
        }
        _ => None,
    }
}

// split-helper 27/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part26(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9d4c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9d9d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v431 = (l.v174.wrapping_add(56_i64));
            l.v371 = (40_i64.wrapping_mul(l.v356));
            l.v370 = sub_308640(&[(0_i64.wrapping_mul(l.v356)), 0_i64]);
            return Some(if (l.v370 == 0_i64) { 1041 } else { 1043 });
        }
        1041 => {
            return Some(1129);
        }
        1042 => {
            return Some(1043);
        }
        1043 => {
            l.v189 = 0_i64;
            l.v190 = 0_i64;
            return Some(1044);
        }
        1044 => {
            return Some(if (l.v371 == l.v189) { 1045 } else { 1047 });
        }
        1045 => {
            return Some(1048);
        }
        1046 => {
            return Some(1047);
        }
        1047 => {
            l.v190 = (l.v190 as i64).wrapping_add(1_i64) as i64;
            let _ = sub_613a90(&[0_i64, (0_i64.wrapping_add(l.v189))]);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v370.wrapping_add((l.v189.wrapping_add(32_i64)))), l.v466);
            l.v191 = ((l.src as i64) as i128);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v370.wrapping_add((l.v189.wrapping_add(16_i64)))), (l.v465 as i64));
            let _ = ((l.v370.wrapping_add(l.v189)), (l.v191 as i64));
            l.v189 = (l.v189 as i64).wrapping_add(40_i64);
            return Some(if (l.v356 != l.v190) { 1044 } else { 1048 });
        }
        1048 => {
            l.v173 = l.v370;
            l.v181 = l.v356;
            return Some(1051);
        }
        1049 => {
            return Some(1050);
        }
        1050 => {
            l.v181 = 0_i64;
            l.v173 = 8_i64;
            return Some(1051);
        }
        1051 => {
            return Some(1053);
        }
        1052 => {
            l.v351 = 0_i64;
            l.v387 = 0_i64;
            l.v181 = 0_i64;
            return Some(1053);
        }
        1053 => {
            l.v19 = l.v181;
            let _ = sub_b9d4c0(&[0_i64, 0_i64, 0_i64]);
            l.v367 = l.v173;
            let _ = sub_b9d9d0(&[0_i64, 0_i64, (0_i64.wrapping_add(8_i64))]);
            let _ = sub_b749a0(&[0_i64]);
            l.v156 = 2_i64;
            l.v188 = l.v19;
            l.v152 = ((l.size as i64) as f64);
            l.v158 = l.v379;
            l.v153 = ((l.s2b as i64) as f64);
            l.v157 = l.v387;
            l.v163 = l.v351;
            return Some(981);
        }
        1054 => {
            return Some(1055);
        }
        1055 => {
            l.s2d = (((l.size as i64).wrapping_sub(((l.v447 as i64).wrapping_add(1_i64)))) as f64);
            l.v164 = (bcmp(&[0_i64, 0_i64, 0_i64]) as i32);
            l.v154 = l.v351;
            l.v153 = ((l.s2d as i64) as f64);
            l.v152 = ((l.size as i64) as f64);
            return Some(if ((l.v164 as i64) != 0_i64) { 1056 } else { 1058 });
        }
        1056 => {
            return Some(1116);
        }
        1057 => {
            return Some(1058);
        }
        1058 => {
            return Some(if ((l.v12 as i64) == 1_i64) { 1059 } else { 1060 });
        }
        1059 => {
            let _ = ((l.src as i64), -9223372036854775808_i64);
            l.v450 = ((l.v465 as i64) as i128);
            l.v451 = l.v466;
            let _ = (l.v449, __PAIR128__(&[((l.src as i64).wrapping_add(1_i64)), -9223372036854775808_i64]));
            return Some(1061);
        }
        1060 => {
            let _ = sub_613a90(&[0_i64, 0_i64]);
            let _ = ((l.src as i64), -9223372036854775808_i64);
            let _ = sub_b749a0(&[0_i64]);
            return Some(1061);
        }
        1061 => {
            return Some(if (((l.v449.wrapping_add(0_i64)) != -9223372036854775800_i64) || (((l.v450 as i64).wrapping_add(1_i64)) == 0_i64)) { 1062 } else { 1064 });
        }
        1062 => {
            return Some(1108);
        }
        1063 => {
            return Some(1064);
        }
        1064 => {
            l.v19 = (l.v450 as i64);
            l.v12 = ((80_i64.wrapping_mul(((l.v450 as i64).wrapping_add(1_i64)))) as u64);
            l.v351 = (80_i64.wrapping_mul(((l.v450 as i64).wrapping_add(1_i64))));
            l.v355 = (l.v450 as i64);
            return Some(1065);
        }
        1065 => {
            return Some(if ((l.v19 != -1_i64) || (((l.v19.wrapping_add(24_i64)) != 5_i64) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v19.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64))) { 1066 } else { 1070 });
        }
        1066 => {
            l.v19 = (l.v19 as i64).wrapping_add(80_i64);
            l.v12 = ((l.v12 as i64).wrapping_sub(80_i64) as u64);
            return Some(if ((l.v12 as i64) == 0_i64) { 1067 } else { 1069 });
        }
        1067 => {
            return Some(1108);
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            return Some(1065);
        }
        1070 => {
            return Some(if ((l.v19.wrapping_add(40_i64)) != -1_i64) { 1071 } else { 1073 });
        }
        1071 => {
            return Some(1108);
        }
        1072 => {
            return Some(1073);
        }
        1073 => {
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v388 = (l.v19.wrapping_add(56_i64));
            // field: DemoFrame::delta_time (f64 @ +64)
            l.v19 = (l.v19.wrapping_add(64_i64));
            l.v369 = l.v439;
            l.v371 = (56_i64.wrapping_mul((l.v440 as i64)));
            l.v430 = (l.v440 as i64);
            return Some(if ((l.v440 as i64) != 0_i64) { 1074 } else { 1081 });
        }
        1074 => {
            l.v12 = (0_i64 as u64);
            return Some(1075);
        }
        1075 => {
            return Some(if (((l.v369.wrapping_add(((l.v12 as i64).wrapping_add(48_i64)))) != l.v19) || (bcmp(&[(0_i64.wrapping_add(((l.v12 as i64).wrapping_add(40_i64)))), 0_i64, 0_i64]) != 0_i64)) { 1076 } else { 1080 });
        }
        1076 => {
            l.v12 = ((l.v12 as i64).wrapping_add(56_i64) as u64);
            return Some(if (l.v371 == (l.v12 as i64)) { 1077 } else { 1079 });
        }
        1077 => {
            return Some(1082);
        }
        1078 => {
            return Some(1079);
        }
        1079 => {
            return Some(1075);
        }
        _ => None,
    }
}

// split-helper 28/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part27(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1abf90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ac150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(1107);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            return Some(if (l.v19 < 0_i64) { 1083 } else { 1085 });
        }
        1083 => {
            return Some(234);
        }
        1084 => {
            return Some(1085);
        }
        1085 => {
            l.v12 = (l.v19 as u64);
            return Some(if (l.v19 != 0_i64) { 1086 } else { 1090 });
        }
        1086 => {
            l.v467 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v467 == 0_i64) { 1087 } else { 1089 });
        }
        1087 => {
            return Some(1128);
        }
        1088 => {
            return Some(1089);
        }
        1089 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(1091);
        }
        1090 => {
            l.v467 = (0_i64.wrapping_add(1_i64));
            return Some(1091);
        }
        1091 => {
            l.v197 = l.v355;
            return Some(1092);
        }
        1092 => {
            return Some(if ((l.v197 != -1_i64) || (((l.v197.wrapping_add(24_i64)) != 10_i64) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v197.wrapping_add(16_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64))) { 1093 } else { 1097 });
        }
        1093 => {
            l.v197 = (l.v197 as i64).wrapping_add(80_i64);
            l.v351 = (l.v351 as i64).wrapping_sub(80_i64);
            return Some(if (l.v351 == 0_i64) { 1094 } else { 1096 });
        }
        1094 => {
            return Some(1099);
        }
        1095 => {
            return Some(1096);
        }
        1096 => {
            return Some(1092);
        }
        1097 => {
            return Some(if ((l.v197.wrapping_add(40_i64)) != -9223372036854775806_i64) { 1098 } else { 1101 });
        }
        1098 => {
            return Some(1099);
        }
        1099 => {
            l.v19 = 0_i64;
            return Some(1104);
        }
        1100 => {
            return Some(1101);
        }
        1101 => {
            l.v198 = l.v197;
            // field: DemoFrame::timestamp (f64 @ +56)
            l.v351 = (l.v197.wrapping_add(56_i64));
            l.v19 = 1_i64;
            return Some(if ((l.v198.wrapping_add(48_i64)) == 0_i64) { 1102 } else { 1103 });
        }
        1102 => {
            l.v19 = (if (l.v351 >= 0_i64) { 1_i64 } else { 0_i64 });
            return Some(1103);
        }
        1103 => {
            return Some(1104);
        }
        1104 => {
            return Some(if (l.v430 == ((l.v438 as i64).wrapping_add(1_i64))) { 1105 } else { 1106 });
        }
        1105 => {
            let _ = sub_1ac150(&[(0_i64.wrapping_add(8_i64))]);
            l.v369 = l.v439;
            return Some(1106);
        }
        1106 => {
            let _ = ((l.v369.wrapping_add(l.v371)), l.v19);
            let _ = ((l.v369.wrapping_add((l.v371.wrapping_add(8_i64)))), l.v351);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v369.wrapping_add((l.v371.wrapping_add(16_i64)))), 1_i64);
            // field: DemoFrame::payload_len (usize @ +24)
            let _ = ((l.v369.wrapping_add((l.v371.wrapping_add(24_i64)))), (l.size as i64));
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v369.wrapping_add((l.v371.wrapping_add(32_i64)))), (l.v12 as i64));
            // field: DemoFrame::events_ptr (*const DemoEvent @ +40)
            let _ = ((l.v369.wrapping_add((l.v371.wrapping_add(40_i64)))), l.v467);
            // field: DemoFrame::events_len (usize @ +48)
            let _ = ((l.v369.wrapping_add((l.v371.wrapping_add(48_i64)))), (l.v12 as i64));
            let _ = ((l.v440 as i64), (l.v430.wrapping_add(1_i64)));
            return Some(1107);
        }
        1107 => {
            return Some(1108);
        }
        1108 => {
            l.v182 = malloc(&[0_i64]);
            return Some(if (l.v182 == 0_i64) { 1109 } else { 1111 });
        }
        1109 => {
            return Some(948);
        }
        1110 => {
            return Some(1111);
        }
        1111 => {
            l.v19 = l.v182;
            let _ = ((l.v182.wrapping_add(4_i64)), 108_i64);
            let _ = (l.v182, 1818321759_i64);
            let _ = sub_b749a0(&[0_i64]);
            l.v183 = (l.v442 as i64);
            return Some(if ((l.v442 as i64) == ((l.v440 as i64).wrapping_add(1_i64))) { 1112 } else { 1113 });
        }
        1112 => {
            let _ = sub_1abf90(&[(0_i64.wrapping_add(8_i64))]);
            return Some(1113);
        }
        1113 => {
            l.v184 = l.v441;
            l.v185 = (9_i64.wrapping_mul(l.v183));
            let _ = ((l.v441.wrapping_add(l.v185)), 0_i64);
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(1_i64)))), 5_i64);
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(2_i64)))), l.v19);
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(3_i64)))), 5_i64);
            l.v186 = l.v403;
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(4_i64)))), l.v403);
            l.v187 = l.v379;
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(5_i64)))), l.v379);
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(6_i64)))), l.v403);
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(7_i64)))), (l.s2d as i64));
            let _ = ((l.v184.wrapping_add((l.v185.wrapping_add(8_i64)))), (l.size as i64));
            let _ = ((l.v442 as i64), (l.v183.wrapping_add(1_i64)));
            l.v188 = l.v403;
            return Some(989);
        }
        1114 => {
            return Some(1115);
        }
        1115 => {
            return Some(1116);
        }
        1116 => {
            l.v165 = (l.v442 as i64);
            return Some(if ((l.v442 as i64) == ((l.v440 as i64).wrapping_add(1_i64))) { 1117 } else { 1118 });
        }
        1117 => {
            l.s2f = ((l.v153 as i64) as f64);
            let _ = sub_1abf90(&[(0_i64.wrapping_add(8_i64))]);
            l.v154 = l.v351;
            l.v153 = ((l.s2f as i64) as f64);
            l.v152 = ((l.size as i64) as f64);
            return Some(1118);
        }
        1118 => {
            l.v166 = l.v441;
            l.v167 = (9_i64.wrapping_mul(l.v165));
            let _ = ((l.v441.wrapping_add(l.v167)), 0_i64);
            let _ = ((l.v166.wrapping_add((l.v167.wrapping_add(1_i64)))), l.v401);
            let _ = ((l.v166.wrapping_add((l.v167.wrapping_add(2_i64)))), l.n);
            let _ = ((l.v166.wrapping_add((l.v167.wrapping_add(3_i64)))), l.v154);
            let _ = ((l.v166.wrapping_add((l.v167.wrapping_add(4_i64)))), l.v403);
            let _ = ((l.v166.wrapping_add((l.v167.wrapping_add(5_i64)))), l.v379);
            let _ = ((l.v166.wrapping_add((l.v167.wrapping_add(6_i64)))), l.v403);
            let _ = ((l.v166.wrapping_add((l.v167.wrapping_add(7_i64)))), (l.v153 as i64));
            let _ = ((l.v166.wrapping_add((l.v167.wrapping_add(8_i64)))), (l.v152 as i64));
            let _ = ((l.v442 as i64), (l.v165.wrapping_add(1_i64)));
            l.v353 = l.v403;
            l.v367 = l.v379;
            l.v371 = l.v403;
            return Some(993);
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/29 | addr=0x605ae0 | source=crates/kr-protocol/src/demo.rs:98 | blocks=1120..1130
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_605ae0_part28(l: &mut Locals605AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_609cd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1121);
        }
        1121 => {
            return Some(1123);
        }
        1122 => {
            return Some(906);
        }
        1123 => {
            l.v352 = ((l.v462.wrapping_add(2_i64)).wrapping_add(2_i64));
            l.n = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.n != 0_i64) { 1124 } else { 1126 });
        }
        1124 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v401 = l.v19;
            return Some(942);
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            return Some(1127);
        }
        1127 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1128);
        }
        1128 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1129);
        }
        1129 => {
            l.v350 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_609cd0(&[0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x605ae0 | size=16874B | source=crates/kr-protocol/src/demo.rs:98
// attributed_module=kr_protocol::demo | attr_crate=kr-protocol | attr_source=crates/kr-protocol/src/demo.rs:244 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_605ae0(mut a1: i64, mut a2: i64, mut a3: i32, mut a4: i64, mut a5: i64, mut a6: f64) {
    let mut l = Locals605AE0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        dest: 0_i64,
        desta: 0_i64,
        destb: 0_i64,
        destc: 0_i64,
        i: 0_i64,
        n: 0_i64,
        p_src: 0_i64,
        ptr: 0_i64,
        s2: 0_i64,
        s2b: 0.0_f64,
        s2c: 0.0_f64,
        s2d: 0.0_f64,
        s2e: 0.0_f64,
        s2f: 0.0_f64,
        s2g: 0.0_f64,
        size: 0.0_f64,
        src: 0_i128,
        v10: 0_u64,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: false,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0.0_f64,
        v116: 0.0_f64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_u64,
        v123: 0_u64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0.0_f64,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0.0_f64,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0.0_f64,
        v153: 0.0_f64,
        v154: 0_i64,
        v155: 0_i32,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i32,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0.0_f64,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0.0_f64,
        v172: 0_i128,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i128,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i128,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0.0_f64,
        v201: 0_i64,
        v202: 0_u64,
        v203: 0_u64,
        v204: 0_i128,
        v207: 0_i32,
        v208: 0_u64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_u64,
        v212: 0_u64,
        v213: 0_i64,
        v214: 0_u64,
        v215: 0_i64,
        v216: 0_u8,
        v217: 0_i64,
        v218: 0_u64,
        v219: 0_u64,
        v22: 0_i64,
        v220: 0_u64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_u64,
        v225: 0_i64,
        v226: 0_u64,
        v227: 0_i64,
        v228: 0_u64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0.0_f64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i128,
        v253: 0_i128,
        v254: 0_u64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_u64,
        v260: 0_u64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i32,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i128,
        v269: 0_i64,
        v27: 0_u64,
        v270: 0_i64,
        v271: 0.0_f64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i8,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i32,
        v28: 0.0_f64,
        v280: 0_i64,
        v281: 0_u64,
        v282: 0_i64,
        v283: 0_u64,
        v284: 0_i128,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_u64,
        v29: 0_i128,
        v290: 0_i64,
        v291: 0_u64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_u64,
        v297: 0_u64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i128,
        v307: 0_i64,
        v308: 0_i128,
        v309: 0_i128,
        v31: 0_i128,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i128,
        v315: 0_i128,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v329: 0_i128,
        v33: 0_i64,
        v330: 0.0_f64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i128,
        v342: 0.0_f64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i128,
        v348: 0_i128,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0.0_f64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v36: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i8,
        v376: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_u64,
        v382: 0_i8,
        v383: 0.0_f64,
        v384: 0_i64,
        v385: 0.0_f64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i128,
        v391: 0_u64,
        v392: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0.0_f64,
        v40: 0_i64,
        v400: 0.0_f64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v409: 0_i64,
        v41: false,
        v410: 0_i64,
        v411: 0_i8,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_u64,
        v415: 0_u64,
        v416: 0_u64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0.0_f64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_u64,
        v425: 0_i64,
        v426: 0_u64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i128,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i128,
        v437: 0_i64,
        v438: 0_i128,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i128,
        v441: 0_i64,
        v442: 0_i128,
        v443: 0_i64,
        v444: 0_i128,
        v445: 0_i64,
        v446: 0_i128,
        v447: 0_i128,
        v448: 0_i8,
        v449: 0_i64,
        v45: 0_i64,
        v450: 0_i128,
        v451: 0_i64,
        v453: 0_i64,
        v455: 0_i64,
        v457: 0_i128,
        v458: 0.0_f64,
        v459: 0.0_f64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i128,
        v465: 0_i128,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i128,
        v47: 0_i64,
        v470: 0_i128,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i8,
        v474: 0.0_f64,
        v475: 0_i64,
        v476: 0_u64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v49: 0.0_f64,
        v50: 0_i64,
        v51: 0_i64,
        v52: false,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0.0_f64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0.0_f64,
        v64: 0_u64,
        v65: 0_u64,
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0.0_f64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v82: 0_i64,
        v84: 0_i64,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_u64,
        v91: 0.0_f64,
        v92: 0_u64,
        v93: 0_u32,
        v94: 0_u64,
        v95: 0.0_f64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_605ae0_part0(&mut l, _pc),
            1 => sub_605ae0_part1(&mut l, _pc),
            2 => sub_605ae0_part2(&mut l, _pc),
            3 => sub_605ae0_part3(&mut l, _pc),
            4 => sub_605ae0_part4(&mut l, _pc),
            5 => sub_605ae0_part5(&mut l, _pc),
            6 => sub_605ae0_part6(&mut l, _pc),
            7 => sub_605ae0_part7(&mut l, _pc),
            8 => sub_605ae0_part8(&mut l, _pc),
            9 => sub_605ae0_part9(&mut l, _pc),
            10 => sub_605ae0_part10(&mut l, _pc),
            11 => sub_605ae0_part11(&mut l, _pc),
            12 => sub_605ae0_part12(&mut l, _pc),
            13 => sub_605ae0_part13(&mut l, _pc),
            14 => sub_605ae0_part14(&mut l, _pc),
            15 => sub_605ae0_part15(&mut l, _pc),
            16 => sub_605ae0_part16(&mut l, _pc),
            17 => sub_605ae0_part17(&mut l, _pc),
            18 => sub_605ae0_part18(&mut l, _pc),
            19 => sub_605ae0_part19(&mut l, _pc),
            20 => sub_605ae0_part20(&mut l, _pc),
            21 => sub_605ae0_part21(&mut l, _pc),
            22 => sub_605ae0_part22(&mut l, _pc),
            23 => sub_605ae0_part23(&mut l, _pc),
            24 => sub_605ae0_part24(&mut l, _pc),
            25 => sub_605ae0_part25(&mut l, _pc),
            26 => sub_605ae0_part26(&mut l, _pc),
            27 => sub_605ae0_part27(&mut l, _pc),
            28 => sub_605ae0_part28(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xb7d910 | source=crates/kr-protocol/src/demo.rs:525 | blocks=73 | chunks=2
#[allow(dead_code)]
struct LocalsB7D910 {
    a1: i64,
    a2: i64,
    a3: f64,
    a4: f64,
    a5: f64,
    a6: i128,
    ptr: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: f64,
    v14: i64,
    v15: i8,
    v16: i128,
    v17: f64,
    v18: u64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: i8,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i128,
    v31: i64,
    v32: i128,
    v33: i128,
    v34: i64,
    v35: i128,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i128,
    v46: i128,
    v47: i64,
    v48: f64,
    v49: i64,
    v50: i64,
    v51: i128,
    v52: i64,
    v54: i64,
    v55: i64,
    v56: f64,
    v6: u64,
    v7: i128,
    v8: f64,
    v9: f64,
}

// split-helper 1/2 | addr=0xb7d910 | source=crates/kr-protocol/src/demo.rs:525 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b7d910_part0(l: &mut LocalsB7D910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_b7dd90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7ea60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ((l.v45 as i64), 0_i64);
            let _ = (((l.v45 as i64).wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v46 as i64), 0_i64);
            let _ = (BYTE8(&[(l.v46 as i64)]), 0_i64);
            return Some(if ((l.a2.wrapping_add(248_i64)) < 3_i64) { 1 } else { 3 });
        }
        1 => {
            l.v7 = ((l.v45 as i64) as i128);
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v46 as i64));
            let _ = (l.a1, (l.v7 as i64));
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v8 = ((l.a2.wrapping_add(192_i64)) as f64);
            return Some(if ((l.v8 as i64) < ((0.0_f64).to_bits() as i64)) { 4 } else { 5 });
        }
        4 => {
            l.v55 = 0_i64;
            l.v56 = ((l.v8 as i64) as f64);
            let _ = ((l.v51 as i64), l.v55);
            let _ = (((l.v51 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v52.wrapping_add(0_i64)), (l.v56 as i64));
            let _ = ((l.v52.wrapping_add(1_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(5);
        }
        5 => {
            l.v9 = (fmin(&[(l.v8 as i64), fmax(&[((0.0_f64).to_bits() as i64), (l.a3 as i64)])]) as f64);
            l.v10 = (l.a2.wrapping_add(152_i64));
            return Some(if (l.v10 != 0_i64) { 6 } else { 22 });
        }
        6 => {
            l.v11 = (l.a2.wrapping_add(144_i64));
            l.v12 = (16_i64.wrapping_mul(l.v10));
            l.v13 = (0_i64 as f64);
            l.v14 = 0_i64;
            l.v15 = (0_i64 as i8);
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 21 });
        }
        8 => {
            l.v16 = ((l.v11.wrapping_add(l.v14)) as i128);
            return Some(if (((l.v9 as i64) >= (l.v16 as i64)) && ((l.v11.wrapping_add((l.v14.wrapping_add(8_i64)))) >= (l.v9 as i64))) { 9 } else { 11 });
        }
        9 => {
            return Some(21);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if ((l.v16 as i64) <= (l.v9 as i64)) { 12 } else { 13 });
        }
        12 => {
            l.v16 = ((l.v11.wrapping_add((l.v14.wrapping_add(8_i64)))) as i128);
            return Some(13);
        }
        13 => {
            l.v17 = (fabs(&[((l.v16 as i64).wrapping_sub((l.v9 as i64)))]) as f64);
            return Some(if ((l.v13 as i64) <= (l.v17 as i64)) { 14 } else { 15 });
        }
        14 => {
            l.v16 = ((l.a6 as i64) as i128);
            return Some(15);
        }
        15 => {
            l.v15 = (((l.v15 as i64) | (if ((l.v13 as i64) > (l.v17 as i64)) { 1_i64 } else { 0_i64 })) as i8);
            l.v14 = (l.v14 as i64).wrapping_add(16_i64);
            l.v13 = (fmin(&[(l.v17 as i64), (l.v13 as i64)]) as f64);
            l.a6 = ((l.v16 as i64) as i128);
            return Some(if (l.v12 == l.v14) { 16 } else { 20 });
        }
        16 => {
            return Some(if (((l.v15 as i64) & 1_i64) == 0_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = ((l.v16 as i64), (l.v9 as i64));
            return Some(18);
        }
        18 => {
            l.v9 = ((l.v16 as i64) as f64);
            return Some(21);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(7);
        }
        21 => {
            return Some(22);
        }
        22 => {
            // field: DemoPlayer::frames_len (usize @ +128)
            l.v18 = ((l.a2.wrapping_add(128_i64)) as u64);
            return Some(if ((l.v18 as i64) == 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(34);
        }
        24 => {
            return Some(25);
        }
        25 => {
            // field: DemoPlayer::frames_ptr (*mut DemoFrame @ +120)
            l.v19 = (l.a2.wrapping_add(120_i64));
            l.v20 = 0_i64;
            l.v21 = (0_i64 as u64);
            l.v22 = (0_i64 as i8);
            return Some(26);
        }
        26 => {
            return Some(if ((l.v9 as i64) < (l.v19.wrapping_add((l.v20.wrapping_add(56_i64))))) { 27 } else { 29 });
        }
        27 => {
            return Some(32);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if ((l.v19.wrapping_add(l.v20)) == 2_i64) { 30 } else { 31 });
        }
        30 => {
            l.v6 = ((l.v21 as i64) as u64);
            return Some(31);
        }
        31 => {
            l.v22 = (((l.v22 as i64) | (if ((l.v19.wrapping_add(l.v20)) == 2_i64) { 1_i64 } else { 0_i64 })) as i8);
            l.v21 = (l.v21 as i64).wrapping_add(1_i64) as u64;
            l.v20 = (l.v20 as i64).wrapping_add(72_i64);
            return Some(if ((72_i64.wrapping_mul((l.v18 as i64))) != l.v20) { 26 } else { 32 });
        }
        32 => {
            return Some(if (((l.v22 as i64) & 1_i64) == 0_i64) { 33 } else { 36 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v32 = ((l.v45 as i64) as i128);
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v46 as i64));
            let _ = (l.a1, (l.v32 as i64));
            return None;
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v48 = ((l.v9 as i64) as f64);
            l.v47 = l.a1;
            l.v50 = l.a2;
            let _ = ((l.a2.wrapping_add(309_i64)), 0_i64);
            return Some(if ((l.v6 as i64) >= (l.v18 as i64)) { 37 } else { 38 });
        }
        37 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(38);
        }
        38 => {
            let _ = sub_b7dd90(&[0_i64, (0_i64.wrapping_add((72_i64.wrapping_mul((l.v6 as i64)))))]);
            return Some(if ((l.v51 as i64) != 2_i64) { 39 } else { 41 });
        }
        39 => {
            let _ = sub_b7ea60(&[0_i64]);
            l.v33 = ((l.v45 as i64) as i128);
            l.v34 = l.v47;
            let _ = ((l.v47.wrapping_add(1_i64)), (l.v46 as i64));
            let _ = (l.v34, (l.v33 as i64));
            return None;
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xb7d910 | source=crates/kr-protocol/src/demo.rs:525 | blocks=40..73
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b7d910_part1(l: &mut LocalsB7D910, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let kr_protocol_demo_seek = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1ac1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b749a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7e910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v49 = ((l.v51 as i64).wrapping_add(1_i64));
            l.v23 = (l.v52.wrapping_add(0_i64));
            l.v24 = (l.v52.wrapping_add(1_i64));
            l.v25 = (l.ptr.wrapping_add(1_i64));
            l.v26 = l.v54;
            return Some(if (l.v54 != 0_i64) { 42 } else { 45 });
        }
        42 => {
            l.v27 = (l.ptr.wrapping_add(1_i64));
            return Some(43);
        }
        43 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v27 = (l.v27 as i64).wrapping_add(40_i64);
            l.v26 = (l.v26 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v26 != 0_i64) { 43 } else { 44 });
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 46 } else { 47 });
        }
        46 => {
            let _ = free(&[0_i64]);
            return Some(47);
        }
        47 => {
            return Some(if ((l.v24 != 0_i64) && (l.v23 == -9223372036854775806_i64)) { 48 } else { 63 });
        }
        48 => {
            l.v28 = (l.v23.wrapping_add(2_i64));
            return Some(if ((l.v28 >= 0_i64) || ((l.v23.wrapping_add(8_i64)) != 0_i64)) { 49 } else { 62 });
        }
        49 => {
            l.v29 = l.v50;
            return Some(if (((l.v50.wrapping_add(7_i64)) == 1_i64) && (l.v28 == (l.v50.wrapping_add(15_i64)))) { 50 } else { 55 });
        }
        50 => {
            let _ = kr_protocol_demo_seek(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v35 = ((l.v45 as i64) as i128);
            l.v36 = l.v47;
            let _ = ((l.v47.wrapping_add(1_i64)), (l.v46 as i64));
            let _ = (l.v36, (l.v35 as i64));
            return Some(51);
        }
        51 => {
            l.v37 = l.v23;
            return Some(52);
        }
        52 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v37 = (l.v37 as i64).wrapping_add(5_i64);
            l.v24 = (l.v24 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v24 != 0_i64) { 52 } else { 53 });
        }
        53 => {
            return Some(70);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v38 = l.v29;
            let _ = sub_b7e910(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_1ac1c0(&[0_i64]);
            l.v39 = ((l.v45 as i64).wrapping_add(1_i64));
            l.v40 = ((l.v51 as i64) as i128);
            l.v41 = (l.v52 as i128);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((((l.v45 as i64).wrapping_add(1_i64)).wrapping_add(32_i64)), l.ptr);
            let _ = ((l.v39.wrapping_add(1_i64)), (l.v41 as i64));
            let _ = (l.v39, (l.v40 as i64));
            let _ = ((l.v46 as i64), 1_i64);
            let _ = ((l.v38.wrapping_add(39_i64)), 2_i64);
            let _ = ((l.v38.wrapping_add(47_i64)), (l.v6 as i64));
            let _ = ((l.v38.wrapping_add(55_i64)), (l.v48 as i64));
            let _ = ((l.v38.wrapping_add(63_i64)), 0_i64);
            l.v42 = ((l.v45 as i64) as i128);
            l.v43 = l.v47;
            let _ = ((l.v47.wrapping_add(1_i64)), (l.v46 as i64));
            let _ = (l.v43, (l.v42 as i64));
            return Some(if (l.v24 != 0_i64) { 57 } else { 60 });
        }
        57 => {
            l.v44 = l.v23;
            return Some(58);
        }
        58 => {
            let _ = sub_b749a0(&[0_i64]);
            l.v44 = (l.v44 as i64).wrapping_add(5_i64);
            l.v24 = (l.v24 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v24 != 0_i64) { 58 } else { 59 });
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(70);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v29 = l.v50;
            return Some(if ((l.v50.wrapping_add(7_i64)) != 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(56);
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = kr_protocol_demo_seek(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v30 = ((l.v45 as i64) as i128);
            l.v31 = l.v47;
            let _ = ((l.v47.wrapping_add(1_i64)), (l.v46 as i64));
            let _ = (l.v31, (l.v30 as i64));
            return Some(if (l.v24 != 0_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(51);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if (l.v49 != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[0_i64]);
            return Some(72);
        }
        72 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb7d910 | size=1142B | source=crates/kr-protocol/src/demo.rs:525
// attributed_module=kr_protocol::demo | attr_crate=kr-protocol | attr_source=crates/kr-protocol/src/demo.rs:525 | confidence=medium (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b7d910(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64, mut a5: f64, mut a6: i128) {
    let mut l = LocalsB7D910 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        ptr: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0.0_f64,
        v14: 0_i64,
        v15: 0_i8,
        v16: 0_i128,
        v17: 0.0_f64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_i8,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i128,
        v31: 0_i64,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_i128,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0.0_f64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i128,
        v52: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0.0_f64,
        v6: 0_u64,
        v7: 0_i128,
        v8: 0.0_f64,
        v9: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b7d910_part0(&mut l, _pc),
            1 => sub_b7d910_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xb7dd90 | source=crates/kr-protocol/src/demo.rs:? | blocks=64 | chunks=2
#[allow(dead_code)]
struct LocalsB7DD90 {
    a1: i64,
    a2: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i128,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i128,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i128,
    v28: f64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: u64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: u64,
    v39: i64,
    v4: i64,
    v41: i128,
    v42: i128,
    v43: i64,
    v44: i64,
    v5: u64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
}

// split-helper 1/2 | addr=0xb7dd90 | source=crates/kr-protocol/src/demo.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b7dd90_part0(l: &mut LocalsB7DD90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = l.a1;
            l.v3 = l.a2;
            l.v4 = (l.a2.wrapping_add(2_i64));
            l.v5 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if (l.a2 != 0_i64) { 1 } else { 38 });
        }
        1 => {
            return Some(if (l.v3 == 1_i64) { 2 } else { 11 });
        }
        2 => {
            l.v6 = 3_i64;
            l.v7 = (l.a2.wrapping_add(3_i64));
            l.v5 = (16_i64 as u64);
            return Some(if (l.v7 == 0_i64) { 3 } else { 5 });
        }
        3 => {
            l.v10 = 1_i64;
            l.v11 = 0_i64;
            l.v9 = 8_i64;
            return Some(7);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v32 = l.a2;
            l.v3 = (8_i64.wrapping_mul(l.v7));
            l.v8 = malloc(&[(8_i64.wrapping_mul(l.v7))]);
            return Some(if (l.v8 != 0_i64) { 6 } else { 9 });
        }
        6 => {
            l.v9 = l.v8;
            let _ = memcpy(&[l.v8, l.v4, (8_i64.wrapping_mul(l.v7))]);
            l.v10 = 1_i64;
            l.v11 = l.v7;
            l.v3 = l.v32;
            l.v6 = 3_i64;
            return Some(7);
        }
        7 => {
            let _ = ((l.v2.wrapping_add(l.v10)), l.v11);
            let _ = ((l.v2.wrapping_add((l.v5 as i64))), l.v9);
            let _ = ((l.v2.wrapping_add(l.v6)), l.v11);
            let _ = (l.v2, l.v3);
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(36);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v9 = 8_i64;
            l.v19 = 8_i64;
            l.v33 = l.a2;
            l.v38 = ((l.a2.wrapping_add(3_i64)) as u64);
            return Some(if ((l.v5 as i64) != 0_i64) { 12 } else { 21 });
        }
        12 => {
            l.v35 = l.a2;
            l.v20 = (40_i64.wrapping_mul((l.v5 as i64)));
            l.v21 = malloc(&[(40_i64.wrapping_mul((l.v5 as i64)))]);
            return Some(if (l.v21 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(35);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v19 = l.v21;
            l.v22 = 0_i64;
            return Some(16);
        }
        16 => {
            return Some(if (l.v20 == l.v22) { 17 } else { 19 });
        }
        17 => {
            return Some(20);
        }
        18 => {
            return Some(19);
        }
        19 => {
            let _ = sub_613a90(&[(l.v41 as i64), (l.v4.wrapping_add(l.v22))]);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v19.wrapping_add((l.v22.wrapping_add(32_i64)))), l.v43);
            l.v23 = ((l.v41 as i64) as i128);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v19.wrapping_add((l.v22.wrapping_add(16_i64)))), (l.v42 as i64));
            let _ = ((l.v19.wrapping_add(l.v22)), (l.v23 as i64));
            l.v22 = (l.v22 as i64).wrapping_add(40_i64);
            l.v5 = (l.v5 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v5 as i64) != 0_i64) { 16 } else { 20 });
        }
        20 => {
            l.v3 = l.v33;
            l.v5 = ((l.v38 as i64) as u64);
            l.a2 = l.v35;
            return Some(21);
        }
        21 => {
            l.v11 = (l.a2.wrapping_add(6_i64));
            return Some(if (l.v11 == 0_i64) { 22 } else { 26 });
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v5 as i64));
            let _ = ((l.a1.wrapping_add(2_i64)), l.v19);
            l.v2 = l.a1;
            let _ = ((l.a1.wrapping_add(3_i64)), (l.v5 as i64));
            return Some(24);
        }
        24 => {
            l.v6 = 6_i64;
            l.v5 = (40_i64 as u64);
            l.v10 = 4_i64;
            return Some(7);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v5 = ((l.a2.wrapping_add(5_i64)) as u64);
            l.v20 = (40_i64.wrapping_mul(l.v11));
            l.v24 = malloc(&[(40_i64.wrapping_mul(l.v11))]);
            return Some(if (l.v24 != 0_i64) { 27 } else { 34 });
        }
        27 => {
            l.v9 = l.v24;
            l.v25 = l.v11;
            l.v26 = 0_i64;
            l.v36 = l.v25;
            return Some(28);
        }
        28 => {
            return Some(if (l.v20 == l.v26) { 29 } else { 31 });
        }
        29 => {
            return Some(32);
        }
        30 => {
            return Some(31);
        }
        31 => {
            let _ = sub_613a90(&[(l.v41 as i64), ((l.v5 as i64).wrapping_add(l.v26))]);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v9.wrapping_add((l.v26.wrapping_add(32_i64)))), l.v43);
            l.v27 = ((l.v41 as i64) as i128);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v9.wrapping_add((l.v26.wrapping_add(16_i64)))), (l.v42 as i64));
            let _ = ((l.v9.wrapping_add(l.v26)), (l.v27 as i64));
            l.v26 = (l.v26 as i64).wrapping_add(40_i64);
            l.v25 = (l.v25 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v25 != 0_i64) { 28 } else { 32 });
        }
        32 => {
            l.v3 = l.v33;
            l.v5 = ((l.v38 as i64) as u64);
            l.v11 = l.v36;
            return Some(23);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = sub_16c973(&[8_i64, l.v20]);
            return Some(36);
        }
        36 => {
            let _ = sub_16c973(&[8_i64, l.v3]);
            return Some(48);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if ((l.v5 as i64) == 0_i64) { 39 } else { 46 });
        }
        39 => {
            l.v44 = 1_i64;
            l.v11 = (l.a2.wrapping_add(6_i64));
            return Some(if (l.v11 != 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xb7dd90 | source=crates/kr-protocol/src/demo.rs:? | blocks=40..64
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_b7dd90_part1(l: &mut LocalsB7DD90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let kr_protocol_demo_seek = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(54);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v9 = 8_i64;
            return Some(44);
        }
        44 => {
            let _ = ((l.v2.wrapping_add(1_i64)), (l.v5 as i64));
            let _ = ((l.v2.wrapping_add(2_i64)), l.v44);
            let _ = ((l.v2.wrapping_add(3_i64)), (l.v5 as i64));
            return Some(24);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v12 = l.a2;
            l.v13 = malloc(&[(l.a2.wrapping_add(3_i64))]);
            return Some(if (l.v13 == 0_i64) { 47 } else { 50 });
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = sub_16c973(&[1_i64, (l.v5 as i64)]);
            return Some(63);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v14 = l.v13;
            let _ = memcpy(&[l.v13, l.v4, (l.v5 as i64)]);
            l.a2 = l.v12;
            l.v44 = l.v14;
            l.v11 = (l.v12.wrapping_add(6_i64));
            return Some(if (l.v11 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(43);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v37 = ((l.v5 as i64) as u64);
            l.v39 = l.v2;
            l.v15 = (l.a2.wrapping_add(5_i64));
            l.v5 = ((40_i64.wrapping_mul(l.v11)) as u64);
            l.v16 = malloc(&[(40_i64.wrapping_mul(l.v11))]);
            return Some(if (l.v16 != 0_i64) { 55 } else { 62 });
        }
        55 => {
            l.v9 = l.v16;
            l.v17 = 0_i64;
            l.v34 = l.v11;
            return Some(56);
        }
        56 => {
            return Some(if ((l.v5 as i64) == l.v17) { 57 } else { 59 });
        }
        57 => {
            return Some(60);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = sub_613a90(&[(l.v41 as i64), (l.v15.wrapping_add(l.v17))]);
            // field: DemoFrame::events_cap (usize @ +32)
            let _ = ((l.v9.wrapping_add((l.v17.wrapping_add(32_i64)))), l.v43);
            l.v18 = ((l.v41 as i64) as i128);
            // field: DemoFrame::payload_ptr (*const u8 @ +16)
            let _ = ((l.v9.wrapping_add((l.v17.wrapping_add(16_i64)))), (l.v42 as i64));
            let _ = ((l.v9.wrapping_add(l.v17)), (l.v18 as i64));
            l.v17 = (l.v17 as i64).wrapping_add(40_i64);
            l.v11 = (l.v11 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v11 != 0_i64) { 56 } else { 60 });
        }
        60 => {
            l.v2 = l.v39;
            l.v5 = ((l.v37 as i64) as u64);
            l.v11 = l.v34;
            return Some(44);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v28 = (sub_16c973(&[8_i64, (l.v5 as i64)]) as f64);
            let _ = kr_protocol_demo_seek(&[l.v30, (l.v31 as i64), l.v29, (l.v28 as i64)]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xb7dd90 | size=836B | source=crates/kr-protocol/src/demo.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_b7dd90(mut a1: i64, mut a2: i64) {
    let mut l = LocalsB7DD90 {
        a1,
        a2,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i128,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0.0_f64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_u64,
        v39: 0_i64,
        v4: 0_i64,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v5: 0_u64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_b7dd90_part0(&mut l, _pc),
            1 => sub_b7dd90_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
