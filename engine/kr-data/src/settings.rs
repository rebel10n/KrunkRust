// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/settings.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/settings.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `RawSetting` (`kr-data::settings`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xa168d0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 7 serde fields from 0xa168d0 (wire renames: $pre->_pre, $discord->_discord, $mobile->_mobile, $tmp->_tmp)
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct RawSetting {
    pub key: Unresolved, // serde field name recovered; type unknown
    pub style: Unresolved, // serde field name recovered; type unknown
    pub _pre: Unresolved, // serde field name recovered; type unknown
    pub _discord: Unresolved, // serde field name recovered; type unknown
    pub _mobile: Unresolved, // serde field name recovered; type unknown
    pub _tmp: Unresolved, // serde field name recovered; type unknown
    pub perf: Unresolved, // serde field name recovered; type unknown
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa2feb0 | size=255B | source=crates/kr-data/src/settings.rs:538
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a2feb0(a1: *mut u8) -> *mut u8 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a0cd4 = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 6]| {
        let ptr = (*src)[0] as *const u8;
        let len = (*src)[1] as usize;
        if ptr.is_null() {
            (*out)[0] = 0xff;
            (*out)[1] = 1;
            return;
        }
        let slice = core::slice::from_raw_parts(ptr, len);
        match core::str::from_utf8(slice) {
            Ok(_) => {
                (*out)[0] = 4;
                (*out)[1] = 0;
                (*out)[2] = ptr as u64;
                (*out)[3] = len as u64;
            }
            Err(_) => {
                (*out)[0] = 0xff;
                (*out)[1] = 2;
            }
        }
    };
    let sub_a168d0 = |out: *mut [u64; 6], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = (-1_i64) as u64;
            (*out)[1] = (*val)[1];
            return;
        }
        (*out)[0] = (*val)[2];
        (*out)[1] = (*val)[3];
        (*out)[2] = (*val)[3];
        (*out)[3] = 0;
        (*out)[4] = 0;
        (*out)[5] = 0;
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("settings.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a0cd4();
    }
    let mut v7: [u64; 6] = [
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
        0,
        0,
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
    ];
    let mut v4: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v4, &v7);
    let err_code: u64;
    if (v4[0] as u8) == 0xff {
        err_code = v4[1];
        sub_172770(b"settings.json".as_ptr(), 13, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v4;
    sub_a168d0(&mut v7, &v10);
    sub_9e0100(&mut v10);
    if v7[0] as i64 == -1 {
        err_code = v7[1];
        sub_172770(b"settings.json".as_ptr(), 13, &err_code, 0, 0);
    }
    core::ptr::write_unaligned(a1.add(16) as *mut u64, v7[2]);
    core::ptr::write_unaligned(a1 as *mut [u64; 2], [v7[0], v7[1]]);
    a1
}

#[cfg(test)]
mod tests_settings_loader {
    use super::sub_a2feb0;

    #[test]
    fn test_a2feb0_loads_settings_header() {
        let mut out = [0u8; 24];
        unsafe {
            assert_eq!(sub_a2feb0(out.as_mut_ptr()), out.as_mut_ptr());
            assert_ne!(u64::from_ne_bytes(out[0..8].try_into().unwrap()), 0);
            assert_eq!(u64::from_ne_bytes(out[8..16].try_into().unwrap()), 2);
            assert_eq!(u64::from_ne_bytes(out[16..24].try_into().unwrap()), 2);
        }
    }
}

// evidence=ida-playable | addr=0xa4dd10 | size=128B | source=crates/kr-data/src/settings.rs:669
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:669 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a4dd10(a1: *mut u8) -> *mut u8 {
    let sub_15bd83c = |out: *mut [u64; 7], pat: *const u8, len: usize| {
        if pat.is_null() {
            (*out)[0] = 0;
            (*out)[1] = 1;
            return;
        }
        (*out)[0] = 1;
        (*out)[1] = pat as u64;
        (*out)[2] = len as u64;
        (*out)[3] = 0;
        (*out)[4] = 0;
        (*out)[5] = 0;
        (*out)[6] = 0;
    };
    let sub_172770 = |msg: *const u8, msg_len: usize, err: *const u128, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(msg, msg_len)).unwrap_or("Result::unwrap");
        panic!("{} (err={})", s, *err);
    };

    let mut v5 = [0u64; 7];
    sub_15bd83c(&mut v5, b"\\.(jpg|jpeg|png|gif|webp)$".as_ptr(), 29);
    if v5[0] == 0 {
        let v8 = (v5[1] as u128) | ((v5[2] as u128) << 64);
        sub_172770(
            b"called `Result::unwrap()` on an `Err` value".as_ptr(),
            43,
            &v8,
            0,
            0,
        );
    }
    let pack = |lo: u64, hi: u64| -> u128 { (lo as u128) | ((hi as u128) << 64) };
    core::ptr::write_unaligned(a1.add(48) as *mut u64, v5[6]);
    core::ptr::write_unaligned(a1.add(32) as *mut u128, pack(v5[4], v5[5]));
    core::ptr::write_unaligned(a1.add(16) as *mut u128, pack(v5[2], v5[3]));
    core::ptr::write_unaligned(a1 as *mut u128, pack(v5[0], v5[1]));
    a1
}

// split-locals | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=1064 | chunks=27
#[allow(dead_code)]
struct Locals5D36E0 {
    a1: i64,
    a2: i64,
    a3: i64,
    data: i64,
    data2: i64,
    data3: i64,
    data4: i64,
    data5: i64,
    mem: Vec<u8>,
    mem10: Vec<u8>,
    mem11: Vec<u8>,
    mem12: Vec<u8>,
    mem13: Vec<u8>,
    mem14: Vec<u8>,
    mem15: Vec<u8>,
    mem16: Vec<u8>,
    mem17: Vec<u8>,
    mem18: Vec<u8>,
    mem19: Vec<u8>,
    mem2: Vec<u8>,
    mem20: Vec<u8>,
    mem21: Vec<u8>,
    mem3: Vec<u8>,
    mem4: Vec<u8>,
    mem5: Vec<u8>,
    mem6: Vec<u8>,
    mem7: Vec<u8>,
    mem8: Vec<u8>,
    mem9: Vec<u8>,
    memcmp_rc: i32,
    memcmp_rc2: i32,
    memcmp_rc3: i32,
    memcmp_rc4: i32,
    memcmp_rc5: i32,
    memcmp_rc6: i32,
    memcmp_rc7: i32,
    memcmp_rc8: i32,
    n: i32,
    n2: i32,
    n3: i32,
    n4: i32,
    n5: i32,
    n6: i32,
    n7: i32,
    n8: i32,
    result: i64,
    size: i32,
    str: i64,
    v1: i32,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: u64,
    v106: i64,
    v107: u64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i128,
    v113: i64,
    v114: i128,
    v115: u64,
    v116: u32,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i128,
    v124: i128,
    v125: i64,
    v126: i128,
    v127: i128,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: u16,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: u64,
    v144: i64,
    v145: u64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i128,
    v151: i64,
    v152: i128,
    v153: u64,
    v154: u32,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i128,
    v162: i128,
    v163: i64,
    v164: i128,
    v165: i128,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: u16,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: u64,
    v182: i64,
    v183: u64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i128,
    v189: i64,
    v19: i64,
    v190: i128,
    v191: u64,
    v192: u32,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i32,
    v20: i64,
    v200: i128,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: u16,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: u64,
    v217: i64,
    v218: u64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i128,
    v224: i64,
    v225: i128,
    v226: i128,
    v227: u64,
    v228: u32,
    v229: i64,
    v23: i128,
    v230: i64,
    v231: i128,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i128,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: u16,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: u64,
    v255: i64,
    v256: u64,
    v257: u64,
    v258: i64,
    v259: i64,
    v26: i128,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i128,
    v265: i64,
    v266: i128,
    v267: i128,
    v268: u64,
    v269: u32,
    v27: i128,
    v270: i64,
    v271: i64,
    v272: i128,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i128,
    v277: i64,
    v278: i128,
    v279: i64,
    v28: i128,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i128,
    v288: i128,
    v289: i128,
    v29: i64,
    v290: i128,
    v291: i128,
    v292: i64,
    v293: i128,
    v294: i128,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: i128,
    v302: i64,
    v303: i128,
    v304: i128,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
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
    v326: i128,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i128,
    v333: i64,
    v334: i64,
    v335: i128,
    v336: i128,
    v337: i128,
    v338: i128,
    v339: i128,
    v34: i64,
    v340: i128,
    v341: i128,
    v342: i128,
    v343: i128,
    v344: i128,
    v345: i128,
    v346: i128,
    v347: i128,
    v348: i128,
    v349: i128,
    v35: i64,
    v350: i128,
    v351: u32,
    v352: i128,
    v353: i128,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i128,
    v359: i64,
    v36: i64,
    v360: i128,
    v361: i128,
    v362: i128,
    v363: i64,
    v364: i128,
    v365: i64,
    v366: i64,
    v367: i128,
    v368: i128,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i32,
    v373: i128,
    v374: i128,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: u32,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: u64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i8,
    v392: i64,
    v393: i64,
    v395: i64,
    v396: i128,
    v397: u64,
    v398: u64,
    v399: i128,
    v4: i8,
    v40: i64,
    v400: i128,
    v401: i128,
    v402: i128,
    v403: i64,
    v404: i128,
    v405: i128,
    v406: i64,
    v407: i128,
    v408: i128,
    v409: i128,
    v41: i128,
    v410: i128,
    v411: i64,
    v412: i128,
    v413: i128,
    v414: i128,
    v415: i64,
    v416: i128,
    v417: i128,
    v418: i128,
    v419: i128,
    v42: i128,
    v420: i128,
    v421: i128,
    v422: i128,
    v423: i128,
    v424: i128,
    v425: i128,
    v426: i128,
    v427: i128,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i128,
    v445: i128,
    v446: i128,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i128,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: i64,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: i128,
    v460: i64,
    v461: i64,
    v462: u64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: i128,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i128,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: u64,
    v481: u64,
    v482: u32,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: i64,
    v489: i64,
    v49: i128,
    v490: i64,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: u32,
    v503: i32,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: i64,
    v510: i128,
    v511: u64,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: u64,
    v516: i64,
    v517: u64,
    v518: i64,
    v519: i64,
    v52: i64,
    v520: i64,
    v521: u64,
    v522: u64,
    v523: u64,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i64,
    v529: i64,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: i64,
    v535: i64,
    v536: i64,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i64,
    v549: i64,
    v55: i64,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: i64,
    v559: i64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v567: u64,
    v568: i64,
    v569: u64,
    v57: u16,
    v570: u64,
    v571: i64,
    v572: u64,
    v573: u64,
    v574: u64,
    v575: i64,
    v576: u64,
    v577: u64,
    v578: u64,
    v579: i64,
    v58: i64,
    v580: u64,
    v581: u64,
    v582: u64,
    v583: i64,
    v584: u64,
    v585: u64,
    v586: u64,
    v587: i64,
    v588: u64,
    v589: u64,
    v59: i64,
    v590: u64,
    v591: i64,
    v592: u64,
    v593: u64,
    v594: i64,
    v595: i64,
    v596: u64,
    v597: u64,
    v598: u64,
    v599: i64,
    v6: i64,
    v60: i64,
    v600: i128,
    v601: i128,
    v602: i64,
    v603: i64,
    v604: i64,
    v605: i64,
    v606: i128,
    v607: i64,
    v608: i128,
    v609: i128,
    v61: i64,
    v610: i32,
    v611: i128,
    v612: i128,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: i128,
    v617: i128,
    v618: i128,
    v619: i64,
    v62: i64,
    v620: i64,
    v621: i64,
    v622: u64,
    v623: i64,
    v624: i64,
    v625: u64,
    v626: i64,
    v627: i64,
    v628: i128,
    v629: i64,
    v63: i64,
    v630: i64,
    v631: i64,
    v632: i64,
    v633: i64,
    v634: i64,
    v635: i64,
    v636: i64,
    v637: i64,
    v638: i64,
    v639: i64,
    v64: u64,
    v640: i64,
    v641: u16,
    v642: i64,
    v643: i64,
    v644: i64,
    v645: i64,
    v646: i64,
    v647: i64,
    v648: i64,
    v649: u64,
    v65: i64,
    v650: i64,
    v651: u64,
    v652: i64,
    v653: i64,
    v654: i64,
    v655: i64,
    v656: i64,
    v657: i128,
    v658: i128,
    v659: i64,
    v66: u64,
    v660: i128,
    v661: i64,
    v662: i128,
    v663: i128,
    v664: i128,
    v665: i128,
    v666: u64,
    v667: u64,
    v668: u32,
    v669: i64,
    v67: i64,
    v670: i64,
    v671: i64,
    v672: i64,
    v673: i64,
    v674: i64,
    v675: i64,
    v676: i64,
    v677: i64,
    v678: i64,
    v679: i64,
    v68: i64,
    v680: i64,
    v681: i64,
    v682: i64,
    v683: i64,
    v684: i64,
    v685: i64,
    v686: i64,
    v687: i64,
    v688: i64,
    v689: i64,
    v69: i64,
    v690: i64,
    v691: i64,
    v692: i64,
    v693: i64,
    v694: i64,
    v695: i64,
    v696: i64,
    v697: i64,
    v698: i64,
    v699: i64,
    v7: i64,
    v70: i64,
    v700: i64,
    v701: i64,
    v702: i64,
    v703: i64,
    v704: i64,
    v705: i64,
    v706: i64,
    v707: i64,
    v708: i64,
    v709: i64,
    v71: i128,
    v710: i64,
    v711: i64,
    v712: i64,
    v713: i64,
    v714: i64,
    v715: u64,
    v716: u64,
    v717: i64,
    v718: u64,
    v719: u64,
    v72: i64,
    v720: u64,
    v721: i64,
    v722: i128,
    v723: i64,
    v724: i64,
    v725: i128,
    v726: i64,
    v727: i64,
    v728: i64,
    v729: i64,
    v73: i64,
    v730: i64,
    v731: i64,
    v732: i64,
    v733: i64,
    v734: i64,
    v735: i64,
    v736: i64,
    v737: i64,
    v738: u64,
    v739: i64,
    v74: i128,
    v740: u64,
    v741: i64,
    v742: i64,
    v743: i64,
    v744: i128,
    v745: i64,
    v746: i128,
    v747: u64,
    v748: u32,
    v749: i64,
    v75: u64,
    v750: i64,
    v751: i32,
    v752: i32,
    v753: i128,
    v754: i128,
    v755: i64,
    v756: i64,
    v757: i128,
    v758: i128,
    v759: i64,
    v76: u32,
    v760: i64,
    v761: i64,
    v762: i64,
    v763: i64,
    v764: i64,
    v765: i64,
    v766: i64,
    v767: i64,
    v768: i64,
    v769: i128,
    v77: i64,
    v770: i64,
    v771: i128,
    v772: i64,
    v773: i64,
    v774: i64,
    v775: i64,
    v776: i64,
    v777: i64,
    v778: i64,
    v779: i64,
    v78: i64,
    v782: i128,
    v783: i64,
    v784: i64,
    v787: i128,
    v788: i64,
    v789: i64,
    v79: i64,
    v790: i64,
    v791: i64,
    v792: i64,
    v793: i128,
    v794: i64,
    v797: i128,
    v798: i64,
    v799: i64,
    v8: i64,
    v80: i64,
    v800: i64,
    v801: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i128,
    v86: i128,
    v87: i64,
    v88: i128,
    v89: i128,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: u16,
    v99: i64,
    _ret: i64,
}

// split-helper 1/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part0(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i32);
            // unsigned char v3 = *(char *)(a2 + 469);
            l.v4 = (0_i64 as i8);
            l.v5 = 1_i64;
            return Some(if ((l.v4 as i64) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(45);
        }
        2 => {
            return Some(13);
        }
        3 => {
            return Some(if (0_i64 != 7_i64) { 4 } else { 6 });
        }
        4 => {
            l.v5 = 0_i64;
            return Some(45);
        }
        5 => {
            return Some(12);
        }
        6 => {
            l.data = 0_i64;
            l.v5 = 1_i64;
            return Some(if (0_i64 == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(45);
        }
        8 => {
            return Some(11);
        }
        9 => {
            l.v5 = 0_i64;
            return Some(45);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.mem = vec![0u8; (32_i64 as usize).min(65536)];
            return Some(if l.mem.is_empty() { 15 } else { 17 });
        }
        15 => {
            panic!("allocation failed");
        }
        16 => {
            return Some(23);
        }
        17 => {
            l.v18 = (l.mem.len() as i64);
            // *mem = v16;
            l.v17 = 4_i64;
            l.v20 = (l.v16.wrapping_add(1_i64));
            l.v7 = l.v20;
            l.v12 = l.v11;
            l.v14 = 1_i64;
            l.v8 = 4_i64;
            l.v15 = 1_i64;
            l.v13 = l.v11;
            l.v6 = l.v20;
            l.v10 = l.v9;
            return Some(if (l.v20 < l.v19) { 18 } else { 20 });
        }
        18 => {
            return Some(740);
        }
        19 => {
            return Some(22);
        }
        20 => {
            return Some(742);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v22 = l.v21;
            l.v24 = ((l.v23 as i64) as i128);
            // function_b68290();
            l.v25 = 0_i64;
            l.v17 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 25 } else { 27 });
        }
        25 => {
            panic!("allocation failed");
            l.v26 = ((l.v24 as i64) as i128);
            return Some(125);
        }
        26 => {
            return Some(37);
        }
        27 => {
            return Some(if (l.v17 == 0_i64) { 28 } else { 30 });
        }
        28 => {
            panic!("allocation failed");
            l.v26 = ((l.v24 as i64) as i128);
            return Some(125);
        }
        29 => {
            return Some(36);
        }
        30 => {
            // *(int32_t *)(v17 + 256) = 0;
            // *(char *)(v17 + 260) = 0;
            // *(int64_t *)(v17 + 264) = 0;
            l.v28 = (0_i64 as i128);
            // *(int128_t *)v17 = (int128_t)__asm_movapd_97(v28);
            // *(int128_t *)(v17 + 128) = (int128_t)__asm_movapd_97(v28);
            // *(int64_t *)(v17 + 272) = 8;
            // __asm_movupd(*(int128_t *)(v17 + 280), v28);
            // *(int64_t *)(v17 + 296) = 8;
            // *(int64_t *)(v17 + 304) = 0;
            // *(char *)(v17 + 312) = 1;
            // *(int64_t *)(v17 + 384) = 1;
            // *(int64_t *)(v17 + 392) = 1;
            // *(char *)(v17 + 400) = 0;
            l.v27 = ((l.v28 as i64) as i128);
            l.v26 = ((l.v28 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(125);
        }
        32 => {
            return Some(35);
        }
        33 => {
            return Some(129);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            panic!("index out of bounds");
            l.v32 = l.v31;
            l.v34 = l.v33;
            l.v35 = l.v29;
            return Some(127);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part1(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            l.v749 = l.v737;
            return Some(if (l.v750 == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(177);
        }
        42 => {
            return Some(43);
        }
        43 => {
            // v750--;
            l.v728 = 0_i64;
            return Some(140);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v429 = 0_i64;
            // function_a4e260(&v17, v429, v5);
            // function_a4dd90(&v428, &v17);
            l.v751 = ((l.v272 as i64) as i32);
            l.v752 = ((l.v751 as i64) as i32);
            l.v372 = ((l.v751 as i64) as i32);
            return Some(if (0_i64 != 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(51);
        }
        47 => {
            return Some(50);
        }
        48 => {
            return Some(53);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v73 = 0_i64;
            l.v17 = 0_i64;
            // function_225270(&g298, 1, &v17, &g179, &g228);
            l.v753 = ((l.v367 as i64) as i128);
            l.v754 = ((l.v368 as i64) as i128);
            l.v755 = l.v369;
            l.v756 = l.v370;
            l.v752 = ((l.v372 as i64) as i32);
            l.v757 = ((l.v373 as i64) as i128);
            l.v758 = ((l.v374 as i64) as i128);
            l.v759 = 0_i64;
            l.v760 = l.v375;
            l.v761 = l.v376;
            return Some(53);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v79 = 0_i64;
            l.v270 = 0_i64;
            l.v9 = l.v760;
            l.v11 = l.v759;
            l.v336 = ((l.v758 as i64) as i128);
            l.v474 = ((l.v757 as i64) as i128);
            l.size = ((l.v752 as i64) as i32);
            l.v499 = l.v756;
            l.v763 = l.v755;
            l.v346 = ((l.v754 as i64) as i128);
            l.v338 = ((l.v753 as i64) as i128);
            l.v434 = (l.v19.wrapping_add(484_i64));
            l.v764 = l.v434;
            l.v16 = 0_i64;
            l.v446 = ((l.v474 as i64) as i128);
            l.v447 = l.v11;
            l.v448 = l.v761;
            return Some(54);
        }
        54 => {
            return Some(if (l.v19 != l.v16) { 55 } else { 62 });
        }
        55 => {
            l.v765 = l.v764;
            return Some(if (0_i64 != 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(14);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v764 = (l.v765.wrapping_add(504_i64));
            l.v766 = (l.v16.wrapping_add(1_i64));
            return Some(if (0_i64 != 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(14);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v16 = l.v766;
            l.v446 = ((l.v474 as i64) as i128);
            l.v447 = l.v11;
            l.v448 = l.v761;
            return Some(54);
        }
        62 => {
            return Some(64);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v23 = ((l.v446 as i64) as i128);
            l.v21 = l.v448;
            return Some(if (l.v19 == 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(24);
        }
        66 => {
            return Some(124);
        }
        67 => {
            l.v767 = (l.v1 as i64);
            l.v768 = (l.v19.wrapping_add(320_i64));
            l.v769 = (0_i64 as i128);
            l.v770 = 0_i64;
            // function_a39540(&v17, v768);
            l.v33 = l.v767;
            l.v29 = 0_i64;
            l.v30 = 0_i64;
            return Some(if (l.v19 == 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(38);
        }
        69 => {
            return Some(123);
        }
        70 => {
            l.v771 = (l.v770 as i128);
            l.v772 = 0_i64;
            l.v773 = 0_i64;
            l.v774 = l.v763;
            l.v775 = 0_i64;
            l.v776 = l.v768;
            l.v777 = l.v447;
            l.v778 = 0_i64;
            l.v779 = (l.v775.wrapping_add(l.v19));
            // unsigned char v780 = *(char *)v779;
            // unsigned char v781 = v780 < 6 ? 4 : v780 - 6;
            return Some(if (0_i64 >= 3_i64) { 71 } else { 77 });
        }
        71 => {
            return Some(if (0_i64 != 3_i64) { 72 } else { 73 });
        }
        72 => {
            // function_9e0100((int64_t *)v779, v776);
            return Some(76);
        }
        73 => {
            return Some(if (0_i64 != 0_i64) { 74 } else { 75 });
        }
        74 => {
            // free((int64_t *)*(int64_t *)(v779 + 16));
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v782 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v779 + 16), __asm_movups(0));
            // __asm_movups_92(*(int128_t *)v779, v782);
            // function_a39540(&v17, v776);
            l.v32 = 4_i64;
            l.v34 = l.v767;
            l.v35 = l.v767;
            return Some(78);
        }
        78 => {
            return Some(if (l.v778 != l.v767) { 79 } else { 121 });
        }
        79 => {
            l.v783 = (l.v775.wrapping_add(l.v19));
            l.v784 = l.v783;
            // unsigned char v785 = *v784;
            // unsigned char v786 = v785 < 6 ? 4 : v785 - 6;
            return Some(if (0_i64 >= 3_i64) { 80 } else { 86 });
        }
        _ => None,
    }
}

// split-helper 3/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part2(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(if (0_i64 != 3_i64) { 81 } else { 82 });
        }
        81 => {
            // function_9e0100((int64_t *)v783, v776);
            return Some(85);
        }
        82 => {
            return Some(if (0_i64 != 0_i64) { 83 } else { 84 });
        }
        83 => {
            // free((int64_t *)*(int64_t *)(v783 + 16));
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v787 = (0_i64 as i128);
            l.v788 = 0_i64;
            l.v789 = (l.v783.wrapping_add(16_i64));
            l.v790 = l.v789;
            // *v790 = (int128_t)v788;
            l.v791 = 0_i64;
            l.v792 = l.v783;
            // *v792 = (int128_t)v791;
            l.v793 = ((l.v787 as i64) as i128);
            l.v794 = l.v777;
            return Some(if (0_i64 == 0_i64) { 87 } else { 107 });
        }
        87 => {
            l.v17 = 0_i64;
            // function_30d440(&v73, &g63, &v17, 4, v777);
            // function_b70a60((int64_t *)&v49, v77, v763, 4);
            return Some(if (l.v73 != 0_i64) { 88 } else { 89 });
        }
        88 => {
            // free((int64_t *)v77);
            return Some(89);
        }
        89 => {
            return Some(if ((l.v49 as i64) == -1_i64) { 90 } else { 91 });
        }
        90 => {
            // function_a39540(&v47, v776);
            return Some(92);
        }
        91 => {
            // __asm_movups_92(0, __asm_movups(0));
            l.v47 = 9_i64;
            return Some(92);
        }
        92 => {
            // function_a4a930(&v73, v19, v19, v778, &v47, 1, (int64_t)&g514, (int64_t)&g514, (int64_t)&g514, (int64_t)&g514);
            // function_a39540(&v17, v773);
            // unsigned char v795 = *v784;
            // unsigned char v796 = v795 < 6 ? 4 : v795 - 6;
            return Some(if (0_i64 >= 3_i64) { 93 } else { 99 });
        }
        93 => {
            return Some(if (0_i64 != 3_i64) { 94 } else { 95 });
        }
        94 => {
            // function_9e0100((int64_t *)v783, v773);
            return Some(98);
        }
        95 => {
            return Some(if (0_i64 != 0_i64) { 96 } else { 97 });
        }
        96 => {
            // free((int64_t *)*(int64_t *)v789);
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v797 = (0_i64 as i128);
            // *v790 = (int128_t)__asm_movdqu_95(__asm_movdqu((int128_t)(v776 - 240)));
            // *v792 = (int128_t)__asm_movdqu_95(v797);
            // function_a4b370(&v428, v778, &v73, 4, v772, (int64_t)&g514, (int64_t)&g514, (int64_t)&g514, (int64_t)&g514, (int64_t)&g514, (int64_t)&g51...
            l.v798 = l.v73;
            l.v799 = 0_i64;
            l.v793 = ((l.v797 as i64) as i128);
            l.v794 = l.v772;
            return Some(if (l.v799 >= 3_i64) { 100 } else { 106 });
        }
        100 => {
            return Some(if (l.v799 != 3_i64) { 101 } else { 102 });
        }
        101 => {
            // function_9e0100(&v73, v778);
            l.v793 = ((l.v797 as i64) as i128);
            l.v794 = l.v772;
            return Some(105);
        }
        102 => {
            l.v793 = ((l.v797 as i64) as i128);
            l.v794 = l.v772;
            return Some(if (l.v77 != 0_i64) { 103 } else { 104 });
        }
        103 => {
            // free(v774);
            l.v793 = ((l.v797 as i64) as i128);
            l.v794 = l.v772;
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            // v775 += 32;
            l.v23 = ((l.v793 as i64) as i128);
            l.v21 = l.v783;
            return Some(if (0_i64 == l.v775) { 108 } else { 110 });
        }
        108 => {
            return Some(24);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v800 = (l.v776.wrapping_add(504_i64));
            l.v801 = (l.v778.wrapping_add(1_i64));
            // function_a39540(&v17, v800);
            l.v31 = 4_i64;
            l.v33 = l.v767;
            return Some(if (l.v19 == l.v801) { 111 } else { 113 });
        }
        111 => {
            return Some(38);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v776 = l.v800;
            l.v777 = l.v794;
            l.v778 = l.v801;
            l.v779 = (l.v775.wrapping_add(l.v19));
            // v780 = *(char *)v779;
            // v781 = v780 < 6 ? 4 : v780 - 6;
            return Some(if (0_i64 >= 3_i64) { 114 } else { 120 });
        }
        114 => {
            return Some(if (0_i64 != 3_i64) { 115 } else { 116 });
        }
        115 => {
            // function_9e0100((int64_t *)v779, v776);
            return Some(119);
        }
        116 => {
            return Some(if (0_i64 != 0_i64) { 117 } else { 118 });
        }
        117 => {
            // free((int64_t *)*(int64_t *)(v779 + 16));
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part3(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v782 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v779 + 16), __asm_movups(0));
            // __asm_movups_92(*(int128_t *)v779, v782);
            // function_a39540(&v17, v776);
            l.v32 = 4_i64;
            l.v34 = l.v767;
            l.v35 = l.v767;
            return Some(78);
        }
        121 => {
            return Some(127);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            // __writefsqword(-24, function_1846ab0());
            // __writefsqword(-16, 512);
            // __writefsbyte(-8, 1);
            l.v27 = ((l.v26 as i64) as i128);
            return Some(129);
        }
        126 => {
            return Some(127);
        }
        127 => {
            panic!("index out of bounds");
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v725 = ((l.v27 as i64) as i128);
            l.v726 = 0_i64;
            // __readfsqword(-16);
            // __writefsqword(-24, v726 + 2);
            // function_b68380();
            l.v371 = 0_i64;
            l.v49 = (0_i64 as i128);
            l.mem20 = vec![0u8; (8_i64 as usize).min(65536)];
            return Some(if l.mem20.is_empty() { 130 } else { 132 });
        }
        130 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
        }
        131 => {
            return Some(132);
        }
        132 => {
            // *mem20 = 0x546d75696d657270;
            l.v47 = 1_i64;
            l.v17 = 8_i64;
            // function_eaf5da(&v73, &v17, &v47, 0x546d75696d657270);
            l.mem21 = vec![0u8; (5_i64 as usize).min(65536)];
            return Some(if l.mem21.is_empty() { 133 } else { 135 });
        }
        133 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        134 => {
            return Some(180);
        }
        135 => {
            // *(char *)((int64_t)mem21 + 4) = 115;
            // *(int32_t *)mem21 = 0x61696c61;
            l.v47 = 3_i64;
            l.v727 = (l.v49 as i64);
            l.v728 = l.v727;
            return Some(if (l.v727 == 0_i64) { 136 } else { 137 });
        }
        136 => {
            l.v17 = 5_i64;
            l.v730 = 32_i64;
            l.v729 = l.v22;
            l.v731 = 0_i64;
            return Some(178);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(if true { 139 } else { 176 });
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v732 = l.v728;
            l.v733 = 0_i64;
            l.v734 = (l.v732.wrapping_add(360_i64));
            l.v735 = -1_i64;
            l.v736 = 0_i64;
            l.v737 = l.v733;
            return Some(141);
        }
        141 => {
            return Some(if (l.v736 != 0_i64) { 142 } else { 174 });
        }
        142 => {
            l.v738 = (0_i64 as u64);
            l.n8 = (0_i64 as i32);
            l.memcmp_rc8 = (0_i64 as i32);
            l.v739 = 0_i64;
            l.v740 = (0_i64 as u64);
            l.v741 = (l.v735.wrapping_add(1_i64));
            // v734 += 24;
            // v736 -= 24;
            l.v735 = l.v741;
            return Some(if ((l.v740 as i64) != 1_i64) { 143 } else { 173 });
        }
        143 => {
            l.v737 = l.v741;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v740 as i64).wrapping_rem(_d) } }) != 0_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(40);
        }
        145 => {
            return Some(172);
        }
        146 => {
            l.v17 = -1_i64;
            l.mem21.clear();
            l.v630 = 0_i64;
            l.v742 = (l.v630.wrapping_add(l.v732));
            l.v743 = l.v742;
            l.v744 = (0_i64 as i128);
            l.v745 = (l.v742.wrapping_add(16_i64));
            l.v627 = 0_i64;
            l.v73 = 0_i64;
            l.v628 = (0_i64 as i128);
            l.v746 = (0_i64 as i128);
            // __asm_movupd(*v743, v628);
            // __asm_movupd(*v745, v746);
            l.v747 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v73.wrapping_rem(_d) } }) as u64);
            l.v46 = ((l.v628 as i64) as i128);
            l.v629 = l.v630;
            return Some(if ((l.v747 as i64) == 255_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(181);
        }
        148 => {
            return Some(171);
        }
        149 => {
            l.v748 = ((l.v747 as i64) as u32);
            l.v46 = ((l.v628 as i64) as i128);
            l.v629 = l.v630;
            return Some(if ((l.v748 as i64) < 3_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(181);
        }
        151 => {
            return Some(170);
        }
        152 => {
            return Some(if ((l.v748 as i64) == 3_i64) { 153 } else { 159 });
        }
        153 => {
            return Some(if (l.v77 == 0_i64) { 154 } else { 156 });
        }
        154 => {
            l.v17 = 0_i64;
            l.v46 = ((l.v628 as i64) as i128);
            l.v629 = l.v630;
            return Some(181);
        }
        155 => {
            return Some(158);
        }
        156 => {
            l.v17 = 1_i64;
            l.v47 = l.v77;
            return Some(920);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(169);
        }
        159 => {
            return Some(if ((l.v747 as i64) != 4_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part4(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            // function_eab653(&v77);
            l.v46 = ((l.v628 as i64) as i128);
            l.v629 = l.v630;
            return Some(181);
        }
        161 => {
            return Some(168);
        }
        162 => {
            l.v675 = l.v627;
            return Some(if (l.v19 == 0_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(922);
        }
        164 => {
            return Some(167);
        }
        165 => {
            return Some(932);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v737 = l.v733;
            return Some(141);
        }
        174 => {
            return Some(40);
        }
        175 => {
            return Some(138);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v17 = 5_i64;
            l.v730 = 24_i64;
            l.v729 = l.v749;
            l.v731 = 0_i64;
            return Some(178);
        }
        178 => {
            // *(int64_t *)(v79 + (int64_t)&g427 + v730) = v731;
            // function_eaf5da(&v73, &v17, &v47, v731);
            l.v46 = ((l.v725 as i64) as i128);
            l.v629 = l.v729;
            return Some(181);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.mem19 = vec![0u8; (4_i64 as usize).min(65536)];
            return Some(if l.mem19.is_empty() { 182 } else { 184 });
        }
        182 => {
            panic!("allocation failed");
            return Some(232);
        }
        183 => {
            return Some(231);
        }
        184 => {
            l.v633 = l.v629;
            // *(int32_t *)mem19 = 0x656d616e;
            l.v47 = 3_i64;
            l.v634 = (l.v49 as i64);
            l.v635 = l.v634;
            l.v636 = l.v633;
            return Some(if (l.v634 == 0_i64) { 185 } else { 186 });
        }
        185 => {
            l.v17 = 4_i64;
            l.v637 = 32_i64;
            l.v638 = 0_i64;
            l.v44 = l.v633;
            return Some(229);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(if true { 188 } else { 228 });
        }
        188 => {
            l.v640 = l.v635;
            return Some(if (0_i64 != 0_i64) { 189 } else { 223 });
        }
        189 => {
            l.v642 = (l.v641 as i64);
            l.v643 = -1_i64;
            l.v644 = 0_i64;
            l.v645 = (l.v640.wrapping_add(360_i64));
            l.v646 = l.v645;
            l.v647 = l.v643;
            l.v648 = (l.v646.wrapping_add(24_i64));
            l.str = 0_i64;
            l.v649 = (0_i64 as u64);
            l.n7 = (0_i64 as i32);
            l.memcmp_rc7 = (0_i64 as i32);
            l.v650 = 0_i64;
            l.v651 = (0_i64 as u64);
            l.v652 = (l.v647.wrapping_add(1_i64));
            return Some(190);
        }
        190 => {
            return Some(if ((l.v651 as i64) == 1_i64) { 191 } else { 195 });
        }
        191 => {
            l.v653 = l.v644;
            l.v654 = (l.v653.wrapping_sub(24_i64));
            l.v643 = l.v652;
            l.v644 = l.v654;
            l.v645 = l.v648;
            return Some(if (l.v654 == 0_i64) { 192 } else { 194 });
        }
        192 => {
            return Some(224);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v646 = l.v645;
            l.v647 = l.v643;
            l.v648 = (l.v646.wrapping_add(24_i64));
            l.str = 0_i64;
            l.v649 = (0_i64 as u64);
            l.n7 = (0_i64 as i32);
            l.memcmp_rc7 = (0_i64 as i32);
            l.v650 = 0_i64;
            l.v651 = (0_i64 as u64);
            l.v652 = (l.v647.wrapping_add(1_i64));
            return Some(190);
        }
        195 => {
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v651 as i64).wrapping_rem(_d) } }) == 0_i64) { 196 } else { 222 });
        }
        196 => {
            l.v17 = -1_i64;
            l.mem19.clear();
            l.v655 = 0_i64;
            l.v656 = l.v655;
            l.v657 = (0_i64 as i128);
            l.v658 = (0_i64 as i128);
            l.v659 = (l.v655.wrapping_add(16_i64));
            l.v660 = (0_i64 as i128);
            l.v632 = 0_i64;
            l.v73 = 0_i64;
            l.v661 = l.v47;
            l.v662 = (0_i64 as i128);
            l.v663 = (0_i64 as i128);
            l.v664 = (0_i64 as i128);
            // __asm_movupd(v664, v662);
            l.v665 = (0_i64 as i128);
            // __asm_movupd(v665, v663);
            l.v666 = (l.v73 as u64);
            l.v667 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v666 as i64).wrapping_rem(_d) } }) as u64);
            return Some(if ((l.v667 as i64) == 255_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(234);
        }
        198 => {
            return Some(221);
        }
        199 => {
            l.v668 = ((l.v667 as i64) as u32);
            return Some(if ((l.v668 as i64) < 3_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part5(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(234);
        }
        201 => {
            return Some(220);
        }
        202 => {
            return Some(if ((l.v668 as i64) == 3_i64) { 203 } else { 209 });
        }
        203 => {
            l.v669 = l.v77;
            return Some(if (l.v669 == 0_i64) { 204 } else { 206 });
        }
        204 => {
            l.v17 = 0_i64;
            return Some(234);
        }
        205 => {
            return Some(208);
        }
        206 => {
            l.v17 = 1_i64;
            l.v47 = l.v669;
            return Some(938);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(219);
        }
        209 => {
            return Some(if ((l.v667 as i64) != 4_i64) { 210 } else { 212 });
        }
        210 => {
            // function_eab653(&v77);
            return Some(234);
        }
        211 => {
            return Some(218);
        }
        212 => {
            l.v631 = l.v632;
            return Some(if (l.v670 == 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(940);
        }
        214 => {
            return Some(217);
        }
        215 => {
            return Some(950);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v639 = l.v636;
            return Some(if (l.v671 == 0_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(228);
        }
        226 => {
            return Some(227);
        }
        227 => {
            // v671--;
            l.v635 = 0_i64;
            l.v636 = l.v639;
            return Some(187);
        }
        228 => {
            l.v17 = 4_i64;
            l.v637 = 24_i64;
            l.v638 = 0_i64;
            l.v44 = l.v639;
            return Some(229);
        }
        229 => {
            // *(int64_t *)(v79 + (int64_t)&g427 + v637) = v638;
            // function_eaf5da(&v73, &v17, &v47, v638);
            return Some(234);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(232);
        }
        232 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.mem2 = vec![0u8; (5_i64 as usize).min(65536)];
            return Some(if l.mem2.is_empty() { 235 } else { 237 });
        }
        235 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        236 => {
            return Some(284);
        }
        237 => {
            l.v43 = l.v44;
            l.v45 = ((l.v46 as i64) as i128);
            // *(char *)((int64_t)mem2 + 4) = 108;
            // *(int32_t *)mem2 = 0x6576656c;
            l.v47 = 2_i64;
            l.v48 = (l.v49 as i64);
            l.v50 = l.v48;
            l.v51 = l.v43;
            return Some(if (l.v48 == 0_i64) { 238 } else { 239 });
        }
        238 => {
            l.v17 = 5_i64;
            l.v53 = 32_i64;
            l.v54 = 0_i64;
            l.v52 = l.v43;
            return Some(282);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part6(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(if true { 241 } else { 281 });
        }
        241 => {
            l.v56 = l.v50;
            l.v57 = (0_i64 as u16);
            l.v58 = l.v51;
            l.v59 = 0_i64;
            return Some(if ((l.v57 as i64) != 0_i64) { 242 } else { 276 });
        }
        242 => {
            l.v60 = (l.v57 as i64);
            l.v61 = 0_i64;
            l.v62 = (l.v56.wrapping_add(360_i64));
            l.v63 = (l.v62.wrapping_add(24_i64));
            l.v64 = (0_i64 as u64);
            l.n = (0_i64 as i32);
            l.memcmp_rc = (0_i64 as i32);
            l.v65 = 0_i64;
            l.v66 = (0_i64 as u64);
            l.v67 = 0_i64;
            return Some(243);
        }
        243 => {
            return Some(if ((l.v66 as i64) == 1_i64) { 244 } else { 248 });
        }
        244 => {
            // v61 -= 24;
            l.v68 = l.v67;
            l.v62 = l.v63;
            l.v58 = l.v63;
            l.v59 = l.v60;
            return Some(if (l.v61 == 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(277);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v63 = (l.v62.wrapping_add(24_i64));
            l.v64 = (0_i64 as u64);
            l.n = (0_i64 as i32);
            l.memcmp_rc = (0_i64 as i32);
            l.v65 = 0_i64;
            l.v66 = (0_i64 as u64);
            l.v67 = (l.v68.wrapping_add(1_i64));
            return Some(243);
        }
        248 => {
            l.v58 = l.v63;
            l.v59 = l.v67;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v66 as i64).wrapping_rem(_d) } }) == 0_i64) { 249 } else { 275 });
        }
        249 => {
            l.v17 = -1_i64;
            l.mem2.clear();
            l.v69 = 0_i64;
            l.v70 = l.v69;
            l.v71 = (0_i64 as i128);
            l.v72 = (l.v69.wrapping_add(16_i64));
            l.v40 = 0_i64;
            l.v73 = 0_i64;
            l.v41 = (0_i64 as i128);
            l.v74 = (0_i64 as i128);
            // __asm_movupd(*v70, v41);
            // __asm_movupd(*v72, v74);
            l.v75 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v73.wrapping_rem(_d) } }) as u64);
            l.v42 = ((l.v41 as i64) as i128);
            l.v38 = l.v56;
            return Some(if ((l.v75 as i64) == 255_i64) { 250 } else { 252 });
        }
        250 => {
            return Some(285);
        }
        251 => {
            return Some(274);
        }
        252 => {
            l.v76 = ((l.v75 as i64) as u32);
            l.v42 = ((l.v41 as i64) as i128);
            l.v38 = l.v56;
            return Some(if ((l.v76 as i64) < 3_i64) { 253 } else { 255 });
        }
        253 => {
            return Some(285);
        }
        254 => {
            return Some(273);
        }
        255 => {
            return Some(if ((l.v76 as i64) == 3_i64) { 256 } else { 262 });
        }
        256 => {
            return Some(if (l.v77 == 0_i64) { 257 } else { 259 });
        }
        257 => {
            l.v17 = 0_i64;
            l.v42 = ((l.v41 as i64) as i128);
            l.v38 = l.v56;
            return Some(285);
        }
        258 => {
            return Some(261);
        }
        259 => {
            l.v17 = 1_i64;
            l.v47 = l.v77;
            l.v39 = l.v56;
            return Some(956);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(272);
        }
        262 => {
            return Some(if ((l.v75 as i64) != 4_i64) { 263 } else { 265 });
        }
        263 => {
            // function_eab653(&v77);
            l.v42 = ((l.v41 as i64) as i128);
            l.v38 = l.v56;
            return Some(285);
        }
        264 => {
            return Some(271);
        }
        265 => {
            l.v36 = l.v40;
            l.v37 = l.v40;
            return Some(if (l.v19 == 0_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(958);
        }
        267 => {
            return Some(270);
        }
        268 => {
            return Some(968);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v55 = l.v58;
            return Some(if (l.v78 == 0_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(281);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part7(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            // v78--;
            l.v50 = 0_i64;
            l.v51 = l.v55;
            return Some(240);
        }
        281 => {
            l.v17 = 5_i64;
            l.v53 = 24_i64;
            l.v54 = 0_i64;
            l.v52 = l.v55;
            return Some(282);
        }
        282 => {
            // *(int64_t *)(v79 + (int64_t)&g427 + v53) = v54;
            // function_eaf5da(&v73, &v17, &v47, v54);
            l.v42 = ((l.v45 as i64) as i128);
            l.v38 = l.v52;
            return Some(285);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.mem3 = vec![0u8; (5_i64 as usize).min(65536)];
            return Some(if l.mem3.is_empty() { 286 } else { 288 });
        }
        286 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        287 => {
            return Some(335);
        }
        288 => {
            l.v87 = l.v38;
            l.v88 = ((l.v42 as i64) as i128);
            // *(char *)((int64_t)mem3 + 4) = 101;
            // *(int32_t *)mem3 = 0x726f6373;
            l.v47 = 2_i64;
            l.v89 = (0_i64 as i128);
            // __asm_movupd(1, v89);
            l.v90 = (l.v49 as i64);
            l.v91 = l.v90;
            l.v92 = l.v87;
            return Some(if (l.v90 == 0_i64) { 289 } else { 290 });
        }
        289 => {
            l.v17 = 5_i64;
            l.v94 = 32_i64;
            l.v95 = 0_i64;
            l.v93 = l.v87;
            return Some(333);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(if true { 292 } else { 332 });
        }
        292 => {
            l.v97 = l.v91;
            l.v98 = (0_i64 as u16);
            l.v99 = l.v92;
            l.v100 = 0_i64;
            return Some(if ((l.v98 as i64) != 0_i64) { 293 } else { 327 });
        }
        293 => {
            l.v101 = (l.v98 as i64);
            l.v102 = 0_i64;
            l.v103 = (l.v97.wrapping_add(360_i64));
            l.v104 = (l.v103.wrapping_add(24_i64));
            l.v105 = (0_i64 as u64);
            l.n2 = (0_i64 as i32);
            l.memcmp_rc2 = (0_i64 as i32);
            l.v106 = 0_i64;
            l.v107 = (0_i64 as u64);
            l.v108 = 0_i64;
            return Some(294);
        }
        294 => {
            return Some(if ((l.v107 as i64) == 1_i64) { 295 } else { 299 });
        }
        295 => {
            // v102 -= 24;
            l.v109 = l.v108;
            l.v103 = l.v104;
            l.v99 = l.v104;
            l.v100 = l.v101;
            return Some(if (l.v102 == 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(328);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v104 = (l.v103.wrapping_add(24_i64));
            l.v105 = (0_i64 as u64);
            l.n2 = (0_i64 as i32);
            l.memcmp_rc2 = (0_i64 as i32);
            l.v106 = 0_i64;
            l.v107 = (0_i64 as u64);
            l.v108 = (l.v109.wrapping_add(1_i64));
            return Some(294);
        }
        299 => {
            l.v99 = l.v104;
            l.v100 = l.v108;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v107 as i64).wrapping_rem(_d) } }) == 0_i64) { 300 } else { 326 });
        }
        300 => {
            l.v17 = -1_i64;
            l.mem3.clear();
            l.v110 = 0_i64;
            l.v111 = l.v110;
            l.v112 = (0_i64 as i128);
            l.v113 = (l.v110.wrapping_add(16_i64));
            l.v84 = 0_i64;
            l.v73 = 0_i64;
            l.v85 = (0_i64 as i128);
            l.v114 = (0_i64 as i128);
            // __asm_movupd(*v111, v85);
            // __asm_movupd(*v113, v114);
            l.v115 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v73.wrapping_rem(_d) } }) as u64);
            l.v86 = ((l.v85 as i64) as i128);
            l.v82 = l.v97;
            return Some(if ((l.v115 as i64) == 255_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(336);
        }
        302 => {
            return Some(325);
        }
        303 => {
            l.v116 = ((l.v115 as i64) as u32);
            l.v86 = ((l.v85 as i64) as i128);
            l.v82 = l.v97;
            return Some(if ((l.v116 as i64) < 3_i64) { 304 } else { 306 });
        }
        304 => {
            return Some(336);
        }
        305 => {
            return Some(324);
        }
        306 => {
            return Some(if ((l.v116 as i64) == 3_i64) { 307 } else { 313 });
        }
        307 => {
            return Some(if (l.v77 == 0_i64) { 308 } else { 310 });
        }
        308 => {
            l.v17 = 0_i64;
            l.v86 = ((l.v85 as i64) as i128);
            l.v82 = l.v97;
            return Some(336);
        }
        309 => {
            return Some(312);
        }
        310 => {
            l.v17 = 1_i64;
            l.v47 = l.v77;
            l.v83 = l.v97;
            return Some(974);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(323);
        }
        313 => {
            return Some(if ((l.v115 as i64) != 4_i64) { 314 } else { 316 });
        }
        314 => {
            // function_eab653(&v77);
            l.v86 = ((l.v85 as i64) as i128);
            l.v82 = l.v97;
            return Some(336);
        }
        315 => {
            return Some(322);
        }
        316 => {
            l.v80 = l.v84;
            l.v81 = l.v84;
            return Some(if (l.v19 == 0_i64) { 317 } else { 319 });
        }
        317 => {
            return Some(976);
        }
        318 => {
            return Some(321);
        }
        319 => {
            return Some(986);
        }
        _ => None,
    }
}

// split-helper 9/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part8(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(325);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(327);
        }
        327 => {
            return Some(328);
        }
        328 => {
            l.v96 = l.v99;
            return Some(if (l.v117 == 0_i64) { 329 } else { 331 });
        }
        329 => {
            return Some(332);
        }
        330 => {
            return Some(331);
        }
        331 => {
            // v117--;
            l.v91 = 0_i64;
            l.v92 = l.v96;
            return Some(291);
        }
        332 => {
            l.v17 = 5_i64;
            l.v94 = 24_i64;
            l.v95 = 0_i64;
            l.v93 = l.v96;
            return Some(333);
        }
        333 => {
            // *(int64_t *)(v79 + (int64_t)&g427 + v94) = v95;
            // function_eaf5da(&v73, &v17, &v47, v95);
            l.v86 = ((l.v89 as i64) as i128);
            l.v82 = l.v93;
            return Some(336);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(336);
        }
        336 => {
            l.mem4 = vec![0u8; (5_i64 as usize).min(65536)];
            return Some(if l.mem4.is_empty() { 337 } else { 339 });
        }
        337 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        338 => {
            return Some(386);
        }
        339 => {
            l.v125 = l.v82;
            l.v126 = ((l.v86 as i64) as i128);
            // *(char *)((int64_t)mem4 + 4) = 115;
            // *(int32_t *)mem4 = 0x646e7566;
            l.v47 = 2_i64;
            l.v127 = (0_i64 as i128);
            // __asm_movupd(1, v127);
            l.v128 = (l.v49 as i64);
            l.v129 = l.v128;
            l.v130 = l.v125;
            return Some(if (l.v128 == 0_i64) { 340 } else { 341 });
        }
        340 => {
            l.v17 = 5_i64;
            l.v132 = 32_i64;
            l.v133 = 0_i64;
            l.v131 = l.v125;
            return Some(384);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(if true { 343 } else { 383 });
        }
        343 => {
            l.v135 = l.v129;
            l.v136 = (0_i64 as u16);
            l.v137 = l.v130;
            l.v138 = 0_i64;
            return Some(if ((l.v136 as i64) != 0_i64) { 344 } else { 378 });
        }
        344 => {
            l.v139 = (l.v136 as i64);
            l.v140 = 0_i64;
            l.v141 = (l.v135.wrapping_add(360_i64));
            l.v142 = (l.v141.wrapping_add(24_i64));
            l.v143 = (0_i64 as u64);
            l.n3 = (0_i64 as i32);
            l.memcmp_rc3 = (0_i64 as i32);
            l.v144 = 0_i64;
            l.v145 = (0_i64 as u64);
            l.v146 = 0_i64;
            return Some(345);
        }
        345 => {
            return Some(if ((l.v145 as i64) == 1_i64) { 346 } else { 350 });
        }
        346 => {
            // v140 -= 24;
            l.v147 = l.v146;
            l.v141 = l.v142;
            l.v137 = l.v142;
            l.v138 = l.v139;
            return Some(if (l.v140 == 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(379);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v142 = (l.v141.wrapping_add(24_i64));
            l.v143 = (0_i64 as u64);
            l.n3 = (0_i64 as i32);
            l.memcmp_rc3 = (0_i64 as i32);
            l.v144 = 0_i64;
            l.v145 = (0_i64 as u64);
            l.v146 = (l.v147.wrapping_add(1_i64));
            return Some(345);
        }
        350 => {
            l.v137 = l.v142;
            l.v138 = l.v146;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v145 as i64).wrapping_rem(_d) } }) == 0_i64) { 351 } else { 377 });
        }
        351 => {
            l.v17 = -1_i64;
            l.mem4.clear();
            l.v148 = 0_i64;
            l.v149 = l.v148;
            l.v150 = (0_i64 as i128);
            l.v151 = (l.v148.wrapping_add(16_i64));
            l.v122 = 0_i64;
            l.v73 = 0_i64;
            l.v123 = (0_i64 as i128);
            l.v152 = (0_i64 as i128);
            // __asm_movupd(*v149, v123);
            // __asm_movupd(*v151, v152);
            l.v153 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v73.wrapping_rem(_d) } }) as u64);
            l.v124 = ((l.v123 as i64) as i128);
            l.v120 = l.v135;
            return Some(if ((l.v153 as i64) == 255_i64) { 352 } else { 354 });
        }
        352 => {
            return Some(387);
        }
        353 => {
            return Some(376);
        }
        354 => {
            l.v154 = ((l.v153 as i64) as u32);
            l.v124 = ((l.v123 as i64) as i128);
            l.v120 = l.v135;
            return Some(if ((l.v154 as i64) < 3_i64) { 355 } else { 357 });
        }
        355 => {
            return Some(387);
        }
        356 => {
            return Some(375);
        }
        357 => {
            return Some(if ((l.v154 as i64) == 3_i64) { 358 } else { 364 });
        }
        358 => {
            return Some(if (l.v77 == 0_i64) { 359 } else { 361 });
        }
        359 => {
            l.v17 = 0_i64;
            l.v124 = ((l.v123 as i64) as i128);
            l.v120 = l.v135;
            return Some(387);
        }
        _ => None,
    }
}

// split-helper 10/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part9(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(363);
        }
        361 => {
            l.v17 = 1_i64;
            l.v47 = l.v77;
            l.v121 = l.v135;
            return Some(992);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(374);
        }
        364 => {
            return Some(if ((l.v153 as i64) != 4_i64) { 365 } else { 367 });
        }
        365 => {
            // function_eab653(&v77);
            l.v124 = ((l.v123 as i64) as i128);
            l.v120 = l.v135;
            return Some(387);
        }
        366 => {
            return Some(373);
        }
        367 => {
            l.v118 = l.v122;
            l.v119 = l.v122;
            return Some(if (l.v19 == 0_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(994);
        }
        369 => {
            return Some(372);
        }
        370 => {
            return Some(1004);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(377);
        }
        377 => {
            return Some(378);
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v134 = l.v137;
            return Some(if (l.v155 == 0_i64) { 380 } else { 382 });
        }
        380 => {
            return Some(383);
        }
        381 => {
            return Some(382);
        }
        382 => {
            // v155--;
            l.v129 = 0_i64;
            l.v130 = l.v134;
            return Some(342);
        }
        383 => {
            l.v17 = 5_i64;
            l.v132 = 24_i64;
            l.v133 = 0_i64;
            l.v131 = l.v134;
            return Some(384);
        }
        384 => {
            // *(int64_t *)(v79 + (int64_t)&g427 + v132) = v133;
            // function_eaf5da(&v73, &v17, &v47, v133);
            l.v124 = ((l.v127 as i64) as i128);
            l.v120 = l.v131;
            return Some(387);
        }
        385 => {
            return Some(386);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.mem5 = vec![0u8; (4_i64 as usize).min(65536)];
            return Some(if l.mem5.is_empty() { 388 } else { 390 });
        }
        388 => {
            panic!("allocation failed");
            return Some(232);
        }
        389 => {
            return Some(437);
        }
        390 => {
            l.v163 = l.v120;
            l.v164 = ((l.v124 as i64) as i128);
            // *(int32_t *)mem5 = 0x736e6977;
            l.v47 = 2_i64;
            l.v165 = (0_i64 as i128);
            // __asm_movupd(1, v165);
            l.v166 = (l.v49 as i64);
            l.v167 = l.v166;
            l.v168 = l.v163;
            return Some(if (l.v166 == 0_i64) { 391 } else { 392 });
        }
        391 => {
            l.v17 = 4_i64;
            l.v170 = 32_i64;
            l.v171 = 0_i64;
            l.v169 = l.v163;
            return Some(435);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(if true { 394 } else { 434 });
        }
        394 => {
            l.v173 = l.v167;
            l.v174 = (0_i64 as u16);
            l.v175 = l.v168;
            l.v176 = 0_i64;
            return Some(if ((l.v174 as i64) != 0_i64) { 395 } else { 429 });
        }
        395 => {
            l.v177 = (l.v174 as i64);
            l.v178 = 0_i64;
            l.v179 = (l.v173.wrapping_add(360_i64));
            l.v180 = (l.v179.wrapping_add(24_i64));
            l.v181 = (0_i64 as u64);
            l.n4 = (0_i64 as i32);
            l.memcmp_rc4 = (0_i64 as i32);
            l.v182 = 0_i64;
            l.v183 = (0_i64 as u64);
            l.v184 = 0_i64;
            return Some(396);
        }
        396 => {
            return Some(if ((l.v183 as i64) == 1_i64) { 397 } else { 401 });
        }
        397 => {
            // v178 -= 24;
            l.v185 = l.v184;
            l.v179 = l.v180;
            l.v175 = l.v180;
            l.v176 = l.v177;
            return Some(if (l.v178 == 0_i64) { 398 } else { 400 });
        }
        398 => {
            return Some(430);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part10(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            l.v180 = (l.v179.wrapping_add(24_i64));
            l.v181 = (0_i64 as u64);
            l.n4 = (0_i64 as i32);
            l.memcmp_rc4 = (0_i64 as i32);
            l.v182 = 0_i64;
            l.v183 = (0_i64 as u64);
            l.v184 = (l.v185.wrapping_add(1_i64));
            return Some(396);
        }
        401 => {
            l.v175 = l.v180;
            l.v176 = l.v184;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v183 as i64).wrapping_rem(_d) } }) == 0_i64) { 402 } else { 428 });
        }
        402 => {
            l.v17 = -1_i64;
            l.mem5.clear();
            l.v186 = 0_i64;
            l.v187 = l.v186;
            l.v188 = (0_i64 as i128);
            l.v189 = (l.v186.wrapping_add(16_i64));
            l.v160 = 0_i64;
            l.v73 = 0_i64;
            l.v161 = (0_i64 as i128);
            l.v190 = (0_i64 as i128);
            // __asm_movupd(*v187, v161);
            // __asm_movupd(*v189, v190);
            l.v191 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v73.wrapping_rem(_d) } }) as u64);
            l.v162 = ((l.v161 as i64) as i128);
            l.v158 = l.v173;
            return Some(if ((l.v191 as i64) == 255_i64) { 403 } else { 405 });
        }
        403 => {
            return Some(438);
        }
        404 => {
            return Some(427);
        }
        405 => {
            l.v192 = ((l.v191 as i64) as u32);
            l.v162 = ((l.v161 as i64) as i128);
            l.v158 = l.v173;
            return Some(if ((l.v192 as i64) < 3_i64) { 406 } else { 408 });
        }
        406 => {
            return Some(438);
        }
        407 => {
            return Some(426);
        }
        408 => {
            return Some(if ((l.v192 as i64) == 3_i64) { 409 } else { 415 });
        }
        409 => {
            return Some(if (l.v77 == 0_i64) { 410 } else { 412 });
        }
        410 => {
            l.v17 = 0_i64;
            l.v162 = ((l.v161 as i64) as i128);
            l.v158 = l.v173;
            return Some(438);
        }
        411 => {
            return Some(414);
        }
        412 => {
            l.v17 = 1_i64;
            l.v47 = l.v77;
            l.v159 = l.v173;
            return Some(1010);
        }
        413 => {
            return Some(414);
        }
        414 => {
            return Some(425);
        }
        415 => {
            return Some(if ((l.v191 as i64) != 4_i64) { 416 } else { 418 });
        }
        416 => {
            // function_eab653(&v77);
            l.v162 = ((l.v161 as i64) as i128);
            l.v158 = l.v173;
            return Some(438);
        }
        417 => {
            return Some(424);
        }
        418 => {
            l.v156 = l.v160;
            l.v157 = l.v160;
            return Some(if (l.v19 == 0_i64) { 419 } else { 421 });
        }
        419 => {
            return Some(1012);
        }
        420 => {
            return Some(423);
        }
        421 => {
            return Some(1022);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(426);
        }
        426 => {
            return Some(427);
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(430);
        }
        430 => {
            l.v172 = l.v175;
            return Some(if (l.v193 == 0_i64) { 431 } else { 433 });
        }
        431 => {
            return Some(434);
        }
        432 => {
            return Some(433);
        }
        433 => {
            // v193--;
            l.v167 = 0_i64;
            l.v168 = l.v172;
            return Some(393);
        }
        434 => {
            l.v17 = 4_i64;
            l.v170 = 24_i64;
            l.v171 = 0_i64;
            l.v169 = l.v172;
            return Some(435);
        }
        435 => {
            // *(int64_t *)(v79 + (int64_t)&g427 + v170) = v171;
            // function_eaf5da(&v73, &v17, &v47, v171);
            l.v162 = ((l.v165 as i64) as i128);
            l.v158 = l.v169;
            return Some(438);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(438);
        }
        438 => {
            l.mem6 = vec![0u8; (5_i64 as usize).min(65536)];
            return Some(if l.mem6.is_empty() { 439 } else { 441 });
        }
        439 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        _ => None,
    }
}

// split-helper 12/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part11(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(488);
        }
        441 => {
            l.v199 = l.v158;
            l.v200 = ((l.v162 as i64) as i128);
            // *(char *)((int64_t)mem6 + 4) = 115;
            // *(int32_t *)mem6 = 0x656d6167;
            l.v47 = 2_i64;
            // __asm_movupd(1, __asm_xorpd(v200, v200));
            l.v201 = (l.v49 as i64);
            l.v202 = l.v201;
            l.v203 = l.v199;
            return Some(if (l.v201 == 0_i64) { 442 } else { 443 });
        }
        442 => {
            l.v17 = 5_i64;
            l.v205 = 32_i64;
            l.v206 = 0_i64;
            l.v204 = l.v199;
            return Some(486);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(if true { 445 } else { 485 });
        }
        445 => {
            l.v208 = l.v202;
            l.v209 = (0_i64 as u16);
            l.v210 = l.v203;
            l.v211 = 0_i64;
            return Some(if ((l.v209 as i64) != 0_i64) { 446 } else { 480 });
        }
        446 => {
            l.v212 = (l.v209 as i64);
            l.v213 = 0_i64;
            l.v214 = (l.v208.wrapping_add(360_i64));
            l.v215 = (l.v214.wrapping_add(24_i64));
            l.v216 = (0_i64 as u64);
            l.n5 = (0_i64 as i32);
            l.memcmp_rc5 = (0_i64 as i32);
            l.v217 = 0_i64;
            l.v218 = (0_i64 as u64);
            l.v219 = 0_i64;
            return Some(447);
        }
        447 => {
            return Some(if ((l.v218 as i64) == 1_i64) { 448 } else { 452 });
        }
        448 => {
            // v213 -= 24;
            l.v220 = l.v219;
            l.v214 = l.v215;
            l.v210 = l.v215;
            l.v211 = l.v212;
            return Some(if (l.v213 == 0_i64) { 449 } else { 451 });
        }
        449 => {
            return Some(481);
        }
        450 => {
            return Some(451);
        }
        451 => {
            l.v215 = (l.v214.wrapping_add(24_i64));
            l.v216 = (0_i64 as u64);
            l.n5 = (0_i64 as i32);
            l.memcmp_rc5 = (0_i64 as i32);
            l.v217 = 0_i64;
            l.v218 = (0_i64 as u64);
            l.v219 = (l.v220.wrapping_add(1_i64));
            return Some(447);
        }
        452 => {
            l.v210 = l.v215;
            l.v211 = l.v219;
            return Some(if (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v218 as i64).wrapping_rem(_d) } }) == 0_i64) { 453 } else { 479 });
        }
        453 => {
            l.v17 = -1_i64;
            l.mem6.clear();
            l.v221 = 0_i64;
            l.v222 = l.v221;
            l.v223 = (0_i64 as i128);
            l.v224 = (l.v221.wrapping_add(16_i64));
            l.v198 = 0_i64;
            l.v73 = 0_i64;
            l.v225 = (0_i64 as i128);
            l.v226 = (0_i64 as i128);
            // __asm_movupd(*v222, v225);
            // __asm_movupd(*v224, v226);
            l.v227 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v73.wrapping_rem(_d) } }) as u64);
            l.v196 = l.v208;
            return Some(if ((l.v227 as i64) == 255_i64) { 454 } else { 456 });
        }
        454 => {
            return Some(489);
        }
        455 => {
            return Some(478);
        }
        456 => {
            l.v228 = ((l.v227 as i64) as u32);
            l.v196 = l.v208;
            return Some(if ((l.v228 as i64) < 3_i64) { 457 } else { 459 });
        }
        457 => {
            return Some(489);
        }
        458 => {
            return Some(477);
        }
        459 => {
            return Some(if ((l.v228 as i64) == 3_i64) { 460 } else { 466 });
        }
        460 => {
            return Some(if (l.v77 == 0_i64) { 461 } else { 463 });
        }
        461 => {
            l.v17 = 0_i64;
            l.v196 = l.v208;
            return Some(489);
        }
        462 => {
            return Some(465);
        }
        463 => {
            l.v17 = 1_i64;
            l.v47 = l.v77;
            l.v197 = l.v208;
            return Some(1028);
        }
        464 => {
            return Some(465);
        }
        465 => {
            return Some(476);
        }
        466 => {
            return Some(if ((l.v227 as i64) != 4_i64) { 467 } else { 469 });
        }
        467 => {
            // function_eab653(&v77);
            l.v196 = l.v208;
            return Some(489);
        }
        468 => {
            return Some(475);
        }
        469 => {
            l.v194 = l.v198;
            l.v195 = l.v198;
            return Some(if (l.v19 == 0_i64) { 470 } else { 472 });
        }
        470 => {
            return Some(1030);
        }
        471 => {
            return Some(474);
        }
        472 => {
            return Some(1040);
        }
        473 => {
            return Some(474);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part12(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            l.v207 = l.v210;
            return Some(if (l.v229 == 0_i64) { 482 } else { 484 });
        }
        482 => {
            return Some(485);
        }
        483 => {
            return Some(484);
        }
        484 => {
            // v229--;
            l.v202 = 0_i64;
            l.v203 = l.v207;
            return Some(444);
        }
        485 => {
            l.v17 = 5_i64;
            l.v205 = 24_i64;
            l.v206 = 0_i64;
            l.v204 = l.v207;
            return Some(486);
        }
        486 => {
            // *(int64_t *)(v79 + (int64_t)&g427 + v205) = v206;
            // function_eaf5da(&v73, &v17, &v47, v206);
            l.v196 = l.v204;
            return Some(489);
        }
        487 => {
            return Some(488);
        }
        488 => {
            return Some(489);
        }
        489 => {
            l.mem7 = vec![0u8; (17_i64 as usize).min(65536)];
            return Some(if l.mem7.is_empty() { 490 } else { 492 });
        }
        490 => {
            panic!("allocation failed");
            panic!("allocation failed");
        }
        491 => {
            return Some(492);
        }
        492 => {
            l.v230 = l.v196;
            l.v231 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)mem7, v231);
            // *(char *)((int64_t)mem7 + 16) = 116;
            l.v47 = 2_i64;
            // __asm_movups_92(1, __asm_xorps(v231, v231));
            l.v232 = (l.v49 as i64);
            l.v233 = l.v232;
            l.v234 = l.v230;
            return Some(if (l.v232 == 0_i64) { 493 } else { 494 });
        }
        493 => {
            l.v17 = 17_i64;
            l.v240 = 32_i64;
            l.v241 = 0_i64;
            l.v237 = l.v230;
            return Some(537);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(if true { 496 } else { 536 });
        }
        496 => {
            l.v246 = l.v233;
            l.v247 = (0_i64 as u16);
            l.v248 = l.v234;
            l.v249 = 0_i64;
            return Some(if ((l.v247 as i64) != 0_i64) { 497 } else { 531 });
        }
        497 => {
            l.v250 = (l.v247 as i64);
            l.v251 = 0_i64;
            l.v252 = (l.v246.wrapping_add(360_i64));
            l.v253 = (l.v252.wrapping_add(24_i64));
            l.v254 = (0_i64 as u64);
            l.n6 = (0_i64 as i32);
            l.memcmp_rc6 = (0_i64 as i32);
            l.v255 = 0_i64;
            l.v256 = (0_i64 as u64);
            l.v257 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v256 as i64).wrapping_rem(_d) } }) as u64);
            l.v258 = 0_i64;
            l.v259 = 0_i64;
            return Some(498);
        }
        498 => {
            return Some(if ((l.v256 as i64) == 1_i64) { 499 } else { 503 });
        }
        499 => {
            // v251 -= 24;
            l.v260 = l.v259;
            l.v261 = l.v258;
            l.v252 = l.v253;
            l.v248 = l.v253;
            l.v249 = l.v250;
            return Some(if (l.v251 == 0_i64) { 500 } else { 502 });
        }
        500 => {
            return Some(532);
        }
        501 => {
            return Some(502);
        }
        502 => {
            l.v253 = (l.v252.wrapping_add(24_i64));
            l.v254 = (0_i64 as u64);
            l.n6 = (0_i64 as i32);
            l.memcmp_rc6 = (0_i64 as i32);
            l.v255 = 0_i64;
            l.v256 = (0_i64 as u64);
            l.v257 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v256 as i64).wrapping_rem(_d) } }) as u64);
            l.v258 = 0_i64;
            l.v259 = (l.v260.wrapping_add(1_i64));
            return Some(498);
        }
        503 => {
            l.v248 = l.v253;
            l.v249 = l.v259;
            return Some(if ((l.v257 as i64) == 0_i64) { 504 } else { 530 });
        }
        504 => {
            l.v17 = -1_i64;
            l.mem7.clear();
            l.v262 = 0_i64;
            l.v263 = l.v262;
            l.v264 = (0_i64 as i128);
            l.v265 = (l.v262.wrapping_add(16_i64));
            l.v244 = 0_i64;
            l.v73 = 0_i64;
            l.v266 = (0_i64 as i128);
            l.v267 = (0_i64 as i128);
            // __asm_movups_92(*v263, v266);
            // __asm_movupd(*v265, v267);
            l.v268 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v73.wrapping_rem(_d) } }) as u64);
            l.v242 = l.v258;
            l.v238 = l.v246;
            return Some(if ((l.v268 as i64) == 255_i64) { 505 } else { 507 });
        }
        505 => {
            return Some(539);
        }
        506 => {
            return Some(529);
        }
        507 => {
            l.v269 = ((l.v268 as i64) as u32);
            l.v242 = l.v258;
            l.v238 = l.v246;
            return Some(if ((l.v269 as i64) < 3_i64) { 508 } else { 510 });
        }
        508 => {
            return Some(539);
        }
        509 => {
            return Some(528);
        }
        510 => {
            return Some(if ((l.v269 as i64) == 3_i64) { 511 } else { 517 });
        }
        511 => {
            return Some(if (l.v77 == 0_i64) { 512 } else { 514 });
        }
        512 => {
            l.v17 = 0_i64;
            l.v242 = l.v270;
            l.v238 = l.v246;
            return Some(539);
        }
        513 => {
            return Some(516);
        }
        514 => {
            l.v17 = 1_i64;
            l.v47 = l.v77;
            l.v243 = 0_i64;
            l.v239 = l.v246;
            return Some(1046);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(527);
        }
        517 => {
            return Some(if ((l.v268 as i64) != 4_i64) { 518 } else { 520 });
        }
        518 => {
            // function_eab653(&v77);
            l.v242 = l.v258;
            l.v238 = l.v246;
            return Some(539);
        }
        519 => {
            return Some(526);
        }
        _ => None,
    }
}

// split-helper 14/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part13(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            l.v235 = l.v244;
            l.v236 = l.v244;
            return Some(if (l.v19 == 0_i64) { 521 } else { 523 });
        }
        521 => {
            return Some(1048);
        }
        522 => {
            return Some(525);
        }
        523 => {
            return Some(1058);
        }
        524 => {
            return Some(525);
        }
        525 => {
            return Some(526);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(530);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(532);
        }
        532 => {
            l.v245 = l.v248;
            return Some(if (l.v271 == 0_i64) { 533 } else { 535 });
        }
        533 => {
            return Some(536);
        }
        534 => {
            return Some(535);
        }
        535 => {
            // v271--;
            l.v233 = 0_i64;
            l.v234 = l.v245;
            return Some(495);
        }
        536 => {
            l.v17 = 17_i64;
            l.v240 = 24_i64;
            l.v241 = 0_i64;
            l.v237 = l.v245;
            return Some(537);
        }
        537 => {
            // *(int64_t *)(v79 + (int64_t)&g427 + v240) = v241;
            // function_eaf5da(&v73, &v17, &v47, v241);
            l.v242 = l.v241;
            l.v238 = l.v237;
            return Some(539);
        }
        538 => {
            return Some(539);
        }
        539 => {
            // __asm_movupd(v272, __asm_movupd_98(0));
            l.v49 = (0_i64 as i128);
            l.mem8 = vec![0u8; (5_i64 as usize).min(65536)];
            return Some(if l.mem8.is_empty() { 540 } else { 542 });
        }
        540 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        541 => {
            return Some(564);
        }
        542 => {
            l.v280 = l.v238;
            l.v277 = (l.mem8.len() as i64);
            // *(char *)(v277 + 4) = 114;
            // *(int32_t *)mem8 = 0x656d6974;
            l.v47 = 2_i64;
            l.v17 = 5_i64;
            // function_eaf5da(&v73, &v17, &v47, v242);
            // __asm_movups_92(v272, __asm_movups(0));
            l.v278 = (0_i64 as i128);
            l.v276 = (0_i64 as i128);
            l.mem9 = vec![0u8; (7_i64 as usize).min(65536)];
            return Some(if l.mem9.is_empty() { 543 } else { 545 });
        }
        543 => {
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        544 => {
            return Some(563);
        }
        545 => {
            // *(int32_t *)((int64_t)mem9 + 3) = 0x746c7561;
            // *(int32_t *)mem9 = 0x61666564;
            l.mem10 = vec![0u8; (7_i64 as usize).min(65536)];
            return Some(if l.mem10.is_empty() { 546 } else { 548 });
        }
        546 => {
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        547 => {
            return Some(562);
        }
        548 => {
            l.v279 = 0_i64;
            // *(int32_t *)((int64_t)mem10 + 3) = 0x746c7561;
            // *(int32_t *)mem10 = 0x61666564;
            l.mem11 = vec![0u8; (48_i64 as usize).min(65536)];
            return Some(if l.mem11.is_empty() { 549 } else { 551 });
        }
        549 => {
            panic!("allocation failed");
            panic!("allocation failed");
            l.v274 = l.v280;
            return Some(565);
        }
        550 => {
            return Some(561);
        }
        551 => {
            l.v281 = (l.mem11.len() as i64);
            // *mem11 = 1;
            // *(int64_t *)(v281 + 8) = 1;
            // *(int64_t *)(v281 + 16) = 0;
            // *(int64_t *)(v281 + 24) = -1;
            l.mem12 = vec![0u8; (704_i64 as usize).min(65536)];
            return Some(if l.mem12.is_empty() { 552 } else { 554 });
        }
        552 => {
            panic!("allocation failed");
            l.v274 = l.v280;
            return Some(565);
        }
        553 => {
            return Some(560);
        }
        554 => {
            l.v282 = (l.mem12.len() as i64);
            l.v274 = l.v282;
            return Some(if (0_i64 != 1_i64) { 555 } else { 557 });
        }
        555 => {
            return Some(565);
        }
        556 => {
            return Some(559);
        }
        557 => {
            l.v275 = 0_i64;
            l.v273 = l.v282;
            return Some(567);
        }
        558 => {
            return Some(559);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part14(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            return Some(562);
        }
        562 => {
            return Some(563);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(565);
        }
        565 => {
            l.v283 = 0_i64;
            // __writefsqword(-16, v279);
            // __writefsbyte(-8, 1);
            l.v275 = l.v283;
            l.v273 = l.v274;
            return Some(567);
        }
        566 => {
            return Some(567);
        }
        567 => {
            l.v284 = l.v273;
            l.v285 = 0_i64;
            l.v286 = (l.v275.wrapping_add(1_i64));
            // __writefsqword(-24, v275 + 3);
            // *(int64_t *)v284 = 1;
            // *(int64_t *)(v284 + 8) = 1;
            // *(int64_t *)(v284 + 16) = -1;
            // *(int64_t *)(v284 + 72) = -1;
            // *(int64_t *)(v284 + 120) = 0;
            // *(int64_t *)(v284 + 128) = 8;
            // *(int64_t *)(v284 + 136) = 0;
            l.v287 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v284 + 144), v287);
            l.v288 = (0_i64 as i128);
            // __asm_movups_92(*(int128_t *)(v284 + 160), v288);
            // *(int64_t *)(v284 + 176) = v275;
            // *(int64_t *)(v284 + 184) = v285;
            // *(int64_t *)(v284 + 192) = 0;
            // *(int64_t *)(v284 + 200) = 8;
            // *(int64_t *)(v284 + 208) = 0;
            // __asm_movups_92(*(int128_t *)(v284 + 216), v287);
            // __asm_movups_92(*(int128_t *)(v284 + 232), v288);
            // *(int64_t *)(v284 + 248) = v286;
            // *(int64_t *)(v284 + 256) = v285;
            // *(int64_t *)(v284 + 264) = 0;
            // *(int64_t *)(v284 + 272) = 8;
            // *(int64_t *)(v284 + 280) = 0;
            // __asm_movups_92(*(int128_t *)(v284 + 304), v288);
            // __asm_movups_92(*(int128_t *)(v284 + 288), v287);
            // *(int64_t *)(v284 + 320) = v275 + 2;
            // *(int64_t *)(v284 + 328) = v285;
            // *(int64_t *)(v284 + 336) = 0;
            // *(int64_t *)(v284 + 344) = 8;
            // *(int64_t *)(v284 + 352) = 0;
            // *(char *)(v284 + 360) = 0;
            // *(int64_t *)(v284 + 368) = 0;
            // *(int64_t *)(v284 + 376) = 1;
            l.v289 = (0_i64 as i128);
            // *(int128_t *)(v284 + 384) = (int128_t)__asm_movdqu_95(v289);
            // *(int64_t *)(v284 + 400) = 1;
            // *(int128_t *)(v284 + 408) = (int128_t)__asm_movdqu_95(v289);
            // *(int64_t *)(v284 + 424) = 1;
            // *(int128_t *)(v284 + 432) = (int128_t)__asm_movdqu_95(v289);
            // *(int64_t *)(v284 + 448) = 1;
            // *(int128_t *)(v284 + 456) = (int128_t)__asm_movdqu_95(v289);
            // *(int64_t *)(v284 + 472) = 1;
            // *(int128_t *)(v284 + 480) = (int128_t)__asm_movdqu_95(v289);
            // *(int64_t *)(v284 + 496) = 0;
            // *(int64_t *)(v284 + 504) = 8;
            // *(int64_t *)(v284 + 512) = 0;
            // *(int64_t *)(v284 + 520) = -1;
            // *(int128_t *)(v284 + 672) = (int128_t)__asm_movdqu_95(v289);
            // *(int128_t *)(v284 + 656) = (int128_t)__asm_movdqu_95(v289);
            // *(int128_t *)(v284 + 640) = (int128_t)__asm_movdqu_95(v289);
            // *(int128_t *)(v284 + 624) = (int128_t)__asm_movdqu_95(v289);
            // *(int128_t *)(v284 + 608) = (int128_t)__asm_movdqu_95(v289);
            // *(int128_t *)(v284 + 592) = (int128_t)__asm_movdqu_95(v289);
            // *(int64_t *)(v284 + 696) = 0;
            l.v290 = ((l.v287 as i64) as i128);
            l.v291 = ((l.v288 as i64) as i128);
            return Some(if (0_i64 == 0_i64) { 568 } else { 569 });
        }
        568 => {
            l.v292 = 0_i64;
            l.v293 = (0_i64 as i128);
            l.v294 = (0_i64 as i128);
            // __writefsqword(-24, v292);
            // __writefsqword(-16, v286);
            // __writefsbyte(-8, 1);
            l.v290 = ((l.v294 as i64) as i128);
            l.v291 = ((l.v293 as i64) as i128);
            return Some(569);
        }
        569 => {
            l.v295 = 0_i64;
            // __readfsqword(-16);
            // __asm_movups_92(v272, v290);
            // __asm_movups_92(v272, v291);
            // __writefsqword(-24, v295 + 2);
            // __writefsqword(-24, v295 + 3);
            // __asm_movups_92(v272, v290);
            // __asm_movups_92(v272, v291);
            // function_b68290();
            // __asm_movq_99(v19, v289);
            // function_f30ce4(&v17);
            l.v296 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 570 } else { 571 });
        }
        570 => {
            // function_b68290();
            l.v296 = 0_i64;
            return Some(571);
        }
        571 => {
            l.v297 = (l.v296.wrapping_sub(7046029254386353131_i64));
            // g304 = v297;
            l.v298 = l.v297;
            return Some(if (l.v297 == 0_i64) { 572 } else { 573 });
        }
        572 => {
            // function_b68290();
            l.v298 = 0_i64;
            return Some(573);
        }
        573 => {
            l.v299 = (l.v298.wrapping_sub(7046029254386353131_i64));
            // g304 = v299;
            return Some(if (0_i64 == 0_i64) { 574 } else { 576 });
        }
        574 => {
            return Some(232);
        }
        575 => {
            return Some(589);
        }
        576 => {
            return Some(if (0_i64 == 0_i64) { 577 } else { 579 });
        }
        577 => {
            return Some(232);
        }
        578 => {
            return Some(588);
        }
        579 => {
            l.v335 = (0_i64 as i128);
            l.v305 = 0_i64;
            l.v306 = 0_i64;
            l.v307 = 0_i64;
            l.v49 = (0_i64 as i128);
            l.v308 = 0_i64;
            l.v309 = 0_i64;
            l.v310 = 0_i64;
            l.v311 = 0_i64;
            l.v312 = 0_i64;
            l.v313 = 0_i64;
            l.v337 = (0_i64 as i128);
            l.v339 = (0_i64 as i128);
            l.v314 = 0_i64;
            // __asm_movups_92(v272, v339);
            l.v315 = 0_i64;
            // __asm_movups_92(v272, __asm_movups((int128_t)v19));
            // __asm_movups_92(v272, v335);
            // __asm_movups_92(v272, v335);
            // __asm_movups_92(v272, v335);
            // __asm_movups_92(v272, v335);
            // __asm_movups_92(v272, v335);
            // __asm_movups_92(v272, v335);
            l.v316 = 0_i64;
            l.v317 = 0_i64;
            // __asm_movups_92(v272, v335);
            l.v340 = (0_i64 as i128);
            l.v341 = (0_i64 as i128);
            l.v342 = (0_i64 as i128);
            l.v318 = 0_i64;
            l.v319 = 0_i64;
            l.v320 = 0_i64;
            l.v321 = 0_i64;
            l.v322 = 0_i64;
            l.v323 = 0_i64;
            l.v324 = 0_i64;
            l.v325 = 0_i64;
            // __asm_movups_92(v272, v335);
            l.v343 = (0_i64 as i128);
            l.v344 = (0_i64 as i128);
            l.v345 = (0_i64 as i128);
            l.v326 = (0_i64 as i128);
            // __asm_movupd(v272, v326);
            l.v327 = 0_i64;
            l.v328 = 0_i64;
            l.v329 = 0_i64;
            l.v347 = (0_i64 as i128);
            l.v330 = 0_i64;
            l.v331 = 0_i64;
            // memcpy: memcpy(&v73, &v17, 544);
            l.v332 = (0_i64 as i128);
            // __asm_movupd(v272, v332);
            // __asm_movupd(v272, v332);
            l.v302 = -1_i64;
            l.v47 = 0_i64;
            // function_b70a60((int64_t *)&v276, (int64_t)&g101, 24, v285);
            l.v333 = (l.v276 as i64);
            // function_b70a60((int64_t *)&v301, (int64_t)&g100, 25, v285);
            l.v334 = (l.v301 as i64);
            // function_f36a6c(&v17, v333 == -1 ? 0 : v19, v19);
            // function_f36a6c(&v300, v334 != -1 ? v19 : 0, (int64_t)v272);
            l.v303 = (0_i64 as i128);
            l.v304 = ((l.v338 as i64) as i128);
            return Some(match l.v302 {
                _ => 587, /* unrecovered default arm at 0x5d36e0 */
            });
        }
        580 => {
            return Some(590);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(599);
        }
        583 => {
            return Some(584);
        }
        584 => {
            // free((int64_t *)v19);
            l.v303 = (1_i64 as i128);
            return Some(599);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(587);
        }
        587 => {
            return Some(588);
        }
        588 => {
            return Some(589);
        }
        589 => {
            return Some(590);
        }
        590 => {
            l.v348 = ((l.v304 as i64) as i128);
            // memcpy: memcpy(&v302, &v17, 144);
            l.v349 = ((l.v348 as i64) as i128);
            return Some(match l.v334 {
                _ => 598, /* unrecovered default arm at 0x5d36e0 */
            });
        }
        591 => {
            return Some(630);
        }
        592 => {
            return Some(593);
        }
        593 => {
            l.v17 = 0_i64;
            l.v349 = ((l.v348 as i64) as i128);
            return Some(630);
        }
        594 => {
            return Some(595);
        }
        595 => {
            l.v17 = 1_i64;
            // free((int64_t *)v19);
            l.v349 = (l.v334 as i128);
            return Some(630);
        }
        596 => {
            return Some(597);
        }
        597 => {
            return Some(598);
        }
        598 => {
            return Some(599);
        }
        599 => {
            l.v350 = ((l.v303 as i64) as i128);
            l.v351 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v1 as i64).wrapping_rem(_d) } }) as u32);
            l.v304 = ((l.v350 as i64) as i128);
            return Some(if ((l.v351 as i64) < 3_i64) { 600 } else { 602 });
        }
        _ => None,
    }
}

// split-helper 16/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part15(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        600 => {
            return Some(590);
        }
        601 => {
            return Some(629);
        }
        602 => {
            return Some(if ((l.v351 as i64) == 3_i64) { 603 } else { 609 });
        }
        603 => {
            l.v353 = (1_i64 as i128);
            l.v304 = (0_i64 as i128);
            return Some(if ((l.v352 as i64) == 0_i64) { 604 } else { 606 });
        }
        604 => {
            return Some(590);
        }
        605 => {
            return Some(608);
        }
        606 => {
            return Some(672);
        }
        607 => {
            return Some(608);
        }
        608 => {
            return Some(628);
        }
        609 => {
            return Some(if ((l.v351 as i64) != 4_i64) { 610 } else { 612 });
        }
        610 => {
            // function_eab653((int64_t *)&v352);
            l.v304 = ((l.v350 as i64) as i128);
            return Some(590);
        }
        611 => {
            return Some(627);
        }
        612 => {
            return Some(if (l.v19 != 0_i64) { 613 } else { 617 });
        }
        613 => {
            l.v355 = (l.v354.wrapping_sub(1_i64));
            // function_cd6a26(v356);
            l.v354 = l.v355;
            // v356 += 32;
            return Some(614);
        }
        614 => {
            return Some(if (l.v355 != 0_i64) { 615 } else { 616 });
        }
        615 => {
            l.v355 = (l.v354.wrapping_sub(1_i64));
            // function_cd6a26(v356);
            l.v354 = l.v355;
            // v356 += 32;
            return Some(614);
        }
        616 => {
            return Some(617);
        }
        617 => {
            l.v357 = (l.v352 as i64);
            l.v304 = (0_i64 as i128);
            return Some(if (l.v357 == 0_i64) { 618 } else { 620 });
        }
        618 => {
            return Some(590);
        }
        619 => {
            return Some(626);
        }
        620 => {
            l.v353 = (8_i64 as i128);
            l.v304 = (8_i64 as i128);
            return Some(if (0_i64 == 0_i64) { 621 } else { 623 });
        }
        621 => {
            return Some(590);
        }
        622 => {
            return Some(625);
        }
        623 => {
            return Some(672);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(626);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(628);
        }
        628 => {
            return Some(629);
        }
        629 => {
            return Some(630);
        }
        630 => {
            l.v358 = ((l.v349 as i64) as i128);
            return Some(match l.v333 {
                _ => 638, /* unrecovered default arm at 0x5d36e0 */
            });
        }
        631 => {
            return Some(639);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v17 = 0_i64;
            return Some(639);
        }
        634 => {
            return Some(635);
        }
        635 => {
            l.v17 = 1_i64;
            l.v301 = (l.v333 as i128);
            // free((int64_t *)v19);
            return Some(639);
        }
        636 => {
            return Some(637);
        }
        637 => {
            return Some(638);
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v359 = l.v302;
            return Some(match l.v359 {
                _ => 647, /* unrecovered default arm at 0x5d36e0 */
            });
        }
        _ => None,
    }
}

// split-helper 17/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part16(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        640 => {
            return Some(648);
        }
        641 => {
            return Some(642);
        }
        642 => {
            l.v17 = 0_i64;
            return Some(674);
        }
        643 => {
            return Some(644);
        }
        644 => {
            l.v17 = 1_i64;
            l.v301 = (l.v359 as i128);
            // free((int64_t *)v19);
            return Some(674);
        }
        645 => {
            return Some(646);
        }
        646 => {
            return Some(647);
        }
        647 => {
            return Some(648);
        }
        648 => {
            l.v302 = -1_i64;
            // function_b70d20(&g100, 25);
            // function_b70d20(&g101, 24);
            // function_b53f00();
            l.v360 = ((l.v332 as i64) as i128);
            return Some(if (l.v302 != -1_i64) { 649 } else { 650 });
        }
        649 => {
            l.v361 = (0_i64 as i128);
            l.v362 = (0_i64 as i128);
            l.v363 = 0_i64;
            // function_b68290();
            // __asm_ucomisd(__asm_movsd(v363), v362);
            l.v360 = ((l.v362 as i64) as i128);
            return Some(650);
        }
        650 => {
            l.v364 = ((l.v360 as i64) as i128);
            // memcpy: memcpy(&v365, &v47, 216);
            l.mem13 = vec![0u8; (240_i64 as usize).min(65536)];
            return Some(if l.mem13.is_empty() { 651 } else { 653 });
        }
        651 => {
            panic!("allocation failed");
            return Some(705);
        }
        652 => {
            return Some(671);
        }
        653 => {
            l.v366 = (l.mem13.len() as i64);
            // *mem13 = 1;
            // *(int64_t *)(v366 + 8) = 1;
            // *(int32_t *)(v366 + 16) = 0;
            // *(char *)(v366 + 20) = 0;
            // memcpy: memcpy((int64_t *)(v366 + 21), &v17, 219);
            l.mem14 = vec![0u8; (8_i64 as usize).min(65536)];
            return Some(if l.mem14.is_empty() { 654 } else { 656 });
        }
        654 => {
            panic!("allocation failed");
            l.v367 = ((l.v358 as i64) as i128);
            l.v368 = (8_i64 as i128);
            l.v369 = 0_i64;
            l.v370 = l.v371;
            l.v372 = (l.v308 as i32);
            l.v373 = ((l.v364 as i64) as i128);
            l.v374 = ((l.v326 as i64) as i128);
            l.v375 = l.v279;
            l.v376 = l.v284;
            return Some(51);
        }
        655 => {
            return Some(670);
        }
        656 => {
            // *mem14 = v366;
            return Some(if ((l.v4 as i64) == 0_i64) { 657 } else { 660 });
        }
        657 => {
            l.v377 = 0_i64;
            return Some(if (l.v377 == 7_i64) { 658 } else { 659 });
        }
        658 => {
            l.data2 = 0_i64;
            // bcmp((int64_t *)data2, (int64_t *)"discordfriendsgooglehealthinfo_circleinstagramlock_openmagnifying_plusmegaphonemessengermobilemouse_wa...
            return Some(659);
        }
        659 => {
            return Some(660);
        }
        660 => {
            l.mem15 = vec![0u8; (7_i64 as usize).min(65536)];
            return Some(if l.mem15.is_empty() { 661 } else { 663 });
        }
        661 => {
            panic!("allocation failed");
            panic!("allocation failed");
            return Some(232);
        }
        662 => {
            return Some(669);
        }
        663 => {
            // *(int32_t *)((int64_t)mem15 + 3) = 0x31312e30;
            // *(int32_t *)mem15 = 0x302e3031;
            return Some(if (0_i64 != 0_i64) { 664 } else { 666 });
        }
        664 => {
            return Some(705);
        }
        665 => {
            return Some(668);
        }
        666 => {
            return Some(707);
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(669);
        }
        669 => {
            return Some(670);
        }
        670 => {
            return Some(671);
        }
        671 => {
            return Some(672);
        }
        672 => {
            // free((int64_t *)v19);
            l.v304 = ((l.v353 as i64) as i128);
            return Some(590);
        }
        673 => {
            return Some(674);
        }
        674 => {
            l.v378 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v1 as i64).wrapping_rem(_d) } }) as u32);
            return Some(if ((l.v378 as i64) < 3_i64) { 675 } else { 677 });
        }
        675 => {
            return Some(648);
        }
        676 => {
            return Some(704);
        }
        677 => {
            return Some(if ((l.v378 as i64) == 3_i64) { 678 } else { 684 });
        }
        678 => {
            l.v379 = (l.v352 as i64);
            return Some(if (l.v379 == 0_i64) { 679 } else { 681 });
        }
        679 => {
            l.v17 = 0_i64;
            return Some(648);
        }
        _ => None,
    }
}

// split-helper 18/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part17(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            return Some(683);
        }
        681 => {
            l.v17 = 1_i64;
            l.v301 = (l.v379 as i128);
            // free((int64_t *)v19);
            return Some(648);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(703);
        }
        684 => {
            return Some(if ((l.v378 as i64) != 4_i64) { 685 } else { 687 });
        }
        685 => {
            // function_eab653((int64_t *)&v352);
            return Some(648);
        }
        686 => {
            return Some(702);
        }
        687 => {
            return Some(if (l.v19 != 0_i64) { 688 } else { 692 });
        }
        688 => {
            l.v381 = (l.v380.wrapping_sub(1_i64));
            // function_cd6a26(v382);
            l.v380 = l.v381;
            // v382 += 32;
            return Some(689);
        }
        689 => {
            return Some(if (l.v381 != 0_i64) { 690 } else { 691 });
        }
        690 => {
            l.v381 = (l.v380.wrapping_sub(1_i64));
            // function_cd6a26(v382);
            l.v380 = l.v381;
            // v382 += 32;
            return Some(689);
        }
        691 => {
            return Some(692);
        }
        692 => {
            l.v383 = (l.v352 as i64);
            return Some(if (l.v383 == 0_i64) { 693 } else { 695 });
        }
        693 => {
            l.v17 = 0_i64;
            return Some(648);
        }
        694 => {
            return Some(701);
        }
        695 => {
            l.v384 = 0_i64;
            l.v17 = 8_i64;
            l.v301 = (l.v384 as i128);
            return Some(if (l.v384 == 0_i64) { 696 } else { 698 });
        }
        696 => {
            return Some(648);
        }
        697 => {
            return Some(700);
        }
        698 => {
            // free((int64_t *)v19);
            return Some(648);
        }
        699 => {
            return Some(700);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(702);
        }
        702 => {
            return Some(703);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(705);
        }
        705 => {
            l.v47 = 0_i64;
            l.v17 = l.v279;
            // function_225270(&g263, 1, &v17, &g177, &g228);
            return Some(707);
        }
        706 => {
            return Some(707);
        }
        707 => {
            l.v385 = (0_i64 as u64);
            l.v386 = ({ let _d = 2_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } });
            return Some(if (0_i64 == 0_i64) { 708 } else { 709 });
        }
        708 => {
            l.v389 = ((l.v385 as i64).wrapping_add(16_i64));
            // g262 = v389;
            l.v387 = l.v389;
            l.v388 = l.v389;
            return Some(710);
        }
        709 => {
            // function_1a1370(&g262);
            l.v387 = 0_i64;
            l.v388 = l.v386;
            return Some(710);
        }
        710 => {
            // g262 = v387 - 16;
            return Some(if (0_i64 == 18_i64) { 711 } else { 712 });
        }
        711 => {
            // function_1a1100(&g262);
            return Some(712);
        }
        712 => {
            // function_b70a60(&v17, (int64_t)&g45, 8, v388);
            l.v390 = l.v17;
            return Some(if (l.v390 == -1_i64) { 713 } else { 715 });
        }
        713 => {
            return Some(732);
        }
        714 => {
            return Some(731);
        }
        715 => {
            l.v391 = (0_i64 as i8);
            l.v392 = 0_i64;
            l.v393 = 0_i64;
            // unsigned char v394 = *(char *)((int64_t)(v391 == 43) + v277 + v393);
            return Some(716);
        }
        716 => {
            return Some(if (0_i64 < 58_i64) { 717 } else { 725 });
        }
        717 => {
            l.v395 = (l.v393.wrapping_add(1_i64));
            return Some(if (l.v392 == (-1_i64.wrapping_sub(l.v393))) { 718 } else { 724 });
        }
        718 => {
            return Some(if (l.v390 != 0_i64) { 719 } else { 721 });
        }
        719 => {
            l.mem8.clear();
            return Some(732);
        }
        _ => None,
    }
}

// split-helper 19/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part18(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            return Some(723);
        }
        721 => {
            return Some(732);
        }
        722 => {
            return Some(723);
        }
        723 => {
            return Some(724);
        }
        724 => {
            l.v393 = l.v395;
            // v394 = *(char *)((int64_t)(v391 == 43) + v277 + v393);
            return Some(716);
        }
        725 => {
            return Some(if (l.v390 == 0_i64) { 726 } else { 728 });
        }
        726 => {
            return Some(732);
        }
        727 => {
            return Some(730);
        }
        728 => {
            l.mem8.clear();
            return Some(732);
        }
        729 => {
            return Some(730);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(732);
        }
        732 => {
            l.mem16 = vec![0u8; (3_i64 as usize).min(65536)];
            return Some(if l.mem16.is_empty() { 733 } else { 735 });
        }
        733 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
        }
        734 => {
            return Some(735);
        }
        735 => {
            // *(char *)((int64_t)mem16 + 2) = 65;
            // *(int16_t *)mem16 = (int16_t)"try";
            l.mem17 = vec![0u8; (3_i64 as usize).min(65536)];
            return Some(if l.mem17.is_empty() { 736 } else { 738 });
        }
        736 => {
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
            panic!("allocation failed");
        }
        737 => {
            return Some(738);
        }
        738 => {
            l.v47 = 0_i64;
            l.v396 = (0_i64 as i128);
            // __asm_movupd(v272, v396);
            l.v302 = 1_i64;
            // __asm_movupd((int128_t)v19, v396);
            // __asm_movupd(0, v396);
            // __asm_movupd(0, v396);
            // __asm_movupd((int128_t)v19, v396);
            // __asm_movsd_93(__asm_movsd(0x4434000044a00000));
            // __asm_movupd(0, v396);
            // __asm_movupd(v272, v396);
            // __asm_movupd(v272, v396);
            // *(char *)((int64_t)mem17 + 2) = 65;
            // *(int16_t *)mem17 = (int16_t)"try";
            l.v397 = (0_i64 as u64);
            l.v398 = (0_i64 as u64);
            l.v399 = (0_i64 as i128);
            l.v400 = (0_i64 as i128);
            l.v401 = (0_i64 as i128);
            l.v402 = (0_i64 as i128);
            l.v403 = 0_i64;
            // __asm_xorps(v401, v401);
            l.v404 = (0_i64 as i128);
            l.v405 = (0_i64 as i128);
            l.v406 = 0_i64;
            // __asm_xorps(v405, v405);
            l.v407 = (0_i64 as i128);
            l.v17 = 1_i64;
            // __asm_movups_92(v272, __asm_movaps((int128_t)v315));
            // __asm_movups_92(0, __asm_movups(v272));
            l.v300 = 7_i64;
            // __asm_movups_92(v272, __asm_movaps((int128_t)v317));
            // __asm_movups_92(v272, __asm_movups(v272));
            // __asm_movups_92(v272, __asm_movups(v272));
            // __asm_movups_92(v272, __asm_movups(v272));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v320));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v319));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v318));
            // __asm_movsd_93(__asm_movsd(v19));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v306));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v307));
            l.v408 = (0_i64 as i128);
            // __asm_movups_92(v272, v408);
            l.v409 = (0_i64 as i128);
            // __asm_movups_92(v272, v409);
            // __asm_movups_92(v272, v408);
            // __asm_movups_92(v272, v409);
            // __asm_movupd(v272, v396);
            l.v410 = (0_i64 as i128);
            // __asm_movsd_93(__asm_movsd(v371));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v323));
            // __asm_movmskpd(v410);
            // __asm_movups_92(v272, __asm_movaps((int128_t)v324));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v325));
            // __asm_movups_92(v272, v408);
            // __asm_movups_92(v272, v409);
            // __asm_movups_92(v272, __asm_movups(v272));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v314));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v316));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v321));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v322));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v330));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v331));
            // memcpy: memcpy(&v411, &v73, 544);
            l.v412 = (0_i64 as i128);
            l.v413 = (0_i64 as i128);
            l.v414 = (0_i64 as i128);
            // __asm_movups_92(v272, v412);
            // __asm_movups_92(v272, v413);
            // __asm_movups_92(v272, v414);
            // __asm_movups_92(v272, __asm_movaps((int128_t)v305));
            l.v416 = (0_i64 as i128);
            l.v417 = (0_i64 as i128);
            l.v418 = (0_i64 as i128);
            l.v419 = (0_i64 as i128);
            // __asm_movups_92(v272, v416);
            // __asm_movups_92(v272, v417);
            // __asm_movups_92(v272, v418);
            // __asm_movups_92(v272, v419);
            // __asm_movups_92(v272, __asm_movups(v272));
            // __asm_movups_92(v272, __asm_movups(v272));
            // __asm_movups_92(v272, __asm_movups(v272));
            l.v420 = (0_i64 as i128);
            l.v421 = (0_i64 as i128);
            // __asm_movups_92(v272, __asm_movups(v272));
            // __asm_movups_92(v272, v421);
            // __asm_movups_92(v272, v420);
            // __asm_movups_92(v272, __asm_movups(v272));
            l.v422 = (0_i64 as i128);
            l.v423 = (0_i64 as i128);
            // __asm_movups_92(v272, __asm_movaps((int128_t)v327));
            // __asm_movups_92(v272, v423);
            // __asm_movups_92(v272, v422);
            // __asm_movups_92(v272, __asm_movups(0));
            l.v424 = (0_i64 as i128);
            // __asm_movsd_93(v424);
            // __asm_movsd_93(v424);
            // __asm_movups_92(v272, __asm_movaps((int128_t)v313));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v312));
            // __asm_movups_92(v272, __asm_movaps((int128_t)v311));
            l.v425 = (0_i64 as i128);
            l.v426 = (0_i64 as i128);
            l.v427 = (0_i64 as i128);
            // __asm_movups_92(v272, __asm_movaps((int128_t)v310));
            // __asm_movups_92(v272, v427);
            // __asm_movups_92(v272, v426);
            // __asm_movups_92(v272, v425);
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        739 => {
            return Some(740);
        }
        740 => {
            l.v430 = l.v14;
            l.v431 = l.v12;
            l.v432 = l.v7;
            l.v433 = 0_i64;
            return Some(748);
        }
        741 => {
            return Some(742);
        }
        742 => {
            l.v472 = l.v6;
            l.v473 = l.v13;
            l.v445 = ((l.v474 as i64) as i128);
            l.v443 = l.v473;
            l.v441 = l.v472;
            return Some(if (0_i64 == 0_i64) { 743 } else { 745 });
        }
        743 => {
            return Some(762);
        }
        744 => {
            return Some(747);
        }
        745 => {
            l.v469 = 0_i64;
            l.data3 = l.v19;
            l.v475 = (l.v19 ^ 8317987319222330741_i64);
            l.v476 = (l.v19 ^ 7237128888997146477_i64);
            l.v477 = (l.v19 ^ 7816392313619706465_i64);
            l.v478 = (l.v19 ^ 8387220255154660723_i64);
            l.v479 = (l.size as i64);
            l.v480 = (0_i64 as u64);
            l.v481 = (({ let _d = 8_i64; if _d == 0 { 0_i64 } else { l.v479.wrapping_rem(_d) } }) as u64);
            l.v482 = ((l.v481 as i64) as u32);
            l.v483 = ((l.v480 as i64).wrapping_add(l.v19));
            l.v484 = l.v483;
            l.v485 = (l.v19.wrapping_add(16_i64));
            l.v486 = (l.v19.wrapping_add(8_i64));
            l.v487 = l.v485;
            l.data5 = l.v486;
            l.v488 = 0_i64;
            l.v489 = 0_i64;
            l.v450 = 0_i64;
            l.v453 = l.v472;
            l.v455 = l.v473;
            l.v457 = l.v10;
            return Some(774);
        }
        746 => {
            return Some(747);
        }
        747 => {
            return Some(748);
        }
        748 => {
            l.v435 = l.v433;
            l.v436 = l.v432;
            return Some(if (0_i64 != 0_i64) { 749 } else { 751 });
        }
        749 => {
            return Some(768);
        }
        750 => {
            return Some(761);
        }
        751 => {
            return Some(if (0_i64 == 0_i64) { 752 } else { 758 });
        }
        752 => {
            l.v439 = (l.v436.wrapping_add(1_i64));
            l.v432 = l.v439;
            l.v433 = (l.v435.wrapping_add(504_i64));
            l.v438 = l.v430;
            l.v437 = l.v431;
            return Some(if (l.v19 == l.v439) { 753 } else { 755 });
        }
        753 => {
            return Some(792);
        }
        754 => {
            return Some(757);
        }
        755 => {
            return Some(748);
        }
        756 => {
            return Some(757);
        }
        757 => {
            return Some(760);
        }
        758 => {
            return Some(768);
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part19(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            return Some(762);
        }
        762 => {
            l.v440 = l.v441;
            l.v442 = l.v443;
            l.v444 = ((l.v445 as i64) as i128);
            l.v446 = ((l.v444 as i64) as i128);
            l.v447 = l.v442;
            l.v448 = l.v440;
            return Some(if (l.v8 == 0_i64) { 763 } else { 765 });
        }
        763 => {
            return Some(64);
        }
        764 => {
            return Some(767);
        }
        765 => {
            l.mem.clear();
            l.v446 = ((l.v444 as i64) as i128);
            l.v447 = l.v442;
            l.v448 = l.v440;
            return Some(64);
        }
        766 => {
            return Some(767);
        }
        767 => {
            return Some(768);
        }
        768 => {
            l.v449 = l.v431;
            return Some(if (l.v430 == l.v17) { 769 } else { 771 });
        }
        769 => {
            // function_19a930(&v17, v430, 1, 8, 8);
            l.v449 = 8_i64;
            return Some(776);
        }
        770 => {
            return Some(773);
        }
        771 => {
            return Some(776);
        }
        772 => {
            return Some(773);
        }
        773 => {
            return Some(774);
        }
        774 => {
            l.v415 = l.v450;
            l.v451 = (l.v450.wrapping_add(1_i64));
            l.v452 = l.v453;
            l.v454 = l.v455;
            l.v456 = l.v457;
            l.v458 = l.v18;
            return Some(782);
        }
        775 => {
            return Some(776);
        }
        776 => {
            // *(int64_t *)(8 * v430 + v18) = v436;
            l.v723 = (l.v430.wrapping_add(1_i64));
            l.v724 = (l.v436.wrapping_add(1_i64));
            l.v7 = l.v724;
            l.v12 = l.v449;
            l.v14 = l.v723;
            l.v438 = l.v723;
            l.v437 = l.v449;
            l.v471 = l.v724;
            return Some(if (l.v724 < l.v19) { 777 } else { 779 });
        }
        777 => {
            return Some(740);
        }
        778 => {
            return Some(781);
        }
        779 => {
            return Some(792);
        }
        780 => {
            return Some(781);
        }
        781 => {
            return Some(782);
        }
        782 => {
            l.v459 = l.v458;
            l.v460 = l.v456;
            l.v461 = l.v452;
            l.v462 = (0_i64 as u64);
            return Some(if ((l.v462 as i64) >= l.v19) { 783 } else { 785 });
        }
        783 => {
            panic!("index out of bounds");
            l.v468 = l.v461;
            l.v467 = l.v469;
            l.v463 = l.v460;
            l.v464 = l.v459;
            l.v465 = l.v270;
            return Some(794);
        }
        784 => {
            return Some(791);
        }
        785 => {
            l.v466 = l.v454;
            // function_a4e900(&v73, 504 * v462 + v19);
            l.v17 = 0_i64;
            // function_30d440((int64_t *)&v49, &g67, &v17, v461, v466);
            return Some(if ((l.v470 as i64) == 0_i64) { 786 } else { 788 });
        }
        786 => {
            return Some(796);
        }
        787 => {
            return Some(790);
        }
        788 => {
            // free(data3);
            return Some(796);
        }
        789 => {
            return Some(790);
        }
        790 => {
            return Some(791);
        }
        791 => {
            return Some(792);
        }
        792 => {
            l.v8 = l.v17;
            l.v15 = l.v438;
            l.v13 = l.v437;
            l.v6 = l.v471;
            l.v10 = l.v436;
            return Some(742);
        }
        793 => {
            return Some(794);
        }
        794 => {
            panic!("allocation failed");
            l.v490 = l.v468;
            l.v491 = l.v467;
            l.v492 = l.v463;
            l.v493 = 1_i64;
            l.v494 = l.v463;
            l.v495 = l.v464;
            l.v496 = l.v465;
            return Some(822);
        }
        795 => {
            return Some(796);
        }
        796 => {
            // __asm_movups_92(0, __asm_movups(0));
            l.v722 = (0_i64 as i128);
            // __asm_movsd_93(__asm_addsd(__asm_unpckhpd(__asm_movapd(v722), v722), v722));
            return Some(if (l.v19 == 1_i64) { 797 } else { 807 });
        }
        797 => {
            l.v497 = l.v461;
            l.v498 = l.v469;
            l.v500 = l.v270;
            return Some(if (0_i64 != l.v479) { 798 } else { 800 });
        }
        798 => {
            return Some(824);
        }
        799 => {
            return Some(806);
        }
        _ => None,
    }
}

// split-helper 21/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part20(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        800 => {
            l.v497 = l.v461;
            l.v498 = l.v469;
            l.v500 = l.v270;
            l.v510 = ((l.v722 as i64) as i128);
            l.v507 = l.v461;
            l.v505 = l.v466;
            return Some(if (0_i64 == 0_i64) { 801 } else { 803 });
        }
        801 => {
            return Some(836);
        }
        802 => {
            return Some(805);
        }
        803 => {
            return Some(824);
        }
        804 => {
            return Some(805);
        }
        805 => {
            return Some(806);
        }
        806 => {
            return Some(821);
        }
        807 => {
            l.v497 = l.v461;
            l.v498 = l.v469;
            l.v500 = l.v270;
            return Some(if (l.v19 != 0_i64) { 808 } else { 818 });
        }
        808 => {
            l.v514 = 0_i64;
            l.v520 = l.v477;
            l.v516 = l.v478;
            l.v512 = l.v476;
            l.v518 = l.v475;
            return Some(if ((l.v480 as i64) == 0_i64) { 809 } else { 815 });
        }
        809 => {
            l.v530 = l.v477;
            l.v531 = l.v478;
            l.v532 = l.v476;
            l.v533 = l.v475;
            l.v534 = l.v477;
            l.v535 = l.v478;
            l.v536 = l.v476;
            l.v537 = l.v475;
            return Some(if ((l.v482 as i64) >= 4_i64) { 810 } else { 812 });
        }
        810 => {
            return Some(856);
        }
        811 => {
            return Some(814);
        }
        812 => {
            return Some(862);
        }
        813 => {
            return Some(814);
        }
        814 => {
            return Some(817);
        }
        815 => {
            return Some(846);
        }
        816 => {
            return Some(817);
        }
        817 => {
            return Some(820);
        }
        818 => {
            return Some(824);
        }
        819 => {
            return Some(820);
        }
        820 => {
            return Some(821);
        }
        821 => {
            return Some(822);
        }
        822 => {
            panic!("index out of bounds");
            panic!("allocation failed");
            l.v31 = l.v490;
            l.v33 = l.v491;
            l.v29 = l.v494;
            l.v30 = l.v496;
            return Some(38);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(if ((l.size as i64) == 0_i64) { 825 } else { 827 });
        }
        825 => {
            return Some(834);
        }
        826 => {
            return Some(833);
        }
        827 => {
            l.mem18 = vec![0u8; ((l.size as i64) as usize).min(65536)];
            l.v468 = l.v497;
            l.v467 = l.v498;
            l.v463 = l.v479;
            l.v464 = l.v499;
            l.v465 = l.v500;
            return Some(if l.mem18.is_empty() { 828 } else { 830 });
        }
        828 => {
            return Some(794);
        }
        829 => {
            return Some(832);
        }
        830 => {
            // memcpy: memcpy(mem18, data3, size);
            return Some(834);
        }
        831 => {
            return Some(832);
        }
        832 => {
            return Some(833);
        }
        833 => {
            return Some(834);
        }
        834 => {
            l.v47 = l.v479;
            // function_a23330(&v17, &v501, &v47, v19);
            l.v502 = (0_i64 as u32);
            l.v503 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        835 => {
            return Some(836);
        }
        836 => {
            l.v504 = l.v505;
            l.v506 = l.v507;
            // function_a4e550(&v73);
            l.v508 = 0_i64;
            l.v509 = (l.v459.wrapping_add(8_i64));
            l.v452 = l.v506;
            l.v454 = l.v504;
            l.v456 = l.v508;
            l.v458 = l.v509;
            return Some(if (l.v509 != 0_i64) { 837 } else { 839 });
        }
        837 => {
            return Some(782);
        }
        838 => {
            return Some(845);
        }
        839 => {
            l.v450 = l.v451;
            l.v453 = l.v506;
            l.v455 = l.v504;
            l.v457 = l.v508;
            return Some(if (l.v451 == 0_i64) { 840 } else { 842 });
        }
        _ => None,
    }
}

// split-helper 22/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part21(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        840 => {
            l.v445 = ((l.v510 as i64) as i128);
            l.v443 = l.v504;
            l.v441 = l.v509;
            return Some(762);
        }
        841 => {
            return Some(844);
        }
        842 => {
            return Some(774);
        }
        843 => {
            return Some(844);
        }
        844 => {
            return Some(845);
        }
        845 => {
            return Some(846);
        }
        846 => {
            l.v511 = (l.v512 as u64);
            l.v513 = 0_i64;
            l.v515 = ((l.v513 ^ l.v516) as u64);
            l.v517 = ((l.v518.wrapping_add((l.v511 as i64))) as u64);
            l.v519 = ((l.v515 as i64).wrapping_add(l.v520));
            l.v521 = (0_i64 as u64);
            l.v522 = (0_i64 as u64);
            l.v523 = ((l.v519.wrapping_add((l.v521 as i64))) as u64);
            l.v524 = 0_i64;
            l.v525 = 0_i64;
            l.v526 = 0_i64;
            l.v527 = 0_i64;
            l.v528 = (l.v524 ^ l.v513);
            l.v529 = (l.v514.wrapping_add(8_i64));
            l.v514 = l.v529;
            l.v520 = l.v526;
            l.v516 = l.v527;
            l.v512 = l.v525;
            l.v518 = l.v528;
            return Some(if (l.v529 < (l.v480 as i64)) { 847 } else { 849 });
        }
        847 => {
            return Some(846);
        }
        848 => {
            return Some(855);
        }
        849 => {
            l.v530 = l.v526;
            l.v531 = l.v527;
            l.v532 = l.v525;
            l.v533 = l.v528;
            l.v534 = l.v526;
            l.v535 = l.v527;
            l.v536 = l.v525;
            l.v537 = l.v528;
            return Some(if ((l.v482 as i64) < 4_i64) { 850 } else { 852 });
        }
        850 => {
            return Some(862);
        }
        851 => {
            return Some(854);
        }
        852 => {
            return Some(856);
        }
        853 => {
            return Some(854);
        }
        854 => {
            return Some(855);
        }
        855 => {
            return Some(856);
        }
        856 => {
            l.v538 = 0_i64;
            l.v539 = 4_i64;
            l.v540 = l.v530;
            l.v541 = l.v531;
            l.v542 = l.v532;
            l.v543 = l.v533;
            l.v544 = l.v538;
            l.v545 = 4_i64;
            l.v546 = l.v530;
            l.v547 = l.v469;
            l.v548 = l.v531;
            l.v549 = l.v532;
            l.v550 = l.v533;
            l.v551 = l.v538;
            return Some(if ((l.v482 as i64) > 5_i64) { 857 } else { 859 });
        }
        857 => {
            return Some(868);
        }
        858 => {
            return Some(861);
        }
        859 => {
            return Some(870);
        }
        860 => {
            return Some(861);
        }
        861 => {
            return Some(862);
        }
        862 => {
            l.v539 = 0_i64;
            l.v540 = l.v534;
            l.v541 = l.v535;
            l.v542 = l.v536;
            l.v543 = l.v537;
            l.v544 = 0_i64;
            l.v545 = 0_i64;
            l.v546 = l.v534;
            l.v547 = l.v469;
            l.v548 = l.v535;
            l.v549 = l.v536;
            l.v550 = l.v537;
            l.v551 = 0_i64;
            return Some(if ((l.v482 as i64) <= 1_i64) { 863 } else { 865 });
        }
        863 => {
            return Some(870);
        }
        864 => {
            return Some(867);
        }
        865 => {
            return Some(868);
        }
        866 => {
            return Some(867);
        }
        867 => {
            return Some(868);
        }
        868 => {
            l.v552 = l.v539;
            l.v553 = 0_i64;
            l.v545 = (l.v552 | 2_i64);
            l.v546 = l.v540;
            l.v547 = l.v553;
            l.v548 = l.v541;
            l.v549 = l.v542;
            l.v550 = l.v543;
            l.v551 = (l.v553 | l.v544);
            return Some(870);
        }
        869 => {
            return Some(870);
        }
        870 => {
            l.v554 = l.v551;
            l.v555 = l.v550;
            l.v556 = l.v549;
            l.v557 = l.v548;
            l.v558 = l.v546;
            l.v559 = l.v545;
            return Some(if (l.v559 >= (l.v482 as i64)) { 871 } else { 877 });
        }
        871 => {
            l.v560 = l.v554;
            l.v564 = l.v558;
            l.v565 = l.v557;
            l.v563 = l.v556;
            l.v561 = l.v555;
            l.v562 = 255_i64;
            return Some(if ((l.v481 as i64) == 0_i64) { 872 } else { 874 });
        }
        872 => {
            return Some(880);
        }
        873 => {
            return Some(876);
        }
        874 => {
            return Some(882);
        }
        875 => {
            return Some(876);
        }
        876 => {
            return Some(879);
        }
        877 => {
            // unsigned char v566 = *(char *)(v559 + v483);
            l.v560 = 0_i64;
            return Some(882);
        }
        878 => {
            return Some(879);
        }
        879 => {
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part22(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        880 => {
            l.v567 = (l.v563 as u64);
            l.v568 = (l.v562 | l.v489);
            l.v569 = ((l.v568 ^ l.v565) as u64);
            l.v570 = ((l.v561.wrapping_add((l.v567 as i64))) as u64);
            l.v571 = ((l.v569 as i64).wrapping_add(l.v564));
            l.v572 = (0_i64 as u64);
            l.v573 = (0_i64 as u64);
            l.v574 = ((l.v571.wrapping_add((l.v572 as i64))) as u64);
            l.v575 = 0_i64;
            l.v576 = (0_i64 as u64);
            l.v577 = (0_i64 as u64);
            l.v578 = (0_i64 as u64);
            l.v579 = 0_i64;
            l.v580 = (0_i64 as u64);
            l.v581 = (0_i64 as u64);
            l.v582 = ((l.v579.wrapping_add((l.v580 as i64))) as u64);
            l.v583 = 0_i64;
            l.v584 = (0_i64 as u64);
            l.v585 = (0_i64 as u64);
            l.v586 = ((l.v583.wrapping_add((l.v584 as i64))) as u64);
            l.v587 = 0_i64;
            l.v588 = (0_i64 as u64);
            l.v589 = (0_i64 as u64);
            l.v590 = ((l.v587.wrapping_add((l.v588 as i64))) as u64);
            l.v591 = 0_i64;
            l.v592 = (0_i64 as u64);
            l.v593 = (0_i64 as u64);
            l.v594 = (l.v591.wrapping_add((l.v592 as i64)));
            l.v595 = 0_i64;
            l.v596 = (0_i64 as u64);
            l.v597 = (0_i64 as u64);
            l.v598 = ((l.v595.wrapping_add((l.v596 as i64))) as u64);
            l.v599 = 0_i64;
            l.v600 = (0_i64 as i128);
            l.v601 = (0_i64 as i128);
            l.v602 = l.v547;
            l.v603 = l.v599;
            l.v604 = 0_i64;
            return Some(888);
        }
        881 => {
            return Some(882);
        }
        882 => {
            l.v714 = (l.v560 | l.v488);
            l.v564 = l.v558;
            l.v565 = l.v557;
            l.v563 = l.v556;
            l.v561 = l.v555;
            l.v562 = l.v714;
            return Some(if ((l.v481 as i64) != 7_i64) { 883 } else { 885 });
        }
        883 => {
            return Some(880);
        }
        884 => {
            return Some(887);
        }
        885 => {
            l.v715 = ((l.v714 ^ l.v557) as u64);
            l.v716 = ((l.v555.wrapping_add(l.v556)) as u64);
            l.v717 = ((l.v715 as i64).wrapping_add(l.v558));
            l.v718 = (0_i64 as u64);
            l.v719 = (0_i64 as u64);
            l.v720 = ((l.v717.wrapping_add((l.v718 as i64))) as u64);
            l.v721 = 0_i64;
            l.v564 = 0_i64;
            l.v565 = 0_i64;
            l.v563 = 0_i64;
            l.v561 = (l.v721 ^ l.v714);
            l.v562 = 0_i64;
            return Some(880);
        }
        886 => {
            return Some(887);
        }
        887 => {
            return Some(888);
        }
        888 => {
            l.v605 = l.v604;
            l.v606 = ((l.v601 as i64) as i128);
            l.v607 = 0_i64;
            l.v608 = (0_i64 as i128);
            l.v609 = (0_i64 as i128);
            l.v610 = (0_i64 as i32);
            l.v611 = ((l.v606 as i64) as i128);
            l.v612 = ((l.v608 as i64) as i128);
            l.v613 = l.v602;
            l.v614 = 0_i64;
            return Some(if ((l.v610 as i64) == 0_i64) { 889 } else { 891 });
        }
        889 => {
            return Some(894);
        }
        890 => {
            return Some(893);
        }
        891 => {
            l.v616 = (0_i64 as i128);
            l.v617 = (0_i64 as i128);
            l.v615 = (l.v610 as i64);
            return Some(900);
        }
        892 => {
            return Some(893);
        }
        893 => {
            return Some(894);
        }
        894 => {
            l.v618 = (0_i64 as i128);
            l.v498 = l.v613;
            l.v500 = l.v614;
            return Some(if (0_i64 != 0_i64) { 895 } else { 897 });
        }
        895 => {
            return Some(824);
        }
        896 => {
            return Some(899);
        }
        897 => {
            l.v619 = (l.v605.wrapping_add(16_i64));
            l.v601 = ((l.v611 as i64) as i128);
            l.v602 = l.v613;
            l.v603 = (l.v619.wrapping_add(l.v607));
            l.v604 = l.v619;
            return Some(888);
        }
        898 => {
            return Some(899);
        }
        899 => {
            return Some(900);
        }
        900 => {
            l.v620 = l.v615;
            l.v621 = 0_i64;
            l.v622 = (0_i64 as u64);
            l.v490 = l.v621;
            l.v493 = (l.v622 as i64);
            l.v494 = l.v479;
            l.v495 = l.v607;
            l.v496 = l.v620;
            return Some(if ((l.v622 as i64) >= l.v19) { 901 } else { 903 });
        }
        901 => {
            return Some(822);
        }
        902 => {
            return Some(913);
        }
        903 => {
            l.v623 = 0_i64;
            return Some(if (0_i64 != l.v479) { 904 } else { 906 });
        }
        904 => {
            return Some(914);
        }
        905 => {
            return Some(912);
        }
        906 => {
            l.data4 = 0_i64;
            l.v510 = ((l.v609 as i64) as i128);
            l.v507 = l.v621;
            l.v505 = l.v594;
            return Some(if (0_i64 == 0_i64) { 907 } else { 909 });
        }
        907 => {
            return Some(836);
        }
        908 => {
            return Some(911);
        }
        909 => {
            return Some(914);
        }
        910 => {
            return Some(911);
        }
        911 => {
            return Some(912);
        }
        912 => {
            return Some(913);
        }
        913 => {
            return Some(914);
        }
        914 => {
            l.v624 = (l.v620.wrapping_add(4294967295_i64));
            l.v625 = (0_i64 as u64);
            l.v626 = 0_i64;
            l.v615 = l.v626;
            l.v611 = (0_i64 as i128);
            l.v612 = (0_i64 as i128);
            l.v614 = l.v626;
            return Some(if ((l.v625 as i64) != 0_i64) { 915 } else { 917 });
        }
        915 => {
            return Some(900);
        }
        916 => {
            return Some(919);
        }
        917 => {
            return Some(894);
        }
        918 => {
            return Some(919);
        }
        919 => {
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part23(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        920 => {
            // free((int64_t *)v627);
            l.v46 = ((l.v628 as i64) as i128);
            l.v629 = l.v630;
            return Some(181);
        }
        921 => {
            return Some(922);
        }
        922 => {
            return Some(if (l.v77 == 0_i64) { 923 } else { 925 });
        }
        923 => {
            l.v17 = 0_i64;
            l.v46 = ((l.v628 as i64) as i128);
            l.v629 = l.v630;
            return Some(181);
        }
        924 => {
            return Some(931);
        }
        925 => {
            l.v672 = 0_i64;
            l.v17 = 8_i64;
            l.v47 = l.v672;
            l.v46 = ((l.v628 as i64) as i128);
            l.v629 = l.v630;
            return Some(if (l.v672 == 0_i64) { 926 } else { 928 });
        }
        926 => {
            return Some(181);
        }
        927 => {
            return Some(930);
        }
        928 => {
            return Some(920);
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
            l.v674 = (l.v673.wrapping_sub(1_i64));
            // function_cd6a26(v675);
            l.v673 = l.v674;
            // v675 += 32;
            return Some(if (l.v674 != 0_i64) { 933 } else { 935 });
        }
        933 => {
            return Some(932);
        }
        934 => {
            return Some(937);
        }
        935 => {
            return Some(922);
        }
        936 => {
            return Some(937);
        }
        937 => {
            return Some(938);
        }
        938 => {
            // free((int64_t *)v632);
            return Some(234);
        }
        939 => {
            return Some(940);
        }
        940 => {
            l.v676 = l.v77;
            return Some(if (l.v676 == 0_i64) { 941 } else { 943 });
        }
        941 => {
            l.v17 = 0_i64;
            return Some(234);
        }
        942 => {
            return Some(949);
        }
        943 => {
            l.v677 = 0_i64;
            l.v17 = 8_i64;
            l.v47 = l.v677;
            return Some(if (l.v677 == 0_i64) { 944 } else { 946 });
        }
        944 => {
            return Some(234);
        }
        945 => {
            return Some(948);
        }
        946 => {
            return Some(938);
        }
        947 => {
            return Some(948);
        }
        948 => {
            return Some(949);
        }
        949 => {
            return Some(950);
        }
        950 => {
            l.v679 = l.v678;
            l.v680 = l.v631;
            l.v681 = (l.v679.wrapping_sub(1_i64));
            // function_cd6a26(v680);
            l.v682 = (l.v680.wrapping_add(32_i64));
            l.v631 = l.v682;
            l.v678 = l.v681;
            return Some(if (l.v681 != 0_i64) { 951 } else { 953 });
        }
        951 => {
            return Some(950);
        }
        952 => {
            return Some(955);
        }
        953 => {
            return Some(940);
        }
        954 => {
            return Some(955);
        }
        955 => {
            return Some(956);
        }
        956 => {
            // free((int64_t *)v40);
            l.v42 = ((l.v41 as i64) as i128);
            l.v38 = l.v39;
            return Some(285);
        }
        957 => {
            return Some(958);
        }
        958 => {
            l.v683 = l.v37;
            return Some(if (l.v77 == 0_i64) { 959 } else { 961 });
        }
        959 => {
            l.v17 = 0_i64;
            l.v42 = ((l.v41 as i64) as i128);
            l.v38 = l.v683;
            return Some(285);
        }
        _ => None,
    }
}

// split-helper 25/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part24(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        960 => {
            return Some(967);
        }
        961 => {
            l.v684 = 0_i64;
            l.v17 = 8_i64;
            l.v47 = l.v684;
            l.v42 = ((l.v41 as i64) as i128);
            l.v38 = l.v683;
            l.v39 = l.v683;
            return Some(if (l.v684 == 0_i64) { 962 } else { 964 });
        }
        962 => {
            return Some(285);
        }
        963 => {
            return Some(966);
        }
        964 => {
            return Some(956);
        }
        965 => {
            return Some(966);
        }
        966 => {
            return Some(967);
        }
        967 => {
            return Some(968);
        }
        968 => {
            l.v686 = (l.v685.wrapping_sub(1_i64));
            // function_cd6a26(v36);
            l.v687 = (l.v36.wrapping_add(32_i64));
            l.v36 = l.v687;
            l.v685 = l.v686;
            l.v37 = l.v687;
            return Some(if (l.v686 != 0_i64) { 969 } else { 971 });
        }
        969 => {
            return Some(968);
        }
        970 => {
            return Some(973);
        }
        971 => {
            return Some(958);
        }
        972 => {
            return Some(973);
        }
        973 => {
            return Some(974);
        }
        974 => {
            // free((int64_t *)v84);
            l.v86 = ((l.v85 as i64) as i128);
            l.v82 = l.v83;
            return Some(336);
        }
        975 => {
            return Some(976);
        }
        976 => {
            l.v688 = l.v81;
            return Some(if (l.v77 == 0_i64) { 977 } else { 979 });
        }
        977 => {
            l.v17 = 0_i64;
            l.v86 = ((l.v85 as i64) as i128);
            l.v82 = l.v688;
            return Some(336);
        }
        978 => {
            return Some(985);
        }
        979 => {
            l.v689 = 0_i64;
            l.v17 = 8_i64;
            l.v47 = l.v689;
            l.v86 = ((l.v85 as i64) as i128);
            l.v82 = l.v688;
            l.v83 = l.v688;
            return Some(if (l.v689 == 0_i64) { 980 } else { 982 });
        }
        980 => {
            return Some(336);
        }
        981 => {
            return Some(984);
        }
        982 => {
            return Some(974);
        }
        983 => {
            return Some(984);
        }
        984 => {
            return Some(985);
        }
        985 => {
            return Some(986);
        }
        986 => {
            l.v691 = (l.v690.wrapping_sub(1_i64));
            // function_cd6a26(v80);
            l.v692 = (l.v80.wrapping_add(32_i64));
            l.v80 = l.v692;
            l.v690 = l.v691;
            l.v81 = l.v692;
            return Some(if (l.v691 != 0_i64) { 987 } else { 989 });
        }
        987 => {
            return Some(986);
        }
        988 => {
            return Some(991);
        }
        989 => {
            return Some(976);
        }
        990 => {
            return Some(991);
        }
        991 => {
            return Some(992);
        }
        992 => {
            // free((int64_t *)v122);
            l.v124 = ((l.v123 as i64) as i128);
            l.v120 = l.v121;
            return Some(387);
        }
        993 => {
            return Some(994);
        }
        994 => {
            l.v693 = l.v119;
            return Some(if (l.v77 == 0_i64) { 995 } else { 997 });
        }
        995 => {
            l.v17 = 0_i64;
            l.v124 = ((l.v123 as i64) as i128);
            l.v120 = l.v693;
            return Some(387);
        }
        996 => {
            return Some(1003);
        }
        997 => {
            l.v694 = 0_i64;
            l.v17 = 8_i64;
            l.v47 = l.v694;
            l.v124 = ((l.v123 as i64) as i128);
            l.v120 = l.v693;
            l.v121 = l.v693;
            return Some(if (l.v694 == 0_i64) { 998 } else { 1000 });
        }
        998 => {
            return Some(387);
        }
        999 => {
            return Some(1002);
        }
        _ => None,
    }
}

// split-helper 26/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part25(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        1000 => {
            return Some(992);
        }
        1001 => {
            return Some(1002);
        }
        1002 => {
            return Some(1003);
        }
        1003 => {
            return Some(1004);
        }
        1004 => {
            l.v696 = (l.v695.wrapping_sub(1_i64));
            // function_cd6a26(v118);
            l.v697 = (l.v118.wrapping_add(32_i64));
            l.v118 = l.v697;
            l.v695 = l.v696;
            l.v119 = l.v697;
            return Some(if (l.v696 != 0_i64) { 1005 } else { 1007 });
        }
        1005 => {
            return Some(1004);
        }
        1006 => {
            return Some(1009);
        }
        1007 => {
            return Some(994);
        }
        1008 => {
            return Some(1009);
        }
        1009 => {
            return Some(1010);
        }
        1010 => {
            // free((int64_t *)v160);
            l.v162 = ((l.v161 as i64) as i128);
            l.v158 = l.v159;
            return Some(438);
        }
        1011 => {
            return Some(1012);
        }
        1012 => {
            l.v698 = l.v157;
            return Some(if (l.v77 == 0_i64) { 1013 } else { 1015 });
        }
        1013 => {
            l.v17 = 0_i64;
            l.v162 = ((l.v161 as i64) as i128);
            l.v158 = l.v698;
            return Some(438);
        }
        1014 => {
            return Some(1021);
        }
        1015 => {
            l.v699 = 0_i64;
            l.v17 = 8_i64;
            l.v47 = l.v699;
            l.v162 = ((l.v161 as i64) as i128);
            l.v158 = l.v698;
            l.v159 = l.v698;
            return Some(if (l.v699 == 0_i64) { 1016 } else { 1018 });
        }
        1016 => {
            return Some(438);
        }
        1017 => {
            return Some(1020);
        }
        1018 => {
            return Some(1010);
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            return Some(1021);
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            l.v701 = (l.v700.wrapping_sub(1_i64));
            // function_cd6a26(v156);
            l.v702 = (l.v156.wrapping_add(32_i64));
            l.v156 = l.v702;
            l.v700 = l.v701;
            l.v157 = l.v702;
            return Some(if (l.v701 != 0_i64) { 1023 } else { 1025 });
        }
        1023 => {
            return Some(1022);
        }
        1024 => {
            return Some(1027);
        }
        1025 => {
            return Some(1012);
        }
        1026 => {
            return Some(1027);
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            // free((int64_t *)v198);
            l.v196 = l.v197;
            return Some(489);
        }
        1029 => {
            return Some(1030);
        }
        1030 => {
            l.v703 = l.v195;
            return Some(if (l.v77 == 0_i64) { 1031 } else { 1033 });
        }
        1031 => {
            l.v17 = 0_i64;
            l.v196 = l.v703;
            return Some(489);
        }
        1032 => {
            return Some(1039);
        }
        1033 => {
            l.v704 = 0_i64;
            l.v17 = 8_i64;
            l.v47 = l.v704;
            l.v196 = l.v703;
            l.v197 = l.v703;
            return Some(if (l.v704 == 0_i64) { 1034 } else { 1036 });
        }
        1034 => {
            return Some(489);
        }
        1035 => {
            return Some(1038);
        }
        1036 => {
            return Some(1028);
        }
        1037 => {
            return Some(1038);
        }
        1038 => {
            return Some(1039);
        }
        1039 => {
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/27 | addr=0x5d36e0 | source=crates/kr-data/src/settings.rs:721 | blocks=1040..1064
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_5d36e0_part26(l: &mut Locals5D36E0, pc: usize) -> Option<usize> {
    match pc {
        1040 => {
            l.v706 = (l.v705.wrapping_sub(1_i64));
            // function_cd6a26(v194);
            l.v707 = (l.v194.wrapping_add(32_i64));
            l.v194 = l.v707;
            l.v705 = l.v706;
            l.v195 = l.v707;
            return Some(if (l.v706 != 0_i64) { 1041 } else { 1043 });
        }
        1041 => {
            return Some(1040);
        }
        1042 => {
            return Some(1045);
        }
        1043 => {
            return Some(1030);
        }
        1044 => {
            return Some(1045);
        }
        1045 => {
            return Some(1046);
        }
        1046 => {
            // free((int64_t *)v244);
            l.v242 = l.v243;
            l.v238 = l.v239;
            return Some(539);
        }
        1047 => {
            return Some(1048);
        }
        1048 => {
            l.v708 = l.v236;
            return Some(if (l.v77 == 0_i64) { 1049 } else { 1051 });
        }
        1049 => {
            l.v17 = 0_i64;
            l.v242 = l.v270;
            l.v238 = l.v708;
            return Some(539);
        }
        1050 => {
            return Some(1057);
        }
        1051 => {
            l.v709 = 0_i64;
            l.v17 = 8_i64;
            l.v710 = 0_i64;
            l.v47 = l.v709;
            l.v242 = l.v710;
            l.v238 = l.v708;
            l.v243 = l.v710;
            l.v239 = l.v708;
            return Some(if (l.v709 == 0_i64) { 1052 } else { 1054 });
        }
        1052 => {
            return Some(539);
        }
        1053 => {
            return Some(1056);
        }
        1054 => {
            return Some(1046);
        }
        1055 => {
            return Some(1056);
        }
        1056 => {
            return Some(1057);
        }
        1057 => {
            return Some(1058);
        }
        1058 => {
            l.v712 = (l.v711.wrapping_sub(1_i64));
            // function_cd6a26(v235);
            l.v713 = (l.v235.wrapping_add(32_i64));
            l.v235 = l.v713;
            l.v711 = l.v712;
            l.v236 = l.v713;
            return Some(if (l.v712 != 0_i64) { 1059 } else { 1061 });
        }
        1059 => {
            return Some(1058);
        }
        1060 => {
            return Some(1063);
        }
        1061 => {
            return Some(1048);
        }
        1062 => {
            return Some(1063);
        }
        1063 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0x5d36e0 | size=22075B | source=crates/kr-data/src/settings.rs:721
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:721 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_5d36e0(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut l = Locals5D36E0 {
        a1,
        a2,
        a3,
        data: 0_i64,
        data2: 0_i64,
        data3: 0_i64,
        data4: 0_i64,
        data5: 0_i64,
        mem: Vec::new(),
        mem10: Vec::new(),
        mem11: Vec::new(),
        mem12: Vec::new(),
        mem13: Vec::new(),
        mem14: Vec::new(),
        mem15: Vec::new(),
        mem16: Vec::new(),
        mem17: Vec::new(),
        mem18: Vec::new(),
        mem19: Vec::new(),
        mem2: Vec::new(),
        mem20: Vec::new(),
        mem21: Vec::new(),
        mem3: Vec::new(),
        mem4: Vec::new(),
        mem5: Vec::new(),
        mem6: Vec::new(),
        mem7: Vec::new(),
        mem8: Vec::new(),
        mem9: Vec::new(),
        memcmp_rc: 0_i32,
        memcmp_rc2: 0_i32,
        memcmp_rc3: 0_i32,
        memcmp_rc4: 0_i32,
        memcmp_rc5: 0_i32,
        memcmp_rc6: 0_i32,
        memcmp_rc7: 0_i32,
        memcmp_rc8: 0_i32,
        n: 0_i32,
        n2: 0_i32,
        n3: 0_i32,
        n4: 0_i32,
        n5: 0_i32,
        n6: 0_i32,
        n7: 0_i32,
        n8: 0_i32,
        result: 0_i64,
        size: 0_i32,
        str: 0_i64,
        v1: 0_i32,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_u64,
        v106: 0_i64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i64,
        v114: 0_i128,
        v115: 0_u64,
        v116: 0_u32,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i64,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_u16,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_u64,
        v144: 0_i64,
        v145: 0_u64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0_i64,
        v152: 0_i128,
        v153: 0_u64,
        v154: 0_u32,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i128,
        v162: 0_i128,
        v163: 0_i64,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_u16,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_u64,
        v182: 0_i64,
        v183: 0_u64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i128,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0_u64,
        v192: 0_u32,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i32,
        v20: 0_i64,
        v200: 0_i128,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_u16,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_u64,
        v217: 0_i64,
        v218: 0_u64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i128,
        v224: 0_i64,
        v225: 0_i128,
        v226: 0_i128,
        v227: 0_u64,
        v228: 0_u32,
        v229: 0_i64,
        v23: 0_i128,
        v230: 0_i64,
        v231: 0_i128,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i128,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_u16,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_u64,
        v255: 0_i64,
        v256: 0_u64,
        v257: 0_u64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i128,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i128,
        v265: 0_i64,
        v266: 0_i128,
        v267: 0_i128,
        v268: 0_u64,
        v269: 0_u32,
        v27: 0_i128,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i128,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i128,
        v277: 0_i64,
        v278: 0_i128,
        v279: 0_i64,
        v28: 0_i128,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i128,
        v288: 0_i128,
        v289: 0_i128,
        v29: 0_i64,
        v290: 0_i128,
        v291: 0_i128,
        v292: 0_i64,
        v293: 0_i128,
        v294: 0_i128,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i128,
        v302: 0_i64,
        v303: 0_i128,
        v304: 0_i128,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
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
        v326: 0_i128,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i128,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i128,
        v338: 0_i128,
        v339: 0_i128,
        v34: 0_i64,
        v340: 0_i128,
        v341: 0_i128,
        v342: 0_i128,
        v343: 0_i128,
        v344: 0_i128,
        v345: 0_i128,
        v346: 0_i128,
        v347: 0_i128,
        v348: 0_i128,
        v349: 0_i128,
        v35: 0_i64,
        v350: 0_i128,
        v351: 0_u32,
        v352: 0_i128,
        v353: 0_i128,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i128,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i128,
        v361: 0_i128,
        v362: 0_i128,
        v363: 0_i64,
        v364: 0_i128,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i128,
        v368: 0_i128,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i32,
        v373: 0_i128,
        v374: 0_i128,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_u32,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_u64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i8,
        v392: 0_i64,
        v393: 0_i64,
        v395: 0_i64,
        v396: 0_i128,
        v397: 0_u64,
        v398: 0_u64,
        v399: 0_i128,
        v4: 0_i8,
        v40: 0_i64,
        v400: 0_i128,
        v401: 0_i128,
        v402: 0_i128,
        v403: 0_i64,
        v404: 0_i128,
        v405: 0_i128,
        v406: 0_i64,
        v407: 0_i128,
        v408: 0_i128,
        v409: 0_i128,
        v41: 0_i128,
        v410: 0_i128,
        v411: 0_i64,
        v412: 0_i128,
        v413: 0_i128,
        v414: 0_i128,
        v415: 0_i64,
        v416: 0_i128,
        v417: 0_i128,
        v418: 0_i128,
        v419: 0_i128,
        v42: 0_i128,
        v420: 0_i128,
        v421: 0_i128,
        v422: 0_i128,
        v423: 0_i128,
        v424: 0_i128,
        v425: 0_i128,
        v426: 0_i128,
        v427: 0_i128,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i128,
        v445: 0_i128,
        v446: 0_i128,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i128,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i128,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_u64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i128,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i128,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_u64,
        v481: 0_u64,
        v482: 0_u32,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i128,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_u32,
        v503: 0_i32,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i128,
        v511: 0_u64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_u64,
        v516: 0_i64,
        v517: 0_u64,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_u64,
        v522: 0_u64,
        v523: 0_u64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v567: 0_u64,
        v568: 0_i64,
        v569: 0_u64,
        v57: 0_u16,
        v570: 0_u64,
        v571: 0_i64,
        v572: 0_u64,
        v573: 0_u64,
        v574: 0_u64,
        v575: 0_i64,
        v576: 0_u64,
        v577: 0_u64,
        v578: 0_u64,
        v579: 0_i64,
        v58: 0_i64,
        v580: 0_u64,
        v581: 0_u64,
        v582: 0_u64,
        v583: 0_i64,
        v584: 0_u64,
        v585: 0_u64,
        v586: 0_u64,
        v587: 0_i64,
        v588: 0_u64,
        v589: 0_u64,
        v59: 0_i64,
        v590: 0_u64,
        v591: 0_i64,
        v592: 0_u64,
        v593: 0_u64,
        v594: 0_i64,
        v595: 0_i64,
        v596: 0_u64,
        v597: 0_u64,
        v598: 0_u64,
        v599: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i128,
        v601: 0_i128,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0_i128,
        v607: 0_i64,
        v608: 0_i128,
        v609: 0_i128,
        v61: 0_i64,
        v610: 0_i32,
        v611: 0_i128,
        v612: 0_i128,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i128,
        v617: 0_i128,
        v618: 0_i128,
        v619: 0_i64,
        v62: 0_i64,
        v620: 0_i64,
        v621: 0_i64,
        v622: 0_u64,
        v623: 0_i64,
        v624: 0_i64,
        v625: 0_u64,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i128,
        v629: 0_i64,
        v63: 0_i64,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0_i64,
        v633: 0_i64,
        v634: 0_i64,
        v635: 0_i64,
        v636: 0_i64,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_u64,
        v640: 0_i64,
        v641: 0_u16,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_i64,
        v646: 0_i64,
        v647: 0_i64,
        v648: 0_i64,
        v649: 0_u64,
        v65: 0_i64,
        v650: 0_i64,
        v651: 0_u64,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i64,
        v655: 0_i64,
        v656: 0_i64,
        v657: 0_i128,
        v658: 0_i128,
        v659: 0_i64,
        v66: 0_u64,
        v660: 0_i128,
        v661: 0_i64,
        v662: 0_i128,
        v663: 0_i128,
        v664: 0_i128,
        v665: 0_i128,
        v666: 0_u64,
        v667: 0_u64,
        v668: 0_u32,
        v669: 0_i64,
        v67: 0_i64,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0_i64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_i64,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_i64,
        v684: 0_i64,
        v685: 0_i64,
        v686: 0_i64,
        v687: 0_i64,
        v688: 0_i64,
        v689: 0_i64,
        v69: 0_i64,
        v690: 0_i64,
        v691: 0_i64,
        v692: 0_i64,
        v693: 0_i64,
        v694: 0_i64,
        v695: 0_i64,
        v696: 0_i64,
        v697: 0_i64,
        v698: 0_i64,
        v699: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i64,
        v703: 0_i64,
        v704: 0_i64,
        v705: 0_i64,
        v706: 0_i64,
        v707: 0_i64,
        v708: 0_i64,
        v709: 0_i64,
        v71: 0_i128,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_i64,
        v713: 0_i64,
        v714: 0_i64,
        v715: 0_u64,
        v716: 0_u64,
        v717: 0_i64,
        v718: 0_u64,
        v719: 0_u64,
        v72: 0_i64,
        v720: 0_u64,
        v721: 0_i64,
        v722: 0_i128,
        v723: 0_i64,
        v724: 0_i64,
        v725: 0_i128,
        v726: 0_i64,
        v727: 0_i64,
        v728: 0_i64,
        v729: 0_i64,
        v73: 0_i64,
        v730: 0_i64,
        v731: 0_i64,
        v732: 0_i64,
        v733: 0_i64,
        v734: 0_i64,
        v735: 0_i64,
        v736: 0_i64,
        v737: 0_i64,
        v738: 0_u64,
        v739: 0_i64,
        v74: 0_i128,
        v740: 0_u64,
        v741: 0_i64,
        v742: 0_i64,
        v743: 0_i64,
        v744: 0_i128,
        v745: 0_i64,
        v746: 0_i128,
        v747: 0_u64,
        v748: 0_u32,
        v749: 0_i64,
        v75: 0_u64,
        v750: 0_i64,
        v751: 0_i32,
        v752: 0_i32,
        v753: 0_i128,
        v754: 0_i128,
        v755: 0_i64,
        v756: 0_i64,
        v757: 0_i128,
        v758: 0_i128,
        v759: 0_i64,
        v76: 0_u32,
        v760: 0_i64,
        v761: 0_i64,
        v762: 0_i64,
        v763: 0_i64,
        v764: 0_i64,
        v765: 0_i64,
        v766: 0_i64,
        v767: 0_i64,
        v768: 0_i64,
        v769: 0_i128,
        v77: 0_i64,
        v770: 0_i64,
        v771: 0_i128,
        v772: 0_i64,
        v773: 0_i64,
        v774: 0_i64,
        v775: 0_i64,
        v776: 0_i64,
        v777: 0_i64,
        v778: 0_i64,
        v779: 0_i64,
        v78: 0_i64,
        v782: 0_i128,
        v783: 0_i64,
        v784: 0_i64,
        v787: 0_i128,
        v788: 0_i64,
        v789: 0_i64,
        v79: 0_i64,
        v790: 0_i64,
        v791: 0_i64,
        v792: 0_i64,
        v793: 0_i128,
        v794: 0_i64,
        v797: 0_i128,
        v798: 0_i64,
        v799: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v800: 0_i64,
        v801: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i64,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u16,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5d36e0_part0(&mut l, _pc),
            1 => sub_5d36e0_part1(&mut l, _pc),
            2 => sub_5d36e0_part2(&mut l, _pc),
            3 => sub_5d36e0_part3(&mut l, _pc),
            4 => sub_5d36e0_part4(&mut l, _pc),
            5 => sub_5d36e0_part5(&mut l, _pc),
            6 => sub_5d36e0_part6(&mut l, _pc),
            7 => sub_5d36e0_part7(&mut l, _pc),
            8 => sub_5d36e0_part8(&mut l, _pc),
            9 => sub_5d36e0_part9(&mut l, _pc),
            10 => sub_5d36e0_part10(&mut l, _pc),
            11 => sub_5d36e0_part11(&mut l, _pc),
            12 => sub_5d36e0_part12(&mut l, _pc),
            13 => sub_5d36e0_part13(&mut l, _pc),
            14 => sub_5d36e0_part14(&mut l, _pc),
            15 => sub_5d36e0_part15(&mut l, _pc),
            16 => sub_5d36e0_part16(&mut l, _pc),
            17 => sub_5d36e0_part17(&mut l, _pc),
            18 => sub_5d36e0_part18(&mut l, _pc),
            19 => sub_5d36e0_part19(&mut l, _pc),
            20 => sub_5d36e0_part20(&mut l, _pc),
            21 => sub_5d36e0_part21(&mut l, _pc),
            22 => sub_5d36e0_part22(&mut l, _pc),
            23 => sub_5d36e0_part23(&mut l, _pc),
            24 => sub_5d36e0_part24(&mut l, _pc),
            25 => sub_5d36e0_part25(&mut l, _pc),
            26 => sub_5d36e0_part26(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xa4f6d0 | size=59B | source=crates/kr-data/src/settings.rs:743
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:743 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a4f6d0(a1: *const u8, a2: *const u8, a3: usize) -> *mut u8 {
    let sub_a4a440 = |map: *const u8, key: *const u8, key_len: usize| -> *const u64 {
        let count = core::ptr::read_unaligned(map.add(8) as *const u64) as usize;
        let entries = core::ptr::read_unaligned(map as *const u64) as *const u8;
        if entries.is_null() || key.is_null() {
            return core::ptr::null();
        }
        let target = core::slice::from_raw_parts(key, key_len);
        for i in 0..count {
            let e = entries.add(i * 24);
            let kptr = core::ptr::read_unaligned(e as *const u64) as *const u8;
            let klen = core::ptr::read_unaligned(e.add(8) as *const u64) as usize;
            if !kptr.is_null() && klen == key_len && core::slice::from_raw_parts(kptr, klen) == target {
                return e.add(16) as *const u64;
            }
        }
        core::ptr::null()
    };
    let sub_172658 = |idx: u64, len: u64, _loc: u64| -> ! {
        panic!("index out of bounds: the len is {} but the index is {}", len, idx);
    };

    let v4 = sub_a4a440(a1.add(24), a2, a3);
    if v4.is_null() {
        return core::ptr::null_mut();
    }
    let v5 = *v4;
    let v6 = core::ptr::read_unaligned(a1.add(16) as *const u64);
    if v5 >= v6 {
        sub_172658(v5, v6, 0);
    }
    let base = core::ptr::read_unaligned(a1.add(8) as *const u64) as *mut u8;
    base.add(504 * (v5 as usize))
}

// split-locals | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=334 | chunks=9
#[allow(dead_code)]
struct Locals6198A0 {
    a1: i64,
    data_ptr: u64,
    length: i64,
    memptr: i64,
    n: u64,
    ptr: i64,
    result: i64,
    s1: i64,
    si128: i128,
    v10: i64,
    v100: i128,
    v101: i64,
    v102: i64,
    v103: i64,
    v105: i64,
    v106: u64,
    v107: u64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i32,
    v111: i64,
    v112: i128,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v12: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: i64,
    v134: i64,
    v135: i64,
    v14: i128,
    v15: u64,
    v16: u64,
    v17: i64,
    v18: i64,
    v19: u64,
    v2: i64,
    v20: u64,
    v21: u64,
    v22: u64,
    v23: i64,
    v24: i128,
    v25: i128,
    v26: u64,
    v27: i128,
    v29: i32,
    v3: i64,
    v30: u32,
    v31: i128,
    v32: i64,
    v33: i64,
    v34: u64,
    v35: u64,
    v37: i64,
    v39: i64,
    v4: i64,
    v40: u64,
    v41: i128,
    v42: i128,
    v43: i64,
    v46: i64,
    v47: u32,
    v48: i64,
    v49: i16,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i32,
    v57: u64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: f64,
    v63: bool,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: bool,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i128,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i128,
    v76: i32,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i32,
    v82: i64,
    v83: i64,
    v84: i64,
    v86: i64,
    v87: i64,
    v88: u64,
    v89: i64,
    v9: i64,
    v90: u64,
    v92: i64,
    v93: i64,
    v94: u64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i128,
    _ret: i64,
}

// split-helper 1/9 | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6198a0_part0(l: &mut Locals6198A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a34590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b0c9e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            l.v2 = (l.a1.wrapping_add(54128_i64));
            return Some(if (l.v2 != -1_i64) { 1 } else { 6 });
        }
        1 => {
            return Some(if (l.v2 != 0_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(54136_i64))]); 0_i64 })]);
            return Some(3);
        }
        3 => {
            return Some(if ((l.a1.wrapping_add(54152_i64)) != 0_i64) { 4 } else { 5 });
        }
        4 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(54160_i64))]); 0_i64 })]);
            return Some(5);
        }
        5 => {
            let _ = sub_b0c9e0(&[(0_i64.wrapping_add(54176_i64))]);
            return Some(6);
        }
        6 => {
            let _ = ((l.a1.wrapping_add(54128_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(54305_i64)), 1_i64);
            l.v3 = malloc(&[0_i64]);
            return Some(if (l.v3 == 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(8);
        }
        8 => {
            l.v98 = l.v3;
            l.v4 = malloc(&[0_i64]);
            return Some(if (l.v4 == 0_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(269);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v5 = l.v4;
            let _ = (l.v4, 30053_i64);
            let _ = ((l.v112 as i64), 2_i64);
            let _ = (((l.v112 as i64).wrapping_add(1_i64)), l.v4);
            l.v113 = 2_i64;
            l.v6 = malloc(&[0_i64]);
            return Some(if (l.v6 == 0_i64) { 12 } else { 15 });
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(14);
        }
        14 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(15);
        }
        15 => {
            l.v7 = l.v6;
            let _ = ((l.v6.wrapping_add(2_i64)), 25968_i64);
            let _ = (l.v6, 1869772101_i64);
            l.v8 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v8 == 0_i64) { 16 } else { 20 });
        }
        16 => {
            l.v21 = ((((((l.v21 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v18 = -1_i64;
            return Some(if (0_i64 != 0_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = ((l.v117.wrapping_add(0_i64)), 0_i64);
            l.memptr = l.v117;
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v18 = -1_i64;
            return Some(18);
        }
        18 => {
            return Some(66);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v15 = (l.v8 as u64);
            l.v16 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if ((l.v15 as i64) >= (l.v16 as i64)) { 21 } else { 23 });
        }
        21 => {
            return Some(14);
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = sub_a32d20(&[0_i64, (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26200_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))))]);
            l.v18 = l.memptr;
            l.v9 = l.s1;
            l.v19 = ((l.n as i64) as u64);
            return Some(if (0_i64 != 0_i64) { 24 } else { 30 });
        }
        24 => {
            let _ = ((l.v117.wrapping_add(0_i64)), 0_i64);
            l.memptr = l.v117;
            l.v60 = l.v18;
            l.v61 = l.s1;
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v9 = l.v61;
            l.v18 = l.v60;
            return Some(if (l.v60 != -1_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(34);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v21 = ((((((l.v21 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v18 = -1_i64;
            return Some(66);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if (l.memptr == -1_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(28);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v20 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(65);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v109 = l.v18;
            l.ptr = l.v9;
            return Some(if (0_i64 != 1_i64) { 38 } else { 63 });
        }
        38 => {
            l.v22 = (sub_a34590(&[0_i64, 0_i64]) as u64);
            l.v11 = 0_i64;
            l.v23 = 0_i64;
            l.v10 = 0_i64;
            l.v24 = (_mm_cvtsi32_si128(&[((l.v22 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v14 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v24 as i64), (l.v24 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v12 = 0_i64;
            l.v25 = (-1_i64 as i128);
            return Some(39);
        }
        39 => {
            return Some(if true { 40 } else { 48 });
        }
        _ => None,
    }
}

// split-helper 2/9 | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6198a0_part1(l: &mut Locals6198A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            l.v26 = ((l.v23 & (l.v22 as i64)) as u64);
            l.v27 = (_mm_loadu_si128(&[(l.v10.wrapping_add((l.v26 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v27 as i64), (l.v14 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(48);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v9 = l.ptr;
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v27 as i64), (l.v25 as i64)])]) != 0_i64) { 45 } else { 47 });
        }
        45 => {
            l.v21 = ((((((l.v21 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            l.v39 = l.v98;
            l.v18 = l.v109;
            return Some(67);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v22 = ((l.v12.wrapping_add(((l.v26 as i64).wrapping_add(16_i64)))) as u64);
            l.v12 = (l.v12 as i64).wrapping_add(16_i64);
            return Some(39);
        }
        48 => {
            l.v105 = l.v23;
            l.v116 = l.v10;
            l.v131 = ((l.v14 as i64) as i128);
            l.v115 = l.v12;
            l.v114 = (l.v26 as i64);
            l.v130 = ((l.v27 as i64) as i128);
            return Some(49);
        }
        49 => {
            return Some(if true { 50 } else { 61 });
        }
        50 => {
            l.v110 = (0_i64 as i32);
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v21 = ((l.v10.wrapping_sub(((8_i64.wrapping_mul((l.v23 & ((l.v26 as i64).wrapping_add(0_i64))))).wrapping_sub(8_i64)))) as u64);
            return Some(if ((l.v21 as i64) >= (l.v20 as i64)) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(52);
        }
        52 => {
            return Some(if ((l.v19 as i64) == (l.v11.wrapping_add(((40_i64.wrapping_mul((l.v21 as i64))).wrapping_add(16_i64))))) { 53 } else { 57 });
        }
        53 => {
            l.v102 = l.v11;
            l.v29 = (bcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(((40_i64.wrapping_mul((l.v21 as i64))).wrapping_add(8_i64))))]); 0_i64 }), 0_i64]) as i32);
            l.v11 = l.v102;
            l.v9 = l.ptr;
            return Some(if ((l.v29 as i64) == 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(61);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v30 = (((l.v110 as i64).wrapping_sub(1_i64)) as u32);
            l.v30 = ((((((l.v30 as i64) >> 16) << 16) | ((((l.v110 as i64) & ((l.v110 as i64).wrapping_sub(1_i64))) as u16) as i64))) as u32);
            let _ = (0_i64, (l.v30 as i64));
            l.v23 = l.v105;
            l.v10 = l.v116;
            l.v14 = (_mm_load_si128(&[(l.v131 as i64)]) as i128);
            l.v12 = l.v115;
            l.v25 = (-1_i64 as i128);
            l.v26 = (l.v114 as u64);
            l.v27 = (_mm_load_si128(&[(l.v130 as i64)]) as i128);
            return Some(if (((l.v110 as i64) & ((l.v110 as i64).wrapping_sub(1_i64))) == 0_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(44);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(49);
        }
        61 => {
            l.v18 = l.v109;
            return Some(77);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if ((l.v19 as i64) != (0_i64.wrapping_add(16_i64))) { 64 } else { 72 });
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v21 = ((((((l.v21 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            return Some(66);
        }
        66 => {
            l.v39 = l.v98;
            return Some(67);
        }
        67 => {
            l.v133 = l.v113;
            l.v132 = ((l.v112 as i64) as i128);
            l.data_ptr = ((((((l.data_ptr as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            return Some(if (((l.v21 as i64) | (if (l.v18 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(279);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(277);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v101 = 0_i64;
            l.v21 = (0_i64 as u64);
            return Some(if (bcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(0_i64.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) != 0_i64) { 73 } else { 76 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v39 = l.v98;
            l.v18 = l.v109;
            l.v9 = l.ptr;
            return Some(67);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v18 = l.v109;
            l.v9 = l.ptr;
            l.v11 = l.v101;
            return Some(77);
        }
        77 => {
            return Some(if ((l.v21 as i64) >= (l.v20 as i64)) { 78 } else { 79 });
        }
        78 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(79);
        }
        79 => {
            l.v31 = ((l.v11.wrapping_add(((40_i64.wrapping_mul((l.v21 as i64))).wrapping_add(32_i64)))) as i128);
            let _ = (((l.v14 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (((l.v31 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/9 | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6198a0_part2(l: &mut Locals6198A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a34590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b76c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(65);
        }
        81 => {
            return Some(82);
        }
        82 => {
            let _ = sub_b76c10(&[0_i64, 0_i64]);
            l.v32 = l.memptr;
            return Some(if (l.memptr == -1_i64) { 83 } else { 85 });
        }
        83 => {
            l.v21 = ((((((l.v21 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            return Some(74);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v33 = l.s1;
            l.v34 = (0_i64 as u64);
            return Some(if (0_i64 == 0_i64) { 86 } else { 88 });
        }
        86 => {
            l.data_ptr = ((((((l.data_ptr as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            l.v39 = l.v98;
            return Some(273);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v108 = l.v7;
            l.v35 = ((l.n as i64) as u64);
            return Some(if (0_i64 != 1_i64) { 89 } else { 112 });
        }
        89 => {
            l.v106 = (0_i64 as u64);
            l.v111 = l.memptr;
            l.v103 = l.s1;
            l.v40 = (sub_a34590(&[0_i64, 0_i64]) as u64);
            l.length = 0_i64;
            l.v11 = 0_i64;
            l.v10 = 0_i64;
            l.v41 = (_mm_cvtsi32_si128(&[((l.v40 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v14 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v41 as i64), (l.v41 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v12 = 0_i64;
            l.v42 = (-1_i64 as i128);
            return Some(90);
        }
        90 => {
            return Some(if true { 91 } else { 99 });
        }
        91 => {
            l.v43 = (l.v11 & (l.v40 as i64));
            l.si128 = (_mm_loadu_si128(&[(l.v10.wrapping_add(l.v43))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.si128 as i64), (l.v14 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(99);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v33 = l.v103;
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.si128 as i64), (l.v42 as i64)])]) != 0_i64) { 96 } else { 98 });
        }
        96 => {
            l.data_ptr = ((((((l.data_ptr as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            l.v39 = l.v98;
            l.v7 = l.v108;
            l.v32 = l.v111;
            return Some(273);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v40 = ((l.v12.wrapping_add((l.v43.wrapping_add(16_i64)))) as u64);
            l.v12 = (l.v12 as i64).wrapping_add(16_i64);
            return Some(90);
        }
        99 => {
            let _ = (((l.v131 as i64).wrapping_add(0_i64)), l.v43);
            l.v115 = l.v11;
            l.v114 = l.v10;
            l.v130 = ((l.v14 as i64) as i128);
            l.v134 = l.v12;
            let _ = ((l.v135.wrapping_add(0_i64)), (l.si128 as i64));
            return Some(100);
        }
        100 => {
            return Some(if true { 101 } else { 110 });
        }
        101 => {
            l.v116 = 0_i64;
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v46 = (8_i64.wrapping_mul((l.v11 & (l.v43.wrapping_add(0_i64)))));
            l.data_ptr = ((l.v10.wrapping_sub((l.v46.wrapping_sub(8_i64)))) as u64);
            return Some(if ((l.data_ptr as i64) >= (l.v106 as i64)) { 102 } else { 103 });
        }
        102 => {
            let _ = sub_172658(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v10.wrapping_sub((l.v46.wrapping_sub(8_i64))))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(103);
        }
        103 => {
            return Some(if (((l.v35 as i64) == (l.length.wrapping_add(((56_i64.wrapping_mul((l.data_ptr as i64))).wrapping_add(16_i64))))) && (bcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.length.wrapping_add(((56_i64.wrapping_mul((l.data_ptr as i64))).wrapping_add(8_i64))))]); 0_i64 }), 0_i64]) == 0_i64)) { 104 } else { 106 });
        }
        104 => {
            return Some(110);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v47 = ((l.v116.wrapping_sub(1_i64)) as u32);
            l.v47 = ((((((l.v47 as i64) >> 16) << 16) | (((l.v116 & (l.v116.wrapping_sub(1_i64))) as u16) as i64))) as u32);
            let _ = (0_i64, (l.v47 as i64));
            l.v43 = ((l.v131 as i64).wrapping_add(0_i64));
            l.v11 = l.v115;
            l.v10 = l.v114;
            l.v14 = (_mm_load_si128(&[(l.v130 as i64)]) as i128);
            l.v12 = l.v134;
            l.v42 = (-1_i64 as i128);
            l.si128 = (_mm_load_si128(&[l.v135]) as i128);
            return Some(if ((l.v116 & (l.v116.wrapping_sub(1_i64))) == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(95);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(100);
        }
        110 => {
            l.v34 = ((l.v106 as i64) as u64);
            return Some(117);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.length = 0_i64;
            return Some(if ((l.n as i64) != (0_i64.wrapping_add(16_i64))) { 113 } else { 115 });
        }
        113 => {
            l.data_ptr = ((((((l.data_ptr as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            l.v39 = l.v98;
            l.v7 = l.v108;
            return Some(273);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v111 = l.memptr;
            l.v103 = l.s1;
            l.data_ptr = (0_i64 as u64);
            return Some(if (bcmp(&[l.s1, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(0_i64.wrapping_add(8_i64))]); 0_i64 }), (l.n as i64)]) == 0_i64) { 116 } else { 271 });
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(if ((l.data_ptr as i64) >= (l.v34 as i64)) { 118 } else { 119 });
        }
        118 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(119);
        }
        119 => {
            l.v48 = (l.length.wrapping_add(((56_i64.wrapping_mul((l.data_ptr as i64))).wrapping_add(32_i64))));
            l.data_ptr = ((l.length.wrapping_add(((56_i64.wrapping_mul((l.data_ptr as i64))).wrapping_add(40_i64)))) as u64);
            return Some(if ((l.data_ptr as i64) != 2_i64) { 120 } else { 128 });
        }
        _ => None,
    }
}

// split-helper 4/9 | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6198a0_part3(l: &mut Locals6198A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if (((l.data_ptr as i64) & -9223372036854775808_i64) != 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(253);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(if ((l.data_ptr as i64) == 0_i64) { 124 } else { 126 });
        }
        124 => {
            l.v51 = 1_i64;
            return Some(140);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v50 = sub_308640(&[0_i64, 0_i64]);
            return Some(136);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if (l.v48 != 25455_i64) { 129 } else { 265 });
        }
        129 => {
            l.v107 = ((l.v34 as i64) as u64);
            l.v49 = (l.v48 as i16);
            l.v50 = malloc(&[0_i64]);
            return Some(if ((l.v49 as i64) == 24947_i64) { 130 } else { 135 });
        }
        130 => {
            return Some(if (l.v50 != 0_i64) { 131 } else { 133 });
        }
        131 => {
            let _ = (l.v50, 24942_i64);
            l.v51 = l.v50;
            l.v34 = ((l.v107 as i64) as u64);
            return Some(140);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(269);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(if (l.v50 == 0_i64) { 137 } else { 139 });
        }
        137 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(259);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v52 = l.v48;
            l.v51 = l.v50;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.length = 0_i64;
            l.v34 = (0_i64 as u64);
            return Some(140);
        }
        140 => {
            let _ = free(&[0_i64]);
            let _ = ((l.v112 as i64), (l.data_ptr as i64));
            let _ = (((l.v112 as i64).wrapping_add(1_i64)), l.v51);
            l.v113 = (l.data_ptr as i64);
            l.v39 = l.v98;
            l.v11 = l.v51;
            return Some(if ((l.v34 as i64) == 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(233);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v54 = (56_i64.wrapping_mul((l.v34 as i64)));
            return Some(144);
        }
        144 => {
            return Some(if true { 145 } else { 154 });
        }
        145 => {
            return Some(if ((l.length.wrapping_add(40_i64)) == (l.data_ptr as i64)) { 146 } else { 150 });
        }
        146 => {
            l.v55 = l.v11;
            l.v56 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.length.wrapping_add(32_i64))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.v11 = l.v55;
            return Some(if ((l.v56 as i64) == 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(154);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.length = (l.length as i64).wrapping_add(56_i64);
            l.v54 = (l.v54 as i64).wrapping_sub(56_i64);
            return Some(if (l.v54 == 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(233);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(144);
        }
        154 => {
            l.v57 = ((l.length.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v57 as i64) == 0_i64) { 155 } else { 157 });
        }
        155 => {
            return Some(233);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v58 = (l.length.wrapping_add(8_i64));
            return Some(if ((l.v57 as i64) == 1_i64) { 158 } else { 162 });
        }
        158 => {
            l.v37 = l.v58;
            return Some(if ((l.v37 == 43_i64) || (l.v37 == 45_i64)) { 159 } else { 161 });
        }
        159 => {
            return Some(233);
        }
        _ => None,
    }
}

// split-helper 5/9 | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6198a0_part4(l: &mut Locals6198A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(163);
        }
        162 => {
            l.v37 = (((((l.v37 as i64) >> 8) << 8) | ((l.v58 as u8) as i64)));
            return Some(163);
        }
        163 => {
            return Some(if (l.v37 == 45_i64) { 164 } else { 199 });
        }
        164 => {
            return Some(if ((l.v57 as i64) >= 17_i64) { 165 } else { 185 });
        }
        165 => {
            l.v89 = 1_i64;
            l.v37 = 0_i64;
            return Some(166);
        }
        166 => {
            return Some(if true { 167 } else { 184 });
        }
        167 => {
            l.v90 = (l.v37 as u64);
            l.v37 = (l.v37 as i64).wrapping_mul(10_i64);
            return Some(if (!(is_mul_ok(&[10_i64, (l.v90 as i64)]) != 0_i64)) { 168 } else { 170 });
        }
        168 => {
            return Some(184);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v10 = ((l.v58.wrapping_add(l.v89)).wrapping_sub(48_i64));
            return Some(if (l.v10 > 9_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(184);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v10 = l.v10;
            l.v63 = (__OFSUB__(&[l.v37, l.v10]) != 0_i64);
            l.v37 = (l.v37 as i64).wrapping_sub(l.v10);
            return Some(if ((l.v63 as i64) != 0_i64) { 174 } else { 176 });
        }
        174 => {
            return Some(184);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(if ((l.v57 as i64) == 0_i64) { 177 } else { 183 });
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(if (l.v37 != -1_i64) { 179 } else { 181 });
        }
        179 => {
            return Some(240);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(184);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(166);
        }
        184 => {
            return Some(198);
        }
        185 => {
            l.v37 = ((l.v57 as i64).wrapping_sub(1_i64));
            return Some(if ((l.v57 as i64) == 1_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(240);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v86 = 1_i64;
            l.v37 = 0_i64;
            return Some(189);
        }
        189 => {
            return Some(if true { 190 } else { 197 });
        }
        190 => {
            l.v10 = ((l.v58.wrapping_add(l.v86)).wrapping_sub(48_i64));
            return Some(if (l.v10 > 9_i64) { 191 } else { 193 });
        }
        191 => {
            return Some(197);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v10 = l.v10;
            l.v37 = ((10_i64.wrapping_mul(l.v37)).wrapping_sub(l.v10));
            return Some(if ((l.v57 as i64) == 0_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(178);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(189);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(232);
        }
        199 => {
            l.v37 = l.v37;
            return Some(if (l.v37 == 43_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/9 | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6198a0_part5(l: &mut Locals6198A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v58 = (l.v58 as i64).wrapping_add(1_i64) as i64;
            l.v57 = (l.v57 as i64).wrapping_sub(1_i64) as u64;
            return Some(201);
        }
        201 => {
            return Some(if ((l.v57 as i64) >= 16_i64) { 202 } else { 218 });
        }
        202 => {
            l.v37 = 0_i64;
            l.v87 = 0_i64;
            return Some(203);
        }
        203 => {
            return Some(if true { 204 } else { 217 });
        }
        204 => {
            l.v88 = (l.v37 as u64);
            l.v37 = (l.v37 as i64).wrapping_mul(10_i64);
            return Some(if (!(is_mul_ok(&[10_i64, (l.v88 as i64)]) != 0_i64)) { 205 } else { 207 });
        }
        205 => {
            return Some(217);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v10 = ((l.v58.wrapping_add(l.v87)).wrapping_sub(48_i64));
            return Some(if (l.v10 > 9_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(217);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v10 = l.v10;
            l.v63 = ((if (l.v10).overflowing_add(l.v37).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v37 = (l.v37 as i64).wrapping_add(l.v10);
            return Some(if ((l.v63 as i64) != 0_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(217);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(if ((l.v57 as i64) == 0_i64) { 214 } else { 216 });
        }
        214 => {
            return Some(178);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(203);
        }
        217 => {
            return Some(231);
        }
        218 => {
            return Some(if ((l.v57 as i64) == 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(240);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v37 = 0_i64;
            l.v59 = 0_i64;
            return Some(222);
        }
        222 => {
            return Some(if true { 223 } else { 230 });
        }
        223 => {
            l.v10 = ((l.v58.wrapping_add(l.v59)).wrapping_sub(48_i64));
            return Some(if (l.v10 > 9_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(230);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v10 = l.v10;
            l.v37 = (l.v10.wrapping_add((10_i64.wrapping_mul(l.v37))));
            return Some(if ((l.v57 as i64) == 0_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(178);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(222);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(if (0_i64 != 0_i64) { 234 } else { 239 });
        }
        234 => {
            let _ = ((l.v117.wrapping_add(0_i64)), (l.v112 as i64));
            let _ = ((l.v117.wrapping_add(1_i64)), 0_i64);
            l.v124 = 1_i64;
            l.v125 = 0_i64;
            l.v126 = 20_i64;
            l.v128 = 0_i64;
            l.v129 = l.v117;
            l.memptr = 0_i64;
            l.s1 = 0_i64;
            l.n = (20_i64 as u64);
            l.v121 = 0_i64;
            l.v122 = 0_i64;
            l.v123 = 32_i64;
            l.v127 = 120259084289_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 235 } else { 236 });
        }
        235 => {
            let _ = (0_i64, 0_i64);
            return Some(236);
        }
        236 => {
            l.v92 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 237 } else { 238 });
        }
        237 => {
            l.v92 = 0_i64;
            return Some(238);
        }
        238 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            l.v11 = ((l.v112 as i64).wrapping_add(1_i64));
            l.data_ptr = (l.v113 as u64);
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/9 | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6198a0_part6(l: &mut Locals6198A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61a750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v93 = 1_i64;
            l.v94 = ((l.data_ptr as i64) as u64);
            l.data_ptr = ((((((l.data_ptr as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(if ((l.v94 as i64) == 2_i64) { 241 } else { 262 });
        }
        241 => {
            return Some(match l.v11 {
                29537_i64 => 243, /* unrecovered variant at 0x6198a0 */
                30053_i64 => 245, /* unrecovered variant at 0x6198a0 */
                24942_i64 => 247, /* unrecovered variant at 0x6198a0 */
                _ => 249, /* unrecovered default arm at 0x6198a0 */
            });
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v95 = 0_i64;
            return Some(251);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v95 = 0_i64;
            return Some(251);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v95 = 0_i64;
            return Some(251);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(263);
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.length = (l.v95.wrapping_add(1_i64));
            return Some(if (l.length < 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(253);
        }
        253 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(254);
        }
        254 => {
            return Some(if (l.length != 0_i64) { 255 } else { 261 });
        }
        255 => {
            l.data_ptr = ((l.v95.wrapping_add(1_i64)) as u64);
            l.v96 = sub_308640(&[(0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(if (l.v96 != 0_i64) { 256 } else { 258 });
        }
        256 => {
            l.v93 = l.v96;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.data_ptr = ((((((l.data_ptr as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            return Some(263);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            l._ret = sub_61a750(&[0_i64]);
            return None;
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            let _ = free(&[0_i64]);
            l.v7 = l.v93;
            return Some(272);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v53 = malloc(&[0_i64]);
            return Some(if (l.v53 != 0_i64) { 266 } else { 268 });
        }
        266 => {
            let _ = (l.v53, 29537_i64);
            l.v51 = l.v53;
            return Some(140);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(13);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v39 = l.v98;
            l.v7 = l.v108;
            return Some(272);
        }
        272 => {
            l.v32 = l.v111;
            l.v33 = l.v103;
            return Some(273);
        }
        273 => {
            l.v133 = l.v113;
            l.v132 = ((l.v112 as i64) as i128);
            return Some(if (l.v32 != 0_i64) { 274 } else { 275 });
        }
        274 => {
            let _ = free(&[0_i64]);
            return Some(275);
        }
        275 => {
            l.v18 = l.v109;
            l.v9 = l.ptr;
            return Some(if (l.v109 != 0_i64) { 276 } else { 278 });
        }
        276 => {
            return Some(277);
        }
        277 => {
            let _ = free(&[0_i64]);
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            let _ = ((l.v39.wrapping_add(2_i64)), l.v133);
            l.v62 = ((l.v132 as i64) as f64);
            let _ = (l.v39, (l.v132 as i64));
            l.v63 = (0_i64 != 0_i64);
            return Some(if ((l.data_ptr as i64) == 0_i64) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/9 | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6198a0_part7(l: &mut Locals6198A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e7af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = free(&[0_i64]);
            return Some(281);
        }
        281 => {
            l.v64 = (l.a1.wrapping_add(57032_i64));
            l.v65 = _InterlockedIncrement64(&[l.v64]);
            return Some(if ((((if (l.v65 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v63 as i64)) | (if (l.v65 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(317);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(if (0_i64 != 2_i64) { 285 } else { 286 });
        }
        285 => {
            let _ = sub_1aa8c0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(286);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v66 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v66 == 0_i64) { 287 } else { 288 });
        }
        288 => {
            l.v67 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            return Some(if (0_i64 != 1_i64) { 289 } else { 309 });
        }
        289 => {
            l.v72 = 0_i64;
            l.v73 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v73 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v67 as i64)) | (if (l.v73 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(317);
        }
        291 => {
            return Some(292);
        }
        292 => {
            l.v74 = (l.v72.wrapping_add(66_i64));
            return Some(if (l.v74 != 0_i64) { 293 } else { 297 });
        }
        293 => {
            return Some(if (_InterlockedIncrement64(&[l.v74]) <= 0_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(317);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v75 = ((l.v72.wrapping_add(33_i64)) as i128);
            return Some(298);
        }
        297 => {
            l.v75 = (0_i64 as i128);
            return Some(298);
        }
        298 => {
            l.v100 = ((l.v75 as i64) as i128);
            l.memptr = 0_i64;
            l.v81 = (posix_memalign(&[l.memptr, 0_i64, 0_i64]) as i32);
            l.v77 = 0_i64;
            l.v82 = l.memptr;
            return Some(if ((l.v81 as i64) == 0_i64) { 299 } else { 300 });
        }
        299 => {
            l.v77 = l.memptr;
            return Some(300);
        }
        300 => {
            return Some(if (l.v77 != 0_i64) { 301 } else { 307 });
        }
        301 => {
            let _ = (l.memptr, 204_i64);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(4_i64)), l.v72);
            let _ = ((l.v82.wrapping_add(5_i64)), l.v66);
            let _ = ((l.v82.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(7_i64)), 1_i64);
            let _ = ((l.v82.wrapping_add(8_i64)), l.v39);
            let _ = ((l.v82.wrapping_add(9_i64)), 1_i64);
            let _ = ((l.v82.wrapping_add(10_i64)), l.v64);
            let _ = ((l.v82.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(18_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(10_i64)), (l.v100 as i64));
            l.v83 = sub_5e7af0(&[(0_i64.wrapping_add(39_i64)), 0_i64]);
            l.memptr = l.v66;
            l.v84 = (l.v72.wrapping_add(64_i64));
            return Some(if (l.v84 != 0_i64) { 302 } else { 303 });
        }
        302 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v72.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(303);
        }
        303 => {
            return Some(if (l.v83 != 0_i64) { 304 } else { 305 });
        }
        304 => {
            let _ = sub_19d4920(&[0_i64, 0_i64]);
            return Some(305);
        }
        305 => {
            return Some(329);
        }
        306 => {
            return Some(307);
        }
        307 => {
            return Some(308);
        }
        308 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(309);
        }
        309 => {
            l.v68 = 0_i64;
            l.v69 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v69 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v67 as i64)) | (if (l.v69 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 310 } else { 312 });
        }
        310 => {
            return Some(317);
        }
        311 => {
            return Some(312);
        }
        312 => {
            l.v70 = (l.v68.wrapping_add(98_i64));
            return Some(if (l.v70 != 0_i64) { 313 } else { 318 });
        }
        313 => {
            return Some(if (_InterlockedIncrement64(&[l.v70]) > 0_i64) { 314 } else { 316 });
        }
        314 => {
            l.v71 = ((l.v68.wrapping_add(49_i64)) as i128);
            return Some(319);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            let _ = BUG(&[]);
            return Some(318);
        }
        318 => {
            l.v71 = (0_i64 as i128);
            return Some(319);
        }
        319 => {
            l.v99 = ((l.v71 as i64) as i128);
            l.memptr = 0_i64;
            l.v76 = (posix_memalign(&[l.memptr, 0_i64, 0_i64]) as i32);
            l.v77 = 0_i64;
            l.v78 = l.memptr;
            return Some(if ((l.v76 as i64) == 0_i64) { 320 } else { 321 });
        }
        _ => None,
    }
}

// split-helper 9/9 | addr=0x6198a0 | source=crates/kr-data/src/settings.rs:752 | blocks=320..334
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6198a0_part8(l: &mut Locals6198A0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e7af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v77 = l.memptr;
            return Some(321);
        }
        321 => {
            return Some(if (l.v77 == 0_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(308);
        }
        323 => {
            return Some(324);
        }
        324 => {
            let _ = (l.memptr, 204_i64);
            let _ = ((l.v78.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(4_i64)), l.v68);
            let _ = ((l.v78.wrapping_add(5_i64)), l.v66);
            let _ = ((l.v78.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(7_i64)), 1_i64);
            let _ = ((l.v78.wrapping_add(8_i64)), l.v39);
            let _ = ((l.v78.wrapping_add(9_i64)), 1_i64);
            let _ = ((l.v78.wrapping_add(10_i64)), l.v64);
            let _ = ((l.v78.wrapping_add(120_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(18_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(10_i64)), (l.v99 as i64));
            l.v79 = sub_5e7af0(&[(0_i64.wrapping_add(62_i64)), 0_i64]);
            l.memptr = l.v66;
            l.v80 = (l.v68.wrapping_add(96_i64));
            return Some(if (l.v80 != 0_i64) { 325 } else { 326 });
        }
        325 => {
            let _ = ({ let _ = (0_i64.wrapping_add((((((l.v68.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(326);
        }
        326 => {
            return Some(if (l.v79 != 0_i64) { 327 } else { 328 });
        }
        327 => {
            let _ = sub_19d2530(&[(0_i64.wrapping_add(16_i64)), 0_i64, 0_i64]);
            return Some(328);
        }
        328 => {
            return Some(329);
        }
        329 => {
            l.result = _InterlockedCompareExchange64(&[l.v77, 132_i64, 204_i64]);
            return Some(if (l.result != 204_i64) { 330 } else { 332 });
        }
        330 => {
            l._ret = 0_i64;
            return None;
        }
        331 => {
            return Some(332);
        }
        332 => {
            l._ret = l.result;
            return None;
        }
        333 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6198a0 | size=3755B | source=crates/kr-data/src/settings.rs:752
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:752 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_6198a0(mut a1: i64) -> i64 {
    let mut l = Locals6198A0 {
        a1,
        data_ptr: 0_u64,
        length: 0_i64,
        memptr: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        result: 0_i64,
        s1: 0_i64,
        si128: 0_i128,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v105: 0_i64,
        v106: 0_u64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i32,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v12: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v14: 0_i128,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u64,
        v2: 0_i64,
        v20: 0_u64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i128,
        v25: 0_i128,
        v26: 0_u64,
        v27: 0_i128,
        v29: 0_i32,
        v3: 0_i64,
        v30: 0_u32,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u64,
        v35: 0_u64,
        v37: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_u64,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i64,
        v46: 0_i64,
        v47: 0_u32,
        v48: 0_i64,
        v49: 0_i16,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i32,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0.0_f64,
        v63: false,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: false,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i128,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i32,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i32,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_u64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_u64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_u64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6198a0_part0(&mut l, _pc),
            1 => sub_6198a0_part1(&mut l, _pc),
            2 => sub_6198a0_part2(&mut l, _pc),
            3 => sub_6198a0_part3(&mut l, _pc),
            4 => sub_6198a0_part4(&mut l, _pc),
            5 => sub_6198a0_part5(&mut l, _pc),
            6 => sub_6198a0_part6(&mut l, _pc),
            7 => sub_6198a0_part7(&mut l, _pc),
            8 => sub_6198a0_part8(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=573 | chunks=15
#[allow(dead_code)]
struct Locals798210 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    ptr: i64,
    v10: i64,
    v100: i64,
    v101: i32,
    v102: i64,
    v103: i64,
    v104: i32,
    v11: i64,
    v12: i64,
    v13: u64,
    v14: i64,
    v15: u32,
    v16: u8,
    v17: bool,
    v18: i64,
    v19: f32,
    v20: i64,
    v21: f32,
    v22: i64,
    v23: f32,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: f32,
    v28: i64,
    v29: f32,
    v30: i64,
    v31: f32,
    v32: i64,
    v33: f32,
    v34: i64,
    v35: f32,
    v36: f64,
    v37: i64,
    v38: f32,
    v39: i64,
    v40: f64,
    v41: f64,
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: u64,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: i64,
    v50: f64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: u64,
    v55: f32,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: u64,
    v60: u64,
    v61: u64,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: i64,
    v66: u64,
    v67: u64,
    v68: i64,
    v69: i64,
    v70: u64,
    v71: u64,
    v72: u64,
    v73: i64,
    v74: i64,
    v75: u64,
    v76: i64,
    v77: i8,
    v78: i8,
    v79: i8,
    v8: i64,
    v80: u8,
    v81: f32,
    v82: f32,
    v83: f32,
    v84: f32,
    v85: u32,
    v86: f64,
    v87: f32,
    v89: i64,
    v9: i64,
    v90: f64,
    v91: i64,
    v92: i32,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i32,
    v99: i64,
}

// split-helper 1/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part0(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_799ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b042e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v5 = l.a3;
            l.v8 = (l.a1.wrapping_add(3_i64));
            l.v9 = sub_a4a440(&[(0_i64.wrapping_add(3_i64)), l.a2, l.a3]);
            return Some(if (l.v9 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v10 = l.v9;
            return Some(if (l.v9 >= (l.a1.wrapping_add(14_i64))) { 4 } else { 5 });
        }
        4 => {
            let _ = sub_172658(&[0_i64, (0_i64.wrapping_add(14_i64)), 0_i64]);
            return Some(5);
        }
        5 => {
            l.v11 = l.v89;
            let _ = sub_799ec0(&[0_i64, ((0_i64.wrapping_add(13_i64)).wrapping_add((32_i64.wrapping_mul(l.v10))))]);
            l.v12 = sub_a4a440(&[0_i64, l.a2, 0_i64]);
            return Some(if (l.v12 != 0_i64) { 6 } else { 9 });
        }
        6 => {
            l.v13 = ((l.a1.wrapping_add(17_i64)) as u64);
            return Some(if (l.v12 >= (l.v13 as i64)) { 7 } else { 8 });
        }
        7 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(8);
        }
        8 => {
            l.v11 = ((l.a1.wrapping_add(16_i64)).wrapping_add((32_i64.wrapping_mul(l.v12))));
            return Some(9);
        }
        9 => {
            let _ = sub_799ec0(&[0_i64, 0_i64]);
            l.v14 = l.a4;
            l.v15 = (l.v89 as u32);
            l.v16 = (4_i64 as u8);
            return Some(if (l.v89 >= 6_i64) { 10 } else { 11 });
        }
        10 => {
            l.v16 = ((l.v89.wrapping_sub(6_i64)) as u8);
            return Some(11);
        }
        11 => {
            l.v80 = ((l.v16 as i64) as u8);
            l.v92 = ((l.v16 as i64) as i32);
            return Some(match (l.v16 as i64) {
                3_i64 => 13, /* unrecovered variant at 0x798210 */
                2_i64 => 17, /* unrecovered variant at 0x798210 */
                1_i64 => 22, /* unrecovered variant at 0x798210 */
                _ => 24, /* unrecovered default arm at 0x798210 */
            });
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v91);
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), 2_i64);
            let _ = sub_b042e0(&[0_i64, l.a2, 0_i64, 0_i64]);
            l.v86 = (sub_a32e70(&[0_i64]) as f64);
            return Some(14);
        }
        14 => {
            l.v17 = ((if ((l.v91.wrapping_add(1_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(15);
        }
        15 => {
            l.v15 = ((((((l.v15 as i64) >> 8) << 8) | (((if (l.v17 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as u8) as i64))) as u32);
            return Some(49);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.v90 as i64));
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = sub_b042e0(&[0_i64, l.a2, 0_i64, 0_i64]);
            l.v86 = (sub_a32e70(&[0_i64]) as f64);
            return Some(if ((l.v90 as i64) != ((0.0_f64).to_bits() as i64)) { 18 } else { 20 });
        }
        18 => {
            l.v15 = ((((((l.v15 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u32);
            return Some(49);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(28);
        }
        21 => {
            return Some(22);
        }
        22 => {
            let _ = ((((((l.ptr.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), ((((l.v89 as u64) >> 8) as u8) as i64));
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), 1_i64);
            let _ = sub_b042e0(&[0_i64, l.a2, 0_i64, 0_i64]);
            l.v86 = (sub_a32e70(&[0_i64]) as f64);
            l.v15 = (((((l.v89 as u64) >> 8) as u8) as i64) as u32);
            return Some(49);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(26);
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), 2_i64);
            let _ = sub_b042e0(&[0_i64, l.a2, 0_i64, 0_i64]);
            l.v86 = (sub_a32e70(&[0_i64]) as f64);
            return Some(if ((l.v80 as i64) == 0_i64) { 27 } else { 30 });
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v15 = (0_i64 as u32);
            return Some(49);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(match (l.v15 as i64) {
                0_i64 => 32, /* unrecovered variant at 0x798210 */
                1_i64 => 34, /* unrecovered variant at 0x798210 */
                2_i64 => 36, /* unrecovered variant at 0x798210 */
                3_i64 => 44, /* unrecovered variant at 0x798210 */
                _ => 46, /* unrecovered default arm at 0x798210 */
            });
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(28);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v15 = (((((l.v89 as u64) >> 8) as u8) as i64) as u32);
            return Some(48);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if ((l.v90 as i64) == ((0.0_f64).to_bits() as i64)) { 37 } else { 38 });
        }
        37 => {
            l.v42 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v91.wrapping_add(0_i64)), 0_i64]), 0_i64]) as i128);
            l.v36 = (((_mm_unpackhi_pd(&[(l.v42 as i64), (l.v42 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v42 as i64).wrapping_add(0_i64)))) as f64);
            return Some(42);
        }
        38 => {
            return Some(if ((((l.v90 as i64) as u32) as i64) == 1_i64) { 39 } else { 40 });
        }
        39 => {
            l.v36 = ((((l.v91.wrapping_add(0_i64)) as i32) as i64) as f64);
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 2/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part1(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_9c7910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v36 = (l.v91 as f64);
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v17 = ((if ((l.v36 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(15);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(14);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v15 = ((((((l.v15 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u32);
            return Some(48);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v85 = ((l.v15 as i64) as u32);
            return Some(match l.v5 {
                0_i64 => 51, /* unrecovered variant at 0x798210 */
                _ => 141, /* unrecovered default arm at 0x798210 */
            });
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 52 } else { 55 });
        }
        52 => {
            l.v18 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v18 != 0_i64) { 53 } else { 54 });
        }
        53 => {
            l.v19 = ((l.v86 as i64) as f32);
            let _ = sub_9c7910(&[0_i64, 0_i64, 0_i64]);
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(143);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 58 } else { 64 });
        }
        58 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 59 } else { 62 });
        }
        59 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = ((l.v14.wrapping_add(7276_i64)), fmin(&[fmax(&[(l.v86 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]));
            return Some(61);
        }
        61 => {
            return Some(63);
        }
        62 => {
            let _ = (((l.a4.wrapping_add(1_i64)).wrapping_add(32_i64)), sub_a32e70(&[0_i64]));
            return Some(63);
        }
        63 => {
            return Some(65);
        }
        64 => {
            let _ = (((l.a4.wrapping_add(1_i64)).wrapping_add(44_i64)), (l.v15 as i64));
            return Some(65);
        }
        65 => {
            return Some(143);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(if (l.a2 == 7308626878877034869_i64) { 68 } else { 71 });
        }
        68 => {
            l.v20 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v20 != 0_i64) { 69 } else { 70 });
        }
        69 => {
            l.v21 = ((l.v86 as i64) as f32);
            let _ = sub_9c7910(&[0_i64, 0_i64, 0_i64]);
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(143);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = (((l.a4.wrapping_add(1_i64)).wrapping_add(45_i64)), (l.v15 as i64));
            return Some(75);
        }
        75 => {
            return Some(143);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 78 } else { 92 });
        }
        78 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 79 } else { 88 });
        }
        79 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 80 } else { 83 });
        }
        _ => None,
    }
}

// split-helper 3/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part2(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_9c7910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a547d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = (((l.a4.wrapping_add(1_i64)).wrapping_add(24_i64)), (l.v86 as i64));
            return Some(82);
        }
        82 => {
            return Some(87);
        }
        83 => {
            l.v39 = (l.a4.wrapping_add(1_i64));
            l.v40 = (sub_a32e70(&[0_i64]) as f64);
            return Some(if (l.v39 != 0_i64) { 84 } else { 85 });
        }
        84 => {
            l.v41 = ((l.v39.wrapping_add(8_i64)) as f64);
            return Some(86);
        }
        85 => {
            l.v41 = (fmax(&[(l.v40 as i64), ((0.0_f64).to_bits() as i64)]) as f64);
            return Some(86);
        }
        86 => {
            let _ = ((l.v39.wrapping_add(16_i64)), (l.v41 as i64));
            return Some(87);
        }
        87 => {
            return Some(91);
        }
        88 => {
            l.v37 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v37 != 0_i64) { 89 } else { 90 });
        }
        89 => {
            l.v38 = ((l.v86 as i64) as f32);
            let _ = sub_9c7910(&[0_i64, 0_i64, 0_i64]);
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(95);
        }
        92 => {
            l.v34 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v34 != 0_i64) { 93 } else { 94 });
        }
        93 => {
            l.v35 = ((l.v86 as i64) as f32);
            let _ = sub_9c7910(&[0_i64, 0_i64, 0_i64]);
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(143);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 98 } else { 103 });
        }
        98 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 99 } else { 102 });
        }
        99 => {
            l.v22 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v22 != 0_i64) { 100 } else { 101 });
        }
        100 => {
            l.v23 = ((l.v86 as i64) as f32);
            let _ = sub_9c7910(&[0_i64, 0_i64, 0_i64]);
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(106);
        }
        103 => {
            l.v28 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v28 != 0_i64) { 104 } else { 105 });
        }
        104 => {
            l.v29 = ((l.v86 as i64) as f32);
            let _ = sub_9c7910(&[0_i64, 0_i64, 0_i64]);
            return Some(105);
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
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 109 } else { 112 });
        }
        109 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = (((l.a4.wrapping_add(1_i64)).wrapping_add(46_i64)), (l.v15 as i64));
            return Some(111);
        }
        111 => {
            return Some(115);
        }
        112 => {
            l.v30 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v30 != 0_i64) { 113 } else { 114 });
        }
        113 => {
            l.v31 = ((l.v86 as i64) as f32);
            let _ = sub_9c7910(&[0_i64, 0_i64, 0_i64]);
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(143);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 118 } else { 130 });
        }
        118 => {
            return Some(if (((if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) & (l.v15 as i64)) != 0_i64) { 119 } else { 129 });
        }
        119 => {
            let _ = sub_a547d0(&[]);
            l.v24 = ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) as u64);
            return Some(if (0_i64 == 3_i64) { 120 } else { 125 });
        }
        _ => None,
    }
}

// split-helper 4/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part3(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c7910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4aaf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.v24 as i64) == 18_i64) { 121 } else { 122 });
        }
        121 => {
            let _ = sub_1a1100(&[0_i64]);
            return Some(122);
        }
        122 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v25 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_b4aaf0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 123 } else { 124 });
        }
        123 => {
            let _ = free(&[0_i64]);
            return Some(124);
        }
        124 => {
            return Some(128);
        }
        125 => {
            return Some(if ((l.v24 as i64) == 18_i64) { 126 } else { 127 });
        }
        126 => {
            let _ = sub_1a1100(&[0_i64]);
            return Some(127);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(133);
        }
        130 => {
            l.v32 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v32 != 0_i64) { 131 } else { 132 });
        }
        131 => {
            l.v33 = ((l.v86 as i64) as f32);
            let _ = sub_9c7910(&[0_i64, 0_i64, 0_i64]);
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(143);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 136 } else { 139 });
        }
        136 => {
            l.v26 = (l.a4.wrapping_add(3_i64));
            return Some(if (l.v26 != 0_i64) { 137 } else { 138 });
        }
        137 => {
            l.v27 = ((l.v86 as i64) as f32);
            let _ = sub_9c7910(&[0_i64, 0_i64, 0_i64]);
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(143);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(143);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v43 = sub_a4a440(&[(0_i64.wrapping_add(3_i64)), l.a2, 0_i64]);
            return Some(if (l.v43 != 0_i64) { 144 } else { 325 });
        }
        144 => {
            l.v49 = (l.v43 as u64);
            l.v46 = ((l.a1.wrapping_add(2_i64)) as u64);
            return Some(if (l.v43 >= (l.v46 as i64)) { 145 } else { 146 });
        }
        145 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(146);
        }
        146 => {
            l.v45 = (504_i64.wrapping_mul((l.v49 as i64)));
            l.v50 = (((l.a1.wrapping_add(1_i64)).wrapping_add(((504_i64.wrapping_mul((l.v49 as i64))).wrapping_add(472_i64)))) as f64);
            l.v51 = (l.a4.wrapping_add(2_i64));
            return Some(if ((l.v50 as i64) >= ((0.0_f64).to_bits() as i64)) { 147 } else { 324 });
        }
        147 => {
            return Some(if (l.v51 == 0_i64) { 148 } else { 150 });
        }
        148 => {
            return Some(261);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v52 = 0_i64;
            return Some(if ((l.v50 as i64) >= ((0.0_f64).to_bits() as i64)) { 151 } else { 152 });
        }
        151 => {
            l.v52 = (l.v50 as i64);
            return Some(152);
        }
        152 => {
            l.v53 = -1_i64;
            return Some(if ((l.v50 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 153 } else { 154 });
        }
        153 => {
            l.v53 = l.v52;
            return Some(154);
        }
        154 => {
            l.v54 = ((l.v53.wrapping_add(1_i64)) as u64);
            l.v55 = ((l.v86 as i64) as f32);
            l.v87 = ((l.v55 as i64) as f32);
            l.v44 = l.v5;
            return Some(155);
        }
        155 => {
            return Some(if (sub_352d40(&[0_i64, l.a2, 0_i64]) == 1_i64) { 156 } else { 163 });
        }
        156 => {
            return Some(if ((l.v44.wrapping_add(l.a2)) == 95_i64) { 157 } else { 159 });
        }
        157 => {
            l.v5 = l.v44;
            return Some(163);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(if (l.v44 > l.v5) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part4(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_79a230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(163);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(155);
        }
        163 => {
            return Some(match l.v5 {
                0_i64 => 165, /* unrecovered variant at 0x798210 */
                _ => 321, /* unrecovered default arm at 0x798210 */
            });
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 166 } else { 168 });
        }
        166 => {
            let _ = sub_79a230(&[(0_i64.wrapping_add(4064_i64)), (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(261);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(261);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v56 = (l.v51.wrapping_add(4040_i64));
            return Some(260);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 174 } else { 215 });
        }
        174 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 175 } else { 183 });
        }
        175 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 176 } else { 180 });
        }
        176 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 177 } else { 179 });
        }
        177 => {
            return Some(261);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v56 = (l.v51.wrapping_add(4112_i64));
            return Some(181);
        }
        180 => {
            l.v56 = (l.v51.wrapping_add(3920_i64));
            return Some(181);
        }
        181 => {
            return Some(260);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v59 = ((l.v51.wrapping_add(4032_i64)) as u64);
            return Some(if ((l.v59 as i64) > (l.v54 as i64)) { 184 } else { 190 });
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(if ((l.v54 as i64) < (l.v59 as i64)) { 186 } else { 188 });
        }
        186 => {
            l.v65 = (l.v51.wrapping_add(4024_i64));
            return Some(247);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            let _ = sub_172658(&[(0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(190);
        }
        190 => {
            l.v71 = ((l.v53.wrapping_add(2_i64)) as u64);
            l.v72 = ((l.v53.wrapping_add((2_i64.wrapping_sub((l.v59 as i64))))) as u64);
            return Some(if ((l.v53.wrapping_add(2_i64)) <= (l.v59 as i64)) { 191 } else { 194 });
        }
        191 => {
            return Some(192);
        }
        192 => {
            let _ = ((l.v51.wrapping_add(4032_i64)), (l.v71 as i64));
            l.v59 = ((l.v71 as i64) as u64);
            return Some(185);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v73 = (l.v51.wrapping_add(4032_i64));
            return Some(if ((l.v72 as i64) > ((l.v51.wrapping_add(4016_i64)).wrapping_sub((l.v59 as i64)))) { 195 } else { 209 });
        }
        195 => {
            let _ = sub_18ae00(&[(0_i64.wrapping_add(4016_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v51.wrapping_add(4032_i64))]); 0_i64 }), (0_i64.wrapping_add((2_i64.wrapping_sub((l.v59 as i64))))), 0_i64, 0_i64]);
            l.v73 = (l.v51.wrapping_add(4032_i64));
            l.v47 = (l.v51.wrapping_add(4024_i64));
            l.v74 = (l.v47.wrapping_add((4_i64.wrapping_mul(l.v73))));
            return Some(if ((l.v72 as i64) >= 2_i64) { 196 } else { 208 });
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v46 = (((l.v53.wrapping_sub((l.v59 as i64))).wrapping_add(1_i64)) as u64);
            l.v44 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v46 as i64) < 8_i64) { 198 } else { 200 });
        }
        198 => {
            return Some(204);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part5(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v75 = (((l.v46 as i64) & -8_i64) as u64);
            l.v74 = (l.v74 as i64).wrapping_add(((l.v46 as i64) & -8_i64));
            l.v44 = (((l.v46 as i64) & -8_i64).wrapping_add(1_i64));
            l.v47 = (l.v47 as i64).wrapping_add(((4_i64.wrapping_mul(l.v73)).wrapping_add(16_i64)));
            l.v48 = 0_i64;
            return Some(201);
        }
        201 => {
            let _ = ((l.v47.wrapping_add(((4_i64.wrapping_mul(l.v48)).wrapping_sub(16_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((4_i64.wrapping_mul(l.v48)))), 0_i64);
            l.v48 = (l.v48 as i64).wrapping_add(8_i64);
            return Some(if ((l.v75 as i64) != l.v48) { 201 } else { 202 });
        }
        202 => {
            return Some(if ((l.v46 as i64) != (l.v75 as i64)) { 203 } else { 207 });
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v44 = (l.v44.wrapping_add(((l.v59 as i64).wrapping_sub((l.v53.wrapping_sub(2_i64))))));
            return Some(205);
        }
        205 => {
            let _ = (0_i64, 2143289344_i64);
            l.v44 = (l.v44 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v44 != 0_i64) { 205 } else { 206 });
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v73 = ((l.v72 as i64).wrapping_add((l.v73.wrapping_sub(1_i64))));
            return Some(208);
        }
        208 => {
            return Some(213);
        }
        209 => {
            l.v47 = (l.v51.wrapping_add(4024_i64));
            l.v74 = (l.v47.wrapping_add((4_i64.wrapping_mul((l.v59 as i64)))));
            return Some(if ((l.v72 as i64) >= 2_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(197);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            let _ = (l.v74, 2143289344_i64);
            l.v71 = ((l.v73.wrapping_add(1_i64)) as u64);
            return Some(192);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v59 = ((l.v51.wrapping_add(4008_i64)) as u64);
            return Some(if ((l.v59 as i64) > (l.v54 as i64)) { 216 } else { 218 });
        }
        216 => {
            return Some(243);
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v66 = ((l.v53.wrapping_add(2_i64)) as u64);
            l.v67 = ((l.v53.wrapping_add((2_i64.wrapping_sub((l.v59 as i64))))) as u64);
            return Some(if ((l.v53.wrapping_add(2_i64)) <= (l.v59 as i64)) { 219 } else { 221 });
        }
        219 => {
            return Some(242);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v68 = (l.v51.wrapping_add(4008_i64));
            return Some(if ((l.v67 as i64) > ((l.v51.wrapping_add(3992_i64)).wrapping_sub((l.v59 as i64)))) { 222 } else { 226 });
        }
        222 => {
            let _ = sub_18ae00(&[(0_i64.wrapping_add(3992_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v51.wrapping_add(4008_i64))]); 0_i64 }), (0_i64.wrapping_add((2_i64.wrapping_sub((l.v59 as i64))))), 0_i64, 0_i64]);
            l.v68 = (l.v51.wrapping_add(4008_i64));
            l.v47 = (l.v51.wrapping_add(4000_i64));
            l.v69 = (l.v47.wrapping_add((4_i64.wrapping_mul(l.v68))));
            return Some(if ((l.v67 as i64) < 2_i64) { 223 } else { 225 });
        }
        223 => {
            return Some(241);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(230);
        }
        226 => {
            l.v47 = (l.v51.wrapping_add(4000_i64));
            l.v69 = (l.v47.wrapping_add((4_i64.wrapping_mul((l.v59 as i64)))));
            return Some(if ((l.v67 as i64) < 2_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(241);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v46 = (((l.v53.wrapping_sub((l.v59 as i64))).wrapping_add(1_i64)) as u64);
            l.v44 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v46 as i64) < 8_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(237);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v70 = (((l.v46 as i64) & -8_i64) as u64);
            l.v69 = (l.v69 as i64).wrapping_add(((l.v46 as i64) & -8_i64));
            l.v44 = (((l.v46 as i64) & -8_i64).wrapping_add(1_i64));
            l.v47 = (l.v47 as i64).wrapping_add(((4_i64.wrapping_mul(l.v68)).wrapping_add(16_i64)));
            l.v48 = 0_i64;
            return Some(234);
        }
        234 => {
            let _ = ((l.v47.wrapping_add(((4_i64.wrapping_mul(l.v48)).wrapping_sub(16_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((4_i64.wrapping_mul(l.v48)))), 0_i64);
            l.v48 = (l.v48 as i64).wrapping_add(8_i64);
            return Some(if ((l.v70 as i64) != l.v48) { 234 } else { 235 });
        }
        235 => {
            return Some(if ((l.v46 as i64) != (l.v70 as i64)) { 236 } else { 240 });
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v44 = (l.v44.wrapping_add(((l.v59 as i64).wrapping_sub((l.v53.wrapping_sub(2_i64))))));
            return Some(238);
        }
        238 => {
            let _ = (0_i64, 2143289344_i64);
            l.v44 = (l.v44 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v44 != 0_i64) { 238 } else { 239 });
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part6(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_79a0e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v68 = ((l.v67 as i64).wrapping_add((l.v68.wrapping_sub(1_i64))));
            return Some(241);
        }
        241 => {
            let _ = (l.v69, 2143289344_i64);
            l.v66 = ((l.v68.wrapping_add(1_i64)) as u64);
            return Some(242);
        }
        242 => {
            let _ = ((l.v51.wrapping_add(4008_i64)), (l.v66 as i64));
            l.v59 = ((l.v66 as i64) as u64);
            return Some(243);
        }
        243 => {
            return Some(if ((l.v54 as i64) >= (l.v59 as i64)) { 244 } else { 246 });
        }
        244 => {
            return Some(189);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v65 = (l.v51.wrapping_add(4000_i64));
            return Some(247);
        }
        247 => {
            let _ = ((l.v65.wrapping_add(((4_i64.wrapping_mul(l.v53)).wrapping_add(4_i64)))), (l.v87 as i64));
            return Some(261);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 250 } else { 278 });
        }
        250 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 251 } else { 258 });
        }
        251 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 252 } else { 256 });
        }
        252 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 253 } else { 255 });
        }
        253 => {
            return Some(261);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v56 = (l.v51.wrapping_add(3872_i64));
            return Some(257);
        }
        256 => {
            l.v56 = (l.v51.wrapping_add(3848_i64));
            return Some(257);
        }
        257 => {
            return Some(259);
        }
        258 => {
            l.v56 = (l.v51.wrapping_add(3824_i64));
            return Some(259);
        }
        259 => {
            return Some(260);
        }
        260 => {
            let _ = sub_79a0e0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(261);
        }
        261 => {
            l.v45 = (l.v93.wrapping_sub(6_i64));
            l.v77 = (4_i64 as i8);
            return Some(if (l.v93 >= 6_i64) { 262 } else { 263 });
        }
        262 => {
            l.v77 = ((l.v93.wrapping_sub(6_i64)) as i8);
            return Some(263);
        }
        263 => {
            return Some(if ((l.v77 as i64) >= 3_i64) { 264 } else { 270 });
        }
        264 => {
            return Some(if ((l.v77 as i64) == 3_i64) { 265 } else { 268 });
        }
        265 => {
            return Some(if (l.v94 != 0_i64) { 266 } else { 267 });
        }
        266 => {
            let _ = free(&[0_i64]);
            return Some(267);
        }
        267 => {
            return Some(269);
        }
        268 => {
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(if ((l.v80 as i64) >= 3_i64) { 271 } else { 276 });
        }
        271 => {
            return Some(if ((l.v92 as i64) == 3_i64) { 272 } else { 274 });
        }
        272 => {
            return Some(566);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(571);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return None;
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v59 = ((l.v51.wrapping_add(3984_i64)) as u64);
            return Some(if ((l.v59 as i64) > (l.v54 as i64)) { 279 } else { 281 });
        }
        279 => {
            return Some(306);
        }
        _ => None,
    }
}

// split-helper 8/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part7(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v60 = ((l.v53.wrapping_add(2_i64)) as u64);
            l.v61 = ((l.v53.wrapping_add((2_i64.wrapping_sub((l.v59 as i64))))) as u64);
            return Some(if ((l.v53.wrapping_add(2_i64)) <= (l.v59 as i64)) { 282 } else { 284 });
        }
        282 => {
            return Some(305);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v62 = (l.v51.wrapping_add(3984_i64));
            return Some(if ((l.v61 as i64) > ((l.v51.wrapping_add(3968_i64)).wrapping_sub((l.v59 as i64)))) { 285 } else { 289 });
        }
        285 => {
            let _ = sub_18ae00(&[(0_i64.wrapping_add(3968_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v51.wrapping_add(3984_i64))]); 0_i64 }), (0_i64.wrapping_add((2_i64.wrapping_sub((l.v59 as i64))))), 0_i64, 0_i64]);
            l.v62 = (l.v51.wrapping_add(3984_i64));
            l.v47 = (l.v51.wrapping_add(3976_i64));
            l.v63 = (l.v47.wrapping_add((4_i64.wrapping_mul(l.v62))));
            return Some(if ((l.v61 as i64) < 2_i64) { 286 } else { 288 });
        }
        286 => {
            return Some(304);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(293);
        }
        289 => {
            l.v47 = (l.v51.wrapping_add(3976_i64));
            l.v63 = (l.v47.wrapping_add((4_i64.wrapping_mul((l.v59 as i64)))));
            return Some(if ((l.v61 as i64) < 2_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(304);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v46 = (((l.v53.wrapping_sub((l.v59 as i64))).wrapping_add(1_i64)) as u64);
            l.v44 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v46 as i64) < 8_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(300);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v64 = (((l.v46 as i64) & -8_i64) as u64);
            l.v63 = (l.v63 as i64).wrapping_add(((l.v46 as i64) & -8_i64));
            l.v44 = (((l.v46 as i64) & -8_i64).wrapping_add(1_i64));
            l.v47 = (l.v47 as i64).wrapping_add(((4_i64.wrapping_mul(l.v62)).wrapping_add(16_i64)));
            l.v48 = 0_i64;
            return Some(297);
        }
        297 => {
            let _ = ((l.v47.wrapping_add(((4_i64.wrapping_mul(l.v48)).wrapping_sub(16_i64)))), 0_i64);
            let _ = ((l.v47.wrapping_add((4_i64.wrapping_mul(l.v48)))), 0_i64);
            l.v48 = (l.v48 as i64).wrapping_add(8_i64);
            return Some(if ((l.v64 as i64) != l.v48) { 297 } else { 298 });
        }
        298 => {
            return Some(if ((l.v46 as i64) != (l.v64 as i64)) { 299 } else { 303 });
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v44 = (l.v44.wrapping_add(((l.v59 as i64).wrapping_sub((l.v53.wrapping_sub(2_i64))))));
            return Some(301);
        }
        301 => {
            let _ = (0_i64, 2143289344_i64);
            l.v44 = (l.v44 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v44 != 0_i64) { 301 } else { 302 });
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v62 = ((l.v61 as i64).wrapping_add((l.v62.wrapping_sub(1_i64))));
            return Some(304);
        }
        304 => {
            let _ = (l.v63, 2143289344_i64);
            l.v60 = ((l.v62.wrapping_add(1_i64)) as u64);
            return Some(305);
        }
        305 => {
            let _ = ((l.v51.wrapping_add(3984_i64)), (l.v60 as i64));
            l.v59 = ((l.v60 as i64) as u64);
            return Some(306);
        }
        306 => {
            return Some(if ((l.v54 as i64) >= (l.v59 as i64)) { 307 } else { 309 });
        }
        307 => {
            return Some(189);
        }
        308 => {
            return Some(309);
        }
        309 => {
            l.v65 = (l.v51.wrapping_add(3976_i64));
            return Some(247);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(261);
        }
        313 => {
            return Some(314);
        }
        314 => {
            l.v56 = (l.v51.wrapping_add(3896_i64));
            return Some(260);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 317 } else { 319 });
        }
        317 => {
            return Some(261);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v56 = (l.v51.wrapping_add(3944_i64));
            return Some(260);
        }
        _ => None,
    }
}

// split-helper 9/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part8(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bdb190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(261);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(326);
        }
        325 => {
            l.v51 = (l.a4.wrapping_add(2_i64));
            return Some(326);
        }
        326 => {
            return Some(if (l.v51 == 0_i64) { 327 } else { 329 });
        }
        327 => {
            return Some(261);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(match l.v5 {
                0_i64 => 331, /* unrecovered variant at 0x798210 */
                _ => 550, /* unrecovered default arm at 0x798210 */
            });
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v81 = ((l.v86 as i64) as f32);
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 332 } else { 335 });
        }
        332 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 333 } else { 334 });
        }
        333 => {
            let _ = ((l.v51.wrapping_add(6268_i64)), (l.v81 as i64));
            return Some(334);
        }
        334 => {
            return Some(336);
        }
        335 => {
            let _ = ((l.v51.wrapping_add(6380_i64)), ((l.v81 as i64).wrapping_mul(((3.5999999_f64).to_bits() as i64))));
            return Some(336);
        }
        336 => {
            return Some(552);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 339 } else { 340 });
        }
        339 => {
            let _ = ((l.v51.wrapping_add(6483_i64)), (l.v85 as i64));
            return Some(340);
        }
        340 => {
            return Some(552);
        }
        341 => {
            return Some(342);
        }
        342 => {
            l.v83 = ((l.v86 as i64) as f32);
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 343 } else { 346 });
        }
        343 => {
            return Some(if ((bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) && ((l.v51.wrapping_add(6280_i64)) != (l.v83 as i64))) { 344 } else { 345 });
        }
        344 => {
            let _ = ((l.v51.wrapping_add(6280_i64)), (l.v83 as i64));
            let _ = ((l.v51.wrapping_add(6284_i64)), (l.v83 as i64));
            return Some(345);
        }
        345 => {
            return Some(347);
        }
        346 => {
            let _ = ((l.v51.wrapping_add(6481_i64)), (l.v85 as i64));
            return Some(347);
        }
        347 => {
            return Some(552);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v82 = ((l.v86 as i64) as f32);
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 350 } else { 371 });
        }
        350 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 351 } else { 366 });
        }
        351 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 352 } else { 364 });
        }
        352 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 353 } else { 362 });
        }
        353 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 354 } else { 356 });
        }
        354 => {
            l.v76 = (l.v51.wrapping_add(4040_i64));
            return Some(521);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 357 } else { 361 });
        }
        357 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v57 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_bdb190(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((l.v99.wrapping_add(0_i64)) != 0_i64) { 358 } else { 359 });
        }
        358 => {
            let _ = ((l.v51.wrapping_add(6372_i64)), (l.v101 as i64));
            let _ = ((l.v51.wrapping_add(6364_i64)), l.v100);
            return Some(359);
        }
        359 => {
            return Some(541);
        }
        _ => None,
    }
}

// split-helper 10/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part9(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_79a370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bdb190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(363);
        }
        362 => {
            let _ = sub_79a370(&[(0_i64.wrapping_add(4064_i64)), 0_i64]);
            return Some(363);
        }
        363 => {
            return Some(365);
        }
        364 => {
            l.v45 = fmin(&[fmax(&[(l.v86 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]);
            let _ = ((l.v51.wrapping_add(6336_i64)), l.v45);
            return Some(365);
        }
        365 => {
            return Some(370);
        }
        366 => {
            return Some(if ((l.v85 as i64) != 0_i64) { 367 } else { 368 });
        }
        367 => {
            let _ = ((l.v51.wrapping_add(6477_i64)), 1_i64);
            let _ = ((l.v51.wrapping_add(11487_i64)), 1_i64);
            let _ = ((l.v51.wrapping_add(6474_i64)), 1_i64);
            return Some(369);
        }
        368 => {
            let _ = ((l.v51.wrapping_add(6477_i64)), 0_i64);
            let _ = ((l.v51.wrapping_add(11487_i64)), 0_i64);
            let _ = ((l.v51.wrapping_add(6475_i64)), 1_i64);
            return Some(369);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(372);
        }
        371 => {
            let _ = ((l.v51.wrapping_add(6482_i64)), (l.v85 as i64));
            return Some(372);
        }
        372 => {
            return Some(552);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(if (l.a2 == 7233177184178171763_i64) { 375 } else { 378 });
        }
        375 => {
            let _ = ((l.v51.wrapping_add(6479_i64)), (l.v85 as i64));
            let _ = ((l.v51.wrapping_add(11488_i64)), (l.v85 as i64));
            let _ = ((l.v51.wrapping_add(6475_i64)), 1_i64);
            return Some(if ((l.v51.wrapping_add(6477_i64)) != 0_i64) { 376 } else { 377 });
        }
        376 => {
            let _ = ((l.v51.wrapping_add(6474_i64)), 1_i64);
            return Some(377);
        }
        377 => {
            return Some(391);
        }
        378 => {
            l.v45 = (l.v85 as i64);
            return Some(match l.a2 {
                7453010382033480044_i64 => 380, /* unrecovered variant at 0x798210 */
                7236828615049373036_i64 => 382, /* unrecovered variant at 0x798210 */
                7813538011414622836_i64 => 384, /* unrecovered variant at 0x798210 */
                _ => 388, /* unrecovered default arm at 0x798210 */
            });
        }
        379 => {
            return Some(380);
        }
        380 => {
            l.v45 = fmin(&[fmax(&[(l.v86 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]);
            let _ = ((l.v51.wrapping_add(6356_i64)), l.v45);
            return Some(390);
        }
        381 => {
            return Some(382);
        }
        382 => {
            let _ = ((l.v51.wrapping_add(6504_i64)), (l.v85 as i64));
            return Some(390);
        }
        383 => {
            return Some(384);
        }
        384 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v57 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_bdb190(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((l.v96.wrapping_add(0_i64)) != 0_i64) { 385 } else { 386 });
        }
        385 => {
            let _ = ((l.v51.wrapping_add(6392_i64)), (l.v98 as i64));
            let _ = ((l.v51.wrapping_add(6384_i64)), l.v97);
            return Some(386);
        }
        386 => {
            return Some(541);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(390);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(552);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v82 = ((l.v86 as i64) as f32);
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 394 } else { 418 });
        }
        394 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 395 } else { 397 });
        }
        395 => {
            l.v76 = (l.v51.wrapping_add(3992_i64));
            return Some(521);
        }
        396 => {
            return Some(397);
        }
        397 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 398 } else { 400 });
        }
        398 => {
            l.v76 = (l.v51.wrapping_add(4016_i64));
            return Some(521);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part10(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 401 } else { 403 });
        }
        401 => {
            l.v76 = (l.v51.wrapping_add(3920_i64));
            return Some(521);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 404 } else { 406 });
        }
        404 => {
            l.v76 = (l.v51.wrapping_add(4112_i64));
            return Some(521);
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 407 } else { 416 });
        }
        407 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 408 } else { 414 });
        }
        408 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 409 } else { 412 });
        }
        409 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 410 } else { 411 });
        }
        410 => {
            let _ = ((l.v51.wrapping_add(9720_i64)), (l.v85 as i64));
            return Some(411);
        }
        411 => {
            return Some(413);
        }
        412 => {
            let _ = ((l.v51.wrapping_add(2000_i64)), (l.v82 as i64));
            return Some(413);
        }
        413 => {
            return Some(415);
        }
        414 => {
            let _ = ((l.v51.wrapping_add(6490_i64)), (l.v85 as i64));
            return Some(415);
        }
        415 => {
            return Some(417);
        }
        416 => {
            let _ = ((l.v51.wrapping_add(6478_i64)), (l.v85 as i64));
            return Some(417);
        }
        417 => {
            return Some(419);
        }
        418 => {
            let _ = ((l.v51.wrapping_add(6501_i64)), (l.v85 as i64));
            return Some(419);
        }
        419 => {
            return Some(552);
        }
        420 => {
            return Some(421);
        }
        421 => {
            l.v82 = ((l.v86 as i64) as f32);
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 422 } else { 455 });
        }
        422 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 423 } else { 453 });
        }
        423 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 424 } else { 451 });
        }
        424 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 425 } else { 449 });
        }
        425 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 426 } else { 447 });
        }
        426 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 427 } else { 429 });
        }
        427 => {
            l.v76 = (l.v51.wrapping_add(3968_i64));
            return Some(521);
        }
        428 => {
            return Some(429);
        }
        429 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 430 } else { 432 });
        }
        430 => {
            l.v76 = (l.v51.wrapping_add(3824_i64));
            return Some(521);
        }
        431 => {
            return Some(432);
        }
        432 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 433 } else { 435 });
        }
        433 => {
            l.v76 = (l.v51.wrapping_add(3848_i64));
            return Some(521);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 436 } else { 438 });
        }
        436 => {
            l.v76 = (l.v51.wrapping_add(3872_i64));
            return Some(521);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 439 } else { 445 });
        }
        439 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 440 } else { 443 });
        }
        _ => None,
    }
}

// split-helper 12/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part11(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_c4b690 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 441 } else { 442 });
        }
        441 => {
            let _ = ((l.v51.wrapping_add(9726_i64)), (l.v85 as i64));
            return Some(442);
        }
        442 => {
            return Some(444);
        }
        443 => {
            let _ = ((l.v51.wrapping_add(9721_i64)), (l.v85 as i64));
            return Some(444);
        }
        444 => {
            return Some(446);
        }
        445 => {
            let _ = ((l.v51.wrapping_add(2004_i64)), ((l.v82 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(446);
        }
        446 => {
            return Some(448);
        }
        447 => {
            let _ = ((l.v51.wrapping_add(6484_i64)), (l.v85 as i64));
            return Some(448);
        }
        448 => {
            return Some(450);
        }
        449 => {
            let _ = ((l.v51.wrapping_add(6502_i64)), (l.v85 as i64));
            return Some(450);
        }
        450 => {
            return Some(452);
        }
        451 => {
            l.v45 = fmin(&[fmax(&[(l.v86 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]);
            let _ = ((l.v51.wrapping_add(6360_i64)), l.v45);
            return Some(452);
        }
        452 => {
            return Some(454);
        }
        453 => {
            let _ = ((l.v51.wrapping_add(6292_i64)), ((l.v82 as i64).wrapping_mul(((60.0_f64).to_bits() as i64))));
            return Some(454);
        }
        454 => {
            return Some(456);
        }
        455 => {
            let _ = sub_c4b690(&[0_i64, 0_i64]);
            return Some(456);
        }
        456 => {
            return Some(552);
        }
        457 => {
            return Some(458);
        }
        458 => {
            l.v82 = ((l.v86 as i64) as f32);
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 459 } else { 489 });
        }
        459 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 460 } else { 487 });
        }
        460 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 461 } else { 485 });
        }
        461 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 462 } else { 483 });
        }
        462 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 463 } else { 481 });
        }
        463 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 464 } else { 466 });
        }
        464 => {
            l.v76 = (l.v51.wrapping_add(3896_i64));
            return Some(521);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 467 } else { 479 });
        }
        467 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 468 } else { 477 });
        }
        468 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 469 } else { 475 });
        }
        469 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 470 } else { 473 });
        }
        470 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 471 } else { 472 });
        }
        471 => {
            let _ = ((l.v51.wrapping_add(6376_i64)), (l.v82 as i64));
            return Some(472);
        }
        472 => {
            return Some(474);
        }
        473 => {
            let _ = ((l.v51.wrapping_add(6491_i64)), (l.v85 as i64));
            return Some(474);
        }
        474 => {
            return Some(476);
        }
        475 => {
            let _ = ((l.v51.wrapping_add(9724_i64)), (l.v85 as i64));
            return Some(476);
        }
        476 => {
            return Some(478);
        }
        477 => {
            let _ = ((l.v51.wrapping_add(9725_i64)), (l.v85 as i64));
            return Some(478);
        }
        478 => {
            return Some(480);
        }
        479 => {
            let _ = ((l.v51.wrapping_add(2008_i64)), ((l.v82 as i64).wrapping_mul(((100.0_f64).to_bits() as i64))));
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part12(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c35a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(482);
        }
        481 => {
            let _ = ((l.v51.wrapping_add(6488_i64)), (l.v85 as i64));
            return Some(482);
        }
        482 => {
            return Some(484);
        }
        483 => {
            let _ = ((l.v51.wrapping_add(6486_i64)), (l.v85 as i64));
            let _ = ((l.v51.wrapping_add(6424_i64)), 0_i64);
            return Some(484);
        }
        484 => {
            return Some(486);
        }
        485 => {
            let _ = ((l.v51.wrapping_add(6487_i64)), (l.v85 as i64));
            return Some(486);
        }
        486 => {
            return Some(488);
        }
        487 => {
            let _ = ((l.v51.wrapping_add(6480_i64)), (l.v85 as i64));
            return Some(488);
        }
        488 => {
            return Some(492);
        }
        489 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            return Some(if ((l.v51.wrapping_add(4136_i64)) != 0_i64) { 490 } else { 491 });
        }
        490 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v51.wrapping_add(4144_i64))]); 0_i64 })]);
            return Some(491);
        }
        491 => {
            let _ = qmemcpy(&[(l.v51.wrapping_add(4136_i64)), l.ptr, 24_i64]);
            return Some(492);
        }
        492 => {
            return Some(552);
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v84 = ((l.v86 as i64) as f32);
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 495 } else { 504 });
        }
        495 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 496 } else { 502 });
        }
        496 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 497 } else { 500 });
        }
        497 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 498 } else { 499 });
        }
        498 => {
            let _ = ((l.v51.wrapping_add(2116_i64)), ((l.v84 as i64).wrapping_mul(((10.0_f64).to_bits() as i64))));
            return Some(499);
        }
        499 => {
            return Some(501);
        }
        500 => {
            let _ = ((l.v51.wrapping_add(6460_i64)), (l.v84 as i64));
            return Some(501);
        }
        501 => {
            return Some(503);
        }
        502 => {
            let _ = ((l.v51.wrapping_add(6489_i64)), (l.v85 as i64));
            return Some(503);
        }
        503 => {
            return Some(505);
        }
        504 => {
            let _ = sub_c35a60(&[0_i64, ({ let _ = (0_i64, [fmax(&[(l.v86 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]); 0_i64 })]);
            return Some(505);
        }
        505 => {
            return Some(552);
        }
        506 => {
            return Some(507);
        }
        507 => {
            l.v82 = ((l.v86 as i64) as f32);
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 508 } else { 520 });
        }
        508 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 509 } else { 518 });
        }
        509 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 510 } else { 516 });
        }
        510 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 511 } else { 514 });
        }
        511 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 512 } else { 513 });
        }
        512 => {
            let _ = ((l.v51.wrapping_add(9722_i64)), (l.v85 as i64));
            return Some(513);
        }
        513 => {
            return Some(515);
        }
        514 => {
            let _ = ((l.v51.wrapping_add(9723_i64)), (l.v85 as i64));
            return Some(515);
        }
        515 => {
            return Some(517);
        }
        516 => {
            let _ = ((l.v51.wrapping_add(9704_i64)), (l.v82 as i64));
            return Some(517);
        }
        517 => {
            return Some(519);
        }
        518 => {
            let _ = ((l.v51.wrapping_add(2120_i64)), ((l.v82 as i64).wrapping_mul(((10.0_f64).to_bits() as i64))));
            return Some(519);
        }
        519 => {
            return Some(522);
        }
        _ => None,
    }
}

// split-helper 14/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part13(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_79a320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bdb190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c55620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c560b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v76 = (l.v51.wrapping_add(3944_i64));
            return Some(521);
        }
        521 => {
            let _ = sub_79a320(&[0_i64, 0_i64]);
            return Some(522);
        }
        522 => {
            return Some(552);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 525 } else { 534 });
        }
        525 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 526 } else { 532 });
        }
        526 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 527 } else { 530 });
        }
        527 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 528 } else { 529 });
        }
        528 => {
            let _ = ((l.v51.wrapping_add(6498_i64)), (l.v85 as i64));
            return Some(529);
        }
        529 => {
            return Some(531);
        }
        530 => {
            let _ = ((l.v51.wrapping_add(6503_i64)), (l.v85 as i64));
            return Some(531);
        }
        531 => {
            return Some(533);
        }
        532 => {
            let _ = sub_c55620(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_c55620(&[0_i64, 0_i64, 0_i64]);
            return Some(533);
        }
        533 => {
            return Some(535);
        }
        534 => {
            let _ = sub_c560b0(&[0_i64, 0_i64]);
            return Some(535);
        }
        535 => {
            return Some(552);
        }
        536 => {
            return Some(537);
        }
        537 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 538 } else { 544 });
        }
        538 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v57 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_bdb190(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (((l.v102.wrapping_add(0_i64)) != 0_i64) && ((l.v51.wrapping_add(9600_i64)) != 0_i64)) { 539 } else { 540 });
        }
        539 => {
            l.v58 = (l.v51.wrapping_add(9592_i64));
            let _ = ((l.v58.wrapping_add(1320_i64)), (l.v104 as i64));
            l.v45 = l.v103;
            let _ = ((l.v58.wrapping_add(1312_i64)), l.v103);
            return Some(540);
        }
        540 => {
            return Some(541);
        }
        541 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 542 } else { 543 });
        }
        542 => {
            let _ = free(&[0_i64]);
            return Some(543);
        }
        543 => {
            return Some(544);
        }
        544 => {
            return Some(552);
        }
        545 => {
            return Some(546);
        }
        546 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 547 } else { 548 });
        }
        547 => {
            let _ = ((l.v51.wrapping_add(6485_i64)), ((l.v85 as i64) ^ 1_i64));
            return Some(548);
        }
        548 => {
            return Some(552);
        }
        549 => {
            return Some(550);
        }
        550 => {
            return Some(552);
        }
        551 => {
            return Some(552);
        }
        552 => {
            l.v78 = ((l.v93.wrapping_sub(6_i64)) as i8);
            l.v79 = (4_i64 as i8);
            return Some(if (l.v93 < 6_i64) { 553 } else { 554 });
        }
        553 => {
            l.v78 = (4_i64 as i8);
            return Some(554);
        }
        554 => {
            return Some(if ((l.v78 as i64) >= 3_i64) { 555 } else { 561 });
        }
        555 => {
            return Some(if ((l.v78 as i64) == 3_i64) { 556 } else { 559 });
        }
        556 => {
            return Some(if (l.v94 != 0_i64) { 557 } else { 558 });
        }
        557 => {
            let _ = free(&[0_i64]);
            return Some(558);
        }
        558 => {
            return Some(560);
        }
        559 => {
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/15 | addr=0x798210 | source=crates/kr-data/src/settings.rs:752 | blocks=560..573
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_798210_part14(l: &mut Locals798210, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            return Some(if (l.v89 >= 6_i64) { 562 } else { 563 });
        }
        562 => {
            l.v79 = ((l.v89.wrapping_sub(6_i64)) as i8);
            return Some(563);
        }
        563 => {
            return Some(if ((l.v79 as i64) >= 3_i64) { 564 } else { 572 });
        }
        564 => {
            return Some(if ((l.v79 as i64) == 3_i64) { 565 } else { 570 });
        }
        565 => {
            return Some(566);
        }
        566 => {
            return Some(if ((l.v90 as i64) != ((0.0_f64).to_bits() as i64)) { 567 } else { 568 });
        }
        567 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(568);
        }
        568 => {
            return None;
        }
        569 => {
            return Some(570);
        }
        570 => {
            return Some(571);
        }
        571 => {
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(572);
        }
        572 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x798210 | size=7333B | source=crates/kr-data/src/settings.rs:752
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:743 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_798210(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = Locals798210 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i32,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i32,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_i64,
        v15: 0_u32,
        v16: 0_u8,
        v17: false,
        v18: 0_i64,
        v19: 0.0_f32,
        v20: 0_i64,
        v21: 0.0_f32,
        v22: 0_i64,
        v23: 0.0_f32,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0.0_f32,
        v28: 0_i64,
        v29: 0.0_f32,
        v30: 0_i64,
        v31: 0.0_f32,
        v32: 0_i64,
        v33: 0.0_f32,
        v34: 0_i64,
        v35: 0.0_f32,
        v36: 0.0_f64,
        v37: 0_i64,
        v38: 0.0_f32,
        v39: 0_i64,
        v40: 0.0_f64,
        v41: 0.0_f64,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_i64,
        v50: 0.0_f64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0.0_f32,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u64,
        v60: 0_u64,
        v61: 0_u64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v70: 0_u64,
        v71: 0_u64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_i8,
        v78: 0_i8,
        v79: 0_i8,
        v8: 0_i64,
        v80: 0_u8,
        v81: 0.0_f32,
        v82: 0.0_f32,
        v83: 0.0_f32,
        v84: 0.0_f32,
        v85: 0_u32,
        v86: 0.0_f64,
        v87: 0.0_f32,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0.0_f64,
        v91: 0_i64,
        v92: 0_i32,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i32,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_798210_part0(&mut l, _pc),
            1 => sub_798210_part1(&mut l, _pc),
            2 => sub_798210_part2(&mut l, _pc),
            3 => sub_798210_part3(&mut l, _pc),
            4 => sub_798210_part4(&mut l, _pc),
            5 => sub_798210_part5(&mut l, _pc),
            6 => sub_798210_part6(&mut l, _pc),
            7 => sub_798210_part7(&mut l, _pc),
            8 => sub_798210_part8(&mut l, _pc),
            9 => sub_798210_part9(&mut l, _pc),
            10 => sub_798210_part10(&mut l, _pc),
            11 => sub_798210_part11(&mut l, _pc),
            12 => sub_798210_part12(&mut l, _pc),
            13 => sub_798210_part13(&mut l, _pc),
            14 => sub_798210_part14(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x7b6990 | source=crates/kr-data/src/settings.rs:752 | blocks=254 | chunks=7
#[allow(dead_code)]
struct Locals7B6990 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    result: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i8,
    v25: i8,
    v26: u64,
    v27: u64,
    v28: i64,
    v29: i64,
    v30: i8,
    v31: i8,
    v32: i8,
    v33: i64,
    v34: f64,
    v35: i64,
    v36: i8,
    v37: i8,
    v38: i128,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: u64,
    v46: i64,
    v47: u32,
    v48: i8,
    v49: i8,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: f64,
    v53: bool,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i128,
    v59: i8,
    v61: i64,
    v62: i64,
    v63: i8,
    v64: i64,
    v65: i64,
    v66: i64,
    v68: f64,
    v69: i64,
    v7: i64,
    v70: i64,
    v72: i8,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i8,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/7 | addr=0x7b6990 | source=crates/kr-data/src/settings.rs:752 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7b6990_part0(l: &mut Locals7B6990, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_798210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_aa49f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v71;
            l.v5 = l.a2;
            l.result = (l.a1.wrapping_add(43712_i64));
            l.v7 = (l.a1.wrapping_add(48_i64));
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.a1.wrapping_add(48_i64))]), 0_i64])]) == 65535_i64) { 1 } else { 2 });
        }
        1 => {
            l.v7 = 0_i64;
            return Some(2);
        }
        2 => {
            l.v8 = (l.a1.wrapping_add(26096_i64));
            l.v9 = (0_i64.wrapping_add(l.a1));
            return Some(if ((0_i64.wrapping_add(l.a1)) == -1_i64) { 3 } else { 4 });
        }
        3 => {
            l.v9 = 0_i64;
            return Some(4);
        }
        4 => {
            let _ = ((l.a2.wrapping_add(1543_i64)), 1_i64);
            let _ = ((l.v77.wrapping_add(2_i64)), l.v7);
            let _ = ((l.v77.wrapping_add(3_i64)), l.v9);
            let _ = ((l.v77.wrapping_add(0_i64)), (l.a1.wrapping_add(43712_i64)));
            let _ = ((l.v77.wrapping_add(1_i64)), l.a2);
            return Some(if (l.a3 == 0_i64) { 5 } else { 112 });
        }
        5 => {
            l.v61 = (l.a1.wrapping_add(26096_i64));
            l.v69 = l.a4;
            l.v13 = (l.a1.wrapping_add(26112_i64));
            return Some(if (l.v13 != 0_i64) { 6 } else { 26 });
        }
        6 => {
            l.v14 = ((l.a1.wrapping_add(26104_i64)).wrapping_add(96_i64));
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 24 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(if true { 10 } else { 17 });
        }
        10 => {
            l.v15 = l.v14;
            return Some(if (l.v14 != 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(17);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = sub_798210(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            l.v14 = (l.v14 as i64).wrapping_add(63_i64);
            return Some(if (((l.v13.wrapping_neg()).wrapping_neg()) == 0_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(27);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(9);
        }
        17 => {
            l.v16 = (l.v14.wrapping_sub(1_i64));
            l.v17 = malloc(&[0_i64]);
            return Some(if (l.v17 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(24);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v18 = l.v17;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_798210(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = free(&[0_i64]);
            l.v14 = (l.v14 as i64).wrapping_add(63_i64);
            return Some(if (((l.v13.wrapping_neg()).wrapping_neg()) == 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(27);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(7);
        }
        24 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(25);
        }
        25 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = sub_aa49f0(&[(0_i64.wrapping_add(26296_i64)), 0_i64]);
            l.v5 = l.a2;
            return Some(28);
        }
        28 => {
            l.v39 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v39 != 0_i64) { 29 } else { 39 });
        }
        29 => {
            l.v26 = (l.v39 as u64);
            l.v27 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if ((l.v26 as i64) >= (l.v27 as i64)) { 30 } else { 32 });
        }
        30 => {
            return Some(31);
        }
        31 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(32);
        }
        32 => {
            let _ = sub_a32d20(&[0_i64, (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26200_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v26 as i64)))))]);
            l.v40 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 33 } else { 38 });
        }
        33 => {
            l.v41 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) == 7_i64) { 34 } else { 35 });
        }
        34 => {
            let _ = bcmp(&[(0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(35);
        }
        35 => {
            return Some(if (l.v40 != 0_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = free(&[0_i64]);
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x7b6990 | source=crates/kr-data/src/settings.rs:752 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7b6990_part1(l: &mut Locals7B6990, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if (l.a3 != 0_i64) { 41 } else { 51 });
        }
        41 => {
            l.result = l.v69;
            return Some(if (l.v69 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(252);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.result = (24_i64.wrapping_mul(l.v69));
            l.v42 = 0_i64;
            return Some(45);
        }
        45 => {
            return Some(if (((l.a3.wrapping_add((l.v42.wrapping_add(16_i64)))) != 8_i64) || ((l.a3.wrapping_add((l.v42.wrapping_add(8_i64)))) != 7310315741053935986_i64)) { 46 } else { 50 });
        }
        46 => {
            l.v42 = (l.v42 as i64).wrapping_add(24_i64);
            return Some(if (l.result == l.v42) { 47 } else { 49 });
        }
        47 => {
            return Some(252);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(45);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v43 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v43 != 0_i64) { 52 } else { 103 });
        }
        52 => {
            l.v44 = (l.v43 as u64);
            l.v45 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v43 >= (l.v45 as i64)) { 53 } else { 55 });
        }
        53 => {
            return Some(25);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v46 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v44 as i64)))));
            l.v47 = (l.v46 as u32);
            l.v48 = (4_i64 as i8);
            return Some(if ((l.v47 as i64) >= 6_i64) { 56 } else { 57 });
        }
        56 => {
            l.v48 = (((l.v47 as i64).wrapping_sub(6_i64)) as i8);
            return Some(57);
        }
        57 => {
            return Some(match (l.v48 as i64) {
                0_i64 => 59, /* unrecovered variant at 0x7b6990 */
                1_i64 => 61, /* unrecovered variant at 0x7b6990 */
                2_i64 => 64, /* unrecovered variant at 0x7b6990 */
                3_i64 => 70, /* unrecovered variant at 0x7b6990 */
                4_i64 => 74, /* unrecovered variant at 0x7b6990 */
                _ => 96, /* unrecovered default arm at 0x7b6990 */
            });
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(66);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v49 = ((l.v46.wrapping_add(1_i64)) as i8);
            return Some(96);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(if ((l.v46.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 65 } else { 67 });
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v49 = (0_i64 as i8);
            return Some(68);
        }
        67 => {
            l.v49 = (1_i64 as i8);
            return Some(68);
        }
        68 => {
            return Some(96);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v53 = ((if ((l.v46.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(72);
        }
        72 => {
            l.v49 = ((if (l.v53 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(96);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(match l.v46 {
                0_i64 => 76, /* unrecovered variant at 0x7b6990 */
                1_i64 => 78, /* unrecovered variant at 0x7b6990 */
                2_i64 => 80, /* unrecovered variant at 0x7b6990 */
                3_i64 => 88, /* unrecovered variant at 0x7b6990 */
                _ => 90, /* unrecovered default arm at 0x7b6990 */
            });
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(66);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(62);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x7b6990 | source=crates/kr-data/src/settings.rs:752 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7b6990_part2(l: &mut Locals7B6990, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_798210 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v51 = (l.v46.wrapping_add(1_i64));
            return Some(if (l.v51 != 0_i64) { 81 } else { 85 });
        }
        81 => {
            return Some(if (l.v51 == 1_i64) { 82 } else { 83 });
        }
        82 => {
            l.v52 = ((l.v46.wrapping_add(2_i64)) as f64);
            return Some(84);
        }
        83 => {
            l.v52 = ((l.v46.wrapping_add(2_i64)) as f64);
            return Some(84);
        }
        84 => {
            return Some(86);
        }
        85 => {
            l.v58 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v46.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v52 = (((_mm_unpackhi_pd(&[(l.v58 as i64), (l.v58 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v58 as i64).wrapping_add(0_i64)))) as f64);
            return Some(86);
        }
        86 => {
            l.v53 = ((if ((l.v52 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(72);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(71);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.result = malloc(&[0_i64]);
            return Some(if (l.result == 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(111);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(99);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.result = malloc(&[0_i64]);
            return Some(if (l.result != 0_i64) { 97 } else { 102 });
        }
        97 => {
            l.v50 = 0_i64;
            return Some(if ((l.v49 as i64) != 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v50 = 4607182418800017408_i64;
            return Some(100);
        }
        100 => {
            return Some(105);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(110);
        }
        103 => {
            l.result = malloc(&[0_i64]);
            return Some(if (l.result != 0_i64) { 104 } else { 109 });
        }
        104 => {
            l.v50 = 0_i64;
            return Some(105);
        }
        105 => {
            let _ = (l.result, l.v50);
            l.v54 = (l.v5.wrapping_add(1160_i64));
            return Some(if (l.v54 == (l.v5.wrapping_add(1144_i64))) { 106 } else { 107 });
        }
        106 => {
            l.v57 = l.result;
            let _ = sub_18c310(&[(0_i64.wrapping_add(1144_i64))]);
            l.result = l.v57;
            return Some(107);
        }
        107 => {
            l.v55 = (l.v5.wrapping_add(1152_i64));
            l.v56 = (l.v54.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v55.wrapping_add(l.v56)), -9223372036854775789_i64);
            let _ = ((l.v55.wrapping_add((l.v56.wrapping_add(8_i64)))), 1_i64);
            let _ = ((l.v55.wrapping_add((l.v56.wrapping_add(16_i64)))), l.result);
            let _ = ((l.v55.wrapping_add((l.v56.wrapping_add(24_i64)))), 1_i64);
            let _ = ((l.v55.wrapping_add((l.v56.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v55.wrapping_add((l.v56.wrapping_add(40_i64)))), 8_i64);
            let _ = ((l.v55.wrapping_add((l.v56.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v55.wrapping_add((l.v56.wrapping_add(56_i64)))), 111_i64);
            let _ = ((l.v5.wrapping_add(1160_i64)), (l.v54.wrapping_add(1_i64)));
            return Some(252);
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
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(112);
        }
        112 => {
            return Some(if (l.a4 != 0_i64) { 113 } else { 251 });
        }
        113 => {
            l.v69 = l.a4;
            l.v10 = (24_i64.wrapping_mul(l.a4));
            l.v11 = 0_i64;
            return Some(114);
        }
        114 => {
            let _ = sub_798210(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add((l.v11.wrapping_add(8_i64))))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add((l.v11.wrapping_add(16_i64))))]); 0_i64 }), 0_i64]);
            l.v11 = (l.v11 as i64).wrapping_add(24_i64);
            return Some(if (l.v10 != l.v11) { 114 } else { 115 });
        }
        115 => {
            l.v12 = 0_i64;
            l.v66 = l.v5;
            l.v76 = l.v10;
            return Some(116);
        }
        116 => {
            return Some(if (((l.a3.wrapping_add((l.v12.wrapping_add(16_i64)))) == 11_i64) && (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add((l.v12.wrapping_add(8_i64))))]); 0_i64 }), 0_i64, 0_i64]) == 0_i64)) { 117 } else { 119 });
        }
        117 => {
            l.v63 = (1_i64 as i8);
            return Some(121);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v12 = (l.v12 as i64).wrapping_add(24_i64);
            return Some(if (l.v10 != l.v12) { 116 } else { 120 });
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x7b6990 | source=crates/kr-data/src/settings.rs:752 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7b6990_part3(l: &mut Locals7B6990, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9f120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9f340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v63 = (0_i64 as i8);
            return Some(121);
        }
        121 => {
            l.v65 = (l.a1.wrapping_add(26296_i64));
            l.v62 = (l.a1.wrapping_add(26120_i64));
            l.v19 = 0_i64;
            return Some(122);
        }
        122 => {
            return Some(if true { 123 } else { 166 });
        }
        123 => {
            l.v21 = (l.a3.wrapping_add((l.v19.wrapping_add(8_i64))));
            l.v22 = (l.a3.wrapping_add((l.v19.wrapping_add(16_i64))));
            l.v23 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            l.v24 = (-1_i64 as i8);
            l.v25 = (-1_i64 as i8);
            return Some(if (l.v23 != 0_i64) { 124 } else { 128 });
        }
        124 => {
            l.v26 = (l.v23 as u64);
            l.v27 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if ((l.v26 as i64) >= (l.v27 as i64)) { 125 } else { 127 });
        }
        125 => {
            return Some(31);
        }
        126 => {
            return Some(127);
        }
        127 => {
            let _ = sub_a9f120(&[0_i64, (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26200_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v26 as i64)))))]);
            l.v25 = ((l.v78.wrapping_add(0_i64)) as i8);
            return Some(128);
        }
        128 => {
            l.v28 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v28 != 0_i64) { 129 } else { 132 });
        }
        129 => {
            l.v29 = l.v28;
            return Some(if (l.v28 >= (l.a1.wrapping_add(26232_i64))) { 130 } else { 131 });
        }
        130 => {
            let _ = sub_172658(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26232_i64))]); 0_i64 }), 0_i64]);
            return Some(131);
        }
        131 => {
            let _ = sub_a9f120(&[0_i64, (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26224_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul(l.v29))))]);
            l.v24 = ((l.v79 as i64) as i8);
            return Some(132);
        }
        132 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v25 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v78.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v78.wrapping_add(1_i64)));
            l.v72 = ((l.v24 as i64) as i8);
            let _ = qmemcpy(&[l.v73, l.v80, 0_i64]);
            return Some(if (((l.v25 as i64) != -1_i64) && ((l.v24 as i64) != -1_i64)) { 133 } else { 135 });
        }
        133 => {
            return Some(166);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(if ((l.v25 as i64) != -1_i64) { 136 } else { 146 });
        }
        136 => {
            l.v31 = (((l.v25 as i64).wrapping_sub(6_i64)) as i8);
            return Some(if ((l.v25 as i64) < 6_i64) { 137 } else { 138 });
        }
        137 => {
            l.v31 = (4_i64 as i8);
            return Some(138);
        }
        138 => {
            return Some(if ((l.v31 as i64) >= 3_i64) { 139 } else { 145 });
        }
        139 => {
            return Some(if ((l.v31 as i64) == 3_i64) { 140 } else { 143 });
        }
        140 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 141 } else { 142 });
        }
        141 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(142);
        }
        142 => {
            return Some(144);
        }
        143 => {
            let _ = sub_a9f340(&[0_i64]);
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(if ((l.v24 as i64) != -1_i64) { 147 } else { 158 });
        }
        147 => {
            l.v32 = (((l.v24 as i64).wrapping_sub(6_i64)) as i8);
            return Some(if ((l.v24 as i64) < 6_i64) { 148 } else { 149 });
        }
        148 => {
            l.v32 = (4_i64 as i8);
            return Some(149);
        }
        149 => {
            return Some(if ((l.v32 as i64) >= 3_i64) { 150 } else { 157 });
        }
        150 => {
            return Some(if ((l.v32 as i64) != 3_i64) { 151 } else { 153 });
        }
        151 => {
            l.v20 = (l.v72 as i64);
            return Some(244);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(if ((l.v73.wrapping_add(7_i64)) != 0_i64) { 154 } else { 156 });
        }
        154 => {
            l.v33 = (l.v73.wrapping_add(15_i64));
            return Some(155);
        }
        155 => {
            let _ = free(&[0_i64]);
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v19 = (l.v19 as i64).wrapping_add(24_i64);
            return Some(if (l.v76 == l.v19) { 160 } else { 165 });
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0x7b6990 | source=crates/kr-data/src/settings.rs:752 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7b6990_part4(l: &mut Locals7B6990, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9ebd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_aa4d50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v5 = l.v66;
            return Some(if ((l.v63 as i64) != 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(28);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(40);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(122);
        }
        166 => {
            l.v74 = (0_i64.wrapping_add(2_i64));
            l.v75 = (0_i64.wrapping_add(1_i64));
            l.v59 = ((l.v73.wrapping_add(0_i64)) as i8);
            l.v68 = ((l.v73.wrapping_add(7_i64)) as f64);
            l.v64 = (l.v73.wrapping_add(15_i64));
            l.v70 = (l.v73.wrapping_add(23_i64));
            let _ = sub_a9ebd0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v22 == 7_i64) { 167 } else { 171 });
        }
        167 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 168 } else { 170 });
        }
        168 => {
            return Some(169);
        }
        169 => {
            let _ = sub_aa4d50(&[0_i64]);
            return Some(170);
        }
        170 => {
            return Some(227);
        }
        171 => {
            return Some(if (l.v22 != 9_i64) { 172 } else { 223 });
        }
        172 => {
            return Some(if ((l.v22 == 13_i64) && (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64)) { 173 } else { 221 });
        }
        173 => {
            l.v30 = (((l.v24 as i64).wrapping_sub(6_i64)) as i8);
            return Some(if ((l.v24 as i64) < 6_i64) { 174 } else { 175 });
        }
        174 => {
            l.v30 = (4_i64 as i8);
            return Some(175);
        }
        175 => {
            return Some(match (l.v30 as i64) {
                0_i64 => 177, /* unrecovered variant at 0x7b6990 */
                1_i64 => 179, /* unrecovered variant at 0x7b6990 */
                2_i64 => 185, /* unrecovered variant at 0x7b6990 */
                3_i64 => 191, /* unrecovered variant at 0x7b6990 */
                4_i64 => 201, /* unrecovered variant at 0x7b6990 */
                _ => 220, /* unrecovered default arm at 0x7b6990 */
            });
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(196);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if (((l.v59 as i64) & 1_i64) != 0_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(198);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(196);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v34 = ((l.v68 as i64) as f64);
            return Some(186);
        }
        186 => {
            return Some(if ((l.v34 as i64) == ((0.0_f64).to_bits() as i64)) { 187 } else { 189 });
        }
        187 => {
            return Some(196);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(198);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(if (l.v70 != 0_i64) { 193 } else { 195 });
        }
        193 => {
            return Some(198);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v35 = 4607182418800017408_i64;
            return Some(if ((l.a1.wrapping_add(36438_i64)) != 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v35 = 0_i64;
            return Some(199);
        }
        199 => {
            l.v82 = l.v35;
            let _ = ((l.v81.wrapping_add(0_i64)), 8_i64);
            let _ = sub_a9ebd0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(220);
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x7b6990 | source=crates/kr-data/src/settings.rs:752 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7b6990_part5(l: &mut Locals7B6990, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9f340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_aa1f10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(match (l.v24 as i64) {
                0_i64 => 203, /* unrecovered variant at 0x7b6990 */
                1_i64 => 205, /* unrecovered variant at 0x7b6990 */
                2_i64 => 207, /* unrecovered variant at 0x7b6990 */
                3_i64 => 215, /* unrecovered variant at 0x7b6990 */
                _ => 217, /* unrecovered default arm at 0x7b6990 */
            });
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(196);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(180);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(if ((l.v68 as i64) == ((0.0_f64).to_bits() as i64)) { 208 } else { 209 });
        }
        208 => {
            l.v38 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[l.v64, 0_i64]), 0_i64]) as i128);
            l.v34 = (((_mm_unpackhi_pd(&[(l.v38 as i64), (l.v38 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v38 as i64).wrapping_add(0_i64)))) as f64);
            return Some(213);
        }
        209 => {
            return Some(if ((l.v68 as i64) == 1_i64) { 210 } else { 211 });
        }
        210 => {
            l.v34 = (l.v64 as f64);
            return Some(212);
        }
        211 => {
            l.v34 = (l.v64 as f64);
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(186);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(192);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(198);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(228);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(169);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            let _ = ((l.a1.wrapping_add(36441_i64)), 257_i64);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(36224_i64))]); 0_i64 });
            let _ = sub_aa1f10(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v36 = (((l.v24 as i64).wrapping_sub(6_i64)) as i8);
            return Some(if ((l.v24 as i64) < 6_i64) { 229 } else { 230 });
        }
        229 => {
            l.v36 = (4_i64 as i8);
            return Some(230);
        }
        230 => {
            return Some(if ((l.v36 as i64) >= 3_i64) { 231 } else { 237 });
        }
        231 => {
            return Some(if ((l.v36 as i64) == 3_i64) { 232 } else { 235 });
        }
        232 => {
            return Some(if ((l.v68 as i64) != ((0.0_f64).to_bits() as i64)) { 233 } else { 234 });
        }
        233 => {
            let _ = free(&[0_i64]);
            return Some(234);
        }
        234 => {
            return Some(236);
        }
        235 => {
            let _ = sub_a9f340(&[0_i64]);
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v37 = (((l.v25 as i64).wrapping_sub(6_i64)) as i8);
            return Some(if ((l.v25 as i64) < 6_i64) { 238 } else { 239 });
        }
        238 => {
            l.v37 = (4_i64 as i8);
            return Some(239);
        }
        239 => {
            return Some(if ((l.v37 as i64) < 3_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x7b6990 | source=crates/kr-data/src/settings.rs:752 | blocks=240..254
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7b6990_part6(l: &mut Locals7B6990, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a9f340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(159);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(if ((l.v37 as i64) != 3_i64) { 243 } else { 246 });
        }
        243 => {
            l.v20 = 0_i64;
            return Some(244);
        }
        244 => {
            let _ = sub_a9f340(&[0_i64]);
            return Some(159);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(if (l.v75 != 0_i64) { 247 } else { 249 });
        }
        247 => {
            l.v33 = l.v74;
            return Some(155);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(159);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(252);
        }
        252 => {
            let _ = ((l.v5.wrapping_add(1544_i64)), 1_i64);
            l._ret = l.result;
            return None;
        }
        253 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x7b6990 | size=2527B | source=crates/kr-data/src/settings.rs:752
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_7b6990(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut l = Locals7B6990 {
        a1,
        a2,
        a3,
        a4,
        result: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i8,
        v25: 0_i8,
        v26: 0_u64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i8,
        v31: 0_i8,
        v32: 0_i8,
        v33: 0_i64,
        v34: 0.0_f64,
        v35: 0_i64,
        v36: 0_i8,
        v37: 0_i8,
        v38: 0_i128,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_u32,
        v48: 0_i8,
        v49: 0_i8,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0.0_f64,
        v53: false,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i128,
        v59: 0_i8,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i8,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v68: 0.0_f64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v72: 0_i8,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i8,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_7b6990_part0(&mut l, _pc),
            1 => sub_7b6990_part1(&mut l, _pc),
            2 => sub_7b6990_part2(&mut l, _pc),
            3 => sub_7b6990_part3(&mut l, _pc),
            4 => sub_7b6990_part4(&mut l, _pc),
            5 => sub_7b6990_part5(&mut l, _pc),
            6 => sub_7b6990_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x852870 | source=crates/kr-data/src/settings.rs:752 | blocks=119 | chunks=3
#[allow(dead_code)]
struct Locals852870 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u8,
    ptr: i64,
    v10: u64,
    v11: i64,
    v12: i64,
    v13: i8,
    v14: i8,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: u64,
    v20: u64,
    v21: i8,
    v22: i64,
    v23: i64,
    v24: i8,
    v25: bool,
    v26: i8,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: f64,
    v33: i128,
    v34: i64,
    v36: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v8: i64,
    v9: u64,
}

// split-helper 1/3 | addr=0x852870 | source=crates/kr-data/src/settings.rs:752 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_852870_part0(l: &mut Locals852870, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66eb80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            return Some(if ((l.a1.wrapping_add(57440_i64)) != 2_i64) { 1 } else { 28 });
        }
        1 => {
            l.v15 = malloc(&[0_i64]);
            return Some(if (l.v15 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(70);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v16 = (l.a1.wrapping_add(57440_i64));
            l.v34 = 0_i64;
            l.ptr = l.v15;
            l.v36 = 0_i64;
            let _ = sub_66eb80(&[0_i64, l.a2, l.a3]);
            l.v17 = l.ptr;
            return Some(if (l.v34 != -1_i64) { 5 } else { 16 });
        }
        5 => {
            l.v38 = l.v34;
            l.v39 = l.ptr;
            l.v40 = l.v36;
            return Some(6);
        }
        6 => {
            l.v28 = 0_i64;
            return Some(if ((l.a4 as i64) != 0_i64) { 7 } else { 8 });
        }
        7 => {
            l.v28 = 0_i64;
            return Some(8);
        }
        8 => {
            let _ = ((l.v41.wrapping_add(0_i64)), l.v28);
            let _ = ((l.v41.wrapping_add(1_i64)), ((5_i64.wrapping_mul(((l.a4 as i64) ^ 1_i64))).wrapping_add(8_i64)));
            l.v34 = l.v41;
            l.ptr = 0_i64;
            l.v36 = l.v38;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v29 = l.v42;
            l.v30 = l.v43;
            let _ = sub_631200(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v34 > 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = free(&[l.ptr]);
            return Some(10);
        }
        10 => {
            return Some(if (l.v29 != 0_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = free(&[0_i64]);
            return Some(12);
        }
        12 => {
            return Some(if (l.v38 != 0_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = free(&[0_i64]);
            return Some(14);
        }
        14 => {
            return None;
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v38 = 0_i64;
            l.v39 = (0_i64.wrapping_add(1_i64));
            l.v40 = 0_i64;
            return Some(if (l.ptr == 1_i64) { 17 } else { 21 });
        }
        17 => {
            l.v27 = ((l.ptr.wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v27.wrapping_sub(2_i64)) < 2_i64) || (l.v27 == 0_i64)) { 18 } else { 20 });
        }
        18 => {
            return Some(26);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v22 = l.ptr;
            let _ = (({ let _ = (0_i64, [(l.ptr.wrapping_add(1_i64))]); 0_i64 }).wrapping_sub(1_i64));
            return Some(25);
        }
        21 => {
            return Some(if ((l.ptr != 0_i64) || ((l.ptr.wrapping_add(2_i64)) == 0_i64)) { 22 } else { 24 });
        }
        22 => {
            return Some(26);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v22 = l.ptr;
            let _ = free(&[({ let _ = (0_i64, [(l.ptr.wrapping_add(1_i64))]); 0_i64 })]);
            return Some(25);
        }
        25 => {
            l.v17 = l.v22;
            return Some(26);
        }
        26 => {
            let _ = free(&[0_i64]);
            return Some(6);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(if ((l.a4 as i64) != 0_i64) { 29 } else { 71 });
        }
        29 => {
            l.v8 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), l.a2, l.a3]);
            return Some(if (l.v8 != 0_i64) { 30 } else { 50 });
        }
        30 => {
            l.v9 = (l.v8 as u64);
            l.v10 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v8 >= (l.v10 as i64)) { 31 } else { 32 });
        }
        31 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(32);
        }
        32 => {
            l.v11 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v9 as i64)))));
            l.v12 = l.v11;
            l.v13 = (4_i64 as i8);
            return Some(if (l.v12 >= 6_i64) { 33 } else { 34 });
        }
        33 => {
            l.v13 = ((l.v12.wrapping_sub(6_i64)) as i8);
            return Some(34);
        }
        34 => {
            l.v14 = (0_i64 as i8);
            return Some(match (l.v13 as i64) {
                0_i64 => 36, /* unrecovered variant at 0x852870 */
                1_i64 => 38, /* unrecovered variant at 0x852870 */
                2_i64 => 40, /* unrecovered variant at 0x852870 */
                3_i64 => 42, /* unrecovered variant at 0x852870 */
                4_i64 => 44, /* unrecovered variant at 0x852870 */
                _ => 46, /* unrecovered default arm at 0x852870 */
            });
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(46);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(80);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x852870 | source=crates/kr-data/src/settings.rs:752 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_852870_part1(l: &mut Locals852870, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_7fe540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(83);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(90);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(94);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v26 = (((l.v14 as i64) ^ 1_i64) as i8);
            return Some(48);
        }
        48 => {
            let _ = (((((l.v34 as u64) >> 8) as u8) as i64), (l.v26 as i64));
            l.v34 = (((((l.v34 as i64) >> 8) << 8) | ((7_i64 as u8) as i64)));
            let _ = sub_7fe540(&[l.a1, l.a2, l.a3, 0_i64]);
            return None;
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v23 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), l.a2, l.a3]);
            return Some(if (l.v23 == 0_i64) { 51 } else { 53 });
        }
        51 => {
            l.v26 = (1_i64 as i8);
            return Some(48);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v19 = (l.v23 as u64);
            l.v20 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v23 < (l.v20 as i64)) { 54 } else { 69 });
        }
        54 => {
            l.v11 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v19 as i64)))));
            l.v12 = l.v11;
            l.v24 = (4_i64 as i8);
            return Some(if (l.v12 >= 6_i64) { 55 } else { 56 });
        }
        55 => {
            l.v24 = ((l.v12.wrapping_sub(6_i64)) as i8);
            return Some(56);
        }
        56 => {
            l.v14 = (0_i64 as i8);
            return Some(match (l.v24 as i64) {
                0_i64 => 58, /* unrecovered variant at 0x852870 */
                1_i64 => 60, /* unrecovered variant at 0x852870 */
                2_i64 => 62, /* unrecovered variant at 0x852870 */
                3_i64 => 64, /* unrecovered variant at 0x852870 */
                4_i64 => 66, /* unrecovered variant at 0x852870 */
                _ => 68, /* unrecovered default arm at 0x852870 */
            });
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(47);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(80);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(83);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(90);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(94);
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
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(71);
        }
        71 => {
            l.v18 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), l.a2, l.a3]);
            return Some(if (l.v18 != 0_i64) { 72 } else { 118 });
        }
        72 => {
            l.v19 = (l.v18 as u64);
            l.v20 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v18 < (l.v20 as i64)) { 73 } else { 116 });
        }
        73 => {
            l.v11 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v19 as i64)))));
            l.v12 = l.v11;
            l.v21 = (4_i64 as i8);
            return Some(if (l.v12 >= 6_i64) { 74 } else { 75 });
        }
        74 => {
            l.v21 = ((l.v12.wrapping_sub(6_i64)) as i8);
            return Some(75);
        }
        75 => {
            l.v14 = (0_i64 as i8);
            return Some(match (l.v21 as i64) {
                0_i64 => 77, /* unrecovered variant at 0x852870 */
                1_i64 => 79, /* unrecovered variant at 0x852870 */
                2_i64 => 82, /* unrecovered variant at 0x852870 */
                3_i64 => 89, /* unrecovered variant at 0x852870 */
                4_i64 => 93, /* unrecovered variant at 0x852870 */
                _ => 114, /* unrecovered default arm at 0x852870 */
            });
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(47);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x852870 | source=crates/kr-data/src/settings.rs:752 | blocks=80..119
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_852870_part2(l: &mut Locals852870, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v14 = ((l.v11.wrapping_add(1_i64)) as i8);
            return Some(114);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(if ((l.v11.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 84 } else { 86 });
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v14 = (0_i64 as i8);
            return Some(87);
        }
        86 => {
            l.v14 = (1_i64 as i8);
            return Some(87);
        }
        87 => {
            return Some(114);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v25 = ((if ((l.v11.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(91);
        }
        91 => {
            l.v14 = ((if (l.v25 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(114);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(match l.v12 {
                0_i64 => 96, /* unrecovered variant at 0x852870 */
                1_i64 => 98, /* unrecovered variant at 0x852870 */
                2_i64 => 100, /* unrecovered variant at 0x852870 */
                3_i64 => 108, /* unrecovered variant at 0x852870 */
                _ => 110, /* unrecovered default arm at 0x852870 */
            });
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(85);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(80);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v31 = (l.v11.wrapping_add(1_i64));
            return Some(if (l.v31 != 0_i64) { 101 } else { 105 });
        }
        101 => {
            return Some(if (l.v31 == 1_i64) { 102 } else { 103 });
        }
        102 => {
            l.v32 = ((l.v11.wrapping_add(2_i64)) as f64);
            return Some(104);
        }
        103 => {
            l.v32 = ((l.v11.wrapping_add(2_i64)) as f64);
            return Some(104);
        }
        104 => {
            return Some(106);
        }
        105 => {
            l.v33 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v32 = (((_mm_unpackhi_pd(&[(l.v33 as i64), (l.v33 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v33 as i64).wrapping_add(0_i64)))) as f64);
            return Some(106);
        }
        106 => {
            l.v25 = ((if ((l.v32 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(91);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(90);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v14 = (1_i64 as i8);
            return Some(112);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(114);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(47);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(70);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x852870 | size=989B | source=crates/kr-data/src/settings.rs:752
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_852870(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u8) {
    let mut l = Locals852870 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        v10: 0_u64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i8,
        v14: 0_i8,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u64,
        v20: 0_u64,
        v21: 0_i8,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i8,
        v25: false,
        v26: 0_i8,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0.0_f64,
        v33: 0_i128,
        v34: 0_i64,
        v36: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v8: 0_i64,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_852870_part0(&mut l, _pc),
            1 => sub_852870_part1(&mut l, _pc),
            2 => sub_852870_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xa4f710 | size=59B | source=crates/kr-data/src/settings.rs:752
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a4f710(a1: *const u8, a2: *const u8, a3: usize) -> *mut u8 {
    let sub_a4a440 = |map: *const u8, key: *const u8, key_len: usize| -> *const u64 {
        let count = core::ptr::read_unaligned(map.add(8) as *const u64) as usize;
        let entries = core::ptr::read_unaligned(map as *const u64) as *const u8;
        if entries.is_null() || key.is_null() {
            return core::ptr::null();
        }
        let target = core::slice::from_raw_parts(key, key_len);
        for i in 0..count {
            let e = entries.add(i * 24);
            let kptr = core::ptr::read_unaligned(e as *const u64) as *const u8;
            let klen = core::ptr::read_unaligned(e.add(8) as *const u64) as usize;
            if !kptr.is_null() && klen == key_len && core::slice::from_raw_parts(kptr, klen) == target {
                return e.add(16) as *const u64;
            }
        }
        core::ptr::null()
    };
    let sub_172658 = |idx: u64, len: u64, _loc: u64| -> ! {
        panic!("index out of bounds: the len is {} but the index is {}", len, idx);
    };

    let v4 = sub_a4a440(a1.add(24), a2, a3);
    if v4.is_null() {
        return core::ptr::null_mut();
    }
    let v5 = *v4;
    let v6 = core::ptr::read_unaligned(a1.add(112) as *const u64);
    if v5 >= v6 {
        sub_172658(v5, v6, 0);
    }
    let base = core::ptr::read_unaligned(a1.add(104) as *const u64) as *mut u8;
    base.add(32 * (v5 as usize))
}

// evidence=ida-playable | addr=0xa4fdb0 | size=262B | source=crates/kr-data/src/settings.rs:752
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:752 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a4fdb0(a1: *const u8) -> u8 {
    let sub_a4a440 = |map: *const u8, key: *const u8, key_len: usize| -> *const u64 {
        let count = core::ptr::read_unaligned(map.add(8) as *const u64) as usize;
        let entries = core::ptr::read_unaligned(map as *const u64) as *const u8;
        if entries.is_null() || key.is_null() {
            return core::ptr::null();
        }
        let target = core::slice::from_raw_parts(key, key_len);
        for i in 0..count {
            let e = entries.add(i * 24);
            let kptr = core::ptr::read_unaligned(e as *const u64) as *const u8;
            let klen = core::ptr::read_unaligned(e.add(8) as *const u64) as usize;
            if !kptr.is_null() && klen == key_len && core::slice::from_raw_parts(kptr, klen) == target {
                return e.add(16) as *const u64;
            }
        }
        core::ptr::null()
    };
    let sub_172658 = |idx: u64, len: u64, _loc: u64| -> ! {
        panic!("index out of bounds: the len is {} but the index is {}", len, idx);
    };
    // SSE2 u64-to-f64 conversion equivalent
    let unpack_u64_to_f64 = |val: u64| -> f64 {
        val as f64
    };

    let v2 = sub_a4a440(a1.add(24), b"mapdet".as_ptr(), 6);
    if v2.is_null() {
        return 0;
    }
    let v3 = *v2;
    let v4 = core::ptr::read_unaligned(a1.add(112) as *const u64);
    if v3 >= v4 {
        sub_172658(v3, v4, 0);
    }
    let base = core::ptr::read_unaligned(a1.add(104) as *const u64) as *const u8;
    let v5 = base.add(32 * (v3 as usize)) as *const u64;
    let v6 = *(v5 as *const u8) as u32;
    let v7: u8 = if v6 >= 6 { (v6 - 6) as u8 } else { 4 };
    match v7 {
        0 => 0,
        1 => *(v5 as *const u8).add(1),
        2 => {
            if f64::from_bits(core::ptr::read_unaligned(v5.add(1))) == 0.0 {
                0
            } else {
                1
            }
        }
        3 => (core::ptr::read_unaligned(v5.add(3)) != 0) as u8,
        4 => match *(v5 as *const u8) {
            0 => 0,
            1 => *(v5 as *const u8).add(1),
            2 => {
                let v9 = core::ptr::read_unaligned(v5.add(1));
                let v10 = if v9 != 0 {
                    if v9 as u32 == 1 {
                        core::ptr::read_unaligned(v5.add(2) as *const i32) as f64
                    } else {
                        f64::from_bits(core::ptr::read_unaligned(v5.add(2)))
                    }
                } else {
                    unpack_u64_to_f64(core::ptr::read_unaligned(v5.add(2)))
                };
                (v10 != 0.0) as u8
            }
            3 => (core::ptr::read_unaligned(v5.add(3)) != 0) as u8,
            _ => 1,
        },
        _ => 1,
    }
}

#[cfg(test)]
mod tests_mapdet {
    use super::sub_a4fdb0;

    #[test]
    fn test_a4fdb0_truthiness_variants() {
        let key = b"mapdet";
        let mut entry = [0u64; 3];
        entry[0] = key.as_ptr() as u64;
        entry[1] = key.len() as u64;
        entry[2] = 0;

        let mut val_buf = [0u8; 32];
        let mut state = [0u8; 160];
        unsafe {
            core::ptr::write_unaligned(state.as_mut_ptr().add(24) as *mut u64, entry.as_ptr() as u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(32) as *mut u64, 1u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(104) as *mut u64, val_buf.as_ptr() as u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(112) as *mut u64, 1u64);

            // Null tag (6 + 0)
            val_buf[0] = 6;
            assert_eq!(sub_a4fdb0(state.as_ptr()), 0);
            // Bool tag (6 + 1) true
            val_buf[0] = 7;
            val_buf[1] = 1;
            assert_eq!(sub_a4fdb0(state.as_ptr()), 1);
            // Nested number tag 2, subtag 1 (i32 = 0 vs 5)
            val_buf[0] = 2;
            core::ptr::write_unaligned(val_buf.as_mut_ptr().add(8) as *mut u64, 1);
            core::ptr::write_unaligned(val_buf.as_mut_ptr().add(16) as *mut i32, 0);
            assert_eq!(sub_a4fdb0(state.as_ptr()), 0);
            core::ptr::write_unaligned(val_buf.as_mut_ptr().add(16) as *mut i32, 5);
            assert_eq!(sub_a4fdb0(state.as_ptr()), 1);
            // String tag (6 + 3), len at offset 24
            val_buf[0] = 9;
            core::ptr::write_unaligned(val_buf.as_mut_ptr().add(24) as *mut u64, 3);
            assert_eq!(sub_a4fdb0(state.as_ptr()), 1);
        }
    }
}

// split-locals | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=643 | chunks=17
#[allow(dead_code)]
struct Locals7C47E0 {
    a1: i64,
    a2: i64,
    ptr: i64,
    v10: u64,
    v100: i128,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: u64,
    v107: f64,
    v108: u64,
    v109: f64,
    v11: u64,
    v110: i64,
    v111: f64,
    v112: u64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: u64,
    v122: i64,
    v123: i128,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: f64,
    v129: u64,
    v13: u64,
    v130: i64,
    v131: f64,
    v132: f64,
    v133: u64,
    v134: f64,
    v135: f64,
    v136: i64,
    v137: i64,
    v138: f64,
    v139: u64,
    v14: i32,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: f64,
    v146: i64,
    v147: i64,
    v148: u64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: f64,
    v157: f64,
    v158: u64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: u64,
    v17: i64,
    v170: u64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i128,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i128,
    v189: i8,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: u64,
    v197: u64,
    v198: i64,
    v199: i64,
    v2: i64,
    v20: i64,
    v200: i64,
    v201: u64,
    v202: i64,
    v203: i64,
    v204: u64,
    v205: u64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v222: i128,
    v223: i64,
    v224: i64,
    v225: i8,
    v226: i64,
    v227: i8,
    v228: i8,
    v229: i8,
    v23: u64,
    v230: i8,
    v231: i8,
    v232: i8,
    v233: bool,
    v234: i128,
    v235: f64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i128,
    v24: i64,
    v240: i64,
    v241: u64,
    v242: i64,
    v243: i8,
    v244: i128,
    v245: i128,
    v246: i64,
    v247: i32,
    v248: i64,
    v249: i128,
    v25: i64,
    v250: u64,
    v251: i64,
    v252: u64,
    v253: i64,
    v254: u64,
    v255: i64,
    v256: u64,
    v257: u64,
    v258: i64,
    v259: u64,
    v26: i64,
    v260: i64,
    v261: f64,
    v262: i64,
    v263: u64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: u64,
    v269: i64,
    v27: i64,
    v270: u64,
    v271: i64,
    v272: i64,
    v273: i32,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: u64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: u64,
    v281: i64,
    v282: i64,
    v283: u64,
    v284: u64,
    v285: u64,
    v286: i64,
    v287: i64,
    v288: u64,
    v289: u64,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: f64,
    v293: f64,
    v294: u64,
    v295: u64,
    v296: i128,
    v297: i64,
    v298: i64,
    v299: u64,
    v3: u64,
    v30: i64,
    v300: u64,
    v301: u64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: u64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: u64,
    v311: u64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: u64,
    v316: f64,
    v317: u64,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i8,
    v323: i128,
    v324: i128,
    v325: i128,
    v326: i128,
    v327: i128,
    v328: i128,
    v329: i128,
    v33: i64,
    v330: i128,
    v331: i128,
    v332: i128,
    v333: i128,
    v334: i128,
    v335: i128,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i8,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: u64,
    v50: i8,
    v51: i32,
    v52: i64,
    v53: f64,
    v54: i64,
    v55: i64,
    v56: i128,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: bool,
    v62: i64,
    v63: i128,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: u64,
    v7: i64,
    v70: i64,
    v71: f64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: u64,
    v78: u64,
    v79: i64,
    v8: i64,
    v80: u64,
    v81: u64,
    v82: u8,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i8,
    v9: f64,
    v90: i64,
    v91: i64,
    v92: i128,
    v93: i64,
    v94: i128,
    v95: i64,
    v96: i64,
    v97: i128,
    v98: i64,
    v99: i64,
}

// split-helper 1/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part0(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a33cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = (((((l.v220 as u64) >> 8) as u8) as i64), (l.a2.wrapping_add(57424_i64)));
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 1 } else { 7 });
        }
        1 => {
            l.v6 = (l.ptr.wrapping_add(1_i64));
            l.v7 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 2 } else { 4 });
        }
        2 => {
            l.v2 = (((((l.v2 as i64) >> 8) << 8) | (((if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(11);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v7 = (0_i64.wrapping_add(1_i64));
            l.v8 = malloc(&[0_i64]);
            return Some(if (l.v8 == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(34);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v6 = l.v8;
            let _ = (l.v8, 48_i64);
            l.v2 = 0_i64;
            return Some(11);
        }
        11 => {
            l.v306 = l.v6;
            l.v9 = (sub_a33cc0(&[0_i64, 0_i64, 0_i64]) as f64);
            return Some(if ((((l.v9 as i64).wrapping_sub(1_i64)) >= 4503599627370495_i64) && ((fabs(&[(l.v9 as i64)]) != ((0.0_f64).to_bits() as i64)) && (((l.v9 as i64) < ((0.0_f64).to_bits() as i64)) || (((((l.v9 as i64) & 0_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) >= 1023_i64)))) { 12 } else { 14 });
        }
        12 => {
            l.v12 = (l.a2.wrapping_add(42528_i64));
            l.v13 = ((l.v12.wrapping_add(32_i64)) as u64);
            return Some(20);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v10 = (0_i64 as u64);
            return Some(if ((l.v9 as i64) >= ((0.0_f64).to_bits() as i64)) { 15 } else { 16 });
        }
        15 => {
            l.v10 = ((l.v9 as i64) as u64);
            return Some(16);
        }
        16 => {
            l.v11 = (-1_i64 as u64);
            return Some(if ((l.v9 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 17 } else { 18 });
        }
        17 => {
            l.v11 = ((l.v10 as i64) as u64);
            return Some(18);
        }
        18 => {
            l.v12 = (l.a2.wrapping_add(42528_i64));
            l.v13 = ((l.v12.wrapping_add(32_i64)) as u64);
            return Some(if ((l.v11 as i64) >= (l.v13 as i64)) { 19 } else { 24 });
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v11 = (0_i64 as u64);
            l.v226 = 0_i64;
            return Some(if ((l.v13 as i64) == 0_i64) { 21 } else { 23 });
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
            l.v226 = ((l.v12.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul((l.v11 as i64)))));
            return Some(25);
        }
        25 => {
            l.v241 = ((l.v11 as i64) as u64);
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v14 = ((l.ptr.wrapping_add(0_i64)) as i32);
            let _ = (((l.v244 as i64).wrapping_add(0_i64)), l.a2);
            l.v273 = (l.v2 as i32);
            l.v320 = l.a1;
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 26 } else { 32 });
        }
        26 => {
            l.v15 = (l.ptr.wrapping_add(1_i64));
            l.v16 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 27 } else { 29 });
        }
        27 => {
            l.v14 = ((((((l.v14 as i64) >> 8) << 8) | (((if ((l.ptr.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v247 = ((l.v14 as i64) as i32);
            return Some(37);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 30 } else { 31 });
        }
        30 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v16 = (0_i64.wrapping_add(1_i64));
            l.v17 = malloc(&[0_i64]);
            return Some(if (l.v17 == 0_i64) { 33 } else { 36 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(35);
        }
        35 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(36);
        }
        36 => {
            l.v15 = l.v17;
            let _ = (l.v17, 50_i64);
            l.v247 = (0_i64 as i32);
            return Some(37);
        }
        37 => {
            l.v305 = l.v15;
            let _ = ((l.v18 as i64), sub_a33cc0(&[0_i64, 0_i64, 0_i64]));
            l.v245 = ((l.v18 as i64) as i128);
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 38 } else { 41 });
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v2 = 0_i64;
            l.v242 = 0_i64;
            l.v38 = l.v226;
            return Some(230);
        }
        _ => None,
    }
}

// split-helper 2/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part1(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18b320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f4ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f4bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v19 = (l.ptr.wrapping_add(1_i64));
            l.v20 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 42 } else { 46 });
        }
        42 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(44);
        }
        44 => {
            return Some(39);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = ((l.v234 as i64), (l.ptr.wrapping_add(0_i64)));
            let _ = ((l.ptr.wrapping_add(3_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(4_i64)), (l.ptr.wrapping_add(2_i64)));
            l.v222 = (0_i64 as i128);
            l.v223 = (l.ptr.wrapping_add(1_i64));
            l.v224 = (l.ptr.wrapping_add(2_i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            l.v225 = (128_i64 as i8);
            l.v21 = 0_i64;
            l.v22 = 4294977024_i64;
            l.v246 = l.v19;
            return Some(47);
        }
        47 => {
            return Some(if true { 48 } else { 55 });
        }
        48 => {
            l.v23 = ((l.v21.wrapping_add(l.v19)) as u64);
            return Some(if (((l.v23 as i64) > 32_i64) || (!(_bittest64(&[l.v22, (l.v23 as i64)]) != 0_i64))) { 49 } else { 51 });
        }
        49 => {
            return Some(55);
        }
        50 => {
            return Some(51);
        }
        51 => {
            let _ = ((l.v222 as i64), 0_i64);
            return Some(if (l.v20 == l.v21) { 52 } else { 54 });
        }
        52 => {
            let _ = (l.v237, 5_i64);
            l.v24 = sub_1776a30(&[(0_i64.wrapping_add(3_i64)), 0_i64, 0_i64]);
            l.v25 = sub_21cac0(&[0_i64, 0_i64]);
            return Some(184);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(47);
        }
        55 => {
            return Some(if ((l.v23 as i64) != 123_i64) { 56 } else { 58 });
        }
        56 => {
            l.v207 = sub_18b320(&[0_i64, 0_i64, 0_i64]);
            return Some(183);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v225 = (127_i64 as i8);
            let _ = ((l.v222 as i64), (l.v21.wrapping_add(1_i64)));
            l.v321 = l.ptr;
            l.v322 = (1_i64 as i8);
            let _ = ((l.v296 as i64), 0_i64);
            l.v297 = 0_i64;
            l.v3 = (l.v321 as u64);
            l.v26 = l.v237;
            return Some(59);
        }
        59 => {
            return Some(if true { 60 } else { 72 });
        }
        60 => {
            let _ = sub_5f4ac0(&[0_i64, 0_i64]);
            l.v30 = (l.v274.wrapping_add(0_i64));
            l.v31 = (l.v274.wrapping_add(1_i64));
            return Some(if ((l.v274.wrapping_add(0_i64)) == -2_i64) { 61 } else { 63 });
        }
        61 => {
            l.v39 = (l.v274.wrapping_add(1_i64));
            return Some(75);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if ((l.v274.wrapping_add(0_i64)) == -1_i64) { 64 } else { 66 });
        }
        64 => {
            l.v3 = (((l.v296 as i64).wrapping_add(1_i64)) as u64);
            l.v2 = (l.v296 as i64);
            l.v242 = l.v297;
            l.v40 = (0_i64 as i8);
            return Some(85);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v32 = l.v275;
            let _ = sub_5f4bb0(&[0_i64, 0_i64]);
            return Some(if ((l.v237.wrapping_add(0_i64)) == 255_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(72);
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = qmemcpy(&[l.v298, l.v237, 0_i64]);
            let _ = ((l.v274.wrapping_add(0_i64)), l.v30);
            let _ = ((l.v274.wrapping_add(1_i64)), l.v31);
            l.v275 = l.v32;
            let _ = sub_5944d0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v237.wrapping_add(0_i64)) != 255_i64) { 70 } else { 71 });
        }
        70 => {
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(71);
        }
        71 => {
            return Some(59);
        }
        72 => {
            l.v39 = (0_i64.wrapping_add(8_i64));
            return Some(if (l.v30 != 0_i64) { 73 } else { 74 });
        }
        73 => {
            l.v41 = (0_i64.wrapping_add(8_i64));
            let _ = free(&[0_i64]);
            l.v39 = l.v41;
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v2 = l.v39;
            return Some(if ((l.v296 as i64) != 0_i64) { 76 } else { 77 });
        }
        76 => {
            l.v27 = ((l.v296 as i64).wrapping_add(1_i64));
            l.v42 = l.v297;
            let _ = ((l.v237.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v237.wrapping_add(16_i64)), (l.v296 as i64));
            l.v238 = 0_i64;
            l.v239 = ((l.v296 as i64) as i128);
            l.v43 = 1_i64;
            return Some(78);
        }
        77 => {
            l.v43 = 0_i64;
            l.v42 = 0_i64;
            return Some(78);
        }
        78 => {
            let _ = (l.v237, l.v43);
            let _ = ((l.v237.wrapping_add(32_i64)), l.v43);
            l.v240 = l.v42;
            return Some(79);
        }
        79 => {
            return Some(if true { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part2(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_594a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f4cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_17772f0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(4_i64)), 0_i64, ({ let _ = (0_i64, [((l.v222 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(if ((l.v274.wrapping_add(0_i64)) == 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(84);
        }
        82 => {
            return Some(83);
        }
        83 => {
            let _ = sub_594a30(&[0_i64]);
            return Some(79);
        }
        84 => {
            l.v40 = (1_i64 as i8);
            return Some(85);
        }
        85 => {
            l.v225 = (l.v225 as i64).wrapping_add(1_i64) as i8;
            l.v44 = sub_5f4cc0(&[0_i64]);
            l.v45 = l.v44;
            l.v38 = l.v226;
            return Some(if ((l.v40 as i64) != 0_i64) { 86 } else { 102 });
        }
        86 => {
            return Some(if (l.v44 == 0_i64) { 87 } else { 90 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v207 = l.v2;
            return Some(183);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v193 = l.v44;
            return Some(if (l.v45 == 1_i64) { 91 } else { 95 });
        }
        91 => {
            l.v206 = ((l.v45.wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v206.wrapping_sub(2_i64)) < 2_i64) || (l.v206 == 0_i64)) { 92 } else { 94 });
        }
        92 => {
            return Some(100);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v194 = l.v45;
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(99);
        }
        95 => {
            return Some(if ((l.v193 != 0_i64) || ((l.v45.wrapping_add(2_i64)) == 0_i64)) { 96 } else { 98 });
        }
        96 => {
            return Some(100);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v194 = l.v45;
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(99);
        }
        99 => {
            l.v45 = l.v194;
            return Some(100);
        }
        100 => {
            let _ = free(&[0_i64]);
            return Some(88);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(if (l.v44 != 0_i64) { 103 } else { 199 });
        }
        103 => {
            l.v236 = l.v44;
            l.v195 = l.v2;
            return Some(if ((l.v2 != 0_i64) && (l.v242 != 0_i64)) { 104 } else { 163 });
        }
        104 => {
            l.v196 = (l.v2 as u64);
            l.v195 = 0_i64;
            l.v2 = 0_i64;
            return Some(105);
        }
        105 => {
            return Some(if true { 106 } else { 155 });
        }
        106 => {
            return Some(if (l.v195 != 0_i64) { 107 } else { 112 });
        }
        107 => {
            return Some(if ((l.v3 as i64) < (l.v195.wrapping_add(313_i64))) { 108 } else { 110 });
        }
        108 => {
            return Some(126);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(130);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if ((l.v3 as i64) == 0_i64) { 113 } else { 115 });
        }
        113 => {
            l.v195 = (l.v196 as i64);
            return Some(124);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v195 = (l.v196 as i64);
            return Some(if (((l.v3 as i64) & 7_i64) == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(155);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v200 = 0_i64;
            return Some(119);
        }
        119 => {
            l.v195 = (l.v195.wrapping_add(79_i64));
            l.v200 = (l.v200 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v3 as i64) & 7_i64) != l.v200) { 119 } else { 120 });
        }
        _ => None,
    }
}

// split-helper 4/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part3(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_594a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v201 = (((l.v3 as i64).wrapping_sub(l.v200)) as u64);
            return Some(if ((l.v3 as i64) >= 8_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(160);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v3 = (0_i64 as u64);
            l.v196 = (0_i64 as u64);
            return Some(if ((l.v195.wrapping_add(313_i64)) != 0_i64) { 125 } else { 128 });
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v199 = l.v195;
            return Some(134);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v199 = (l.v195.wrapping_add(44_i64));
            return Some(if (l.v199 == 0_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = free(&[0_i64]);
            let _ = sub_1726b0(&[0_i64]);
            return Some(132);
        }
        132 => {
            l.v196 = (l.v196 as i64).wrapping_add(1_i64) as u64;
            l.v3 = ((l.v195.wrapping_add(312_i64)) as u64);
            let _ = free(&[0_i64]);
            l.v195 = l.v199;
            return Some(if ((l.v3 as i64) >= (l.v199.wrapping_add(313_i64))) { 129 } else { 133 });
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(if ((l.v196 as i64) != 0_i64) { 135 } else { 150 });
        }
        135 => {
            l.v202 = (l.v199.wrapping_add(((8_i64.wrapping_mul((l.v3 as i64))).wrapping_add(640_i64))));
            return Some(if (((l.v196 as i64) & 7_i64) != 0_i64) { 136 } else { 144 });
        }
        136 => {
            l.v203 = 0_i64;
            return Some(137);
        }
        137 => {
            l.v26 = l.v202;
            l.v202 = (l.v202.wrapping_add(632_i64));
            l.v203 = (l.v203 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v196 as i64) & 7_i64) != l.v203) { 137 } else { 138 });
        }
        138 => {
            l.v204 = (((l.v196 as i64).wrapping_sub(l.v203)) as u64);
            l.v197 = ((l.v3 as i64) as u64);
            return Some(if ((l.v196 as i64) >= 8_i64) { 139 } else { 143 });
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v26 = (((((((l.v202.wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64));
            l.v202 = (l.v26.wrapping_add(632_i64));
            l.v204 = ((l.v204 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v204 as i64) != 0_i64) { 140 } else { 142 });
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(148);
        }
        144 => {
            l.v204 = ((l.v196 as i64) as u64);
            l.v197 = ((l.v3 as i64) as u64);
            return Some(if ((l.v196 as i64) >= 8_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(141);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v3 = (0_i64 as u64);
            return Some(151);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v197 = (0_i64 as u64);
            l.v26 = l.v199;
            return Some(151);
        }
        151 => {
            l.v198 = (l.v242.wrapping_sub(1_i64));
            let _ = (l.v237, l.v199);
            let _ = ((l.v237.wrapping_add(8_i64)), (l.v196 as i64));
            let _ = ((l.v237.wrapping_add(16_i64)), (l.v197 as i64));
            let _ = sub_594a30(&[0_i64]);
            l.v196 = (0_i64 as u64);
            l.v242 = l.v198;
            l.v195 = l.v26;
            return Some(if (l.v198 == 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(176);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(105);
        }
        155 => {
            l.v201 = ((l.v3 as i64) as u64);
            return Some(if ((l.v3 as i64) < 8_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(124);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part4(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19aaf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v195 = ((((((((l.v195.wrapping_add(79_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64));
            l.v201 = ((l.v201 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v201 as i64) != 0_i64) { 159 } else { 161 });
        }
        161 => {
            return Some(124);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(if (l.v2 != 0_i64) { 164 } else { 182 });
        }
        164 => {
            return Some(if ((l.v3 as i64) != 0_i64) { 165 } else { 175 });
        }
        165 => {
            return Some(if (((l.v3 as i64) & 7_i64) != 0_i64) { 166 } else { 169 });
        }
        166 => {
            l.v215 = 0_i64;
            return Some(167);
        }
        167 => {
            l.v195 = (l.v195.wrapping_add(79_i64));
            l.v215 = (l.v215 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v3 as i64) & 7_i64) != l.v215) { 167 } else { 168 });
        }
        168 => {
            l.v205 = (((l.v3 as i64).wrapping_sub(l.v215)) as u64);
            return Some(170);
        }
        169 => {
            l.v205 = ((l.v3 as i64) as u64);
            return Some(170);
        }
        170 => {
            return Some(if ((l.v3 as i64) >= 8_i64) { 171 } else { 174 });
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v195 = ((((((((l.v195.wrapping_add(79_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64));
            l.v205 = ((l.v205 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v205 as i64) != 0_i64) { 172 } else { 173 });
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v216 = (l.v195.wrapping_add(44_i64));
            return Some(if (l.v216 != 0_i64) { 177 } else { 180 });
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v217 = l.v216;
            let _ = free(&[0_i64]);
            l.v216 = (l.v217.wrapping_add(44_i64));
            l.v195 = l.v217;
            return Some(if (l.v216 != 0_i64) { 178 } else { 179 });
        }
        179 => {
            return Some(181);
        }
        180 => {
            l.v217 = l.v195;
            return Some(181);
        }
        181 => {
            let _ = free(&[0_i64]);
            return Some(182);
        }
        182 => {
            l.v207 = l.v236;
            return Some(183);
        }
        183 => {
            l.v25 = sub_19aaf0(&[0_i64]);
            return Some(184);
        }
        184 => {
            l.v212 = l.v25;
            return Some(185);
        }
        185 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 186 } else { 187 });
        }
        186 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(187);
        }
        187 => {
            return Some(if (l.v212 == 1_i64) { 188 } else { 191 });
        }
        188 => {
            l.v218 = ((l.v212.wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v218.wrapping_sub(2_i64)) >= 2_i64) && (l.v218 != 0_i64)) { 189 } else { 190 });
        }
        189 => {
            let _ = (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v212.wrapping_add(8_i64))]); 0_i64 }).wrapping_sub(1_i64));
            return Some(190);
        }
        190 => {
            return Some(194);
        }
        191 => {
            return Some(if ((l.v212 == 0_i64) && ((l.v212.wrapping_add(16_i64)) != 0_i64)) { 192 } else { 193 });
        }
        192 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v212.wrapping_add(8_i64))]); 0_i64 })]);
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            let _ = free(&[0_i64]);
            l.v50 = (0_i64 as i8);
            l.v38 = l.v226;
            return Some(if ((l.v234 as i64) == 0_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(227);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(225);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v46 = 4294977024_i64;
            return Some(if ((l.v222 as i64) < (l.ptr.wrapping_add(4_i64))) { 200 } else { 220 });
        }
        _ => None,
    }
}

// split-helper 6/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part5(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_594a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v47 = ((l.v222 as i64).wrapping_add(1_i64));
            return Some(201);
        }
        201 => {
            return Some(if true { 202 } else { 209 });
        }
        202 => {
            l.v48 = (((l.ptr.wrapping_add(3_i64)).wrapping_add((l.v47.wrapping_sub(1_i64)))) as u64);
            return Some(if (((l.v48 as i64) > 32_i64) || (!(_bittest64(&[l.v46, (l.v48 as i64)]) != 0_i64))) { 203 } else { 205 });
        }
        203 => {
            return Some(209);
        }
        204 => {
            return Some(205);
        }
        205 => {
            let _ = ((l.v222 as i64), l.v47);
            l.v49 = (((l.v47.wrapping_sub((l.ptr.wrapping_add(4_i64)))).wrapping_add(1_i64)) as u64);
            l.v47 = (l.v47 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v49 as i64) == 1_i64) { 206 } else { 208 });
        }
        206 => {
            return Some(221);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(201);
        }
        209 => {
            let _ = (l.v237, 22_i64);
            l.v208 = sub_1776a30(&[(0_i64.wrapping_add(3_i64)), 0_i64, (0_i64.wrapping_add(3_i64))]);
            l.v212 = sub_21cac0(&[0_i64, 0_i64]);
            return Some(if (l.v2 != 0_i64) { 210 } else { 211 });
        }
        210 => {
            let _ = ((l.v237.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v237.wrapping_add(16_i64)), l.v2);
            let _ = ((l.v237.wrapping_add(24_i64)), (l.v3 as i64));
            l.v238 = 0_i64;
            let _ = ((l.v239 as i64), l.v2);
            let _ = (((l.v239 as i64).wrapping_add(1_i64)), (l.v3 as i64));
            l.v213 = 1_i64;
            l.v214 = l.v242;
            return Some(212);
        }
        211 => {
            l.v213 = 0_i64;
            l.v214 = 0_i64;
            return Some(212);
        }
        212 => {
            let _ = (l.v237, l.v213);
            let _ = ((l.v237.wrapping_add(32_i64)), l.v213);
            l.v240 = l.v214;
            l.v3 = (l.v237 as u64);
            return Some(213);
        }
        213 => {
            return Some(if true { 214 } else { 218 });
        }
        214 => {
            let _ = sub_17772f0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(4_i64)), 0_i64, ({ let _ = (0_i64, [((l.v222 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64]);
            return Some(if ((l.v298.wrapping_add(0_i64)) == 0_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(218);
        }
        216 => {
            return Some(217);
        }
        217 => {
            let _ = sub_594a30(&[0_i64]);
            return Some(213);
        }
        218 => {
            return Some(185);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 222 } else { 223 });
        }
        222 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(223);
        }
        223 => {
            l.v50 = (1_i64 as i8);
            return Some(if ((l.v234 as i64) != 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(225);
        }
        225 => {
            let _ = free(&[0_i64]);
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(if ((l.v50 as i64) == 0_i64) { 228 } else { 229 });
        }
        228 => {
            l.v2 = 0_i64;
            l.v242 = 0_i64;
            return Some(229);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v246 = l.v2;
            return Some(if (l.v38 != 0_i64) { 231 } else { 235 });
        }
        231 => {
            l.v51 = ((l.v38.wrapping_add(712_i64)) as i32);
            l.v52 = malloc(&[0_i64]);
            return Some(if (l.v52 == 0_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(276);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(239);
        }
        235 => {
            l.v51 = (0_i64 as i32);
            l.v52 = malloc(&[0_i64]);
            return Some(if (l.v52 == 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(276);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v54 = l.v52;
            l.v295 = (-9223372036854775806_i64 as u64);
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) != 0_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part6(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_631530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6319a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c8e00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = ((l.v237.wrapping_add(8_i64)), 1_i64);
            let _ = ((l.v237.wrapping_add(16_i64)), -1_i64);
            let _ = (l.v237, -9223372036854775806_i64);
            return Some(248);
        }
        241 => {
            return Some(if ((l.v38 != 0_i64) && ((l.v38.wrapping_add(9_i64)) != 0_i64)) { 242 } else { 243 });
        }
        242 => {
            l.v53 = ((l.v38.wrapping_add(8_i64)) as f64);
            l.v55 = 1_i64;
            return Some(244);
        }
        243 => {
            l.v55 = 0_i64;
            return Some(244);
        }
        244 => {
            let _ = sub_7c8e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v51 as i64) != 0_i64) { 245 } else { 247 });
        }
        245 => {
            let _ = sub_7c8e00(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(249);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            return Some(249);
        }
        249 => {
            let _ = ((l.v54.wrapping_add(4_i64)), (l.v237.wrapping_add(32_i64)));
            l.v56 = (l.v237 as i128);
            let _ = ((l.v54.wrapping_add(1_i64)), (l.v237.wrapping_add(16_i64)));
            let _ = (l.v54, (l.v56 as i64));
            let _ = qmemcpy(&[(l.v54.wrapping_add(5_i64)), l.ptr, 40_i64]);
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v57 = (l.ptr.wrapping_add(0_i64));
            l.v319 = l.v54;
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 250 } else { 252 });
        }
        250 => {
            return Some(256);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v58 = (l.ptr.wrapping_add(1_i64));
            l.v59 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 253 } else { 261 });
        }
        253 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 254 } else { 255 });
        }
        254 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(255);
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v61 = (1_i64 != 0_i64);
            l.v236 = 0_i64;
            l.v2 = 0_i64;
            l.v62 = malloc(&[0_i64]);
            return Some(if (l.v62 == 0_i64) { 257 } else { 259 });
        }
        257 => {
            return Some(276);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(278);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v226 = (((((l.v226 as i64) >> 32) << 32) | (((l.v51 as i64) as u32) as i64)));
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.ptr.wrapping_add(2_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(4_i64)), l.v58);
            let _ = ((l.v222 as i64), l.v59);
            let _ = sub_631530(&[0_i64, 0_i64]);
            l.v60 = l.v237;
            return Some(if (l.v237 != -1_i64) { 262 } else { 267 });
        }
        262 => {
            l.v236 = (l.v237.wrapping_add(8_i64));
            l.v2 = (0_i64.wrapping_add(16_i64));
            return Some(if (l.v57 == 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(271);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(269);
        }
        266 => {
            return Some(267);
        }
        267 => {
            let _ = sub_6319a0(&[0_i64]);
            return Some(if (l.v57 != 0_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(269);
        }
        269 => {
            let _ = free(&[0_i64]);
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(if (l.v60 == -1_i64) { 272 } else { 273 });
        }
        272 => {
            l.v61 = (1_i64 != 0_i64);
            l.v236 = 0_i64;
            l.v2 = 0_i64;
            return Some(274);
        }
        273 => {
            l.v61 = ((if (l.v60 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(274);
        }
        274 => {
            l.v51 = ((((((l.v51 as i64) >> 8) << 8) | ((l.v226 as u8) as i64))) as i32);
            l.v62 = malloc(&[0_i64]);
            return Some(if (l.v62 == 0_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(276);
        }
        276 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(277);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v64 = l.v62;
            l.v233 = ((l.v61 as i64) != 0_i64);
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) != 0_i64) { 279 } else { 281 });
        }
        279 => {
            l.v63 = (0_i64 as i128);
            l.v65 = 1_i64;
            l.v66 = -1_i64;
            l.v67 = -9223372036854775806_i64;
            l.v68 = -9223372036854775806_i64;
            return Some(324);
        }
        _ => None,
    }
}

// split-helper 8/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part7(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c9060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(if (l.v2 == 0_i64) { 282 } else { 284 });
        }
        282 => {
            l.v67 = -9223372036854775806_i64;
            l.v68 = -9223372036854775808_i64;
            l.v65 = 1_i64;
            l.v66 = -1_i64;
            return Some(324);
        }
        283 => {
            return Some(284);
        }
        284 => {
            let _ = sub_7c9060(&[0_i64, 0_i64]);
            let _ = qmemcpy(&[l.ptr, l.v237, 0_i64]);
            l.v69 = ((l.v237 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v237 ^ -9223372036854775808_i64) == 4_i64) { 285 } else { 289 });
        }
        285 => {
            return Some(if ((l.ptr.wrapping_add(1_i64)) != ((-2.0_f64).to_bits() as i64)) { 286 } else { 288 });
        }
        286 => {
            return Some(294);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(300);
        }
        289 => {
            return Some(if ((l.v69 as i64) != 3_i64) { 290 } else { 296 });
        }
        290 => {
            return Some(if (((l.v69 as i64) == 2_i64) && (((((l.ptr.wrapping_add(1_i64)) as u8) as i64) != 0_i64) && ((((l.ptr.wrapping_add(2_i64)) as i32) as i64) == ((-2.0_f64).to_bits() as i64)))) { 291 } else { 293 });
        }
        291 => {
            return Some(301);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v226 = l.v237;
            l.v234 = ((l.ptr.wrapping_add(1_i64)) as i128);
            let _ = (l.v237, (l.ptr.wrapping_add(3_i64)));
            return Some(302);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(if ((l.ptr.wrapping_add(1_i64)) != ((-2.0_f64).to_bits() as i64)) { 297 } else { 299 });
        }
        297 => {
            return Some(294);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(301);
        }
        301 => {
            let _ = sub_60a220(&[0_i64]);
            l.v234 = (0_i64 as i128);
            l.v226 = -9223372036854775806_i64;
            return Some(302);
        }
        302 => {
            let _ = (l.v274, l.v237);
            l.v235 = (((-0.0_f64).to_bits() as i64) as f64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_60a220(&[0_i64]);
            l.v65 = 1_i64;
            l.v66 = -1_i64;
            return Some(if (l.v2 != (0_i64.wrapping_add(1_i64))) { 303 } else { 322 });
        }
        303 => {
            let _ = sub_7c9060(&[0_i64, (0_i64.wrapping_add(32_i64))]);
            let _ = qmemcpy(&[l.v237, l.ptr, 0_i64]);
            l.v67 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -2_i64) { 304 } else { 321 });
        }
        304 => {
            return Some(if (((l.v51 as i64) & (if ((l.ptr.wrapping_add(0_i64)) != (l.v235 as i64)) { 1_i64 } else { 0_i64 })) == 1_i64) { 305 } else { 320 });
        }
        305 => {
            l.v65 = (l.v237.wrapping_add(8_i64));
            l.v66 = (l.v237.wrapping_add(16_i64));
            l.v70 = ((l.ptr.wrapping_add(0_i64)) ^ (l.v235 as i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)) ^ (l.v235 as i64)) == 4_i64) { 306 } else { 307 });
        }
        306 => {
            l.v71 = ((l.v237.wrapping_add(8_i64)) as f64);
            l.v68 = l.v226;
            return Some(314);
        }
        307 => {
            l.v68 = l.v226;
            return Some(if (l.v70 == 3_i64) { 308 } else { 309 });
        }
        308 => {
            l.v71 = ((l.v237.wrapping_add(8_i64)) as f64);
            return Some(313);
        }
        309 => {
            return Some(if ((l.v70 != 2_i64) || (((l.v237.wrapping_add(8_i64)) & 1_i64) == 0_i64)) { 310 } else { 312 });
        }
        310 => {
            return Some(318);
        }
        311 => {
            return Some(312);
        }
        312 => {
            l.v71 = ((l.v237.wrapping_add(16_i64)) as f64);
            return Some(313);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(if ((l.v71 as i64) == ((-2.0_f64).to_bits() as i64)) { 315 } else { 317 });
        }
        315 => {
            let _ = sub_60a220(&[0_i64]);
            l.v68 = l.v226;
            l.v66 = -1_i64;
            l.v65 = 1_i64;
            l.v67 = -9223372036854775806_i64;
            return Some(323);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(318);
        }
        318 => {
            let _ = (l.v298, (l.v237.wrapping_add(24_i64)));
            return Some(323);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part8(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_799ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = sub_60a220(&[0_i64]);
            return Some(321);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v67 = -9223372036854775806_i64;
            l.v68 = l.v226;
            return Some(323);
        }
        323 => {
            l.v63 = ((l.v234 as i64) as i128);
            return Some(324);
        }
        324 => {
            let _ = (l.v64, l.v68);
            let _ = ((l.v64.wrapping_add(8_i64)), (l.v63 as i64));
            let _ = ((l.v64.wrapping_add(24_i64)), l.v274);
            let _ = ((l.v64.wrapping_add(5_i64)), l.v67);
            let _ = ((l.v64.wrapping_add(6_i64)), l.v65);
            let _ = ((l.v64.wrapping_add(7_i64)), l.v66);
            l.v318 = l.v64;
            let _ = ((l.v64.wrapping_add(4_i64)), l.v298);
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v72 = (l.ptr.wrapping_add(0_i64));
            l.v73 = ((l.v244 as i64).wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 325 } else { 332 });
        }
        325 => {
            l.v74 = (l.ptr.wrapping_add(1_i64));
            l.v75 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 326 } else { 329 });
        }
        326 => {
            return Some(327);
        }
        327 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), (0_i64.wrapping_add(10_i64)));
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = (l.v237, -1_i64);
            let _ = ((l.v237.wrapping_add(8_i64)), l.v72);
            let _ = ((l.v237.wrapping_add(16_i64)), l.v74);
            let _ = ((l.v237.wrapping_add(24_i64)), l.v75);
            let _ = sub_60a220(&[0_i64]);
            return Some(340);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 330 } else { 331 });
        }
        330 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(331);
        }
        331 => {
            return Some(332);
        }
        332 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v72 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 333 } else { 339 });
        }
        333 => {
            l.v74 = (l.ptr.wrapping_add(1_i64));
            l.v75 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 334 } else { 336 });
        }
        334 => {
            return Some(327);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 337 } else { 338 });
        }
        337 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(338);
        }
        338 => {
            return Some(339);
        }
        339 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), (0_i64.wrapping_add(10_i64)));
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = ((l.v237.wrapping_add(32_i64)), (l.ptr.wrapping_add(4_i64)));
            let _ = (l.v237, -9223372036854775806_i64);
            let _ = ((l.v237.wrapping_add(16_i64)), __PAIR128__(&[(l.ptr.wrapping_add(3_i64)), 2482_i64]));
            return Some(340);
        }
        340 => {
            l.v76 = sub_a4a440(&[(0_i64.wrapping_add(3265_i64)), 0_i64, 0_i64]);
            return Some(if (l.v76 != 0_i64) { 341 } else { 348 });
        }
        341 => {
            l.v77 = (l.v76 as u64);
            l.v78 = ((l.v73.wrapping_add(3279_i64)) as u64);
            return Some(if ((l.v77 as i64) >= (l.v78 as i64)) { 342 } else { 344 });
        }
        342 => {
            return Some(35);
        }
        343 => {
            return Some(344);
        }
        344 => {
            let _ = sub_799ec0(&[0_i64, ((0_i64.wrapping_add(3278_i64)).wrapping_add((32_i64.wrapping_mul((l.v77 as i64)))))]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 345 } else { 347 });
        }
        345 => {
            return Some(356);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(359);
        }
        348 => {
            l.v79 = sub_a4a440(&[(0_i64.wrapping_add(3265_i64)), 0_i64, 0_i64]);
            return Some(if (l.v79 == 0_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(356);
        }
        350 => {
            return Some(351);
        }
        351 => {
            l.v80 = (l.v79 as u64);
            l.v81 = ((l.v73.wrapping_add(3276_i64)) as u64);
            return Some(if ((l.v80 as i64) >= (l.v81 as i64)) { 352 } else { 354 });
        }
        352 => {
            return Some(392);
        }
        353 => {
            return Some(354);
        }
        354 => {
            let _ = sub_799ec0(&[0_i64, ((0_i64.wrapping_add(3275_i64)).wrapping_add((32_i64.wrapping_mul((l.v80 as i64)))))]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 355 } else { 358 });
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v261 = (0_i64 as f64);
            return Some(371);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            l.v82 = ((l.ptr.wrapping_add(0_i64)) as u8);
            l.v83 = (l.ptr.wrapping_add(1_i64));
            l.v226 = (l.ptr.wrapping_add(2_i64));
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v84 = (l.v298.wrapping_add(1_i64));
            l.v261 = (sub_a33850(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]) as f64);
            return Some(if ((l.v298.wrapping_add(0_i64)) != 0_i64) { 360 } else { 361 });
        }
        _ => None,
    }
}

// split-helper 10/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part9(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = free(&[0_i64]);
            return Some(361);
        }
        361 => {
            l.v89 = (4_i64 as i8);
            return Some(if ((l.v82 as i64) >= 6_i64) { 362 } else { 363 });
        }
        362 => {
            l.v89 = (((l.v82 as i64).wrapping_sub(6_i64)) as i8);
            return Some(363);
        }
        363 => {
            return Some(if ((l.v89 as i64) >= 3_i64) { 364 } else { 370 });
        }
        364 => {
            return Some(if ((l.v89 as i64) == 3_i64) { 365 } else { 368 });
        }
        365 => {
            return Some(if (l.v83 != 0_i64) { 366 } else { 367 });
        }
        366 => {
            let _ = free(&[0_i64]);
            return Some(367);
        }
        367 => {
            return Some(369);
        }
        368 => {
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v82 as i64).wrapping_sub(6_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(369);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(371);
        }
        371 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v90 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 372 } else { 374 });
        }
        372 => {
            return Some(378);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v91 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 375 } else { 383 });
        }
        375 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 376 } else { 377 });
        }
        376 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(377);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v93 = malloc(&[0_i64]);
            return Some(if (l.v93 != 0_i64) { 379 } else { 381 });
        }
        379 => {
            l.v91 = l.v93;
            let _ = (l.v93, 48_i64);
            let _ = ((l.v94 as i64), sub_a33cc0(&[0_i64, 0_i64, 0_i64]));
            l.v234 = ((l.v94 as i64) as i128);
            return Some(385);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(34);
        }
        382 => {
            return Some(383);
        }
        383 => {
            let _ = ((l.v92 as i64), sub_a33cc0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]));
            l.v234 = ((l.v92 as i64) as i128);
            return Some(if (l.v90 != 0_i64) { 384 } else { 386 });
        }
        384 => {
            return Some(385);
        }
        385 => {
            let _ = free(&[0_i64]);
            return Some(386);
        }
        386 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v95 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 387 } else { 393 });
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v99 = malloc(&[0_i64]);
            return Some(if (l.v99 != 0_i64) { 389 } else { 391 });
        }
        389 => {
            l.v96 = l.v99;
            let _ = (l.v99, 12589_i64);
            let _ = ((l.v100 as i64), sub_a33cc0(&[0_i64, 0_i64, 0_i64]));
            l.v249 = ((l.v100 as i64) as i128);
            l.v98 = ((l.v244 as i64).wrapping_add(0_i64));
            return Some(400);
        }
        390 => {
            return Some(391);
        }
        391 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(392);
        }
        392 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(393);
        }
        393 => {
            l.v96 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 394 } else { 398 });
        }
        394 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 395 } else { 396 });
        }
        395 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(396);
        }
        396 => {
            return Some(388);
        }
        397 => {
            return Some(398);
        }
        398 => {
            let _ = ((l.v97 as i64), sub_a33cc0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]));
            l.v249 = ((l.v97 as i64) as i128);
            l.v98 = ((l.v244 as i64).wrapping_add(0_i64));
            return Some(if (l.v95 != 0_i64) { 399 } else { 401 });
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part10(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = free(&[0_i64]);
            return Some(401);
        }
        401 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v102 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 402 } else { 408 });
        }
        402 => {
            l.v103 = (l.ptr.wrapping_add(1_i64));
            l.v104 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 403 } else { 405 });
        }
        403 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            l.v105 = l.v102;
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            l.v290 = l.v105;
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v105);
            l.v98 = ((l.v244 as i64).wrapping_add(0_i64));
            l.v291 = l.v103;
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v103);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v104);
            l.v289 = (-1_i64 as u64);
            return Some(409);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 406 } else { 407 });
        }
        406 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            l.v290 = 1_i64;
            l.v291 = -1_i64;
            l.v289 = (-9223372036854775806_i64 as u64);
            return Some(409);
        }
        409 => {
            l.v106 = ((l.v241 as i64) as u64);
            return Some(if ((l.v241 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 410 } else { 411 });
        }
        410 => {
            l.v106 = (9223372036854775807_i64 as u64);
            return Some(411);
        }
        411 => {
            l.v323 = ((l.ptr.wrapping_add(3_i64)) as i128);
            l.v317 = ((l.v106 as i64) as u64);
            let _ = ((l.v107 as i64), ((l.v106 as i64).wrapping_shr((63_i64 as u32))));
            l.v108 = (-9223372036854775804_i64 as u64);
            l.v109 = ((l.v241 as i64) as f64);
            return Some(if (((l.v241 as i64).wrapping_shr((53_i64 as u32))) == 0_i64) { 412 } else { 413 });
        }
        412 => {
            l.v109 = ((l.v107 as i64) as f64);
            return Some(413);
        }
        413 => {
            l.v316 = ((l.v109 as i64) as f64);
            l.v294 = (-9223372036854775804_i64 as u64);
            return Some(if (((l.v241 as i64).wrapping_shr((53_i64 as u32))) == 0_i64) { 414 } else { 415 });
        }
        414 => {
            l.v108 = (-9223372036854775806_i64 as u64);
            return Some(415);
        }
        415 => {
            l.v315 = ((l.v108 as i64) as u64);
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) == 0_i64) { 416 } else { 452 });
        }
        416 => {
            l.v235 = ((l.v237.wrapping_add(8_i64)) as f64);
            l.v248 = (l.v237.wrapping_add(16_i64));
            l.v263 = (l.v237 as u64);
            l.v112 = ((l.v237 ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v237 ^ -9223372036854775808_i64) == 4_i64) { 417 } else { 421 });
        }
        417 => {
            return Some(if ((l.v235 as i64) != ((-2.0_f64).to_bits() as i64)) { 418 } else { 420 });
        }
        418 => {
            return Some(426);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(449);
        }
        421 => {
            return Some(if ((l.v112 as i64) != 3_i64) { 422 } else { 445 });
        }
        422 => {
            return Some(if (((l.v112 as i64) == 2_i64) && ((((((l.v235 as i64) as u8) as i64) & 1_i64) != 0_i64) && (l.v248 == ((-2.0_f64).to_bits() as i64)))) { 423 } else { 425 });
        }
        423 => {
            return Some(450);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v324 = ((l.v237.wrapping_add(24_i64)) as i128);
            return Some(427);
        }
        427 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v241 = ((l.ptr.wrapping_add(0_i64)) as u64);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 428 } else { 434 });
        }
        428 => {
            l.v113 = (l.ptr.wrapping_add(1_i64));
            l.v114 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 429 } else { 431 });
        }
        429 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            l.v115 = l.v113;
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.v241 as i64));
            l.v260 = l.v115;
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v115);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v114);
            l.v259 = (-1_i64 as u64);
            return Some(435);
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(if ((l.v241 as i64) != 0_i64) { 432 } else { 433 });
        }
        432 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(433);
        }
        433 => {
            return Some(434);
        }
        434 => {
            l.v241 = (1_i64 as u64);
            l.v260 = -1_i64;
            l.v259 = (-9223372036854775806_i64 as u64);
            return Some(435);
        }
        435 => {
            l.v325 = ((l.ptr.wrapping_add(3_i64)) as i128);
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v116 = (l.ptr.wrapping_add(0_i64));
            let _ = ((l.v111 as i64), (_mm_load_si128(&[(l.v245 as i64)]).wrapping_add(0_i64)));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 436 } else { 443 });
        }
        436 => {
            l.v117 = (l.ptr.wrapping_add(1_i64));
            l.v118 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 437 } else { 440 });
        }
        437 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            l.v119 = l.v117;
            l.v120 = l.v116;
            let _ = sub_60a220(&[0_i64]);
            l.v110 = l.v120;
            l.v98 = ((l.v244 as i64).wrapping_add(0_i64));
            let _ = ((l.v111 as i64), (_mm_load_si128(&[(l.v245 as i64)]).wrapping_add(0_i64)));
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v120);
            l.v258 = l.v119;
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v119);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v118);
            l.v257 = (-1_i64 as u64);
            return Some(438);
        }
        438 => {
            l.v326 = ((l.ptr.wrapping_add(3_i64)) as i128);
            return Some(453);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part11(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c98f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 441 } else { 442 });
        }
        441 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            let _ = ((l.v111 as i64), (_mm_load_si128(&[(l.v245 as i64)]).wrapping_add(0_i64)));
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            l.v110 = 1_i64;
            l.v258 = -1_i64;
            l.v257 = (-9223372036854775806_i64 as u64);
            return Some(438);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(if ((l.v235 as i64) != ((-2.0_f64).to_bits() as i64)) { 446 } else { 448 });
        }
        446 => {
            return Some(426);
        }
        447 => {
            return Some(448);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(450);
        }
        450 => {
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.v235 as i64), 1_i64);
            l.v248 = -1_i64;
            l.v263 = (-9223372036854775806_i64 as u64);
            return Some(427);
        }
        451 => {
            return Some(452);
        }
        452 => {
            l.v260 = -1_i64;
            l.v241 = (1_i64 as u64);
            l.v259 = (-9223372036854775806_i64 as u64);
            l.v248 = -1_i64;
            let _ = ((l.v235 as i64), 1_i64);
            l.v263 = (-9223372036854775806_i64 as u64);
            l.v258 = -1_i64;
            l.v110 = 1_i64;
            l.v257 = (-9223372036854775806_i64 as u64);
            let _ = ((l.v111 as i64), (_mm_load_si128(&[(l.v245 as i64)]).wrapping_add(0_i64)));
            return Some(453);
        }
        453 => {
            l.v314 = l.v110;
            l.v226 = (l.v98.wrapping_add(26096_i64));
            l.v293 = ((l.v111 as i64) as f64);
            return Some(if (((((l.v111 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) || ((({ l.v111 = (sub_1fa2550(&[0_i64, 0_i64]) as f64); (l.v111 as i64) }) != (l.v245 as i64)) || ({ let _ = ({ l.v111 = ((l.v245 as i64) as f64); (l.v111 as i64) }); (fabs(&[(l.v245 as i64)]) > ((9.007199254740991e15_f64).to_bits() as i64)) }))) { 454 } else { 455 });
        }
        454 => {
            l.v288 = (-9223372036854775804_i64 as u64);
            return Some(458);
        }
        455 => {
            l.v121 = ((l.v245 as i64) as u64);
            return Some(if ((l.v245 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 456 } else { 457 });
        }
        456 => {
            l.v121 = (9223372036854775807_i64 as u64);
            return Some(457);
        }
        457 => {
            l.v301 = ((l.v121 as i64) as u64);
            let _ = ((l.v293 as i64), ((l.v121 as i64).wrapping_shr((63_i64 as u32))));
            l.v288 = (-9223372036854775806_i64 as u64);
            return Some(458);
        }
        458 => {
            l.v232 = ((l.v98.wrapping_add(57408_i64)) as i8);
            l.v231 = (sub_7c98f0(&[(0_i64.wrapping_add(26096_i64)), 0_i64, 0_i64, 0_i64]) as i8);
            return Some(if ((l.v98.wrapping_add(54672_i64)) == 1_i64) { 459 } else { 468 });
        }
        459 => {
            l.v123 = (_mm_loadl_epi64(&[(l.v98.wrapping_add(54680_i64))]) as i128);
            l.v262 = ((l.v123 as i64).wrapping_add(0_i64));
            return Some(if ((((((l.v123 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) || (({ let _ = ({ l.v244 = ((l.v123 as i64) as i128); (l.v244 as i64) }); (({ l.v128 = (sub_1fa2550(&[0_i64, 0_i64]) as f64); (l.v128 as i64) }) != (l.v244 as i64)) }) || (fabs(&[(l.v244 as i64)]) > ((9.007199254740991e15_f64).to_bits() as i64)))) { 460 } else { 461 });
        }
        460 => {
            l.v256 = (-9223372036854775804_i64 as u64);
            return Some(464);
        }
        461 => {
            l.v129 = ((l.v244 as i64) as u64);
            return Some(if ((l.v244 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 462 } else { 463 });
        }
        462 => {
            l.v129 = (9223372036854775807_i64 as u64);
            return Some(463);
        }
        463 => {
            l.v276 = (l.v129 as i64);
            l.v262 = ((l.v129 as i64).wrapping_shr((63_i64 as u32)));
            l.v256 = (-9223372036854775806_i64 as u64);
            return Some(464);
        }
        464 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) != 0_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(470);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(473);
        }
        468 => {
            l.v276 = 1_i64;
            l.v262 = 0_i64;
            l.v256 = (-9223372036854775806_i64 as u64);
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) != 0_i64) { 469 } else { 472 });
        }
        469 => {
            return Some(470);
        }
        470 => {
            l.v255 = 1_i64;
            l.v127 = -1_i64;
            l.v254 = (-9223372036854775806_i64 as u64);
            return Some(484);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(473);
        }
        473 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v124 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 474 } else { 476 });
        }
        474 => {
            return Some(480);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v125 = (l.ptr.wrapping_add(1_i64));
            l.v126 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 477 } else { 482 });
        }
        477 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 478 } else { 479 });
        }
        478 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(479);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part12(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v255 = 1_i64;
            l.v127 = -1_i64;
            l.v254 = (-9223372036854775806_i64 as u64);
            return Some(483);
        }
        481 => {
            return Some(482);
        }
        482 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            l.v267 = l.v125;
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            l.v255 = l.v124;
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v124);
            l.v127 = l.v267;
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v267);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v126);
            l.v254 = (-1_i64 as u64);
            return Some(483);
        }
        483 => {
            l.v327 = ((l.ptr.wrapping_add(3_i64)) as i128);
            return Some(484);
        }
        484 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v131 as i64), (_mm_load_si128(&[(l.v234 as i64)]).wrapping_add(0_i64)));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 485 } else { 488 });
        }
        485 => {
            return Some(486);
        }
        486 => {
            l.v286 = (0_i64.wrapping_add(1_i64));
            l.v287 = -1_i64;
            l.v285 = (-9223372036854775806_i64 as u64);
            return Some(494);
        }
        487 => {
            return Some(488);
        }
        488 => {
            l.v130 = (l.ptr.wrapping_add(1_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 489 } else { 493 });
        }
        489 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 490 } else { 491 });
        }
        490 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            let _ = ((l.v131 as i64), (_mm_load_si128(&[(l.v234 as i64)]).wrapping_add(0_i64)));
            return Some(491);
        }
        491 => {
            return Some(486);
        }
        492 => {
            return Some(493);
        }
        493 => {
            l.v304 = (l.ptr.wrapping_add(2_i64));
            l.v286 = (l.ptr.wrapping_add(0_i64));
            l.v287 = (l.ptr.wrapping_add(1_i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.v131 as i64), (_mm_load_si128(&[(l.v234 as i64)]).wrapping_add(0_i64)));
            l.v285 = (-1_i64 as u64);
            return Some(494);
        }
        494 => {
            l.v292 = ((l.v131 as i64) as f64);
            return Some(if (((((l.v131 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) || ((({ l.v132 = (sub_1fa2550(&[0_i64, 0_i64]) as f64); (l.v132 as i64) }) != (l.v234 as i64)) || (fabs(&[(l.v234 as i64)]) > ((9.007199254740991e15_f64).to_bits() as i64)))) { 495 } else { 496 });
        }
        495 => {
            l.v284 = (-9223372036854775804_i64 as u64);
            return Some(499);
        }
        496 => {
            l.v133 = ((l.v234 as i64) as u64);
            return Some(if ((l.v234 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 497 } else { 498 });
        }
        497 => {
            l.v133 = (9223372036854775807_i64 as u64);
            return Some(498);
        }
        498 => {
            l.v300 = ((l.v133 as i64) as u64);
            let _ = ((l.v292 as i64), ((l.v133 as i64).wrapping_shr((63_i64 as u32))));
            l.v284 = (-9223372036854775806_i64 as u64);
            return Some(499);
        }
        499 => {
            l.v267 = l.v127;
            let _ = ((l.v134 as i64), (_mm_load_si128(&[(l.v249 as i64)]).wrapping_add(0_i64)));
            l.v135 = ((l.v134 as i64) as f64);
            return Some(if (((((l.v134 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) || ((({ l.v138 = (sub_1fa2550(&[0_i64, 0_i64]) as f64); (l.v138 as i64) }) != (l.v249 as i64)) || (fabs(&[(l.v249 as i64)]) > ((9.007199254740991e15_f64).to_bits() as i64)))) { 500 } else { 506 });
        }
        500 => {
            l.v283 = ((l.v135 as i64) as u64);
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) == 0_i64) { 501 } else { 503 });
        }
        501 => {
            return Some(512);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v253 = -1_i64;
            l.v251 = 1_i64;
            l.v252 = (-9223372036854775806_i64 as u64);
            l.v136 = -1_i64;
            l.v137 = (0_i64.wrapping_add(1_i64));
            l.v250 = (-9223372036854775806_i64 as u64);
            return Some(531);
        }
        505 => {
            return Some(506);
        }
        506 => {
            l.v139 = ((l.v249 as i64) as u64);
            return Some(if ((l.v249 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 507 } else { 508 });
        }
        507 => {
            l.v139 = (9223372036854775807_i64 as u64);
            return Some(508);
        }
        508 => {
            l.v299 = ((l.v139 as i64) as u64);
            l.v283 = (((l.v139 as i64).wrapping_shr((63_i64 as u32))) as u64);
            l.v294 = (-9223372036854775806_i64 as u64);
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) != 0_i64) { 509 } else { 511 });
        }
        509 => {
            return Some(504);
        }
        510 => {
            return Some(511);
        }
        511 => {
            return Some(512);
        }
        512 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v140 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 513 } else { 519 });
        }
        513 => {
            l.v141 = (l.ptr.wrapping_add(1_i64));
            l.v142 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 514 } else { 516 });
        }
        514 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            l.v143 = l.v140;
            l.v251 = l.v140;
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v143);
            l.v253 = l.v141;
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v141);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v142);
            l.v252 = (-1_i64 as u64);
            return Some(520);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 517 } else { 518 });
        }
        517 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(518);
        }
        518 => {
            return Some(519);
        }
        519 => {
            l.v251 = 1_i64;
            l.v253 = -1_i64;
            l.v252 = (-9223372036854775806_i64 as u64);
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part13(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c98f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v328 = ((l.ptr.wrapping_add(3_i64)) as i128);
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v137 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 521 } else { 524 });
        }
        521 => {
            return Some(522);
        }
        522 => {
            l.v137 = (0_i64.wrapping_add(1_i64));
            l.v136 = -1_i64;
            l.v250 = (-9223372036854775806_i64 as u64);
            return Some(530);
        }
        523 => {
            return Some(524);
        }
        524 => {
            l.v136 = (l.ptr.wrapping_add(1_i64));
            l.v144 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 525 } else { 529 });
        }
        525 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 526 } else { 527 });
        }
        526 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(527);
        }
        527 => {
            return Some(522);
        }
        528 => {
            return Some(529);
        }
        529 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v137);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v136);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v144);
            l.v250 = (-1_i64 as u64);
            return Some(530);
        }
        530 => {
            l.v329 = ((l.ptr.wrapping_add(3_i64)) as i128);
            return Some(531);
        }
        531 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 532 } else { 538 });
        }
        532 => {
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 533 } else { 535 });
        }
        533 => {
            l.v303 = (l.ptr.wrapping_add(2_i64));
            l.v281 = (l.ptr.wrapping_add(0_i64));
            l.v282 = (l.ptr.wrapping_add(1_i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            l.v280 = (-1_i64 as u64);
            return Some(539);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 536 } else { 537 });
        }
        536 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(537);
        }
        537 => {
            return Some(538);
        }
        538 => {
            l.v281 = (0_i64.wrapping_add(1_i64));
            l.v282 = -1_i64;
            l.v280 = (-9223372036854775806_i64 as u64);
            return Some(539);
        }
        539 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 540 } else { 546 });
        }
        540 => {
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 541 } else { 543 });
        }
        541 => {
            l.v302 = (l.ptr.wrapping_add(2_i64));
            l.v278 = (l.ptr.wrapping_add(0_i64));
            l.v279 = (l.ptr.wrapping_add(1_i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            l.v277 = (-1_i64 as u64);
            return Some(547);
        }
        542 => {
            return Some(543);
        }
        543 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 544 } else { 545 });
        }
        544 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(545);
        }
        545 => {
            return Some(546);
        }
        546 => {
            l.v278 = (0_i64.wrapping_add(1_i64));
            l.v279 = -1_i64;
            l.v277 = (-9223372036854775806_i64 as u64);
            return Some(547);
        }
        547 => {
            l.v230 = (sub_7c98f0(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            let _ = ((l.v234 as i64), -1_i64);
            let _ = (((l.v249 as i64).wrapping_add(0_i64)), 1_i64);
            l.v270 = (-9223372036854775806_i64 as u64);
            let _ = (((l.v244 as i64).wrapping_add(0_i64)), 1_i64);
            l.v272 = -1_i64;
            l.v271 = -1_i64;
            l.v147 = 1_i64;
            l.v148 = (-9223372036854775806_i64 as u64);
            l.v312 = l.v137;
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) != 0_i64) { 548 } else { 550 });
        }
        548 => {
            return Some(569);
        }
        549 => {
            return Some(550);
        }
        550 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            let _ = (((l.v244 as i64).wrapping_add(0_i64)), (l.ptr.wrapping_add(0_i64)));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 551 } else { 557 });
        }
        551 => {
            l.v149 = (l.ptr.wrapping_add(1_i64));
            l.v150 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 552 } else { 554 });
        }
        552 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), ((l.v244 as i64).wrapping_add(0_i64)));
            l.v272 = l.v149;
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v149);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v150);
            l.v270 = (-1_i64 as u64);
            return Some(558);
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(if (((l.v244 as i64).wrapping_add(0_i64)) != 0_i64) { 555 } else { 556 });
        }
        555 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(556);
        }
        556 => {
            return Some(557);
        }
        557 => {
            let _ = (((l.v244 as i64).wrapping_add(0_i64)), 1_i64);
            l.v272 = -1_i64;
            l.v270 = (-9223372036854775806_i64 as u64);
            return Some(558);
        }
        558 => {
            l.v330 = ((l.ptr.wrapping_add(3_i64)) as i128);
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 559 } else { 562 });
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part14(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c98f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c9aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v147 = 1_i64;
            l.v271 = -1_i64;
            l.v148 = (-9223372036854775806_i64 as u64);
            return Some(568);
        }
        561 => {
            return Some(562);
        }
        562 => {
            l.v151 = (l.ptr.wrapping_add(1_i64));
            l.v152 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 563 } else { 567 });
        }
        563 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 564 } else { 565 });
        }
        564 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(565);
        }
        565 => {
            return Some(560);
        }
        566 => {
            return Some(567);
        }
        567 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            l.v153 = l.v136;
            l.v154 = (l.ptr.wrapping_add(0_i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v154);
            l.v271 = l.v151;
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v151);
            l.v147 = l.v154;
            l.v136 = l.v153;
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v152);
            l.v148 = (-1_i64 as u64);
            return Some(568);
        }
        568 => {
            l.v146 = (l.ptr.wrapping_add(3_i64));
            l.v331 = ((l.ptr.wrapping_add(3_i64)) as i128);
            return Some(569);
        }
        569 => {
            l.v311 = ((l.v148 as i64) as u64);
            l.v313 = l.v136;
            l.v155 = l.v226;
            l.v229 = (sub_7c98f0(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            l.v228 = (sub_7c98f0(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            l.v227 = (sub_7c98f0(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            l.v158 = (-9223372036854775806_i64 as u64);
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) != 0_i64) { 570 } else { 572 });
        }
        570 => {
            return Some(583);
        }
        571 => {
            return Some(572);
        }
        572 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v159 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 573 } else { 575 });
        }
        573 => {
            return Some(579);
        }
        574 => {
            return Some(575);
        }
        575 => {
            l.v160 = (l.ptr.wrapping_add(1_i64));
            l.v161 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 576 } else { 581 });
        }
        576 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 577 } else { 578 });
        }
        577 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(578);
        }
        578 => {
            return Some(579);
        }
        579 => {
            let _ = (((l.v249 as i64).wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v234 as i64), -1_i64);
            l.v158 = (-9223372036854775806_i64 as u64);
            return Some(582);
        }
        580 => {
            return Some(581);
        }
        581 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            l.v162 = l.v160;
            l.v163 = l.v147;
            l.v164 = l.v159;
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = (((l.v249 as i64).wrapping_add(0_i64)), l.v164);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v164);
            l.v147 = l.v163;
            let _ = ((l.v234 as i64), l.v162);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v162);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v161);
            l.v158 = (-1_i64 as u64);
            return Some(582);
        }
        582 => {
            l.v332 = ((l.ptr.wrapping_add(3_i64)) as i128);
            return Some(583);
        }
        583 => {
            l.v309 = l.v147;
            l.v310 = ((l.v158 as i64) as u64);
            let _ = sub_7c9aa0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_7c9aa0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v269 = 1_i64;
            let _ = sub_7c9aa0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            l.v166 = -1_i64;
            l.v268 = (-9223372036854775806_i64 as u64);
            l.v167 = -1_i64;
            l.v168 = (0_i64.wrapping_add(1_i64));
            l.v169 = (-9223372036854775806_i64 as u64);
            l.v170 = (-9223372036854775806_i64 as u64);
            l.v171 = (0_i64.wrapping_add(1_i64));
            l.v172 = -1_i64;
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) != 0_i64) { 584 } else { 586 });
        }
        584 => {
            return Some(613);
        }
        585 => {
            return Some(586);
        }
        586 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v168 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 587 } else { 593 });
        }
        587 => {
            l.v167 = (l.ptr.wrapping_add(1_i64));
            l.v173 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 588 } else { 590 });
        }
        588 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v168);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v167);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v173);
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), -1_i64);
            return Some(594);
        }
        589 => {
            return Some(590);
        }
        590 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 591 } else { 592 });
        }
        591 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(592);
        }
        592 => {
            return Some(593);
        }
        593 => {
            l.v168 = (0_i64.wrapping_add(1_i64));
            l.v167 = -1_i64;
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), -9223372036854775806_i64);
            return Some(594);
        }
        594 => {
            l.v333 = ((l.ptr.wrapping_add(3_i64)) as i128);
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v174 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 595 } else { 601 });
        }
        595 => {
            l.v175 = (l.ptr.wrapping_add(1_i64));
            l.v176 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 596 } else { 598 });
        }
        596 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            l.v265 = l.v175;
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            l.v269 = l.v174;
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v174);
            l.v166 = l.v265;
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v265);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v176);
            l.v268 = (-1_i64 as u64);
            return Some(602);
        }
        597 => {
            return Some(598);
        }
        598 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 599 } else { 600 });
        }
        599 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part15(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_594a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c98f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            l.v269 = 1_i64;
            l.v166 = -1_i64;
            l.v268 = (-9223372036854775806_i64 as u64);
            return Some(602);
        }
        602 => {
            l.v334 = ((l.ptr.wrapping_add(3_i64)) as i128);
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v177 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 603 } else { 606 });
        }
        603 => {
            return Some(604);
        }
        604 => {
            l.v171 = (0_i64.wrapping_add(1_i64));
            l.v172 = -1_i64;
            l.v170 = (-9223372036854775806_i64 as u64);
            return Some(612);
        }
        605 => {
            return Some(606);
        }
        606 => {
            l.v178 = (l.ptr.wrapping_add(1_i64));
            l.v179 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) == 0_i64) { 607 } else { 611 });
        }
        607 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 608 } else { 609 });
        }
        608 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(609);
        }
        609 => {
            return Some(604);
        }
        610 => {
            return Some(611);
        }
        611 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            l.v264 = l.v178;
            l.v266 = l.v167;
            l.v180 = l.v177;
            let _ = sub_60a220(&[0_i64]);
            l.v172 = l.v264;
            l.v171 = l.v180;
            l.v167 = l.v266;
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v171);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v264);
            let _ = ((l.ptr.wrapping_add(3_i64)), l.v179);
            l.v170 = (-1_i64 as u64);
            return Some(612);
        }
        612 => {
            l.v165 = (l.ptr.wrapping_add(3_i64));
            l.v335 = ((l.ptr.wrapping_add(3_i64)) as i128);
            l.v169 = (((l.v245 as i64).wrapping_add(0_i64)) as u64);
            return Some(613);
        }
        613 => {
            let _ = (((l.v245 as i64).wrapping_add(0_i64)), (l.v169 as i64));
            l.v307 = ((l.v170 as i64) as u64);
            l.v264 = l.v172;
            l.v308 = l.v171;
            l.v265 = l.v166;
            l.v266 = l.v167;
            l.v226 = (((((l.v226 as i64) >> 8) << 8) | ((sub_7c98f0(&[0_i64, 0_i64, 0_i64, 0_i64]) as u8) as i64)));
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            l.v185 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 614 } else { 620 });
        }
        614 => {
            l.v186 = (l.ptr.wrapping_add(1_i64));
            l.v167 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 615 } else { 617 });
        }
        615 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_60a220(&[0_i64]);
            l.v295 = (-1_i64 as u64);
            return Some(621);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 618 } else { 619 });
        }
        618 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(619);
        }
        619 => {
            return Some(620);
        }
        620 => {
            l.v186 = -1_i64;
            l.v185 = (0_i64.wrapping_add(1_i64));
            return Some(621);
        }
        621 => {
            l.v187 = l.v320;
            let _ = (l.v320, 2_i64);
            let _ = ((l.v187.wrapping_add(8_i64)), l.v319);
            let _ = ((l.v187.wrapping_add(16_i64)), 2_i64);
            let _ = ((l.v187.wrapping_add(24_i64)), 2_i64);
            let _ = ((l.v187.wrapping_add(32_i64)), l.v318);
            let _ = ((l.v187.wrapping_add(40_i64)), 2_i64);
            let _ = ((l.v187.wrapping_add(48_i64)), -1_i64);
            let _ = ((l.v187.wrapping_add(72_i64)), 0_i64);
            let _ = ((l.v187.wrapping_add(76_i64)), 0_i64);
            let _ = ((l.v187.wrapping_add(80_i64)), (l.v315 as i64));
            let _ = ((l.v187.wrapping_add(88_i64)), (l.v316 as i64));
            let _ = ((l.v187.wrapping_add(96_i64)), (l.v317 as i64));
            let _ = ((l.v187.wrapping_add(120_i64)), (l.v263 as i64));
            let _ = ((l.v187.wrapping_add(128_i64)), (l.v235 as i64));
            let _ = ((l.v187.wrapping_add(136_i64)), l.v248);
            let _ = ((l.v187.wrapping_add(144_i64)), (l.v324 as i64));
            let _ = ((l.v187.wrapping_add(160_i64)), (l.v259 as i64));
            let _ = ((l.v187.wrapping_add(168_i64)), (l.v241 as i64));
            let _ = ((l.v187.wrapping_add(176_i64)), l.v260);
            let _ = ((l.v187.wrapping_add(184_i64)), (l.v325 as i64));
            let _ = ((l.v187.wrapping_add(200_i64)), (l.v257 as i64));
            let _ = ((l.v187.wrapping_add(208_i64)), l.v314);
            let _ = ((l.v187.wrapping_add(216_i64)), l.v258);
            let _ = ((l.v187.wrapping_add(224_i64)), (l.v326 as i64));
            let _ = ((l.v187.wrapping_add(240_i64)), (l.v288 as i64));
            let _ = ((l.v187.wrapping_add(248_i64)), (l.v293 as i64));
            let _ = ((l.v187.wrapping_add(256_i64)), (l.v301 as i64));
            let _ = ((l.v187.wrapping_add(280_i64)), (l.v256 as i64));
            let _ = ((l.v187.wrapping_add(288_i64)), l.v262);
            let _ = ((l.v187.wrapping_add(296_i64)), l.v276);
            let _ = ((l.v187.wrapping_add(320_i64)), (l.v254 as i64));
            let _ = ((l.v187.wrapping_add(328_i64)), l.v255);
            let _ = ((l.v187.wrapping_add(336_i64)), l.v267);
            let _ = ((l.v187.wrapping_add(344_i64)), (l.v327 as i64));
            let _ = ((l.v187.wrapping_add(360_i64)), (l.v285 as i64));
            let _ = ((l.v187.wrapping_add(368_i64)), l.v286);
            let _ = ((l.v187.wrapping_add(376_i64)), l.v287);
            let _ = ((l.v187.wrapping_add(384_i64)), l.v304);
            let _ = ((l.v187.wrapping_add(400_i64)), (l.v284 as i64));
            let _ = ((l.v187.wrapping_add(408_i64)), (l.v292 as i64));
            let _ = ((l.v187.wrapping_add(416_i64)), (l.v300 as i64));
            let _ = ((l.v187.wrapping_add(440_i64)), (l.v294 as i64));
            let _ = ((l.v187.wrapping_add(448_i64)), (l.v283 as i64));
            let _ = ((l.v187.wrapping_add(456_i64)), (l.v299 as i64));
            let _ = ((l.v187.wrapping_add(480_i64)), (l.v289 as i64));
            let _ = ((l.v187.wrapping_add(488_i64)), l.v290);
            let _ = ((l.v187.wrapping_add(496_i64)), l.v291);
            let _ = ((l.v187.wrapping_add(504_i64)), (l.v323 as i64));
            let _ = ((l.v187.wrapping_add(520_i64)), (l.v252 as i64));
            let _ = ((l.v187.wrapping_add(528_i64)), l.v251);
            let _ = ((l.v187.wrapping_add(536_i64)), l.v253);
            let _ = ((l.v187.wrapping_add(544_i64)), (l.v328 as i64));
            let _ = ((l.v187.wrapping_add(560_i64)), (l.v250 as i64));
            let _ = ((l.v187.wrapping_add(568_i64)), l.v312);
            let _ = ((l.v187.wrapping_add(576_i64)), l.v313);
            let _ = ((l.v187.wrapping_add(584_i64)), (l.v329 as i64));
            let _ = ((l.v187.wrapping_add(600_i64)), (l.v280 as i64));
            let _ = ((l.v187.wrapping_add(608_i64)), l.v281);
            let _ = ((l.v187.wrapping_add(616_i64)), l.v282);
            let _ = ((l.v187.wrapping_add(624_i64)), l.v303);
            let _ = ((l.v187.wrapping_add(640_i64)), (l.v277 as i64));
            let _ = ((l.v187.wrapping_add(648_i64)), l.v278);
            let _ = ((l.v187.wrapping_add(656_i64)), l.v279);
            let _ = ((l.v187.wrapping_add(664_i64)), l.v302);
            let _ = ((l.v187.wrapping_add(680_i64)), (l.v270 as i64));
            let _ = ((l.v187.wrapping_add(688_i64)), ((l.v244 as i64).wrapping_add(0_i64)));
            let _ = ((l.v187.wrapping_add(696_i64)), l.v272);
            let _ = ((l.v187.wrapping_add(704_i64)), (l.v330 as i64));
            let _ = ((l.v187.wrapping_add(720_i64)), (l.v311 as i64));
            let _ = ((l.v187.wrapping_add(728_i64)), l.v309);
            let _ = ((l.v187.wrapping_add(736_i64)), l.v271);
            let _ = ((l.v187.wrapping_add(744_i64)), (l.v331 as i64));
            let _ = ((l.v187.wrapping_add(760_i64)), (l.v310 as i64));
            let _ = ((l.v187.wrapping_add(768_i64)), ((l.v249 as i64).wrapping_add(0_i64)));
            let _ = ((l.v187.wrapping_add(776_i64)), (l.v234 as i64));
            let _ = ((l.v187.wrapping_add(784_i64)), (l.v332 as i64));
            let _ = ((l.v187.wrapping_add(832_i64)), l.v337);
            l.v188 = (l.v336 as i128);
            let _ = ((l.v187.wrapping_add(816_i64)), (l.v336.wrapping_add(2_i64)));
            let _ = ((l.v187.wrapping_add(800_i64)), (l.v188 as i64));
            let _ = qmemcpy(&[(l.v187.wrapping_add(840_i64)), l.v338, 40_i64]);
            let _ = qmemcpy(&[(l.v187.wrapping_add(880_i64)), l.v339, 40_i64]);
            let _ = ((l.v187.wrapping_add(920_i64)), ((l.v245 as i64).wrapping_add(0_i64)));
            let _ = ((l.v187.wrapping_add(928_i64)), l.v168);
            let _ = ((l.v187.wrapping_add(936_i64)), l.v266);
            let _ = ((l.v187.wrapping_add(944_i64)), (l.v333 as i64));
            let _ = ((l.v187.wrapping_add(960_i64)), (l.v268 as i64));
            let _ = ((l.v187.wrapping_add(968_i64)), l.v269);
            let _ = ((l.v187.wrapping_add(976_i64)), l.v265);
            let _ = ((l.v187.wrapping_add(984_i64)), (l.v334 as i64));
            let _ = ((l.v187.wrapping_add(1000_i64)), (l.v307 as i64));
            let _ = ((l.v187.wrapping_add(1008_i64)), l.v308);
            let _ = ((l.v187.wrapping_add(1016_i64)), l.v264);
            let _ = ((l.v187.wrapping_add(1024_i64)), (l.v335 as i64));
            let _ = ((l.v187.wrapping_add(1040_i64)), (l.v295 as i64));
            let _ = ((l.v187.wrapping_add(1048_i64)), l.v185);
            let _ = ((l.v187.wrapping_add(1056_i64)), l.v186);
            let _ = ((l.v187.wrapping_add(1064_i64)), l.v167);
            let _ = ((l.v187.wrapping_add(1080_i64)), (l.v261 as i64));
            let _ = ((l.v187.wrapping_add(1088_i64)), (l.v232 as i64));
            let _ = ((l.v187.wrapping_add(1089_i64)), (l.v231 as i64));
            let _ = ((l.v187.wrapping_add(1090_i64)), (l.v230 as i64));
            let _ = ((l.v187.wrapping_add(1091_i64)), (l.v229 as i64));
            let _ = ((l.v187.wrapping_add(1092_i64)), (l.v228 as i64));
            let _ = ((l.v187.wrapping_add(1093_i64)), (l.v227 as i64));
            let _ = ((l.v187.wrapping_add(1094_i64)), l.v226);
            return Some(if (((((l.v220 as u64) >> 8) as u8) as i64) != 0_i64) { 622 } else { 623 });
        }
        622 => {
            let _ = sub_60a220(&[0_i64]);
            return Some(623);
        }
        623 => {
            l.v189 = ((l.v273 as i64) as i8);
            return Some(if (l.v2 != 0_i64) { 624 } else { 627 });
        }
        624 => {
            l.v190 = l.v236;
            return Some(625);
        }
        625 => {
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v190 = (l.v190 as i64).wrapping_add(4_i64);
            l.v2 = (l.v2.wrapping_sub(1_i64));
            return Some(if (l.v2 != 0_i64) { 625 } else { 626 });
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(if (!((l.v233 as i64) != 0_i64)) { 628 } else { 629 });
        }
        628 => {
            let _ = free(&[0_i64]);
            return Some(629);
        }
        629 => {
            return Some(if (l.v246 != 0_i64) { 630 } else { 631 });
        }
        630 => {
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v246);
            let _ = ((l.ptr.wrapping_add(3_i64)), (l.v3 as i64));
            let _ = ((l.v222 as i64), 0_i64);
            let _ = (((l.v222 as i64).wrapping_add(1_i64)), l.v246);
            l.v223 = (l.v3 as i64);
            l.v191 = (0_i64.wrapping_add(1_i64));
            l.v192 = l.v242;
            return Some(632);
        }
        631 => {
            l.v191 = 0_i64;
            l.v192 = 0_i64;
            return Some(632);
        }
        632 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v191);
            let _ = ((l.ptr.wrapping_add(4_i64)), l.v191);
            l.v224 = l.v192;
            return Some(633);
        }
        633 => {
            return Some(if true { 634 } else { 638 });
        }
        634 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }) }) }) }) });
            return Some(if (l.v237 == 0_i64) { 635 } else { 637 });
        }
        635 => {
            return Some(638);
        }
        636 => {
            return Some(637);
        }
        637 => {
            let _ = sub_594a30(&[0_i64]);
            return Some(633);
        }
        638 => {
            return Some(if ((l.v247 as i64) == 0_i64) { 639 } else { 640 });
        }
        639 => {
            let _ = free(&[0_i64]);
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/17 | addr=0x7c47e0 | source=crates/kr-data/src/settings.rs:756 | blocks=640..643
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7c47e0_part16(l: &mut Locals7C47E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(if ((l.v189 as i64) == 0_i64) { 641 } else { 642 });
        }
        641 => {
            let _ = free(&[0_i64]);
            return Some(642);
        }
        642 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x7c47e0 | size=12608B | source=crates/kr-data/src/settings.rs:756
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_7c47e0(mut a1: i64, mut a2: i64) {
    let mut l = Locals7C47E0 {
        a1,
        a2,
        ptr: 0_i64,
        v10: 0_u64,
        v100: 0_i128,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_u64,
        v107: 0.0_f64,
        v108: 0_u64,
        v109: 0.0_f64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0.0_f64,
        v112: 0_u64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_u64,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0.0_f64,
        v129: 0_u64,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0.0_f64,
        v132: 0.0_f64,
        v133: 0_u64,
        v134: 0.0_f64,
        v135: 0.0_f64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0.0_f64,
        v139: 0_u64,
        v14: 0_i32,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0.0_f64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0.0_f64,
        v157: 0.0_f64,
        v158: 0_u64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_i64,
        v170: 0_u64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i128,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i128,
        v189: 0_i8,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_u64,
        v197: 0_u64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_u64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_u64,
        v205: 0_u64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v222: 0_i128,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i8,
        v226: 0_i64,
        v227: 0_i8,
        v228: 0_i8,
        v229: 0_i8,
        v23: 0_u64,
        v230: 0_i8,
        v231: 0_i8,
        v232: 0_i8,
        v233: false,
        v234: 0_i128,
        v235: 0.0_f64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i128,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_u64,
        v242: 0_i64,
        v243: 0_i8,
        v244: 0_i128,
        v245: 0_i128,
        v246: 0_i64,
        v247: 0_i32,
        v248: 0_i64,
        v249: 0_i128,
        v25: 0_i64,
        v250: 0_u64,
        v251: 0_i64,
        v252: 0_u64,
        v253: 0_i64,
        v254: 0_u64,
        v255: 0_i64,
        v256: 0_u64,
        v257: 0_u64,
        v258: 0_i64,
        v259: 0_u64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0.0_f64,
        v262: 0_i64,
        v263: 0_u64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_u64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_u64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i32,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_u64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_u64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_u64,
        v284: 0_u64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_u64,
        v289: 0_u64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0.0_f64,
        v293: 0.0_f64,
        v294: 0_u64,
        v295: 0_u64,
        v296: 0_i128,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_u64,
        v3: 0_u64,
        v30: 0_i64,
        v300: 0_u64,
        v301: 0_u64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_u64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_u64,
        v311: 0_u64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_u64,
        v316: 0.0_f64,
        v317: 0_u64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i8,
        v323: 0_i128,
        v324: 0_i128,
        v325: 0_i128,
        v326: 0_i128,
        v327: 0_i128,
        v328: 0_i128,
        v329: 0_i128,
        v33: 0_i64,
        v330: 0_i128,
        v331: 0_i128,
        v332: 0_i128,
        v333: 0_i128,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i8,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_u64,
        v50: 0_i8,
        v51: 0_i32,
        v52: 0_i64,
        v53: 0.0_f64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i128,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: false,
        v62: 0_i64,
        v63: 0_i128,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_u64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0.0_f64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_u64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_u64,
        v81: 0_u64,
        v82: 0_u8,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i8,
        v9: 0.0_f64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i128,
        v93: 0_i64,
        v94: 0_i128,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i128,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_7c47e0_part0(&mut l, _pc),
            1 => sub_7c47e0_part1(&mut l, _pc),
            2 => sub_7c47e0_part2(&mut l, _pc),
            3 => sub_7c47e0_part3(&mut l, _pc),
            4 => sub_7c47e0_part4(&mut l, _pc),
            5 => sub_7c47e0_part5(&mut l, _pc),
            6 => sub_7c47e0_part6(&mut l, _pc),
            7 => sub_7c47e0_part7(&mut l, _pc),
            8 => sub_7c47e0_part8(&mut l, _pc),
            9 => sub_7c47e0_part9(&mut l, _pc),
            10 => sub_7c47e0_part10(&mut l, _pc),
            11 => sub_7c47e0_part11(&mut l, _pc),
            12 => sub_7c47e0_part12(&mut l, _pc),
            13 => sub_7c47e0_part13(&mut l, _pc),
            14 => sub_7c47e0_part14(&mut l, _pc),
            15 => sub_7c47e0_part15(&mut l, _pc),
            16 => sub_7c47e0_part16(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x7c98f0 | size=422B | source=crates/kr-data/src/settings.rs:756
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_7c98f0(a1: *const u8, a2: *const u8, a3: usize) -> u8 {
    extern "C" {
        fn free(ptr: *mut core::ffi::c_void);
    }
    let sub_a4a440 = |map: *const u8, key: *const u8, key_len: usize| -> *const u64 {
        let count = core::ptr::read_unaligned(map.add(8) as *const u64) as usize;
        let entries = core::ptr::read_unaligned(map as *const u64) as *const u8;
        if entries.is_null() || key.is_null() {
            return core::ptr::null();
        }
        let target = core::slice::from_raw_parts(key, key_len);
        for i in 0..count {
            let e = entries.add(i * 24);
            let kptr = core::ptr::read_unaligned(e as *const u64) as *const u8;
            let klen = core::ptr::read_unaligned(e.add(8) as *const u64) as usize;
            if !kptr.is_null() && klen == key_len && core::slice::from_raw_parts(kptr, klen) == target {
                return e.add(16) as *const u64;
            }
        }
        core::ptr::null()
    };
    let sub_172658 = |idx: u64, len: u64, _loc: u64| -> ! {
        panic!("index out of bounds: the len is {} but the index is {}", len, idx);
    };
    let sub_799ec0 = |out: *mut u8, src: *const u8| {
        core::ptr::copy_nonoverlapping(src, out, 32);
    };
    let sub_5946b0 = |val: *mut u8, _tag: u8, _len: u64, _sub: u64, _k1: u8, _k2: u8| {
        *val = 0;
    };

    let v6 = a1.add(24);
    let v7 = sub_a4a440(v6, a2, a3);
    let (v8, v9): (u64, usize) = if !v7.is_null() {
        let idx = *v7;
        let len = core::ptr::read_unaligned(a1.add(136) as *const u64);
        if idx >= core::ptr::read_unaligned(a1.add(136) as *const u64) {
            sub_172658(idx, len, 0);
        }
        (idx, 128)
    } else {
        let v10 = sub_a4a440(v6, a2, a3);
        if v10.is_null() {
            return 0;
        }
        let idx = *v10;
        let len = core::ptr::read_unaligned(a1.add(112) as *const u64);
        if idx >= core::ptr::read_unaligned(a1.add(112) as *const u64) {
            sub_172658(idx, len, 0);
        }
        (idx, 104)
    };
    let mut v19 = [0u8; 32];
    let base = core::ptr::read_unaligned(a1.add(v9) as *const u64) as *const u8;
    sub_799ec0(v19.as_mut_ptr(), base.add(32 * (v8 as usize)));
    let tag = v19[0];
    if tag == 255 {
        return 0;
    }
    let b1 = v19[1];
    let v20 = core::ptr::read_unaligned((v19.as_ptr() as *const u64).add(1));
    let ptr = core::ptr::read_unaligned((v19.as_ptr() as *const u64).add(2));
    let v22 = core::ptr::read_unaligned((v19.as_ptr() as *const u64).add(3));
    let mut v12: u8 = 4;
    if tag >= 6 {
        v12 = tag - 6;
    }
    let v11: u8 = if v12 == 4 {
        let v14: u8 = match tag {
            0 => 0,
            1 => b1,
            2 => {
                let v15 = if f64::from_bits(v20) == 0.0 {
                    ptr as f64
                } else if v20 == 1 {
                    (ptr as i32) as f64
                } else {
                    f64::from_bits(ptr)
                };
                (v15 != 0.0) as u8
            }
            3 => (v22 != 0) as u8,
            _ => 1,
        };
        sub_5946b0(v19.as_mut_ptr(), tag, v22, v20, v12, v12);
        v14
    } else {
        match v12 {
            0 => 0,
            1 => b1,
            2 => {
                if f64::from_bits(v20) == 0.0 {
                    0
                } else {
                    1
                }
            }
            3 => {
                let nonempty = (v22 != 0) as u8;
                if f64::from_bits(v20) == 0.0 {
                    return nonempty & 1;
                }
                free(ptr as *mut _);
                nonempty
            }
            _ => 1,
        }
    };
    v11 & 1
}

#[cfg(test)]
mod tests_settings_get_bool {
    use super::sub_7c98f0;

    #[test]
    fn test_7c98f0_missing_and_present_bool() {
        let key = b"chat";
        let mut entry = [0u64; 3];
        entry[0] = key.as_ptr() as u64;
        entry[1] = key.len() as u64;
        entry[2] = 0;

        let mut cur_buf = [0u8; 32];
        let mut state = [0u8; 160];
        unsafe {
            core::ptr::write_unaligned(state.as_mut_ptr().add(24) as *mut u64, entry.as_ptr() as u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(32) as *mut u64, 1u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(128) as *mut u64, cur_buf.as_mut_ptr() as u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(136) as *mut u64, 1u64);

            assert_eq!(sub_7c98f0(state.as_ptr(), b"nope".as_ptr(), 4), 0);
            cur_buf[0] = 7; // bool tag
            cur_buf[1] = 1;
            assert_eq!(sub_7c98f0(state.as_ptr(), key.as_ptr(), key.len()), 1);
            cur_buf[1] = 0;
            assert_eq!(sub_7c98f0(state.as_ptr(), key.as_ptr(), key.len()), 0);
            cur_buf[0] = 255; // None tag
            assert_eq!(sub_7c98f0(state.as_ptr(), key.as_ptr(), key.len()), 0);
        }
    }
}

// split-locals | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=766 | chunks=20
#[allow(dead_code)]
struct Locals7FE670 {
    a1: i64,
    a2: i8,
    a3: i8,
    si128: i128,
    v10: i64,
    v100: u64,
    v101: u64,
    v102: u64,
    v103: u64,
    v104: u64,
    v105: u64,
    v106: u64,
    v107: u64,
    v108: i64,
    v109: i128,
    v11: u32,
    v110: u64,
    v111: i64,
    v112: i64,
    v113: u64,
    v114: i64,
    v115: i64,
    v116: u64,
    v117: u64,
    v118: u64,
    v119: i64,
    v12: i8,
    v120: f64,
    v121: i64,
    v122: f64,
    v123: i64,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i128,
    v129: i64,
    v13: i8,
    v130: f64,
    v131: i64,
    v132: f64,
    v133: i64,
    v134: f64,
    v135: i64,
    v136: f64,
    v137: i64,
    v138: f64,
    v139: i64,
    v14: i64,
    v140: f64,
    v141: i64,
    v142: f64,
    v143: i64,
    v144: f64,
    v145: i64,
    v146: f64,
    v147: i64,
    v148: f64,
    v149: i128,
    v15: u64,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i128,
    v154: i128,
    v155: i128,
    v156: i128,
    v157: i128,
    v158: i128,
    v159: f64,
    v16: i8,
    v17: bool,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i128,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i8,
    v26: i8,
    v27: i64,
    v28: i8,
    v29: bool,
    v30: i8,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i8,
    v35: i8,
    v36: i64,
    v37: i8,
    v38: bool,
    v39: i8,
    v40: i64,
    v41: i64,
    v42: u32,
    v43: i8,
    v44: i8,
    v45: i64,
    v46: i8,
    v47: bool,
    v48: i8,
    v49: i64,
    v50: i64,
    v51: u32,
    v52: i8,
    v53: i8,
    v54: i64,
    v55: i8,
    v56: bool,
    v57: i64,
    v58: i64,
    v59: u32,
    v6: i64,
    v60: i8,
    v61: i8,
    v62: i64,
    v63: i8,
    v64: bool,
    v65: i64,
    v66: i64,
    v67: u32,
    v68: i8,
    v69: i8,
    v7: i64,
    v70: i64,
    v71: i8,
    v72: bool,
    v73: i64,
    v74: i64,
    v75: u32,
    v76: i8,
    v77: i8,
    v78: i64,
    v79: i8,
    v8: u64,
    v80: bool,
    v81: i64,
    v82: f64,
    v83: i64,
    v84: i64,
    v85: u32,
    v86: i8,
    v87: i8,
    v88: i64,
    v89: i8,
    v9: u64,
    v90: bool,
    v91: i64,
    v92: i64,
    v93: u32,
    v94: i64,
    v95: i8,
    v96: i64,
    v97: bool,
    v98: i64,
    v99: i128,
}

// split-helper 1/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part0(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v6 = (l.a1.wrapping_add(26120_i64));
            l.v7 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v7 != 0_i64) { 1 } else { 19 });
        }
        1 => {
            l.v8 = (l.v7 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v7 >= (l.v9 as i64)) { 2 } else { 4 });
        }
        2 => {
            return Some(760);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v10 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v11 = (l.v10 as u32);
            l.v12 = (4_i64 as i8);
            return Some(if ((l.v11 as i64) >= 6_i64) { 5 } else { 6 });
        }
        5 => {
            l.v12 = (((l.v11 as i64).wrapping_sub(6_i64)) as i8);
            return Some(6);
        }
        6 => {
            l.v13 = (0_i64 as i8);
            return Some(match (l.v12 as i64) {
                0_i64 => 8, /* unrecovered variant at 0x7fe670 */
                1_i64 => 10, /* unrecovered variant at 0x7fe670 */
                2_i64 => 12, /* unrecovered variant at 0x7fe670 */
                3_i64 => 14, /* unrecovered variant at 0x7fe670 */
                4_i64 => 16, /* unrecovered variant at 0x7fe670 */
                _ => 18, /* unrecovered default arm at 0x7fe670 */
            });
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(18);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(30);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(33);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(36);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(40);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(63);
        }
        19 => {
            l.v14 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v14 != 0_i64) { 20 } else { 61 });
        }
        20 => {
            l.v15 = (l.v14 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v14 >= (l.v9 as i64)) { 21 } else { 23 });
        }
        21 => {
            return Some(757);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v10 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v11 = (l.v10 as u32);
            l.v16 = (4_i64 as i8);
            return Some(if ((l.v11 as i64) >= 6_i64) { 24 } else { 25 });
        }
        24 => {
            l.v16 = (((l.v11 as i64).wrapping_sub(6_i64)) as i8);
            return Some(25);
        }
        25 => {
            l.v13 = (0_i64 as i8);
            return Some(match (l.v16 as i64) {
                0_i64 => 27, /* unrecovered variant at 0x7fe670 */
                1_i64 => 29, /* unrecovered variant at 0x7fe670 */
                2_i64 => 32, /* unrecovered variant at 0x7fe670 */
                3_i64 => 35, /* unrecovered variant at 0x7fe670 */
                4_i64 => 39, /* unrecovered variant at 0x7fe670 */
                _ => 60, /* unrecovered default arm at 0x7fe670 */
            });
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(60);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v13 = ((l.v10.wrapping_add(1_i64)) as i8);
            return Some(60);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v13 = ((if ((l.v10.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(60);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v17 = ((if ((l.v10.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(37);
        }
        37 => {
            l.v13 = ((if (l.v17 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(60);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part1(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(match (l.v11 as i64) {
                0_i64 => 42, /* unrecovered variant at 0x7fe670 */
                1_i64 => 44, /* unrecovered variant at 0x7fe670 */
                2_i64 => 46, /* unrecovered variant at 0x7fe670 */
                3_i64 => 54, /* unrecovered variant at 0x7fe670 */
                _ => 56, /* unrecovered default arm at 0x7fe670 */
            });
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v13 = (0_i64 as i8);
            return Some(58);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(30);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v129 = (l.v10.wrapping_add(1_i64));
            return Some(if (l.v129 != 0_i64) { 47 } else { 51 });
        }
        47 => {
            return Some(if (l.v129 == 1_i64) { 48 } else { 49 });
        }
        48 => {
            l.v130 = ((l.v10.wrapping_add(2_i64)) as f64);
            return Some(50);
        }
        49 => {
            l.v130 = ((l.v10.wrapping_add(2_i64)) as f64);
            return Some(50);
        }
        50 => {
            return Some(52);
        }
        51 => {
            l.v149 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v10.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v130 = (((_mm_unpackhi_pd(&[(l.v149 as i64), (l.v149 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v149 as i64).wrapping_add(0_i64)))) as f64);
            return Some(52);
        }
        52 => {
            l.v17 = ((if ((l.v130 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(37);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(36);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v13 = (1_i64 as i8);
            return Some(58);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(60);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(62);
        }
        61 => {
            l.v13 = (0_i64 as i8);
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            let _ = ((l.a1.wrapping_add(42117_i64)), (l.v13 as i64));
            l.v18 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v18 != 0_i64) { 64 } else { 70 });
        }
        64 => {
            l.v8 = (l.v18 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v18 >= (l.v9 as i64)) { 65 } else { 67 });
        }
        65 => {
            return Some(760);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v19 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            return Some(68);
        }
        68 => {
            let _ = (((l.v21 as i64).wrapping_add(0_i64)), sub_a32e70(&[0_i64]));
            return Some(77);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v20 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v20 != 0_i64) { 71 } else { 76 });
        }
        71 => {
            l.v15 = (l.v20 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v20 >= (l.v9 as i64)) { 72 } else { 74 });
        }
        72 => {
            return Some(757);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v19 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            return Some(68);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v21 = (0_i64 as i128);
            return Some(77);
        }
        77 => {
            let _ = ((l.a1.wrapping_add(42088_i64)), ((_mm_cmpord_sd(&[(l.v21 as i64), (l.v21 as i64)]).wrapping_add(0_i64)) & ((l.v21 as i64).wrapping_add(0_i64))));
            l.v22 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v22 != 0_i64) { 78 } else { 98 });
        }
        78 => {
            l.v8 = (l.v22 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v22 >= (l.v9 as i64)) { 79 } else { 81 });
        }
        79 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 3/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part2(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v23 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v24 = l.v23;
            l.v25 = (4_i64 as i8);
            return Some(if (l.v24 >= 6_i64) { 82 } else { 83 });
        }
        82 => {
            l.v25 = ((l.v24.wrapping_sub(6_i64)) as i8);
            return Some(83);
        }
        83 => {
            l.v26 = (0_i64 as i8);
            return Some(match (l.v25 as i64) {
                0_i64 => 85, /* unrecovered variant at 0x7fe670 */
                1_i64 => 87, /* unrecovered variant at 0x7fe670 */
                2_i64 => 89, /* unrecovered variant at 0x7fe670 */
                3_i64 => 91, /* unrecovered variant at 0x7fe670 */
                4_i64 => 93, /* unrecovered variant at 0x7fe670 */
                _ => 95, /* unrecovered default arm at 0x7fe670 */
            });
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(95);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(109);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(112);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(119);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(123);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v30 = (((l.v26 as i64) ^ 1_i64) as i8);
            return Some(146);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v27 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v27 != 0_i64) { 99 } else { 145 });
        }
        99 => {
            l.v15 = (l.v27 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v27 >= (l.v9 as i64)) { 100 } else { 102 });
        }
        100 => {
            return Some(757);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v23 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v24 = l.v23;
            l.v28 = (4_i64 as i8);
            return Some(if (l.v24 >= 6_i64) { 103 } else { 104 });
        }
        103 => {
            l.v28 = ((l.v24.wrapping_sub(6_i64)) as i8);
            return Some(104);
        }
        104 => {
            l.v26 = (0_i64 as i8);
            return Some(match (l.v28 as i64) {
                0_i64 => 106, /* unrecovered variant at 0x7fe670 */
                1_i64 => 108, /* unrecovered variant at 0x7fe670 */
                2_i64 => 111, /* unrecovered variant at 0x7fe670 */
                3_i64 => 118, /* unrecovered variant at 0x7fe670 */
                4_i64 => 122, /* unrecovered variant at 0x7fe670 */
                _ => 143, /* unrecovered default arm at 0x7fe670 */
            });
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(96);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v26 = ((l.v23.wrapping_add(1_i64)) as i8);
            return Some(143);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(if ((l.v23.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 113 } else { 115 });
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v26 = (0_i64 as i8);
            return Some(116);
        }
        115 => {
            l.v26 = (1_i64 as i8);
            return Some(116);
        }
        116 => {
            return Some(143);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v29 = ((if ((l.v23.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part3(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v26 = ((if (l.v29 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(143);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(match l.v24 {
                0_i64 => 125, /* unrecovered variant at 0x7fe670 */
                1_i64 => 127, /* unrecovered variant at 0x7fe670 */
                2_i64 => 129, /* unrecovered variant at 0x7fe670 */
                3_i64 => 137, /* unrecovered variant at 0x7fe670 */
                _ => 139, /* unrecovered default arm at 0x7fe670 */
            });
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(114);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(109);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v131 = (l.v23.wrapping_add(1_i64));
            return Some(if (l.v131 != 0_i64) { 130 } else { 134 });
        }
        130 => {
            return Some(if (l.v131 == 1_i64) { 131 } else { 132 });
        }
        131 => {
            l.v132 = ((l.v23.wrapping_add(2_i64)) as f64);
            return Some(133);
        }
        132 => {
            l.v132 = ((l.v23.wrapping_add(2_i64)) as f64);
            return Some(133);
        }
        133 => {
            return Some(135);
        }
        134 => {
            l.v150 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v23.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v132 = (((_mm_unpackhi_pd(&[(l.v150 as i64), (l.v150 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v150 as i64).wrapping_add(0_i64)))) as f64);
            return Some(135);
        }
        135 => {
            l.v29 = ((if ((l.v132 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(120);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(119);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v26 = (1_i64 as i8);
            return Some(141);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(143);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(96);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v30 = (1_i64 as i8);
            return Some(146);
        }
        146 => {
            l.v31 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v31 != 0_i64) { 147 } else { 167 });
        }
        147 => {
            l.v8 = (l.v31 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v31 >= (l.v9 as i64)) { 148 } else { 150 });
        }
        148 => {
            return Some(760);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v32 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v33 = l.v32;
            l.v34 = (4_i64 as i8);
            return Some(if (l.v33 >= 6_i64) { 151 } else { 152 });
        }
        151 => {
            l.v34 = ((l.v33.wrapping_sub(6_i64)) as i8);
            return Some(152);
        }
        152 => {
            l.v35 = (0_i64 as i8);
            return Some(match (l.v34 as i64) {
                0_i64 => 154, /* unrecovered variant at 0x7fe670 */
                1_i64 => 156, /* unrecovered variant at 0x7fe670 */
                2_i64 => 158, /* unrecovered variant at 0x7fe670 */
                3_i64 => 160, /* unrecovered variant at 0x7fe670 */
                4_i64 => 162, /* unrecovered variant at 0x7fe670 */
                _ => 164, /* unrecovered default arm at 0x7fe670 */
            });
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(164);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(178);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(181);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part4(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(188);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(192);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v39 = (((l.v35 as i64) ^ 1_i64) as i8);
            return Some(215);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v36 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v36 != 0_i64) { 168 } else { 214 });
        }
        168 => {
            l.v15 = (l.v36 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v36 >= (l.v9 as i64)) { 169 } else { 171 });
        }
        169 => {
            return Some(757);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v32 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v33 = l.v32;
            l.v37 = (4_i64 as i8);
            return Some(if (l.v33 >= 6_i64) { 172 } else { 173 });
        }
        172 => {
            l.v37 = ((l.v33.wrapping_sub(6_i64)) as i8);
            return Some(173);
        }
        173 => {
            l.v35 = (0_i64 as i8);
            return Some(match (l.v37 as i64) {
                0_i64 => 175, /* unrecovered variant at 0x7fe670 */
                1_i64 => 177, /* unrecovered variant at 0x7fe670 */
                2_i64 => 180, /* unrecovered variant at 0x7fe670 */
                3_i64 => 187, /* unrecovered variant at 0x7fe670 */
                4_i64 => 191, /* unrecovered variant at 0x7fe670 */
                _ => 212, /* unrecovered default arm at 0x7fe670 */
            });
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(165);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v35 = ((l.v32.wrapping_add(1_i64)) as i8);
            return Some(212);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(if ((l.v32.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 182 } else { 184 });
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v35 = (0_i64 as i8);
            return Some(185);
        }
        184 => {
            l.v35 = (1_i64 as i8);
            return Some(185);
        }
        185 => {
            return Some(212);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v38 = ((if ((l.v32.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(189);
        }
        189 => {
            l.v35 = ((if (l.v38 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(212);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(match l.v33 {
                0_i64 => 194, /* unrecovered variant at 0x7fe670 */
                1_i64 => 196, /* unrecovered variant at 0x7fe670 */
                2_i64 => 198, /* unrecovered variant at 0x7fe670 */
                3_i64 => 206, /* unrecovered variant at 0x7fe670 */
                _ => 208, /* unrecovered default arm at 0x7fe670 */
            });
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(183);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(178);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v133 = (l.v32.wrapping_add(1_i64));
            return Some(if (l.v133 != 0_i64) { 199 } else { 203 });
        }
        199 => {
            return Some(if (l.v133 == 1_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part5(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v134 = ((l.v32.wrapping_add(2_i64)) as f64);
            return Some(202);
        }
        201 => {
            l.v134 = ((l.v32.wrapping_add(2_i64)) as f64);
            return Some(202);
        }
        202 => {
            return Some(204);
        }
        203 => {
            l.v151 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v32.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v134 = (((_mm_unpackhi_pd(&[(l.v151 as i64), (l.v151 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v151 as i64).wrapping_add(0_i64)))) as f64);
            return Some(204);
        }
        204 => {
            l.v38 = ((if ((l.v134 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(189);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(188);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v35 = (1_i64 as i8);
            return Some(210);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(212);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(165);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v39 = (1_i64 as i8);
            return Some(215);
        }
        215 => {
            l.v40 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v40 != 0_i64) { 216 } else { 236 });
        }
        216 => {
            l.v8 = (l.v40 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v40 >= (l.v9 as i64)) { 217 } else { 219 });
        }
        217 => {
            return Some(760);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v41 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v42 = (l.v41 as u32);
            l.v43 = (4_i64 as i8);
            return Some(if ((l.v42 as i64) >= 6_i64) { 220 } else { 221 });
        }
        220 => {
            l.v43 = (((l.v42 as i64).wrapping_sub(6_i64)) as i8);
            return Some(221);
        }
        221 => {
            l.v44 = (0_i64 as i8);
            return Some(match (l.v43 as i64) {
                0_i64 => 223, /* unrecovered variant at 0x7fe670 */
                1_i64 => 225, /* unrecovered variant at 0x7fe670 */
                2_i64 => 227, /* unrecovered variant at 0x7fe670 */
                3_i64 => 229, /* unrecovered variant at 0x7fe670 */
                4_i64 => 231, /* unrecovered variant at 0x7fe670 */
                _ => 233, /* unrecovered default arm at 0x7fe670 */
            });
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(233);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(247);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(250);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(257);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(261);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v48 = (((l.v44 as i64) ^ 1_i64) as i8);
            return Some(284);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v45 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v45 != 0_i64) { 237 } else { 283 });
        }
        237 => {
            l.v15 = (l.v45 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v45 >= (l.v9 as i64)) { 238 } else { 240 });
        }
        238 => {
            return Some(757);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part6(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v41 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v42 = (l.v41 as u32);
            l.v46 = (4_i64 as i8);
            return Some(if ((l.v42 as i64) >= 6_i64) { 241 } else { 242 });
        }
        241 => {
            l.v46 = (((l.v42 as i64).wrapping_sub(6_i64)) as i8);
            return Some(242);
        }
        242 => {
            l.v44 = (0_i64 as i8);
            return Some(match (l.v46 as i64) {
                0_i64 => 244, /* unrecovered variant at 0x7fe670 */
                1_i64 => 246, /* unrecovered variant at 0x7fe670 */
                2_i64 => 249, /* unrecovered variant at 0x7fe670 */
                3_i64 => 256, /* unrecovered variant at 0x7fe670 */
                4_i64 => 260, /* unrecovered variant at 0x7fe670 */
                _ => 281, /* unrecovered default arm at 0x7fe670 */
            });
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(234);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v44 = ((l.v41.wrapping_add(1_i64)) as i8);
            return Some(281);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(if ((l.v41.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 251 } else { 253 });
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v44 = (0_i64 as i8);
            return Some(254);
        }
        253 => {
            l.v44 = (1_i64 as i8);
            return Some(254);
        }
        254 => {
            return Some(281);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v47 = ((if ((l.v41.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(258);
        }
        258 => {
            l.v44 = ((if (l.v47 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(281);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(match (l.v42 as i64) {
                0_i64 => 263, /* unrecovered variant at 0x7fe670 */
                1_i64 => 265, /* unrecovered variant at 0x7fe670 */
                2_i64 => 267, /* unrecovered variant at 0x7fe670 */
                3_i64 => 275, /* unrecovered variant at 0x7fe670 */
                _ => 277, /* unrecovered default arm at 0x7fe670 */
            });
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(252);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(247);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v135 = (l.v41.wrapping_add(1_i64));
            return Some(if (l.v135 != 0_i64) { 268 } else { 272 });
        }
        268 => {
            return Some(if (l.v135 == 1_i64) { 269 } else { 270 });
        }
        269 => {
            l.v136 = ((l.v41.wrapping_add(2_i64)) as f64);
            return Some(271);
        }
        270 => {
            l.v136 = ((l.v41.wrapping_add(2_i64)) as f64);
            return Some(271);
        }
        271 => {
            return Some(273);
        }
        272 => {
            l.v152 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v41.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v136 = (((_mm_unpackhi_pd(&[(l.v152 as i64), (l.v152 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v152 as i64).wrapping_add(0_i64)))) as f64);
            return Some(273);
        }
        273 => {
            l.v47 = ((if ((l.v136 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(258);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(257);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v44 = (1_i64 as i8);
            return Some(279);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(281);
        }
        _ => None,
    }
}

// split-helper 8/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part7(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(234);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v48 = (1_i64 as i8);
            return Some(284);
        }
        284 => {
            let _ = ((l.a1.wrapping_add(42118_i64)), (l.v30 as i64));
            let _ = ((l.a1.wrapping_add(42119_i64)), (l.v39 as i64));
            let _ = ((l.a1.wrapping_add(42120_i64)), (l.v48 as i64));
            l.v49 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v49 != 0_i64) { 285 } else { 303 });
        }
        285 => {
            l.v8 = (l.v49 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v49 >= (l.v9 as i64)) { 286 } else { 288 });
        }
        286 => {
            return Some(760);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v50 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v51 = (l.v50 as u32);
            l.v52 = (4_i64 as i8);
            return Some(if ((l.v51 as i64) >= 6_i64) { 289 } else { 290 });
        }
        289 => {
            l.v52 = (((l.v51 as i64).wrapping_sub(6_i64)) as i8);
            return Some(290);
        }
        290 => {
            l.v53 = (0_i64 as i8);
            return Some(match (l.v52 as i64) {
                0_i64 => 292, /* unrecovered variant at 0x7fe670 */
                1_i64 => 294, /* unrecovered variant at 0x7fe670 */
                2_i64 => 296, /* unrecovered variant at 0x7fe670 */
                3_i64 => 298, /* unrecovered variant at 0x7fe670 */
                4_i64 => 300, /* unrecovered variant at 0x7fe670 */
                _ => 302, /* unrecovered default arm at 0x7fe670 */
            });
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(302);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(314);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(317);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(320);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(324);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(347);
        }
        303 => {
            l.v54 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v54 != 0_i64) { 304 } else { 345 });
        }
        304 => {
            l.v15 = (l.v54 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v54 >= (l.v9 as i64)) { 305 } else { 307 });
        }
        305 => {
            return Some(757);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v50 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v51 = (l.v50 as u32);
            l.v55 = (4_i64 as i8);
            return Some(if ((l.v51 as i64) >= 6_i64) { 308 } else { 309 });
        }
        308 => {
            l.v55 = (((l.v51 as i64).wrapping_sub(6_i64)) as i8);
            return Some(309);
        }
        309 => {
            l.v53 = (0_i64 as i8);
            return Some(match (l.v55 as i64) {
                0_i64 => 311, /* unrecovered variant at 0x7fe670 */
                1_i64 => 313, /* unrecovered variant at 0x7fe670 */
                2_i64 => 316, /* unrecovered variant at 0x7fe670 */
                3_i64 => 319, /* unrecovered variant at 0x7fe670 */
                4_i64 => 323, /* unrecovered variant at 0x7fe670 */
                _ => 344, /* unrecovered default arm at 0x7fe670 */
            });
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(344);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(314);
        }
        314 => {
            l.v53 = ((l.v50.wrapping_add(1_i64)) as i8);
            return Some(344);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v53 = ((if ((l.v50.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(344);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part8(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v56 = ((if ((l.v50.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(321);
        }
        321 => {
            l.v53 = ((if (l.v56 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(344);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(match (l.v51 as i64) {
                0_i64 => 326, /* unrecovered variant at 0x7fe670 */
                1_i64 => 328, /* unrecovered variant at 0x7fe670 */
                2_i64 => 330, /* unrecovered variant at 0x7fe670 */
                3_i64 => 338, /* unrecovered variant at 0x7fe670 */
                _ => 340, /* unrecovered default arm at 0x7fe670 */
            });
        }
        325 => {
            return Some(326);
        }
        326 => {
            l.v53 = (0_i64 as i8);
            return Some(342);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(314);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v137 = (l.v50.wrapping_add(1_i64));
            return Some(if (l.v137 != 0_i64) { 331 } else { 335 });
        }
        331 => {
            return Some(if (l.v137 == 1_i64) { 332 } else { 333 });
        }
        332 => {
            l.v138 = ((l.v50.wrapping_add(2_i64)) as f64);
            return Some(334);
        }
        333 => {
            l.v138 = ((l.v50.wrapping_add(2_i64)) as f64);
            return Some(334);
        }
        334 => {
            return Some(336);
        }
        335 => {
            l.v153 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v50.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v138 = (((_mm_unpackhi_pd(&[(l.v153 as i64), (l.v153 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v153 as i64).wrapping_add(0_i64)))) as f64);
            return Some(336);
        }
        336 => {
            l.v56 = ((if ((l.v138 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(321);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(320);
        }
        339 => {
            return Some(340);
        }
        340 => {
            l.v53 = (1_i64 as i8);
            return Some(342);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(344);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(346);
        }
        345 => {
            l.v53 = (0_i64 as i8);
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            let _ = ((l.a1.wrapping_add(42121_i64)), (l.v53 as i64));
            l.v57 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v57 != 0_i64) { 348 } else { 366 });
        }
        348 => {
            l.v8 = (l.v57 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v57 >= (l.v9 as i64)) { 349 } else { 351 });
        }
        349 => {
            return Some(760);
        }
        350 => {
            return Some(351);
        }
        351 => {
            l.v58 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v59 = (l.v58 as u32);
            l.v60 = (4_i64 as i8);
            return Some(if ((l.v59 as i64) >= 6_i64) { 352 } else { 353 });
        }
        352 => {
            l.v60 = (((l.v59 as i64).wrapping_sub(6_i64)) as i8);
            return Some(353);
        }
        353 => {
            l.v61 = (0_i64 as i8);
            return Some(match (l.v60 as i64) {
                0_i64 => 355, /* unrecovered variant at 0x7fe670 */
                1_i64 => 357, /* unrecovered variant at 0x7fe670 */
                2_i64 => 359, /* unrecovered variant at 0x7fe670 */
                3_i64 => 361, /* unrecovered variant at 0x7fe670 */
                4_i64 => 363, /* unrecovered variant at 0x7fe670 */
                _ => 365, /* unrecovered default arm at 0x7fe670 */
            });
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(365);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(377);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(380);
        }
        _ => None,
    }
}

// split-helper 10/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part9(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(383);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(387);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(410);
        }
        366 => {
            l.v62 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v62 != 0_i64) { 367 } else { 408 });
        }
        367 => {
            l.v15 = (l.v62 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v62 >= (l.v9 as i64)) { 368 } else { 370 });
        }
        368 => {
            return Some(757);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.v58 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v59 = (l.v58 as u32);
            l.v63 = (4_i64 as i8);
            return Some(if ((l.v59 as i64) >= 6_i64) { 371 } else { 372 });
        }
        371 => {
            l.v63 = (((l.v59 as i64).wrapping_sub(6_i64)) as i8);
            return Some(372);
        }
        372 => {
            l.v61 = (0_i64 as i8);
            return Some(match (l.v63 as i64) {
                0_i64 => 374, /* unrecovered variant at 0x7fe670 */
                1_i64 => 376, /* unrecovered variant at 0x7fe670 */
                2_i64 => 379, /* unrecovered variant at 0x7fe670 */
                3_i64 => 382, /* unrecovered variant at 0x7fe670 */
                4_i64 => 386, /* unrecovered variant at 0x7fe670 */
                _ => 407, /* unrecovered default arm at 0x7fe670 */
            });
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(407);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v61 = ((l.v58.wrapping_add(1_i64)) as i8);
            return Some(407);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(380);
        }
        380 => {
            l.v61 = ((if ((l.v58.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(407);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(383);
        }
        383 => {
            l.v64 = ((if ((l.v58.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(384);
        }
        384 => {
            l.v61 = ((if (l.v64 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(407);
        }
        385 => {
            return Some(386);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(match (l.v59 as i64) {
                0_i64 => 389, /* unrecovered variant at 0x7fe670 */
                1_i64 => 391, /* unrecovered variant at 0x7fe670 */
                2_i64 => 393, /* unrecovered variant at 0x7fe670 */
                3_i64 => 401, /* unrecovered variant at 0x7fe670 */
                _ => 403, /* unrecovered default arm at 0x7fe670 */
            });
        }
        388 => {
            return Some(389);
        }
        389 => {
            l.v61 = (0_i64 as i8);
            return Some(405);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(377);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v139 = (l.v58.wrapping_add(1_i64));
            return Some(if (l.v139 != 0_i64) { 394 } else { 398 });
        }
        394 => {
            return Some(if (l.v139 == 1_i64) { 395 } else { 396 });
        }
        395 => {
            l.v140 = ((l.v58.wrapping_add(2_i64)) as f64);
            return Some(397);
        }
        396 => {
            l.v140 = ((l.v58.wrapping_add(2_i64)) as f64);
            return Some(397);
        }
        397 => {
            return Some(399);
        }
        398 => {
            l.v154 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v58.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v140 = (((_mm_unpackhi_pd(&[(l.v154 as i64), (l.v154 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v154 as i64).wrapping_add(0_i64)))) as f64);
            return Some(399);
        }
        399 => {
            l.v64 = ((if ((l.v140 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(384);
        }
        _ => None,
    }
}

// split-helper 11/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part10(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(383);
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v61 = (1_i64 as i8);
            return Some(405);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(407);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(409);
        }
        408 => {
            l.v61 = (0_i64 as i8);
            return Some(409);
        }
        409 => {
            return Some(410);
        }
        410 => {
            let _ = ((l.a1.wrapping_add(42122_i64)), (l.v61 as i64));
            l.v65 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v65 != 0_i64) { 411 } else { 429 });
        }
        411 => {
            l.v8 = (l.v65 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v65 >= (l.v9 as i64)) { 412 } else { 414 });
        }
        412 => {
            return Some(760);
        }
        413 => {
            return Some(414);
        }
        414 => {
            l.v66 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v67 = (l.v66 as u32);
            l.v68 = (4_i64 as i8);
            return Some(if ((l.v67 as i64) >= 6_i64) { 415 } else { 416 });
        }
        415 => {
            l.v68 = (((l.v67 as i64).wrapping_sub(6_i64)) as i8);
            return Some(416);
        }
        416 => {
            l.v69 = (0_i64 as i8);
            return Some(match (l.v68 as i64) {
                0_i64 => 418, /* unrecovered variant at 0x7fe670 */
                1_i64 => 420, /* unrecovered variant at 0x7fe670 */
                2_i64 => 422, /* unrecovered variant at 0x7fe670 */
                3_i64 => 424, /* unrecovered variant at 0x7fe670 */
                4_i64 => 426, /* unrecovered variant at 0x7fe670 */
                _ => 428, /* unrecovered default arm at 0x7fe670 */
            });
        }
        417 => {
            return Some(418);
        }
        418 => {
            return Some(428);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(440);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(443);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(446);
        }
        425 => {
            return Some(426);
        }
        426 => {
            return Some(450);
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(473);
        }
        429 => {
            l.v70 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v70 != 0_i64) { 430 } else { 471 });
        }
        430 => {
            l.v15 = (l.v70 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v70 >= (l.v9 as i64)) { 431 } else { 433 });
        }
        431 => {
            return Some(757);
        }
        432 => {
            return Some(433);
        }
        433 => {
            l.v66 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v67 = (l.v66 as u32);
            l.v71 = (4_i64 as i8);
            return Some(if ((l.v67 as i64) >= 6_i64) { 434 } else { 435 });
        }
        434 => {
            l.v71 = (((l.v67 as i64).wrapping_sub(6_i64)) as i8);
            return Some(435);
        }
        435 => {
            l.v69 = (0_i64 as i8);
            return Some(match (l.v71 as i64) {
                0_i64 => 437, /* unrecovered variant at 0x7fe670 */
                1_i64 => 439, /* unrecovered variant at 0x7fe670 */
                2_i64 => 442, /* unrecovered variant at 0x7fe670 */
                3_i64 => 445, /* unrecovered variant at 0x7fe670 */
                4_i64 => 449, /* unrecovered variant at 0x7fe670 */
                _ => 470, /* unrecovered default arm at 0x7fe670 */
            });
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(470);
        }
        438 => {
            return Some(439);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part11(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v69 = ((l.v66.wrapping_add(1_i64)) as i8);
            return Some(470);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            l.v69 = ((if ((l.v66.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(470);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(446);
        }
        446 => {
            l.v72 = ((if ((l.v66.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(447);
        }
        447 => {
            l.v69 = ((if (l.v72 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(470);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(450);
        }
        450 => {
            return Some(match (l.v67 as i64) {
                0_i64 => 452, /* unrecovered variant at 0x7fe670 */
                1_i64 => 454, /* unrecovered variant at 0x7fe670 */
                2_i64 => 456, /* unrecovered variant at 0x7fe670 */
                3_i64 => 464, /* unrecovered variant at 0x7fe670 */
                _ => 466, /* unrecovered default arm at 0x7fe670 */
            });
        }
        451 => {
            return Some(452);
        }
        452 => {
            l.v69 = (0_i64 as i8);
            return Some(468);
        }
        453 => {
            return Some(454);
        }
        454 => {
            return Some(440);
        }
        455 => {
            return Some(456);
        }
        456 => {
            l.v141 = (l.v66.wrapping_add(1_i64));
            return Some(if (l.v141 != 0_i64) { 457 } else { 461 });
        }
        457 => {
            return Some(if (l.v141 == 1_i64) { 458 } else { 459 });
        }
        458 => {
            l.v142 = ((l.v66.wrapping_add(2_i64)) as f64);
            return Some(460);
        }
        459 => {
            l.v142 = ((l.v66.wrapping_add(2_i64)) as f64);
            return Some(460);
        }
        460 => {
            return Some(462);
        }
        461 => {
            l.v155 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v66.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v142 = (((_mm_unpackhi_pd(&[(l.v155 as i64), (l.v155 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v155 as i64).wrapping_add(0_i64)))) as f64);
            return Some(462);
        }
        462 => {
            l.v72 = ((if ((l.v142 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(447);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(446);
        }
        465 => {
            return Some(466);
        }
        466 => {
            l.v69 = (1_i64 as i8);
            return Some(468);
        }
        467 => {
            return Some(468);
        }
        468 => {
            return Some(470);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(472);
        }
        471 => {
            l.v69 = (0_i64 as i8);
            return Some(472);
        }
        472 => {
            return Some(473);
        }
        473 => {
            let _ = ((l.a1.wrapping_add(42123_i64)), (l.v69 as i64));
            l.v73 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v73 != 0_i64) { 474 } else { 492 });
        }
        474 => {
            l.v8 = (l.v73 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v73 >= (l.v9 as i64)) { 475 } else { 477 });
        }
        475 => {
            return Some(760);
        }
        476 => {
            return Some(477);
        }
        477 => {
            l.v74 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v75 = (l.v74 as u32);
            l.v76 = (4_i64 as i8);
            return Some(if ((l.v75 as i64) >= 6_i64) { 478 } else { 479 });
        }
        478 => {
            l.v76 = (((l.v75 as i64).wrapping_sub(6_i64)) as i8);
            return Some(479);
        }
        479 => {
            l.v77 = (0_i64 as i8);
            return Some(match (l.v76 as i64) {
                0_i64 => 481, /* unrecovered variant at 0x7fe670 */
                1_i64 => 483, /* unrecovered variant at 0x7fe670 */
                2_i64 => 485, /* unrecovered variant at 0x7fe670 */
                3_i64 => 487, /* unrecovered variant at 0x7fe670 */
                4_i64 => 489, /* unrecovered variant at 0x7fe670 */
                _ => 491, /* unrecovered default arm at 0x7fe670 */
            });
        }
        _ => None,
    }
}

// split-helper 13/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part12(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            return Some(491);
        }
        482 => {
            return Some(483);
        }
        483 => {
            return Some(503);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(506);
        }
        486 => {
            return Some(487);
        }
        487 => {
            return Some(509);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(513);
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(536);
        }
        492 => {
            l.v78 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v78 != 0_i64) { 493 } else { 534 });
        }
        493 => {
            l.v15 = (l.v78 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v78 >= (l.v9 as i64)) { 494 } else { 496 });
        }
        494 => {
            return Some(757);
        }
        495 => {
            return Some(496);
        }
        496 => {
            l.v74 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v75 = (l.v74 as u32);
            l.v79 = (4_i64 as i8);
            return Some(if ((l.v75 as i64) >= 6_i64) { 497 } else { 498 });
        }
        497 => {
            l.v79 = (((l.v75 as i64).wrapping_sub(6_i64)) as i8);
            return Some(498);
        }
        498 => {
            l.v77 = (0_i64 as i8);
            return Some(match (l.v79 as i64) {
                0_i64 => 500, /* unrecovered variant at 0x7fe670 */
                1_i64 => 502, /* unrecovered variant at 0x7fe670 */
                2_i64 => 505, /* unrecovered variant at 0x7fe670 */
                3_i64 => 508, /* unrecovered variant at 0x7fe670 */
                4_i64 => 512, /* unrecovered variant at 0x7fe670 */
                _ => 533, /* unrecovered default arm at 0x7fe670 */
            });
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(533);
        }
        501 => {
            return Some(502);
        }
        502 => {
            return Some(503);
        }
        503 => {
            l.v77 = ((l.v74.wrapping_add(1_i64)) as i8);
            return Some(533);
        }
        504 => {
            return Some(505);
        }
        505 => {
            return Some(506);
        }
        506 => {
            l.v77 = ((if ((l.v74.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(533);
        }
        507 => {
            return Some(508);
        }
        508 => {
            return Some(509);
        }
        509 => {
            l.v80 = ((if ((l.v74.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(510);
        }
        510 => {
            l.v77 = ((if (l.v80 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(533);
        }
        511 => {
            return Some(512);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(match (l.v75 as i64) {
                0_i64 => 515, /* unrecovered variant at 0x7fe670 */
                1_i64 => 517, /* unrecovered variant at 0x7fe670 */
                2_i64 => 519, /* unrecovered variant at 0x7fe670 */
                3_i64 => 527, /* unrecovered variant at 0x7fe670 */
                _ => 529, /* unrecovered default arm at 0x7fe670 */
            });
        }
        514 => {
            return Some(515);
        }
        515 => {
            l.v77 = (0_i64 as i8);
            return Some(531);
        }
        516 => {
            return Some(517);
        }
        517 => {
            return Some(503);
        }
        518 => {
            return Some(519);
        }
        519 => {
            l.v143 = (l.v74.wrapping_add(1_i64));
            return Some(if (l.v143 != 0_i64) { 520 } else { 524 });
        }
        _ => None,
    }
}

// split-helper 14/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part13(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(if (l.v143 == 1_i64) { 521 } else { 522 });
        }
        521 => {
            l.v144 = ((l.v74.wrapping_add(2_i64)) as f64);
            return Some(523);
        }
        522 => {
            l.v144 = ((l.v74.wrapping_add(2_i64)) as f64);
            return Some(523);
        }
        523 => {
            return Some(525);
        }
        524 => {
            l.v156 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v74.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v156 as i64), (l.v156 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v156 as i64).wrapping_add(0_i64)))) as f64);
            return Some(525);
        }
        525 => {
            l.v80 = ((if ((l.v144 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(510);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(509);
        }
        528 => {
            return Some(529);
        }
        529 => {
            l.v77 = (1_i64 as i8);
            return Some(531);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(533);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(535);
        }
        534 => {
            l.v77 = (0_i64 as i8);
            return Some(535);
        }
        535 => {
            return Some(536);
        }
        536 => {
            let _ = ((l.a1.wrapping_add(42126_i64)), (l.v77 as i64));
            let _ = ((l.a1.wrapping_add(42124_i64)), (l.v77 as i64));
            l.v81 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v81 != 0_i64) { 537 } else { 541 });
        }
        537 => {
            l.v15 = (l.v81 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v81 >= (l.v9 as i64)) { 538 } else { 540 });
        }
        538 => {
            return Some(757);
        }
        539 => {
            return Some(540);
        }
        540 => {
            l.v82 = (sub_a32e70(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26200_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))))]) as f64);
            return Some(542);
        }
        541 => {
            l.v82 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(542);
        }
        542 => {
            let _ = ((l.a1.wrapping_add(42096_i64)), (l.v82 as i64));
            l.v83 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v83 != 0_i64) { 543 } else { 561 });
        }
        543 => {
            l.v8 = (l.v83 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v83 >= (l.v9 as i64)) { 544 } else { 546 });
        }
        544 => {
            return Some(760);
        }
        545 => {
            return Some(546);
        }
        546 => {
            l.v84 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v85 = (l.v84 as u32);
            l.v86 = (4_i64 as i8);
            return Some(if ((l.v85 as i64) >= 6_i64) { 547 } else { 548 });
        }
        547 => {
            l.v86 = (((l.v85 as i64).wrapping_sub(6_i64)) as i8);
            return Some(548);
        }
        548 => {
            l.v87 = (0_i64 as i8);
            return Some(match (l.v86 as i64) {
                0_i64 => 550, /* unrecovered variant at 0x7fe670 */
                1_i64 => 552, /* unrecovered variant at 0x7fe670 */
                2_i64 => 554, /* unrecovered variant at 0x7fe670 */
                3_i64 => 556, /* unrecovered variant at 0x7fe670 */
                4_i64 => 558, /* unrecovered variant at 0x7fe670 */
                _ => 560, /* unrecovered default arm at 0x7fe670 */
            });
        }
        549 => {
            return Some(550);
        }
        550 => {
            return Some(560);
        }
        551 => {
            return Some(552);
        }
        552 => {
            return Some(572);
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(575);
        }
        555 => {
            return Some(556);
        }
        556 => {
            return Some(578);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(582);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part14(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(605);
        }
        561 => {
            l.v88 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v88 != 0_i64) { 562 } else { 603 });
        }
        562 => {
            l.v15 = (l.v88 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v88 >= (l.v9 as i64)) { 563 } else { 565 });
        }
        563 => {
            return Some(757);
        }
        564 => {
            return Some(565);
        }
        565 => {
            l.v84 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v85 = (l.v84 as u32);
            l.v89 = (4_i64 as i8);
            return Some(if ((l.v85 as i64) >= 6_i64) { 566 } else { 567 });
        }
        566 => {
            l.v89 = (((l.v85 as i64).wrapping_sub(6_i64)) as i8);
            return Some(567);
        }
        567 => {
            l.v87 = (0_i64 as i8);
            return Some(match (l.v89 as i64) {
                0_i64 => 569, /* unrecovered variant at 0x7fe670 */
                1_i64 => 571, /* unrecovered variant at 0x7fe670 */
                2_i64 => 574, /* unrecovered variant at 0x7fe670 */
                3_i64 => 577, /* unrecovered variant at 0x7fe670 */
                4_i64 => 581, /* unrecovered variant at 0x7fe670 */
                _ => 602, /* unrecovered default arm at 0x7fe670 */
            });
        }
        568 => {
            return Some(569);
        }
        569 => {
            return Some(602);
        }
        570 => {
            return Some(571);
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v87 = ((l.v84.wrapping_add(1_i64)) as i8);
            return Some(602);
        }
        573 => {
            return Some(574);
        }
        574 => {
            return Some(575);
        }
        575 => {
            l.v87 = ((if ((l.v84.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(602);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(578);
        }
        578 => {
            l.v90 = ((if ((l.v84.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(579);
        }
        579 => {
            l.v87 = ((if (l.v90 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(602);
        }
        580 => {
            return Some(581);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(match (l.v85 as i64) {
                0_i64 => 584, /* unrecovered variant at 0x7fe670 */
                1_i64 => 586, /* unrecovered variant at 0x7fe670 */
                2_i64 => 588, /* unrecovered variant at 0x7fe670 */
                3_i64 => 596, /* unrecovered variant at 0x7fe670 */
                _ => 598, /* unrecovered default arm at 0x7fe670 */
            });
        }
        583 => {
            return Some(584);
        }
        584 => {
            l.v87 = (0_i64 as i8);
            return Some(600);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(572);
        }
        587 => {
            return Some(588);
        }
        588 => {
            l.v145 = (l.v84.wrapping_add(1_i64));
            return Some(if (l.v145 != 0_i64) { 589 } else { 593 });
        }
        589 => {
            return Some(if (l.v145 == 1_i64) { 590 } else { 591 });
        }
        590 => {
            l.v146 = ((l.v84.wrapping_add(2_i64)) as f64);
            return Some(592);
        }
        591 => {
            l.v146 = ((l.v84.wrapping_add(2_i64)) as f64);
            return Some(592);
        }
        592 => {
            return Some(594);
        }
        593 => {
            l.v157 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v84.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v146 = (((_mm_unpackhi_pd(&[(l.v157 as i64), (l.v157 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v157 as i64).wrapping_add(0_i64)))) as f64);
            return Some(594);
        }
        594 => {
            l.v90 = ((if ((l.v146 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(579);
        }
        595 => {
            return Some(596);
        }
        596 => {
            return Some(578);
        }
        597 => {
            return Some(598);
        }
        598 => {
            l.v87 = (1_i64 as i8);
            return Some(600);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part15(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(602);
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(604);
        }
        603 => {
            l.v87 = (0_i64 as i8);
            return Some(604);
        }
        604 => {
            return Some(605);
        }
        605 => {
            let _ = ((l.a1.wrapping_add(42127_i64)), (l.v87 as i64));
            let _ = ((l.a1.wrapping_add(42125_i64)), (l.a1.wrapping_add(52501_i64)));
            let _ = ((l.a1.wrapping_add(42128_i64)), (l.a2 as i64));
            l.v91 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v91 != 0_i64) { 606 } else { 624 });
        }
        606 => {
            l.v8 = (l.v91 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v91 >= (l.v9 as i64)) { 607 } else { 609 });
        }
        607 => {
            return Some(760);
        }
        608 => {
            return Some(609);
        }
        609 => {
            l.v92 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))));
            l.v93 = (l.v92 as u32);
            l.v94 = (((((l.v94 as i64) >> 8) << 8) | ((4_i64 as u8) as i64)));
            return Some(if ((l.v93 as i64) >= 6_i64) { 610 } else { 611 });
        }
        610 => {
            l.v94 = (((((l.v94 as i64) >> 8) << 8) | ((((l.v93 as i64).wrapping_sub(6_i64)) as u8) as i64)));
            return Some(611);
        }
        611 => {
            l.v95 = (0_i64 as i8);
            l.v94 = l.v94;
            return Some(match l.v94 {
                0_i64 => 613, /* unrecovered variant at 0x7fe670 */
                1_i64 => 615, /* unrecovered variant at 0x7fe670 */
                2_i64 => 617, /* unrecovered variant at 0x7fe670 */
                3_i64 => 619, /* unrecovered variant at 0x7fe670 */
                4_i64 => 621, /* unrecovered variant at 0x7fe670 */
                _ => 623, /* unrecovered default arm at 0x7fe670 */
            });
        }
        612 => {
            return Some(613);
        }
        613 => {
            return Some(623);
        }
        614 => {
            return Some(615);
        }
        615 => {
            return Some(635);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(638);
        }
        618 => {
            return Some(619);
        }
        619 => {
            return Some(644);
        }
        620 => {
            return Some(621);
        }
        621 => {
            return Some(648);
        }
        622 => {
            return Some(623);
        }
        623 => {
            return Some(672);
        }
        624 => {
            l.v96 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v96 != 0_i64) { 625 } else { 669 });
        }
        625 => {
            l.v15 = (l.v96 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v96 >= (l.v9 as i64)) { 626 } else { 628 });
        }
        626 => {
            return Some(757);
        }
        627 => {
            return Some(628);
        }
        628 => {
            l.v92 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))));
            l.v93 = (l.v92 as u32);
            l.v94 = (((((l.v94 as i64) >> 8) << 8) | ((4_i64 as u8) as i64)));
            return Some(if ((l.v93 as i64) >= 6_i64) { 629 } else { 630 });
        }
        629 => {
            l.v94 = (((((l.v94 as i64) >> 8) << 8) | ((((l.v93 as i64).wrapping_sub(6_i64)) as u8) as i64)));
            return Some(630);
        }
        630 => {
            l.v95 = (0_i64 as i8);
            l.v94 = l.v94;
            return Some(match l.v94 {
                0_i64 => 632, /* unrecovered variant at 0x7fe670 */
                1_i64 => 634, /* unrecovered variant at 0x7fe670 */
                2_i64 => 637, /* unrecovered variant at 0x7fe670 */
                3_i64 => 643, /* unrecovered variant at 0x7fe670 */
                4_i64 => 647, /* unrecovered variant at 0x7fe670 */
                _ => 668, /* unrecovered default arm at 0x7fe670 */
            });
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(668);
        }
        633 => {
            return Some(634);
        }
        634 => {
            return Some(635);
        }
        635 => {
            l.v95 = ((l.v92.wrapping_add(1_i64)) as i8);
            return Some(668);
        }
        636 => {
            return Some(637);
        }
        637 => {
            return Some(638);
        }
        638 => {
            return Some(if ((l.v92.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 639 } else { 641 });
        }
        639 => {
            return Some(670);
        }
        _ => None,
    }
}

// split-helper 17/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part16(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packus_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            l.v95 = (1_i64 as i8);
            return Some(668);
        }
        642 => {
            return Some(643);
        }
        643 => {
            return Some(644);
        }
        644 => {
            l.v97 = ((if ((l.v92.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(645);
        }
        645 => {
            l.v95 = ((if (l.v97 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(668);
        }
        646 => {
            return Some(647);
        }
        647 => {
            return Some(648);
        }
        648 => {
            return Some(match (l.v93 as i64) {
                0_i64 => 650, /* unrecovered variant at 0x7fe670 */
                1_i64 => 652, /* unrecovered variant at 0x7fe670 */
                2_i64 => 654, /* unrecovered variant at 0x7fe670 */
                3_i64 => 662, /* unrecovered variant at 0x7fe670 */
                _ => 664, /* unrecovered default arm at 0x7fe670 */
            });
        }
        649 => {
            return Some(650);
        }
        650 => {
            return Some(670);
        }
        651 => {
            return Some(652);
        }
        652 => {
            return Some(635);
        }
        653 => {
            return Some(654);
        }
        654 => {
            l.v147 = (l.v92.wrapping_add(1_i64));
            return Some(if (l.v147 != 0_i64) { 655 } else { 659 });
        }
        655 => {
            return Some(if (l.v147 == 1_i64) { 656 } else { 657 });
        }
        656 => {
            l.v148 = ((l.v92.wrapping_add(2_i64)) as f64);
            return Some(658);
        }
        657 => {
            l.v148 = ((l.v92.wrapping_add(2_i64)) as f64);
            return Some(658);
        }
        658 => {
            return Some(660);
        }
        659 => {
            l.v158 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v92.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v148 = (((_mm_unpackhi_pd(&[(l.v158 as i64), (l.v158 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v158 as i64).wrapping_add(0_i64)))) as f64);
            return Some(660);
        }
        660 => {
            l.v97 = ((if ((l.v148 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(645);
        }
        661 => {
            return Some(662);
        }
        662 => {
            return Some(644);
        }
        663 => {
            return Some(664);
        }
        664 => {
            l.v95 = (1_i64 as i8);
            return Some(666);
        }
        665 => {
            return Some(666);
        }
        666 => {
            return Some(668);
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(671);
        }
        669 => {
            return Some(670);
        }
        670 => {
            l.v95 = (0_i64 as i8);
            return Some(671);
        }
        671 => {
            return Some(672);
        }
        672 => {
            let _ = ((l.a1.wrapping_add(42129_i64)), (l.v95 as i64));
            let _ = ((l.a1.wrapping_add(42130_i64)), ((l.a3 as i64) ^ 1_i64));
            l.v98 = (l.a1.wrapping_add(42144_i64));
            let _ = ((l.a1.wrapping_add(42072_i64)), (l.a1.wrapping_add(42136_i64)));
            let _ = ((l.a1.wrapping_add(42080_i64)), l.v98);
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.a1.wrapping_add(48_i64))]), 0_i64])]) == 65535_i64) { 673 } else { 675 });
        }
        673 => {
            return Some(749);
        }
        674 => {
            return Some(675);
        }
        675 => {
            let _ = ((l.a1.wrapping_add(42112_i64)), (l.a1.wrapping_add(9768_i64)));
            l.v99 = (_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(l.a1.wrapping_add(9773_i64))]), _mm_cvtsi32_si128(&[(l.a1.wrapping_add(9770_i64))])]), 0_i64]), 180_i64]) as i128);
            let _ = ((l.a1.wrapping_add(42113_i64)), _mm_cvtsi128_si32(&[_mm_packus_epi16(&[(l.v99 as i64), (l.v99 as i64)])]));
            let _ = ((l.a1.wrapping_add(43096_i64)), (if ((l.a1.wrapping_add(6384_i64)) == 1_i64) { 1_i64 } else { 0_i64 }));
            l.v100 = ((l.a1.wrapping_add(4056_i64)) as u64);
            l.v101 = ((8_i64.wrapping_mul((l.v100 as i64))) as u64);
            return Some(if ((8_i64.wrapping_mul((l.v100 as i64))) >= 9223372036854775801_i64) { 676 } else { 677 });
        }
        676 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(677);
        }
        677 => {
            l.v102 = ((l.a1.wrapping_add(4048_i64)) as u64);
            return Some(if ((l.v101 as i64) != 0_i64) { 678 } else { 686 });
        }
        678 => {
            l.v103 = (malloc(&[(0_i64.wrapping_mul((l.v100 as i64)))]) as u64);
            l.v104 = ((l.v100 as i64) as u64);
            return Some(if ((l.v103 as i64) == 0_i64) { 679 } else { 682 });
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part17(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_7ffb30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v159 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_7ffb30(&[0_i64]);
            return None;
        }
        681 => {
            return Some(682);
        }
        682 => {
            return Some(if ((l.v100 as i64) == 0_i64) { 683 } else { 685 });
        }
        683 => {
            return Some(707);
        }
        684 => {
            return Some(685);
        }
        685 => {
            return Some(690);
        }
        686 => {
            l.v103 = (8_i64 as u64);
            l.v104 = (0_i64 as u64);
            return Some(if ((l.v100 as i64) == 0_i64) { 687 } else { 689 });
        }
        687 => {
            return Some(707);
        }
        688 => {
            return Some(689);
        }
        689 => {
            return Some(690);
        }
        690 => {
            return Some(if (((l.v100 as i64) < 8_i64) || ({ let _ = ({ l.v101 = ((l.v101 as i64).wrapping_add((l.v103 as i64)) as u64); (l.v101 as i64) }); (((l.v102 as i64) < (l.v101 as i64)) && ((l.v103 as i64) < ((l.v102 as i64).wrapping_add((4_i64.wrapping_mul((l.v100 as i64))))))) })) { 691 } else { 692 });
        }
        691 => {
            l.v105 = (0_i64 as u64);
            return Some(698);
        }
        692 => {
            l.v105 = (((l.v100 as i64) & -4_i64) as u64);
            l.v108 = 0_i64;
            return Some(693);
        }
        693 => {
            l.v109 = (_mm_cvtps_pd(&[((l.v102 as i64).wrapping_add(((4_i64.wrapping_mul(l.v108)).wrapping_add(8_i64))))]) as i128);
            let _ = (((l.v103 as i64).wrapping_add((8_i64.wrapping_mul(l.v108)))), _mm_cvtps_pd(&[((l.v102 as i64).wrapping_add((4_i64.wrapping_mul(l.v108))))]));
            let _ = (((l.v103 as i64).wrapping_add(((8_i64.wrapping_mul(l.v108)).wrapping_add(16_i64)))), (l.v109 as i64));
            l.v108 = (l.v108 as i64).wrapping_add(4_i64);
            return Some(if ((l.v105 as i64) != l.v108) { 693 } else { 694 });
        }
        694 => {
            return Some(if ((l.v100 as i64) == (l.v105 as i64)) { 695 } else { 697 });
        }
        695 => {
            return Some(707);
        }
        696 => {
            return Some(697);
        }
        697 => {
            return Some(698);
        }
        698 => {
            l.v106 = ((l.v105 as i64) as u64);
            l.v107 = (((l.v100 as i64) & 3_i64) as u64);
            return Some(if (((l.v100 as i64) & 3_i64) != 0_i64) { 699 } else { 702 });
        }
        699 => {
            l.v106 = ((l.v105 as i64) as u64);
            return Some(700);
        }
        700 => {
            let _ = (((l.v103 as i64).wrapping_add((8_i64.wrapping_mul((l.v106 as i64))))), ((l.v102 as i64).wrapping_add((4_i64.wrapping_mul((l.v106 as i64))))));
            l.v106 = (l.v106 as i64).wrapping_add(1_i64) as u64;
            l.v107 = (l.v107 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v107 as i64) != 0_i64) { 700 } else { 701 });
        }
        701 => {
            return Some(702);
        }
        702 => {
            return Some(if (((l.v105 as i64).wrapping_sub((l.v100 as i64))) <= -4_i64) { 703 } else { 706 });
        }
        703 => {
            return Some(704);
        }
        704 => {
            let _ = (((l.v103 as i64).wrapping_add((8_i64.wrapping_mul((l.v106 as i64))))), ((l.v102 as i64).wrapping_add((4_i64.wrapping_mul((l.v106 as i64))))));
            let _ = (((l.v103 as i64).wrapping_add(((8_i64.wrapping_mul((l.v106 as i64))).wrapping_add(8_i64)))), ((l.v102 as i64).wrapping_add(((4_i64.wrapping_mul((l.v106 as i64))).wrapping_add(4_i64)))));
            let _ = (((l.v103 as i64).wrapping_add(((8_i64.wrapping_mul((l.v106 as i64))).wrapping_add(16_i64)))), ((l.v102 as i64).wrapping_add(((4_i64.wrapping_mul((l.v106 as i64))).wrapping_add(8_i64)))));
            let _ = (((l.v103 as i64).wrapping_add(((8_i64.wrapping_mul((l.v106 as i64))).wrapping_add(24_i64)))), ((l.v102 as i64).wrapping_add(((4_i64.wrapping_mul((l.v106 as i64))).wrapping_add(12_i64)))));
            l.v106 = ((l.v106 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v100 as i64) != (l.v106 as i64)) { 704 } else { 705 });
        }
        705 => {
            return Some(706);
        }
        706 => {
            return Some(707);
        }
        707 => {
            return Some(if ((l.a1.wrapping_add(43024_i64)) != 0_i64) { 708 } else { 709 });
        }
        708 => {
            l.v101 = ((l.v104 as i64) as u64);
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(43032_i64))]); 0_i64 })]);
            l.v104 = ((l.v101 as i64) as u64);
            return Some(709);
        }
        709 => {
            let _ = ((l.a1.wrapping_add(43024_i64)), (l.v104 as i64));
            let _ = ((l.a1.wrapping_add(43032_i64)), (l.v103 as i64));
            let _ = ((l.a1.wrapping_add(43040_i64)), (l.v100 as i64));
            l.v110 = ((l.a1.wrapping_add(4128_i64)) as u64);
            return Some(if ((l.v110 as i64) != 0_i64) { 710 } else { 718 });
        }
        710 => {
            l.v111 = (l.a1.wrapping_add(4120_i64));
            l.v112 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(4128_i64))]); 0_i64 })]);
            return Some(if (l.v112 == 0_i64) { 711 } else { 714 });
        }
        711 => {
            return Some(712);
        }
        712 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(680);
        }
        713 => {
            return Some(714);
        }
        714 => {
            l.v101 = (l.v112 as u64);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.a1.wrapping_add(43048_i64)) != 0_i64) { 715 } else { 717 });
        }
        715 => {
            return Some(720);
        }
        716 => {
            return Some(717);
        }
        717 => {
            return Some(722);
        }
        718 => {
            l.v101 = (1_i64 as u64);
            return Some(if ((l.a1.wrapping_add(43048_i64)) != 0_i64) { 719 } else { 721 });
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part18(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpneq_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(43056_i64))]); 0_i64 })]);
            return Some(721);
        }
        721 => {
            return Some(722);
        }
        722 => {
            let _ = ((l.a1.wrapping_add(43048_i64)), (l.v110 as i64));
            let _ = ((l.a1.wrapping_add(43056_i64)), (l.v101 as i64));
            let _ = ((l.a1.wrapping_add(43064_i64)), (l.v110 as i64));
            l.v110 = ((l.a1.wrapping_add(4104_i64)) as u64);
            return Some(if ((l.v110 as i64) == 0_i64) { 723 } else { 725 });
        }
        723 => {
            l.v115 = 1_i64;
            return Some(746);
        }
        724 => {
            return Some(725);
        }
        725 => {
            l.v113 = ((l.a1.wrapping_add(4096_i64)) as u64);
            l.v114 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(4104_i64))]); 0_i64 })]);
            return Some(if (l.v114 == 0_i64) { 726 } else { 728 });
        }
        726 => {
            return Some(712);
        }
        727 => {
            return Some(728);
        }
        728 => {
            l.v115 = l.v114;
            return Some(if (((l.v110 as i64) < 8_i64) || (((l.v113 as i64) < (l.v114.wrapping_add((l.v110 as i64)))) && (l.v114 < ((l.v113 as i64).wrapping_add((4_i64.wrapping_mul((l.v110 as i64)))))))) { 729 } else { 740 });
        }
        729 => {
            l.v116 = (0_i64 as u64);
            return Some(730);
        }
        730 => {
            l.v117 = ((l.v116 as i64) as u64);
            l.v118 = (((l.v110 as i64) & 3_i64) as u64);
            return Some(if (((l.v110 as i64) & 3_i64) != 0_i64) { 731 } else { 734 });
        }
        731 => {
            l.v117 = ((l.v116 as i64) as u64);
            return Some(732);
        }
        732 => {
            let _ = ((l.v115.wrapping_add((l.v117 as i64))), (if (((l.v113 as i64).wrapping_add((4_i64.wrapping_mul((l.v117 as i64))))) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            l.v117 = (l.v117 as i64).wrapping_add(1_i64) as u64;
            l.v118 = (l.v118 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v118 as i64) != 0_i64) { 732 } else { 733 });
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(if (((l.v116 as i64).wrapping_sub((l.v110 as i64))) <= -4_i64) { 735 } else { 738 });
        }
        735 => {
            return Some(736);
        }
        736 => {
            let _ = ((l.v115.wrapping_add((l.v117 as i64))), (if (((l.v113 as i64).wrapping_add((4_i64.wrapping_mul((l.v117 as i64))))) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v115.wrapping_add(((l.v117 as i64).wrapping_add(1_i64)))), (if (((l.v113 as i64).wrapping_add(((4_i64.wrapping_mul((l.v117 as i64))).wrapping_add(4_i64)))) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v115.wrapping_add(((l.v117 as i64).wrapping_add(2_i64)))), (if (((l.v113 as i64).wrapping_add(((4_i64.wrapping_mul((l.v117 as i64))).wrapping_add(8_i64)))) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            let _ = ((l.v115.wrapping_add(((l.v117 as i64).wrapping_add(3_i64)))), (if (((l.v113 as i64).wrapping_add(((4_i64.wrapping_mul((l.v117 as i64))).wrapping_add(12_i64)))) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }));
            l.v117 = ((l.v117 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v110 as i64) != (l.v117 as i64)) { 736 } else { 737 });
        }
        737 => {
            return Some(738);
        }
        738 => {
            return Some(746);
        }
        739 => {
            return Some(740);
        }
        740 => {
            l.v116 = (((l.v110 as i64) & -8_i64) as u64);
            l.v123 = 0_i64;
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(741);
        }
        741 => {
            l.v125 = (_mm_and_ps(&[_mm_cmpord_ps(&[((l.v113 as i64).wrapping_add((4_i64.wrapping_mul(l.v123)))), 0_i64]), _mm_cmpneq_ps(&[((l.v113 as i64).wrapping_add((4_i64.wrapping_mul(l.v123)))), 0_i64])]) as i128);
            l.v126 = (_mm_packs_epi32(&[(l.v125 as i64), (l.v125 as i64)]) as i128);
            l.v127 = (_mm_and_ps(&[_mm_cmpord_ps(&[((l.v113 as i64).wrapping_add(((4_i64.wrapping_mul(l.v123)).wrapping_add(16_i64)))), 0_i64]), _mm_cmpneq_ps(&[((l.v113 as i64).wrapping_add(((4_i64.wrapping_mul(l.v123)).wrapping_add(16_i64)))), 0_i64])]) as i128);
            l.v128 = (_mm_packs_epi32(&[(l.v127 as i64), (l.v127 as i64)]) as i128);
            let _ = ((l.v115.wrapping_add(l.v123)), _mm_cvtsi128_si32(&[_mm_and_si128(&[_mm_packs_epi16(&[(l.v126 as i64), (l.v126 as i64)]), (l.si128 as i64)])]));
            let _ = ((l.v115.wrapping_add((l.v123.wrapping_add(4_i64)))), _mm_cvtsi128_si32(&[_mm_and_si128(&[_mm_packs_epi16(&[(l.v128 as i64), (l.v128 as i64)]), (l.si128 as i64)])]));
            l.v123 = (l.v123 as i64).wrapping_add(8_i64);
            return Some(if ((l.v116 as i64) != l.v123) { 741 } else { 742 });
        }
        742 => {
            return Some(if ((l.v110 as i64) != (l.v116 as i64)) { 743 } else { 745 });
        }
        743 => {
            return Some(730);
        }
        744 => {
            return Some(745);
        }
        745 => {
            return Some(746);
        }
        746 => {
            return Some(if ((l.a1.wrapping_add(43072_i64)) != 0_i64) { 747 } else { 748 });
        }
        747 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(43080_i64))]); 0_i64 })]);
            return Some(748);
        }
        748 => {
            let _ = ((l.a1.wrapping_add(43072_i64)), (l.v110 as i64));
            let _ = ((l.a1.wrapping_add(43080_i64)), l.v115);
            let _ = ((l.a1.wrapping_add(43088_i64)), (l.v110 as i64));
            return Some(749);
        }
        749 => {
            l.v119 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v119 == 0_i64) { 750 } else { 758 });
        }
        750 => {
            l.v121 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v121 == 0_i64) { 751 } else { 753 });
        }
        751 => {
            return Some(763);
        }
        752 => {
            return Some(753);
        }
        753 => {
            l.v15 = (l.v121 as u64);
            l.v9 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v121 < (l.v9 as i64)) { 754 } else { 756 });
        }
        754 => {
            l.v120 = (sub_a32e70(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26200_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v15 as i64)))))]) as f64);
            return Some(762);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(757);
        }
        757 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(758);
        }
        758 => {
            l.v8 = (l.v119 as u64);
            l.v9 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v119 >= (l.v9 as i64)) { 759 } else { 761 });
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/20 | addr=0x7fe670 | source=crates/kr-data/src/settings.rs:756 | blocks=760..766
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_7fe670_part19(l: &mut Locals7FE670, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(761);
        }
        761 => {
            l.v120 = (sub_a32e70(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26224_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v8 as i64)))))]) as f64);
            return Some(762);
        }
        762 => {
            let _ = ((l.a1.wrapping_add(42000_i64)), (l.v120 as i64));
            return Some(763);
        }
        763 => {
            return Some(if ((0_i64.wrapping_add(l.a1)) != -1_i64) { 764 } else { 765 });
        }
        764 => {
            l.v122 = ((l.a1.wrapping_add(85052_i64)) as f64);
            let _ = ((l.a1.wrapping_add(43104_i64)), _mm_cvtps_pd(&[(l.a1.wrapping_add(85044_i64))]));
            let _ = ((l.a1.wrapping_add(43120_i64)), (l.v122 as i64));
            return Some(765);
        }
        765 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x7fe670 | size=5307B | source=crates/kr-data/src/settings.rs:756
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_7fe670(mut a1: i64, mut a2: i8, mut a3: i8) {
    let mut l = Locals7FE670 {
        a1,
        a2,
        a3,
        si128: 0_i128,
        v10: 0_i64,
        v100: 0_u64,
        v101: 0_u64,
        v102: 0_u64,
        v103: 0_u64,
        v104: 0_u64,
        v105: 0_u64,
        v106: 0_u64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_i128,
        v11: 0_u32,
        v110: 0_u64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0_u64,
        v118: 0_u64,
        v119: 0_i64,
        v12: 0_i8,
        v120: 0.0_f64,
        v121: 0_i64,
        v122: 0.0_f64,
        v123: 0_i64,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i64,
        v13: 0_i8,
        v130: 0.0_f64,
        v131: 0_i64,
        v132: 0.0_f64,
        v133: 0_i64,
        v134: 0.0_f64,
        v135: 0_i64,
        v136: 0.0_f64,
        v137: 0_i64,
        v138: 0.0_f64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0.0_f64,
        v141: 0_i64,
        v142: 0.0_f64,
        v143: 0_i64,
        v144: 0.0_f64,
        v145: 0_i64,
        v146: 0.0_f64,
        v147: 0_i64,
        v148: 0.0_f64,
        v149: 0_i128,
        v15: 0_u64,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i128,
        v154: 0_i128,
        v155: 0_i128,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i128,
        v159: 0.0_f64,
        v16: 0_i8,
        v17: false,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i128,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i8,
        v26: 0_i8,
        v27: 0_i64,
        v28: 0_i8,
        v29: false,
        v30: 0_i8,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i8,
        v35: 0_i8,
        v36: 0_i64,
        v37: 0_i8,
        v38: false,
        v39: 0_i8,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_u32,
        v43: 0_i8,
        v44: 0_i8,
        v45: 0_i64,
        v46: 0_i8,
        v47: false,
        v48: 0_i8,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_u32,
        v52: 0_i8,
        v53: 0_i8,
        v54: 0_i64,
        v55: 0_i8,
        v56: false,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u32,
        v6: 0_i64,
        v60: 0_i8,
        v61: 0_i8,
        v62: 0_i64,
        v63: 0_i8,
        v64: false,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_u32,
        v68: 0_i8,
        v69: 0_i8,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i8,
        v72: false,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u32,
        v76: 0_i8,
        v77: 0_i8,
        v78: 0_i64,
        v79: 0_i8,
        v8: 0_u64,
        v80: false,
        v81: 0_i64,
        v82: 0.0_f64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u32,
        v86: 0_i8,
        v87: 0_i8,
        v88: 0_i64,
        v89: 0_i8,
        v9: 0_u64,
        v90: false,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_u32,
        v94: 0_i64,
        v95: 0_i8,
        v96: 0_i64,
        v97: false,
        v98: 0_i64,
        v99: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_7fe670_part0(&mut l, _pc),
            1 => sub_7fe670_part1(&mut l, _pc),
            2 => sub_7fe670_part2(&mut l, _pc),
            3 => sub_7fe670_part3(&mut l, _pc),
            4 => sub_7fe670_part4(&mut l, _pc),
            5 => sub_7fe670_part5(&mut l, _pc),
            6 => sub_7fe670_part6(&mut l, _pc),
            7 => sub_7fe670_part7(&mut l, _pc),
            8 => sub_7fe670_part8(&mut l, _pc),
            9 => sub_7fe670_part9(&mut l, _pc),
            10 => sub_7fe670_part10(&mut l, _pc),
            11 => sub_7fe670_part11(&mut l, _pc),
            12 => sub_7fe670_part12(&mut l, _pc),
            13 => sub_7fe670_part13(&mut l, _pc),
            14 => sub_7fe670_part14(&mut l, _pc),
            15 => sub_7fe670_part15(&mut l, _pc),
            16 => sub_7fe670_part16(&mut l, _pc),
            17 => sub_7fe670_part17(&mut l, _pc),
            18 => sub_7fe670_part18(&mut l, _pc),
            19 => sub_7fe670_part19(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x808240 | source=crates/kr-data/src/settings.rs:756 | blocks=112 | chunks=3
#[allow(dead_code)]
struct Locals808240 {
    a1: i64,
    a2: f64,
    cosx: f64,
    sinx: f64,
    v10: i8,
    v11: i64,
    v12: u64,
    v13: u64,
    v14: i8,
    v15: bool,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: f64,
    v20: i64,
    v21: i128,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: f64,
    v26: i32,
    v27: f64,
    v28: f64,
    v29: f64,
    v3: i64,
    v30: f64,
    v31: f64,
    v32: f64,
    v33: f64,
    v34: f64,
    v35: f64,
    v36: f64,
    v37: f64,
    v38: f64,
    v39: f64,
    v4: i64,
    v40: f64,
    v41: f64,
    v42: f64,
    v43: f64,
    v44: f64,
    v45: f64,
    v46: f64,
    v47: f64,
    v48: f64,
    v49: f64,
    v5: u64,
    v50: f64,
    v51: i64,
    v52: f64,
    v53: i128,
    v54: f64,
    v57: f64,
    v58: f64,
    v59: f64,
    v6: u64,
    v60: f64,
    v61: f64,
    v62: f64,
    v63: f64,
    v64: f64,
    v65: f64,
    v68: i64,
    v7: i64,
    v8: i64,
    v9: i8,
    _ret: i8,
}

// split-helper 1/3 | addr=0x808240 | source=crates/kr-data/src/settings.rs:756 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_808240_part0(l: &mut Locals808240, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = (l.a1.wrapping_add(26120_i64));
            l.v4 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v4 != 0_i64) { 1 } else { 19 });
        }
        1 => {
            l.v5 = (l.v4 as u64);
            l.v6 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v4 >= (l.v6 as i64)) { 2 } else { 4 });
        }
        2 => {
            return Some(72);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v7 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v5 as i64)))));
            l.v8 = l.v7;
            l.v9 = (4_i64 as i8);
            return Some(if (l.v8 >= 6_i64) { 5 } else { 6 });
        }
        5 => {
            l.v9 = ((l.v8.wrapping_sub(6_i64)) as i8);
            return Some(6);
        }
        6 => {
            l.v10 = (0_i64 as i8);
            return Some(match (l.v9 as i64) {
                0_i64 => 8, /* unrecovered variant at 0x808240 */
                1_i64 => 10, /* unrecovered variant at 0x808240 */
                2_i64 => 12, /* unrecovered variant at 0x808240 */
                3_i64 => 14, /* unrecovered variant at 0x808240 */
                4_i64 => 16, /* unrecovered variant at 0x808240 */
                _ => 18, /* unrecovered default arm at 0x808240 */
            });
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(18);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(30);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(33);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(39);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(43);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(67);
        }
        19 => {
            l.v11 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v11 != 0_i64) { 20 } else { 64 });
        }
        20 => {
            l.v12 = (l.v11 as u64);
            l.v13 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v11 >= (l.v13 as i64)) { 21 } else { 23 });
        }
        21 => {
            return Some(78);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v7 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v12 as i64)))));
            l.v8 = l.v7;
            l.v14 = (4_i64 as i8);
            return Some(if (l.v8 >= 6_i64) { 24 } else { 25 });
        }
        24 => {
            l.v14 = ((l.v8.wrapping_sub(6_i64)) as i8);
            return Some(25);
        }
        25 => {
            l.v10 = (0_i64 as i8);
            return Some(match (l.v14 as i64) {
                0_i64 => 27, /* unrecovered variant at 0x808240 */
                1_i64 => 29, /* unrecovered variant at 0x808240 */
                2_i64 => 32, /* unrecovered variant at 0x808240 */
                3_i64 => 38, /* unrecovered variant at 0x808240 */
                4_i64 => 42, /* unrecovered variant at 0x808240 */
                _ => 63, /* unrecovered default arm at 0x808240 */
            });
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(63);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v10 = ((l.v7.wrapping_add(1_i64)) as i8);
            return Some(63);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(if ((l.v7.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 34 } else { 36 });
        }
        34 => {
            return Some(65);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v10 = (1_i64 as i8);
            return Some(63);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v15 = ((if ((l.v7.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x808240 | source=crates/kr-data/src/settings.rs:756 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_808240_part1(l: &mut Locals808240, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v10 = ((if (l.v15 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(63);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(match l.v8 {
                0_i64 => 45, /* unrecovered variant at 0x808240 */
                1_i64 => 47, /* unrecovered variant at 0x808240 */
                2_i64 => 49, /* unrecovered variant at 0x808240 */
                3_i64 => 57, /* unrecovered variant at 0x808240 */
                _ => 59, /* unrecovered default arm at 0x808240 */
            });
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(65);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(30);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v51 = (l.v7.wrapping_add(1_i64));
            return Some(if (l.v51 != 0_i64) { 50 } else { 54 });
        }
        50 => {
            return Some(if (l.v51 == 1_i64) { 51 } else { 52 });
        }
        51 => {
            l.v52 = ((l.v7.wrapping_add(2_i64)) as f64);
            return Some(53);
        }
        52 => {
            l.v52 = ((l.v7.wrapping_add(2_i64)) as f64);
            return Some(53);
        }
        53 => {
            return Some(55);
        }
        54 => {
            l.v53 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v7.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v52 = (((_mm_unpackhi_pd(&[(l.v53 as i64), (l.v53 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v53 as i64).wrapping_add(0_i64)))) as f64);
            return Some(55);
        }
        55 => {
            l.v15 = ((if ((l.v52 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(40);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(39);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v10 = (1_i64 as i8);
            return Some(61);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(63);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(66);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v10 = (0_i64 as i8);
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v16 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v16 != 0_i64) { 68 } else { 73 });
        }
        68 => {
            l.v5 = (l.v16 as u64);
            l.v6 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v16 < (l.v6 as i64)) { 69 } else { 71 });
        }
        69 => {
            l.v17 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v5 as i64)))));
            return Some(80);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(73);
        }
        73 => {
            l.v18 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v18 == 0_i64) { 74 } else { 76 });
        }
        74 => {
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v21 = (0_i64 as i128);
            return Some(83);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v12 = (l.v18 as u64);
            l.v13 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v18 >= (l.v13 as i64)) { 77 } else { 79 });
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(79);
        }
        79 => {
            l.v17 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v12 as i64)))));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x808240 | source=crates/kr-data/src/settings.rs:756 | blocks=80..112
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_808240_part2(l: &mut Locals808240, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sincos = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v19 = (sub_a32e70(&[0_i64]) as f64);
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | (((if ((((l.v19 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v21 = (0_i64 as i128);
            return Some(if ((((l.v19 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = ((l.v21 as i64), (((0.15_f64).to_bits() as i64).wrapping_mul((l.v19 as i64))));
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(if (((l.v10 as i64) != 0_i64) && (((l.v21 as i64) > ((0.0_f64).to_bits() as i64)) && ((l.a1.wrapping_add(42672_i64)) == 1_i64))) { 84 } else { 110 });
        }
        84 => {
            l.v22 = ((l.a1.wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v23 = (4616_i64.wrapping_mul((l.a1.wrapping_add(42664_i64))));
            return Some(85);
        }
        85 => {
            return Some(if (l.v23 == 0_i64) { 86 } else { 88 });
        }
        86 => {
            l._ret = (l.v20 as i8);
            return None;
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v20 = (l.v22.wrapping_add(4616_i64));
            l.v23 = (l.v23 as i64).wrapping_sub(4616_i64);
            l.v15 = ((if ((l.v22.wrapping_add(9144_i64)) == (l.a1.wrapping_add(42676_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v22 = (l.v22 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v15 as i64) != 0_i64)) { 85 } else { 89 });
        }
        89 => {
            return Some(if ((l.v20.wrapping_add(4550_i64)) != 1_i64) { 90 } else { 92 });
        }
        90 => {
            l._ret = (l.v20 as i8);
            return None;
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(if (((l.v20.wrapping_add(3816_i64)) == ((0.0_f64).to_bits() as i64)) || ((l.v20.wrapping_add(3632_i64)) == ((0.0_f64).to_bits() as i64))) { 93 } else { 94 });
        }
        93 => {
            l.v25 = ((l.a1.wrapping_add(51048_i64)) as f64);
            l.v24 = (l.a1.wrapping_add(51048_i64));
            return Some(106);
        }
        94 => {
            l.v24 = (l.a1.wrapping_add(51048_i64));
            l.v25 = ((l.a1.wrapping_add(51048_i64)) as f64);
            l.v26 = ((l.v20.wrapping_add(4536_i64)) as i32);
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | (((if ((l.v26 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(if ((l.v26 as i64) != 0_i64) { 95 } else { 105 });
        }
        95 => {
            let _ = (l.v68, (l.v21 as i64));
            l.v61 = ((l.v25 as i64) as f64);
            let _ = sincos(&[(0_i64.wrapping_mul(((0.5_f64).to_bits() as i64))), (l.sinx as i64), (l.cosx as i64)]);
            l.v60 = ((l.sinx as i64) as f64);
            l.v59 = ((l.cosx as i64) as f64);
            let _ = sincos(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(51032_i64))]); 0_i64 }).wrapping_mul(((0.5_f64).to_bits() as i64))), 0_i64, 0_i64]);
            l.v58 = ((l.v63 as i64) as f64);
            l.v57 = ((l.v62 as i64) as f64);
            let _ = sincos(&[(0_i64.wrapping_mul((l.a1.wrapping_add(51040_i64)))), 0_i64, 0_i64]);
            l.v27 = ((((l.v57 as i64).wrapping_mul((l.v64 as i64))).wrapping_sub((((l.v58 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_sub(((l.v65 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))))) as f64);
            l.v28 = ((((l.v58 as i64).wrapping_mul((l.v64 as i64))).wrapping_add((((l.v57 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add((((0.0_f64).to_bits() as i64).wrapping_sub(((l.v65 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))))))) as f64);
            l.v29 = (((((l.v57 as i64).wrapping_mul((l.v65 as i64))).wrapping_sub(((l.v58 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))).wrapping_add((((l.v64 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((0.0_f64).to_bits() as i64))))) as f64);
            l.v30 = (((l.v29 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))) as f64);
            l.v31 = ((((l.v58 as i64).wrapping_mul((l.v65 as i64))).wrapping_add((((l.v57 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((l.v64 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))))) as f64);
            l.v32 = ((((l.v59 as i64).wrapping_mul((l.v27 as i64))).wrapping_sub((((l.v28 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_sub((((l.v29 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_sub(((l.v60 as i64).wrapping_mul((l.v31 as i64))))))))) as f64);
            l.v33 = (((l.v32 as i64).wrapping_add((l.v32 as i64))) as f64);
            l.v34 = ((((l.v59 as i64).wrapping_mul((l.v28 as i64))).wrapping_add((((l.v27 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add((((l.v60 as i64).wrapping_mul((l.v29 as i64))).wrapping_sub(((l.v31 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))))))) as f64);
            l.v35 = (((((l.v27 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_sub(((l.v28 as i64).wrapping_mul((l.v60 as i64))))).wrapping_add((((l.v29 as i64).wrapping_mul((l.v59 as i64))).wrapping_add(((l.v31 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))))) as f64);
            l.v36 = (((((l.v34 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_sub(((l.v35 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))))).wrapping_mul(((l.v32 as i64).wrapping_add((l.v32 as i64))))) as f64);
            l.v37 = ((((l.v27 as i64).wrapping_mul((l.v60 as i64))).wrapping_add(((((l.v28 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_sub((l.v30 as i64))).wrapping_add(((l.v31 as i64).wrapping_mul((l.v59 as i64))))))) as f64);
            l.v38 = (((l.v37 as i64).wrapping_mul((l.v37 as i64))) as f64);
            l.v39 = ((((l.v35 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add((((l.v34 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add(((l.v37 as i64).wrapping_add((((l.v35 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add((((l.v34 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))).wrapping_add((l.v37 as i64))))))))))) as f64);
            l.v40 = (((l.v37 as i64).wrapping_mul((l.v39 as i64))) as f64);
            l.v41 = (((l.v37 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))) as f64);
            l.v42 = (((l.v35 as i64).wrapping_sub((l.v41 as i64))) as f64);
            l.v43 = (((l.v41 as i64).wrapping_sub((l.v34 as i64))) as f64);
            l.v44 = ((((l.v32 as i64).wrapping_mul((l.v32 as i64))).wrapping_sub((((l.v35 as i64).wrapping_mul((l.v35 as i64))).wrapping_add((((l.v34 as i64).wrapping_mul((l.v34 as i64))).wrapping_add((l.v38 as i64))))))) as f64);
            l.v45 = (((l.v40 as i64).wrapping_add(((l.v44 as i64).wrapping_add((l.v36 as i64))))) as f64);
            l.v46 = (((l.v44 as i64).wrapping_mul(((0.0_f64).to_bits() as i64))) as f64);
            l.v47 = ((((l.v34 as i64).wrapping_mul((l.v39 as i64))).wrapping_add(((l.v46 as i64).wrapping_add(((l.v42 as i64).wrapping_mul((l.v33 as i64))))))) as f64);
            l.v48 = ((((((l.v39 as i64).wrapping_mul((l.v35 as i64))).wrapping_add(((l.v46 as i64).wrapping_add(((l.v43 as i64).wrapping_mul((l.v33 as i64))))))).wrapping_mul((((l.v39 as i64).wrapping_mul((l.v35 as i64))).wrapping_add(((l.v46 as i64).wrapping_add(((l.v43 as i64).wrapping_mul((l.v33 as i64))))))))).wrapping_add((((l.v47 as i64).wrapping_mul((l.v47 as i64))).wrapping_add(((l.v45 as i64).wrapping_mul((l.v45 as i64))))))) as f64);
            l.v20 = (((((l.v20 as i64) >> 32) << 32) | ((((l.v26 as i64).wrapping_sub(3_i64)) as u32) as i64)));
            return Some(if (((l.v26 as i64).wrapping_sub(3_i64)) < 2_i64) { 96 } else { 97 });
        }
        96 => {
            l.v49 = (((l.v68.wrapping_add(0_i64)).wrapping_neg()) as f64);
            return Some(98);
        }
        97 => {
            l.v49 = ((l.v68.wrapping_add(0_i64)) as f64);
            return Some(98);
        }
        98 => {
            l.v54 = (sqrt(&[(l.v48 as i64)]) as f64);
            return Some(if (l.v20 >= 2_i64) { 99 } else { 100 });
        }
        99 => {
            l.v47 = ((l.v45 as i64) as f64);
            return Some(100);
        }
        100 => {
            return Some(if (((l.v26 as i64) & 1_i64) != 0_i64) { 101 } else { 102 });
        }
        101 => {
            l.v49 = (((l.v49 as i64).wrapping_neg()) as f64);
            return Some(102);
        }
        102 => {
            l.v50 = ((((l.a2 as i64).wrapping_mul(({ let _d = ((30.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (((l.v47 as i64).wrapping_mul((({ let _d = (l.v54 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }).wrapping_mul((l.v49 as i64))))).wrapping_sub((l.v61 as i64))).wrapping_div(_d) } }))).wrapping_add((l.v61 as i64))) as f64);
            return Some(103);
        }
        103 => {
            let _ = (l.v24, (l.v50 as i64));
            l._ret = (l.v20 as i8);
            return None;
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            l.v50 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (fabs(&[(({ let _d = ((40.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (((0.0_f64).to_bits() as i64).wrapping_sub((l.v25 as i64))).wrapping_div(_d) } }).wrapping_add((l.v25 as i64)))]) >= ((0.0001_f64).to_bits() as i64)) { 107 } else { 108 });
        }
        107 => {
            l.v50 = ((({ let _d = ((40.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (((0.0_f64).to_bits() as i64).wrapping_sub((l.v25 as i64))).wrapping_div(_d) } }).wrapping_add((l.v25 as i64))) as f64);
            return Some(108);
        }
        108 => {
            return Some(103);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l._ret = (l.v20 as i8);
            return None;
        }
        111 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x808240 | size=1666B | source=crates/kr-data/src/settings.rs:756
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_808240(mut a1: i64, mut a2: f64) -> i8 {
    let mut l = Locals808240 {
        a1,
        a2,
        cosx: 0.0_f64,
        sinx: 0.0_f64,
        v10: 0_i8,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_u64,
        v14: 0_i8,
        v15: false,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0.0_f64,
        v20: 0_i64,
        v21: 0_i128,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0.0_f64,
        v26: 0_i32,
        v27: 0.0_f64,
        v28: 0.0_f64,
        v29: 0.0_f64,
        v3: 0_i64,
        v30: 0.0_f64,
        v31: 0.0_f64,
        v32: 0.0_f64,
        v33: 0.0_f64,
        v34: 0.0_f64,
        v35: 0.0_f64,
        v36: 0.0_f64,
        v37: 0.0_f64,
        v38: 0.0_f64,
        v39: 0.0_f64,
        v4: 0_i64,
        v40: 0.0_f64,
        v41: 0.0_f64,
        v42: 0.0_f64,
        v43: 0.0_f64,
        v44: 0.0_f64,
        v45: 0.0_f64,
        v46: 0.0_f64,
        v47: 0.0_f64,
        v48: 0.0_f64,
        v49: 0.0_f64,
        v5: 0_u64,
        v50: 0.0_f64,
        v51: 0_i64,
        v52: 0.0_f64,
        v53: 0_i128,
        v54: 0.0_f64,
        v57: 0.0_f64,
        v58: 0.0_f64,
        v59: 0.0_f64,
        v6: 0_u64,
        v60: 0.0_f64,
        v61: 0.0_f64,
        v62: 0.0_f64,
        v63: 0.0_f64,
        v64: 0.0_f64,
        v65: 0.0_f64,
        v68: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i8,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_808240_part0(&mut l, _pc),
            1 => sub_808240_part1(&mut l, _pc),
            2 => sub_808240_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x844cf0 | size=446B | source=crates/kr-data/src/settings.rs:756
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_844cf0(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i8 = 0_i8;
    let mut v11: i8 = 0_i8;
    let mut v12: i8 = 0_i8;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v2: u32 = 0_u32;
    let mut v5: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpneq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afd7a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v5 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
    if (v5 != 0_i64) {
        v6 = (v5 as u64);
        v7 = ((a1.wrapping_add(26232_i64)) as u64);
        if (v5 >= (v7 as i64)) {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
        }
        let _ = (((v8 as i64).wrapping_add(0_i64)), sub_a32e70(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(26224_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((v6 as i64)))))]));
        let _ = (((v9 as i64).wrapping_add(0_i64)), ((2.0_f64).to_bits() as i64));
        v10 = (((((_mm_cmpneq_sd(&[(v8 as i64), (v9 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as i8);
    } else {
        v10 = (1_i64 as i8);
    }
    v11 = ((((a1.wrapping_add(84480_i64)) & (((a1.wrapping_add(35356_i64)) ^ 1_i64) & ((a1.wrapping_add(57407_i64)) & (v10 as i64)))) ^ 1_i64) as i8);
    v2 = ((((((v2 as i64) >> 8) << 8) | ((((v11 as i64) | ((a1.wrapping_add(43699_i64)) | (if ((0_i64.wrapping_add(a1)) == -1_i64) { 1_i64 } else { 0_i64 }))) as u8) as i64))) as u32);
    if ((((v11 as i64) & 1_i64) | (((a1.wrapping_add(43699_i64)) & 1_i64) | (if ((0_i64.wrapping_add(a1)) == -1_i64) { 1_i64 } else { 0_i64 }))) == 0_i64) {
        v12 = (((a1.wrapping_add(42544_i64)).wrapping_add(1816_i64)) as i8);
        let _ = ((a1.wrapping_add(35357_i64)), (v12 as i64));
        if ((v12 as i64) == 0_i64) {
            let _ = ((a1.wrapping_add(35352_i64)), 0_i64);
        }
        let _ = ((a1.wrapping_add(35356_i64)), 1_i64);
        let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(36224_i64))]); 0_i64 });
        let _ = ((a1.wrapping_add(36442_i64)), 1_i64);
        let _ = ((a1.wrapping_add(52534_i64)), 0_i64);
        let _ = memset(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(51144_i64))]); 0_i64 }), 0_i64, 0_i64]);
        let _ = ((a1.wrapping_add(51784_i64)), 0_i64);
        let _ = ((a1.wrapping_add(51800_i64)), 0_i64);
        let _ = ((a1.wrapping_add(51816_i64)), 0_i64);
        let _ = ((a1.wrapping_add(51832_i64)), 0_i64);
        let _ = ((a1.wrapping_add(51847_i64)), 0_i64);
        let _ = ((a1.wrapping_add(52512_i64)), 1_i64);
        let _ = sub_afd7a0(&[(0_i64.wrapping_add(43712_i64))]);
        if (((a1.wrapping_add(52517_i64)) == 1_i64) && ((a1.wrapping_add(52514_i64)) != 0_i64)) {
            let _ = ((a1.wrapping_add(52522_i64)), 1_i64);
            v13 = (a2.wrapping_add(145_i64));
            if (v13 == (a2.wrapping_add(143_i64))) {
                let _ = sub_18c310(&[(0_i64.wrapping_add(143_i64))]);
            }
            v14 = (a2.wrapping_add(144_i64));
            v15 = (v13.wrapping_shl((6_i64 as u32)));
            let _ = ((v14.wrapping_add(v15)), -9223372036854775808_i64);
            let _ = ((v14.wrapping_add((v15.wrapping_add(8_i64)))), 0_i64);
            let _ = ((a2.wrapping_add(145_i64)), (v13.wrapping_add(1_i64)));
        }
        let _ = ((a1.wrapping_add(52523_i64)), 1_i64);
    }
    v2 = ((((((v2 as i64) >> 8) << 8) | (((if (((v2 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u32);
    return (v2 as i64);
    0_i64
}

// split-locals | addr=0x876dc0 | source=crates/kr-data/src/settings.rs:756 | blocks=86 | chunks=3
#[allow(dead_code)]
struct Locals876DC0 {
    a1: i64,
    a2: u32,
    a3: i32,
    a4: i32,
    a5: f32,
    i: i64,
    v10: i64,
    v11: u64,
    v12: u64,
    v13: bool,
    v14: i64,
    v15: f64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: bool,
    v20: i64,
    v21: f64,
    v23: i64,
    v24: i64,
    v25: f32,
    v26: u64,
    v27: i32,
    v28: u64,
    v29: f32,
    v31: i64,
    v32: u64,
    v34: i64,
    v35: i64,
    v36: i128,
    v37: i128,
    v39: u64,
    v40: i128,
    v42: f32,
    v43: i64,
    v44: i128,
    v45: f32,
    v46: f32,
    v47: f32,
    v48: f32,
    v49: f64,
    v50: f32,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: u64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v65: i64,
    v67: i64,
    v9: i64,
}

// split-helper 1/3 | addr=0x876dc0 | source=crates/kr-data/src/settings.rs:756 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_876dc0_part0(l: &mut Locals876DC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_9c8f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            l.v46 = ((l.a5 as i64) as f32);
            l.v45 = ((l.a5 as i64) as f32);
            l.v9 = (l.a1.wrapping_add(26120_i64));
            l.v10 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v10 != 0_i64) { 1 } else { 5 });
        }
        1 => {
            l.v11 = (l.v10 as u64);
            l.v12 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v10 >= (l.v12 as i64)) { 2 } else { 4 });
        }
        2 => {
            return Some(14);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v13 = ((if (sub_a32e70(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26224_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v11 as i64)))))]) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(6);
        }
        5 => {
            l.v13 = (1_i64 != 0_i64);
            return Some(6);
        }
        6 => {
            l.v14 = sub_a4a440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v14 == 0_i64) { 7 } else { 12 });
        }
        7 => {
            l.v15 = (((25.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.a3 as i64) != 1_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(17);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(28);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v11 = (l.v14 as u64);
            l.v12 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v14 >= (l.v12 as i64)) { 13 } else { 15 });
        }
        13 => {
            return Some(14);
        }
        14 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(15);
        }
        15 => {
            l.v15 = (sub_a32e70(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26224_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v11 as i64)))))]) as f64);
            return Some(if ((l.a3 as i64) != 1_i64) { 16 } else { 27 });
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if ((0_i64.wrapping_add(l.a1)) != -1_i64) { 18 } else { 25 });
        }
        18 => {
            l.v20 = (l.a1.wrapping_add(84616_i64));
            let _ = ((l.v21 as i64), (((l.v46 as i64) as u32) as i64));
            return Some(if (0_i64 >= 3_i64) { 19 } else { 24 });
        }
        19 => {
            l.v63 = (l.v45 as i64);
            let _ = (0_i64, 0_i64);
            l.v57 = 3_i64;
            l.v58 = 0_i64;
            l.v59 = 19_i64;
            l.v61 = 0_i64;
            l.v62 = l.v63;
            l.v51 = 0_i64;
            l.v52 = 0_i64;
            l.v53 = 19_i64;
            l.v54 = (0_i64 as u64);
            l.v55 = 0_i64;
            l.v56 = 31_i64;
            l.v60 = 1013612281857_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = (0_i64, 0_i64);
            return Some(21);
        }
        21 => {
            l.v23 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 22 } else { 23 });
        }
        22 => {
            l.v23 = 0_i64;
            return Some(23);
        }
        23 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64, ({ let _ = (0_i64, [(((l.v46 as i64) as u32) as i64)]); 0_i64 })]); 0_i64 });
            let _ = ((l.v21 as i64), (((l.v45 as i64) as u32) as i64));
            return Some(24);
        }
        24 => {
            let _ = sub_9c8f50(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(25);
        }
        25 => {
            return None;
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v16 = ((l.a1.wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v17 = (4616_i64.wrapping_mul((l.a1.wrapping_add(42664_i64))));
            return Some(29);
        }
        29 => {
            return Some(if (l.v17 == 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(17);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v18 = (l.v16.wrapping_add(4616_i64));
            l.v17 = (l.v17 as i64).wrapping_sub(4616_i64);
            l.v19 = ((if ((l.v16.wrapping_add(9144_i64)) == (l.a4 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v16 = (l.v16 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v19 as i64) != 0_i64)) { 29 } else { 33 });
        }
        33 => {
            return Some(if ((l.v13 as i64) != 0_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(17);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if ((0_i64.wrapping_add(l.a1)) != -1_i64) { 37 } else { 85 });
        }
        37 => {
            l.v24 = (l.v15 as i64);
            l.v25 = ((l.v15 as i64) as f32);
            l.v26 = (((((l.v15 as i64) & 0_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) as u64);
            let _ = ((l.v27 as i64), ((25.0_f64).to_bits() as i64));
            return Some(if (l.v24 >= 0_i64) { 38 } else { 46 });
        }
        38 => {
            let _ = ((l.v27 as i64), (l.v25 as i64));
            l.v28 = ((l.v24.wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v26 as i64) < 1023_i64) { 39 } else { 45 });
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0x876dc0 | source=crates/kr-data/src/settings.rs:756 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_876dc0_part1(l: &mut Locals876DC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmple_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c5c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v28 as i64) < 4503599627370495_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(52);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(83);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(50);
        }
        46 => {
            l.v28 = ((l.v24.wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v26 as i64) < 1023_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(40);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            let _ = ((l.v27 as i64), ((25.0_f64).to_bits() as i64));
            return Some(if ((l.v28 as i64) < 4503599627370495_i64) { 51 } else { 82 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v29 = ((l.v18.wrapping_add(3488_i64)) as f32);
            l.v49 = ((l.v18.wrapping_add(3472_i64)) as f64);
            l.v50 = ((l.v29 as i64) as f32);
            l.v47 = ((l.v25 as i64) as f32);
            return Some(if (0_i64 > 2_i64) { 53 } else { 58 });
        }
        53 => {
            l.v63 = (l.v49 as i64);
            let _ = (0_i64, 0_i64);
            l.v65 = (l.v47 as i64);
            let _ = (0_i64, 0_i64);
            l.v67 = (l.v45 as i64);
            let _ = (0_i64, 0_i64);
            l.v57 = 3_i64;
            l.v58 = 0_i64;
            l.v59 = 19_i64;
            l.v61 = 0_i64;
            l.v62 = l.v63;
            l.v51 = 0_i64;
            l.v52 = 0_i64;
            l.v53 = 19_i64;
            l.v54 = (0_i64 as u64);
            l.v55 = 0_i64;
            l.v56 = 31_i64;
            l.v60 = 996432412673_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = (0_i64, 0_i64);
            return Some(55);
        }
        55 => {
            l.v31 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 56 } else { 57 });
        }
        56 => {
            l.v31 = 0_i64;
            return Some(57);
        }
        57 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            l.v46 = ((l.v45 as i64) as f32);
            l.v25 = ((l.v47 as i64) as f32);
            return Some(58);
        }
        58 => {
            return Some(if ((0_i64.wrapping_add(l.a1)) != 0_i64) { 59 } else { 80 });
        }
        59 => {
            l.v48 = ((l.v25 as i64) as f32);
            l.v32 = (sub_109d660(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(84960_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(84968_i64))]); 0_i64 }), 0_i64]) as u64);
            l.v34 = (0_i64.wrapping_add(l.a1));
            l.v35 = (l.a1.wrapping_add(84936_i64));
            l.v36 = (_mm_cvtsi32_si128(&[((l.v32 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v37 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v36 as i64), (l.v36 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(60);
        }
        60 => {
            return Some(if true { 61 } else { 70 });
        }
        61 => {
            l.v39 = ((l.v35 & (l.v32 as i64)) as u64);
            l.v40 = (_mm_loadu_si128(&[(l.v34.wrapping_add((l.v39 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v40 as i64), (l.v37 as i64)])]));
            l.v42 = ((l.v48 as i64) as f32);
            return Some(if (0_i64 != 0_i64) { 63 } else { 65 });
        }
        62 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(60);
        }
        63 => {
            return Some(70);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v40 as i64), -1_i64])]) != 0_i64) { 67 } else { 69 });
        }
        67 => {
            return None;
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v32 = ((l.i.wrapping_add(((l.v39 as i64).wrapping_add(16_i64)))) as u64);
            return Some(60);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(if true { 72 } else { 79 });
        }
        72 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.a2 as i64) == (l.v34.wrapping_sub(((104_i64.wrapping_mul((l.v35 & ((l.v39 as i64).wrapping_add(0_i64))))).wrapping_sub(104_i64))))) { 73 } else { 75 });
        }
        73 => {
            return Some(79);
        }
        74 => {
            return Some(75);
        }
        75 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(66);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(71);
        }
        79 => {
            l.v43 = (l.a1.wrapping_add(85040_i64));
            let _ = ((l.a1.wrapping_add(85040_i64)), ((if (l.v43 == -1_i64) { 1_i64 } else { 0_i64 }).wrapping_add(1_i64)));
            let _ = (((l.v44 as i64).wrapping_add(0_i64)), 1065353216_i64);
            l.v51 = (((((l.v51 as i64) >> 32) << 32) | (((_mm_cvtsi128_si32(&[_mm_and_ps(&[_mm_cmple_ss(&[(((l.v46 as i64) as u32) as i64), (l.v44 as i64)]), _mm_cmple_ss(&[0_i64, (((l.v46 as i64) as u32) as i64)])])]) & 1_i64) as u32) as i64)));
            let _ = ((l.v51.wrapping_add(1_i64)), (l.v46 as i64));
            l.v52 = (((((l.v52 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = (((((l.v56 as u64) >> 32) as u8) as i64), 0_i64);
            l.v53 = (l.v49 as i64);
            l.v54 = (__PAIR64__(&[(((l.v42 as i64) as u32) as i64), (((l.v50 as i64) as u32) as i64)]) as u64);
            l.v55 = 5051983251812384768_i64;
            l.v56 = (((((l.v56 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            let _ = sub_9c5c80(&[(0_i64.wrapping_add(l.a1)), (l.a2 as i64), 0_i64, 0_i64]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0x876dc0 | source=crates/kr-data/src/settings.rs:756 | blocks=80..86
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_876dc0_part2(l: &mut Locals876DC0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return None;
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v25 = ((l.v27 as i64) as f32);
            return Some(52);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x876dc0 | size=1421B | source=crates/kr-data/src/settings.rs:756
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_876dc0(mut a1: i64, mut a2: u32, mut a3: i32, mut a4: i32, mut a5: f32) {
    let mut l = Locals876DC0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_u64,
        v13: false,
        v14: 0_i64,
        v15: 0.0_f64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: false,
        v20: 0_i64,
        v21: 0.0_f64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0.0_f32,
        v26: 0_u64,
        v27: 0_i32,
        v28: 0_u64,
        v29: 0.0_f32,
        v31: 0_i64,
        v32: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i128,
        v37: 0_i128,
        v39: 0_u64,
        v40: 0_i128,
        v42: 0.0_f32,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0.0_f32,
        v46: 0.0_f32,
        v47: 0.0_f32,
        v48: 0.0_f32,
        v49: 0.0_f64,
        v50: 0.0_f32,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_u64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v65: 0_i64,
        v67: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_876dc0_part0(&mut l, _pc),
            1 => sub_876dc0_part1(&mut l, _pc),
            2 => sub_876dc0_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x88cb30 | source=crates/kr-data/src/settings.rs:756 | blocks=249 | chunks=7
#[allow(dead_code)]
struct Locals88CB30 {
    a1: i64,
    a2: i64,
    memptr: i64,
    ptr: i64,
    ptra: i64,
    ptrb: i64,
    v10: f64,
    v11: i32,
    v12: i64,
    v13: i64,
    v14: i128,
    v15: f64,
    v16: i64,
    v17: i64,
    v18: u64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: u64,
    v28: i8,
    v29: i8,
    v30: i64,
    v31: i64,
    v32: i8,
    v33: i32,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: f64,
    v42: f64,
    v43: u64,
    v44: u64,
    v45: i64,
    v46: u32,
    v47: i64,
    v48: i8,
    v49: i64,
    v5: i64,
    v50: u64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: bool,
    v58: i8,
    v59: i8,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: u64,
    v66: u64,
    v67: i64,
    v68: i32,
    v69: i64,
    v7: i64,
    v70: f64,
    v71: i64,
    v72: bool,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i128,
    v77: i128,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v89: i64,
    v9: i64,
    v90: i64,
}

// split-helper 1/7 | addr=0x88cb30 | source=crates/kr-data/src/settings.rs:756 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_88cb30_part0(l: &mut Locals88CB30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a1.wrapping_add(42672_i64)) == 1_i64) { 1 } else { 8 });
        }
        1 => {
            l.v4 = ((l.a1.wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v5 = (4616_i64.wrapping_mul((l.a1.wrapping_add(42664_i64))));
            return Some(2);
        }
        2 => {
            return Some(if (l.v5 != 0_i64) { 3 } else { 7 });
        }
        3 => {
            l.v6 = (l.v4.wrapping_add(4616_i64));
            l.v5 = (l.v5 as i64).wrapping_sub(4616_i64);
            l.v57 = ((if ((l.v4.wrapping_add(9144_i64)) == (l.a1.wrapping_add(42676_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v4 = (l.v4 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v57 as i64) != 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(9);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(2);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v6 = 0_i64;
            return Some(9);
        }
        9 => {
            let _ = ((l.a1.wrapping_add(26079_i64)), (l.a2.wrapping_add(1538_i64)));
            let _ = ((l.a1.wrapping_add(26080_i64)), (l.a2.wrapping_add(1539_i64)));
            let _ = ((l.a1.wrapping_add(26040_i64)), (l.a1.wrapping_add(85248_i64)));
            let _ = ((l.a1.wrapping_add(26032_i64)), (l.a1.wrapping_add(57208_i64)));
            let _ = ((l.a1.wrapping_add(26075_i64)), (l.a1.wrapping_add(84480_i64)));
            let _ = ((l.a1.wrapping_add(26076_i64)), (l.a1.wrapping_add(57407_i64)));
            let _ = ((l.a1.wrapping_add(26078_i64)), (l.a1.wrapping_add(57409_i64)));
            let _ = ((l.a1.wrapping_add(26090_i64)), (if (l.v6 != 0_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (l.v6 != 0_i64) { 10 } else { 11 });
        }
        10 => {
            let _ = ((l.a1.wrapping_add(26089_i64)), (l.v6.wrapping_add(4550_i64)));
            l.v7 = (l.v6.wrapping_add(4532_i64));
            let _ = ((l.a1.wrapping_add(25680_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(25688_i64)), l.v7);
            l.v6 = (l.v6.wrapping_add(4528_i64));
            l.v8 = 1_i64;
            return Some(12);
        }
        11 => {
            let _ = ((l.a1.wrapping_add(26089_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(25680_i64)), 0_i64);
            l.v8 = 0_i64;
            return Some(12);
        }
        12 => {
            let _ = ((l.a1.wrapping_add(25648_i64)), l.v8);
            let _ = ((l.a1.wrapping_add(25656_i64)), l.v6);
            l.v9 = (l.a1.wrapping_add(24584_i64));
            l.v10 = (((0.0_f64).to_bits() as i64) as f64);
            l.v11 = ((l.a1.wrapping_add(24584_i64)) as i32);
            return Some(if ((l.v11 as i64) == 4_i64) { 13 } else { 26 });
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(if true { 15 } else { 22 });
        }
        15 => {
            l.v12 = (l.v9.wrapping_add(3_i64));
            return Some(if (l.v12 != 1_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(22);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v9 = (l.v9.wrapping_add(2_i64));
            l.v11 = (l.v9 as i32);
            return Some(if ((l.v11 as i64) != 4_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(27);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(14);
        }
        22 => {
            return Some(if (l.v12 != 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v10 = (0_i64 as f64);
            return Some(25);
        }
        25 => {
            return Some(46);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(match (l.v11 as i64) {
                0_i64 => 29, /* unrecovered variant at 0x88cb30 */
                1_i64 => 31, /* unrecovered variant at 0x88cb30 */
                2_i64 => 33, /* unrecovered variant at 0x88cb30 */
                3_i64 => 41, /* unrecovered variant at 0x88cb30 */
                5_i64 => 43, /* unrecovered variant at 0x88cb30 */
                _ => 45, /* unrecovered default arm at 0x88cb30 */
            });
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(45);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v10 = ((l.v9.wrapping_add(1_i64)) as f64);
            return Some(45);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v13 = (l.v9.wrapping_add(1_i64));
            return Some(if (l.v13 != 0_i64) { 34 } else { 38 });
        }
        34 => {
            return Some(if (l.v13 == 1_i64) { 35 } else { 36 });
        }
        35 => {
            l.v10 = ((l.v9.wrapping_add(2_i64)) as f64);
            return Some(37);
        }
        36 => {
            l.v10 = ((l.v9.wrapping_add(2_i64)) as f64);
            return Some(37);
        }
        37 => {
            return Some(39);
        }
        38 => {
            l.v14 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v9.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v10 = (((_mm_unpackhi_pd(&[(l.v14 as i64), (l.v14 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v14 as i64).wrapping_add(0_i64)))) as f64);
            return Some(39);
        }
        39 => {
            return Some(45);
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x88cb30 | source=crates/kr-data/src/settings.rs:756 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_88cb30_part1(l: &mut Locals88CB30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v10 = (sub_a05bb0(&[({ let _ = (0_i64, [(l.v9.wrapping_add(2_i64))]); 0_i64 }), ({ let _ = (0_i64, [(l.v9.wrapping_add(3_i64))]); 0_i64 }), 0_i64]) as f64);
            return Some(45);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(24);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v15 = (fmax(&[(l.v10 as i64), ((0.0_f64).to_bits() as i64)]) as f64);
            l.v16 = 0_i64;
            return Some(if ((l.v15 as i64) >= ((0.0_f64).to_bits() as i64)) { 47 } else { 48 });
        }
        47 => {
            l.v16 = (l.v15 as i64);
            return Some(48);
        }
        48 => {
            l.v17 = -1_i64;
            return Some(if ((l.v15 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 49 } else { 50 });
        }
        49 => {
            l.v17 = l.v16;
            return Some(50);
        }
        50 => {
            let _ = ((l.a1.wrapping_add(26048_i64)), l.v17);
            l.v18 = ((l.a1.wrapping_add(55416_i64)) as u64);
            return Some(if ((l.v18 as i64) != 0_i64) { 51 } else { 58 });
        }
        51 => {
            l.v19 = (l.a1.wrapping_add(55408_i64));
            l.v20 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(55416_i64))]); 0_i64 })]);
            return Some(if (l.v20 == 0_i64) { 52 } else { 54 });
        }
        52 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(149);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v21 = l.v20;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.a1.wrapping_add(25768_i64)) == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(63);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(62);
        }
        58 => {
            l.v21 = 1_i64;
            return Some(if ((l.a1.wrapping_add(25768_i64)) == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(63);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(25776_i64))]); 0_i64 })]);
            return Some(63);
        }
        63 => {
            let _ = ((l.a1.wrapping_add(25768_i64)), (l.v18 as i64));
            let _ = ((l.a1.wrapping_add(25776_i64)), l.v21);
            let _ = ((l.a1.wrapping_add(25784_i64)), (l.v18 as i64));
            l.v22 = (l.a1.wrapping_add(25504_i64));
            l.v23 = (l.a1.wrapping_add(25512_i64));
            let _ = ((l.a1.wrapping_add(26086_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(26094_i64)), 0_i64);
            l.v78 = l.v23;
            return Some(match 0_i64 {
                0_i64 => 65, /* unrecovered variant at 0x88cb30 */
                1_i64 => 67, /* unrecovered variant at 0x88cb30 */
                2_i64 => 69, /* unrecovered variant at 0x88cb30 */
                3_i64 => 71, /* unrecovered variant at 0x88cb30 */
                _ => 77, /* unrecovered default arm at 0x88cb30 */
            });
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v26 = 0_i64;
            l.v27 = (4_i64 as u64);
            return Some(72);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v26 = 0_i64;
            l.v27 = (8_i64 as u64);
            return Some(72);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v26 = 0_i64;
            l.v27 = (6_i64 as u64);
            return Some(72);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v26 = 0_i64;
            l.v27 = (5_i64 as u64);
            return Some(72);
        }
        72 => {
            l.v28 = (1_i64 as i8);
            l.v29 = (0_i64 as i8);
            l.v84 = l.a2;
            return Some(if ((l.a1.wrapping_add(26024_i64)) == (l.v27 as i64)) { 73 } else { 75 });
        }
        73 => {
            return Some(79);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(84);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v26 = (0_i64.wrapping_add(1_i64));
            l.v29 = (1_i64 as i8);
            l.v28 = (0_i64 as i8);
            l.v27 = (0_i64 as u64);
            l.v84 = l.a2;
            return Some(if ((l.a1.wrapping_add(26024_i64)) == 0_i64) { 78 } else { 83 });
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v30 = l.a2;
            l.v31 = l.v26;
            l.ptrb = l.v22;
            l.v32 = ((l.v28 as i64) as i8);
            l.v33 = (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26016_i64))]); 0_i64 }), 0_i64, 0_i64]) as i32);
            l.v26 = l.v31;
            l.v34 = l.v30;
            l.v57 = ((if ((l.v33 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v28 = ((l.v32 as i64) as i8);
            l.v22 = l.ptrb;
            return Some(if ((l.v57 as i64) != 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x88cb30 | source=crates/kr-data/src/settings.rs:756 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_88cb30_part2(l: &mut Locals88CB30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        80 => {
            return Some(101);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v35 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v29 as i64) != 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(98);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v36 = l.v26;
            return Some(if ((l.v28 as i64) != 0_i64) { 88 } else { 89 });
        }
        88 => {
            l.v35 = malloc(&[0_i64]);
            l.v37 = l.v36;
            return Some(94);
        }
        89 => {
            let _ = ((l.memptr.wrapping_add(0_i64)), 0_i64);
            return Some(if (posix_memalign(&[l.memptr, 0_i64, 0_i64]) != 0_i64) { 90 } else { 93 });
        }
        90 => {
            return Some(91);
        }
        91 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(156);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v37 = l.v36;
            l.v35 = (l.memptr.wrapping_add(0_i64));
            return Some(94);
        }
        94 => {
            return Some(if (l.v35 == 0_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(91);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(98);
        }
        98 => {
            return Some(if ((l.a1.wrapping_add(26008_i64)) != 0_i64) { 99 } else { 100 });
        }
        99 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(26016_i64))]); 0_i64 })]);
            return Some(100);
        }
        100 => {
            let _ = ((l.a1.wrapping_add(26008_i64)), (l.v27 as i64));
            let _ = ((l.a1.wrapping_add(26016_i64)), l.v35);
            let _ = ((l.a1.wrapping_add(26024_i64)), (l.v27 as i64));
            l.v34 = l.v84;
            return Some(101);
        }
        101 => {
            let _ = ((l.a1.wrapping_add(26093_i64)), ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) }));
            return Some(if (((l.a1.wrapping_add(25952_i64)) == 3_i64) && (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(25944_i64))]); 0_i64 }), 0_i64, 0_i64]) == 0_i64)) { 102 } else { 131 });
        }
        102 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v51 = (l.memptr.wrapping_add(0_i64));
            return Some(if ((l.memptr.wrapping_add(0_i64)) != -1_i64) { 103 } else { 130 });
        }
        103 => {
            l.v52 = (l.memptr.wrapping_add(1_i64));
            l.v53 = (l.memptr.wrapping_add(2_i64));
            l.v54 = (l.memptr.wrapping_add(3_i64));
            l.ptr = (l.memptr.wrapping_add(4_i64));
            l.v79 = (l.memptr.wrapping_add(6_i64));
            l.v55 = l.v89;
            return Some(if ((l.memptr.wrapping_add(2_i64)) != 0_i64) { 104 } else { 122 });
        }
        104 => {
            l.v87 = l.v89;
            l.v56 = (l.memptr.wrapping_add(5_i64));
            l.v86 = l.v90;
            return Some(if ((l.a1.wrapping_add(25936_i64)) != 0_i64) { 105 } else { 106 });
        }
        105 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(25944_i64))]); 0_i64 })]);
            return Some(106);
        }
        106 => {
            let _ = ((l.a1.wrapping_add(25936_i64)), l.v51);
            let _ = ((l.a1.wrapping_add(25944_i64)), l.v52);
            let _ = ((l.a1.wrapping_add(25952_i64)), l.v53);
            return Some(if (l.v56 != 0_i64) { 107 } else { 112 });
        }
        107 => {
            return Some(if ((l.a1.wrapping_add(25960_i64)) != 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(25968_i64))]); 0_i64 })]);
            return Some(109);
        }
        109 => {
            let _ = ((l.a1.wrapping_add(25960_i64)), l.v54);
            let _ = ((l.a1.wrapping_add(25968_i64)), l.ptr);
            let _ = ((l.a1.wrapping_add(25976_i64)), l.v56);
            return Some(if ((l.a1.wrapping_add(25984_i64)) != 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(25992_i64))]); 0_i64 })]);
            return Some(111);
        }
        111 => {
            let _ = ((l.a1.wrapping_add(25984_i64)), l.v79);
            let _ = ((l.a1.wrapping_add(25992_i64)), l.v87);
            let _ = ((l.a1.wrapping_add(26000_i64)), l.v86);
            l.v34 = l.v84;
            return Some(121);
        }
        112 => {
            l.v74 = malloc(&[0_i64]);
            return Some(if (l.v74 == 0_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            let _ = BUG(&[]);
            return Some(114);
        }
        114 => {
            l.v75 = l.v74;
            let _ = ((l.v74.wrapping_add(2_i64)), 65_i64);
            let _ = (l.v74, 12110_i64);
            return Some(if ((l.a1.wrapping_add(25960_i64)) != 0_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(25968_i64))]); 0_i64 })]);
            return Some(116);
        }
        116 => {
            let _ = ((l.a1.wrapping_add(25960_i64)), 3_i64);
            let _ = ((l.a1.wrapping_add(25968_i64)), l.v75);
            let _ = ((l.a1.wrapping_add(25976_i64)), 3_i64);
            return Some(if ((l.a1.wrapping_add(25984_i64)) != 0_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(25992_i64))]); 0_i64 })]);
            return Some(118);
        }
        118 => {
            let _ = ((l.a1.wrapping_add(25984_i64)), l.v79);
            let _ = ((l.a1.wrapping_add(25992_i64)), l.v87);
            let _ = ((l.a1.wrapping_add(26000_i64)), l.v86);
            l.v57 = ((if (l.v54 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v34 = l.v84;
            return Some(if (!((l.v57 as i64) != 0_i64)) { 119 } else { 120 });
        }
        119 => {
            let _ = free(&[l.ptr]);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x88cb30 | source=crates/kr-data/src/settings.rs:756 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_88cb30_part3(l: &mut Locals88CB30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(129);
        }
        122 => {
            return Some(if ((l.memptr.wrapping_add(0_i64)) != 0_i64) { 123 } else { 124 });
        }
        123 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(124);
        }
        124 => {
            return Some(if (l.v54 != 0_i64) { 125 } else { 126 });
        }
        125 => {
            let _ = free(&[l.ptr]);
            return Some(126);
        }
        126 => {
            l.v34 = l.v84;
            return Some(if (l.v79 != 0_i64) { 127 } else { 128 });
        }
        127 => {
            let _ = free(&[0_i64]);
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            let _ = ((l.a1.wrapping_add(26087_i64)), (l.v34.wrapping_add(1291_i64)));
            l.v38 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v38 != 0_i64) { 132 } else { 150 });
        }
        132 => {
            l.v43 = (l.v38 as u64);
            l.v44 = ((l.a1.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v38 < (l.v44 as i64)) { 133 } else { 148 });
        }
        133 => {
            l.v45 = ((l.a1.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v43 as i64)))));
            l.v46 = (l.v45 as u32);
            l.v47 = (((((l.v47 as i64) >> 8) << 8) | ((4_i64 as u8) as i64)));
            return Some(if ((l.v46 as i64) >= 6_i64) { 134 } else { 135 });
        }
        134 => {
            l.v47 = (((((l.v47 as i64) >> 8) << 8) | ((((l.v46 as i64).wrapping_sub(6_i64)) as u8) as i64)));
            return Some(135);
        }
        135 => {
            l.v48 = (0_i64 as i8);
            l.v47 = l.v47;
            return Some(match l.v47 {
                0_i64 => 137, /* unrecovered variant at 0x88cb30 */
                1_i64 => 139, /* unrecovered variant at 0x88cb30 */
                2_i64 => 141, /* unrecovered variant at 0x88cb30 */
                3_i64 => 143, /* unrecovered variant at 0x88cb30 */
                4_i64 => 145, /* unrecovered variant at 0x88cb30 */
                _ => 147, /* unrecovered default arm at 0x88cb30 */
            });
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(198);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(164);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(167);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(173);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(177);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(150);
        }
        150 => {
            l.v49 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v49 == 0_i64) { 151 } else { 154 });
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v48 = (0_i64 as i8);
            return Some(198);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v50 = (l.v49 as u64);
            l.v44 = ((l.a1.wrapping_add(26208_i64)) as u64);
            return Some(if (l.v49 >= (l.v44 as i64)) { 155 } else { 157 });
        }
        155 => {
            return Some(156);
        }
        156 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(157);
        }
        157 => {
            l.v45 = ((l.a1.wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v50 as i64)))));
            l.v46 = (l.v45 as u32);
            l.v47 = (((((l.v47 as i64) >> 8) << 8) | ((4_i64 as u8) as i64)));
            return Some(if ((l.v46 as i64) >= 6_i64) { 158 } else { 159 });
        }
        158 => {
            l.v47 = (((((l.v47 as i64) >> 8) << 8) | ((((l.v46 as i64).wrapping_sub(6_i64)) as u8) as i64)));
            return Some(159);
        }
        159 => {
            l.v48 = (0_i64 as i8);
            l.v47 = l.v47;
            return Some(match l.v47 {
                0_i64 => 161, /* unrecovered variant at 0x88cb30 */
                1_i64 => 163, /* unrecovered variant at 0x88cb30 */
                2_i64 => 166, /* unrecovered variant at 0x88cb30 */
                3_i64 => 172, /* unrecovered variant at 0x88cb30 */
                4_i64 => 176, /* unrecovered variant at 0x88cb30 */
                _ => 197, /* unrecovered default arm at 0x88cb30 */
            });
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0x88cb30 | source=crates/kr-data/src/settings.rs:756 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_88cb30_part4(l: &mut Locals88CB30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(197);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v48 = ((l.v45.wrapping_add(1_i64)) as i8);
            return Some(197);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v41 = ((l.v45.wrapping_add(1_i64)) as f64);
            l.v42 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v41 as i64) == ((0.0_f64).to_bits() as i64)) { 168 } else { 170 });
        }
        168 => {
            return Some(152);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v48 = (1_i64 as i8);
            return Some(197);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v57 = ((if ((l.v45.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(174);
        }
        174 => {
            l.v48 = ((if (l.v57 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(197);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(match (l.v46 as i64) {
                0_i64 => 179, /* unrecovered variant at 0x88cb30 */
                1_i64 => 181, /* unrecovered variant at 0x88cb30 */
                2_i64 => 183, /* unrecovered variant at 0x88cb30 */
                3_i64 => 191, /* unrecovered variant at 0x88cb30 */
                _ => 193, /* unrecovered default arm at 0x88cb30 */
            });
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(152);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(164);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v73 = (l.v45.wrapping_add(1_i64));
            return Some(if (l.v73 != 0_i64) { 184 } else { 188 });
        }
        184 => {
            return Some(if (l.v73 == 1_i64) { 185 } else { 186 });
        }
        185 => {
            l.v41 = ((l.v45.wrapping_add(2_i64)) as f64);
            return Some(187);
        }
        186 => {
            l.v41 = ((l.v45.wrapping_add(2_i64)) as f64);
            return Some(187);
        }
        187 => {
            return Some(189);
        }
        188 => {
            l.v77 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v45.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v41 = (((_mm_unpackhi_pd(&[(l.v77 as i64), (l.v77 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v77 as i64).wrapping_add(0_i64)))) as f64);
            return Some(189);
        }
        189 => {
            l.v42 = (((0.0_f64).to_bits() as i64) as f64);
            l.v57 = ((if ((l.v41 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(174);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(173);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v48 = (1_i64 as i8);
            return Some(195);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(197);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(198);
        }
        198 => {
            let _ = ((l.a1.wrapping_add(26085_i64)), (l.v48 as i64));
            let _ = ((l.a1.wrapping_add(26077_i64)), (l.a1.wrapping_add(43699_i64)));
            l.v58 = (0_i64 as i8);
            l.v59 = ((l.a1.wrapping_add(42482_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(l.a1)) == -1_i64) { 199 } else { 200 });
        }
        199 => {
            l.v59 = (0_i64 as i8);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x88cb30 | source=crates/kr-data/src/settings.rs:756 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_88cb30_part5(l: &mut Locals88CB30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = ((l.a1.wrapping_add(26091_i64)), (l.v59 as i64));
            l.v60 = (l.a1.wrapping_add(23824_i64));
            return Some(if (l.v60 != 255_i64) { 201 } else { 242 });
        }
        201 => {
            return Some(if ((l.v60 == 5_i64) && (({ l.v60 = (l.a1.wrapping_add(23832_i64)); (l.v60 as i64) }) != 0_i64)) { 202 } else { 239 });
        }
        202 => {
            l.v85 = (l.a1.wrapping_add(23840_i64));
            return Some(203);
        }
        203 => {
            l.v61 = (l.v60.wrapping_add(360_i64));
            l.v80 = l.v60;
            l.ptra = (l.v60.wrapping_add(626_i64));
            l.v62 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.ptra))));
            l.v63 = -1_i64;
            return Some(204);
        }
        204 => {
            return Some(if (l.v62 == 0_i64) { 205 } else { 211 });
        }
        205 => {
            l.v63 = l.ptra;
            return Some(206);
        }
        206 => {
            l.v60 = l.v80;
            return Some(if (l.v85 == 0_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(240);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v85 = (l.v85 as i64).wrapping_sub(1_i64) as i64;
            l.v60 = (l.v80.wrapping_add(((8_i64.wrapping_mul(l.v63)).wrapping_add(632_i64))));
            return Some(203);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v64 = (l.v61.wrapping_add(24_i64));
            l.v65 = ((l.v61.wrapping_add(16_i64)) as u64);
            l.v66 = (((l.v65 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v65 as i64) >= 5_i64) { 212 } else { 213 });
        }
        212 => {
            l.v65 = (5_i64 as u64);
            return Some(213);
        }
        213 => {
            l.v67 = ((l.v66 as i64).wrapping_neg());
            l.v68 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v61.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v68 as i64) != 0_i64) { 214 } else { 215 });
        }
        214 => {
            l.v67 = (l.v68 as i64);
            return Some(215);
        }
        215 => {
            l.v60 = (((((l.v60 as i64) >> 8) << 8) | ((((if (l.v67 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v67 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8) as i64)));
            l.v63 = (l.v63 as i64).wrapping_add(1_i64) as i64;
            l.v62 = (l.v62 as i64).wrapping_sub(24_i64);
            l.v61 = l.v64;
            return Some(if (l.v60 == 1_i64) { 204 } else { 216 });
        }
        216 => {
            return Some(if (l.v60 != 0_i64) { 217 } else { 219 });
        }
        217 => {
            return Some(206);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v69 = (32_i64.wrapping_mul(l.v63));
            l.v47 = (l.v69.wrapping_add(l.v80));
            return Some(match (l.v80.wrapping_add(l.v69)) {
                0_i64 => 221, /* unrecovered variant at 0x88cb30 */
                1_i64 => 223, /* unrecovered variant at 0x88cb30 */
                2_i64 => 225, /* unrecovered variant at 0x88cb30 */
                3_i64 => 233, /* unrecovered variant at 0x88cb30 */
                _ => 236, /* unrecovered default arm at 0x88cb30 */
            });
        }
        220 => {
            return Some(221);
        }
        221 => {
            return Some(240);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v58 = ((l.v47.wrapping_add(1_i64)) as i8);
            return Some(238);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v71 = (l.v47.wrapping_add(8_i64));
            return Some(if (l.v71 != 0_i64) { 226 } else { 230 });
        }
        226 => {
            return Some(if (l.v71 == 1_i64) { 227 } else { 228 });
        }
        227 => {
            l.v41 = ((l.v47.wrapping_add(16_i64)) as f64);
            return Some(229);
        }
        228 => {
            l.v41 = ((l.v47.wrapping_add(16_i64)) as f64);
            return Some(229);
        }
        229 => {
            return Some(231);
        }
        230 => {
            l.v76 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v47.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v41 = (((_mm_unpackhi_pd(&[(l.v76 as i64), (l.v76 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v76 as i64).wrapping_add(0_i64)))) as f64);
            return Some(231);
        }
        231 => {
            l.v42 = (((0.0_f64).to_bits() as i64) as f64);
            l.v72 = ((if ((l.v41 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(234);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v72 = ((if ((l.v47.wrapping_add(24_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(234);
        }
        234 => {
            l.v58 = ((if (l.v72 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(238);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v47 = l.v80;
            l.v58 = (1_i64 as i8);
            return Some(238);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(241);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x88cb30 | source=crates/kr-data/src/settings.rs:756 | blocks=240..249
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_88cb30_part6(l: &mut Locals88CB30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4be90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v58 = (0_i64 as i8);
            return Some(241);
        }
        241 => {
            return Some(242);
        }
        242 => {
            let _ = ((l.a1.wrapping_add(26092_i64)), (l.v58 as i64));
            l.v70 = (sub_b68380(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as f64);
            return Some(if (((l.v70 as i64).wrapping_sub((l.a1.wrapping_add(57328_i64)))) >= ((1000.0_f64).to_bits() as i64)) { 243 } else { 246 });
        }
        243 => {
            let _ = ((l.a1.wrapping_add(57328_i64)), (l.v70 as i64));
            let _ = sub_b4be90(&[0_i64]);
            return Some(if ((l.a1.wrapping_add(25792_i64)) != 0_i64) { 244 } else { 245 });
        }
        244 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a1.wrapping_add(25800_i64))]); 0_i64 })]);
            return Some(245);
        }
        245 => {
            let _ = qmemcpy(&[(l.a1.wrapping_add(25792_i64)), l.memptr, 24_i64]);
            return Some(246);
        }
        246 => {
            return None;
        }
        247 => {
            return Some(248);
        }
        248 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x88cb30 | size=2655B | source=crates/kr-data/src/settings.rs:756
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_88cb30(mut a1: i64, mut a2: i64) {
    let mut l = Locals88CB30 {
        a1,
        a2,
        memptr: 0_i64,
        ptr: 0_i64,
        ptra: 0_i64,
        ptrb: 0_i64,
        v10: 0.0_f64,
        v11: 0_i32,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i128,
        v15: 0.0_f64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_u64,
        v28: 0_i8,
        v29: 0_i8,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i8,
        v33: 0_i32,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0.0_f64,
        v42: 0.0_f64,
        v43: 0_u64,
        v44: 0_u64,
        v45: 0_i64,
        v46: 0_u32,
        v47: 0_i64,
        v48: 0_i8,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: false,
        v58: 0_i8,
        v59: 0_i8,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i32,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0.0_f64,
        v71: 0_i64,
        v72: false,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_88cb30_part0(&mut l, _pc),
            1 => sub_88cb30_part1(&mut l, _pc),
            2 => sub_88cb30_part2(&mut l, _pc),
            3 => sub_88cb30_part3(&mut l, _pc),
            4 => sub_88cb30_part4(&mut l, _pc),
            5 => sub_88cb30_part5(&mut l, _pc),
            6 => sub_88cb30_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xa4fc70 | size=65B | source=crates/kr-data/src/settings.rs:756
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:756 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a4fc70(a1: *const u8, a2: *const u8, a3: usize) -> *mut u8 {
    let sub_a4a440 = |map: *const u8, key: *const u8, key_len: usize| -> *const u64 {
        let count = core::ptr::read_unaligned(map.add(8) as *const u64) as usize;
        let entries = core::ptr::read_unaligned(map as *const u64) as *const u8;
        if entries.is_null() || key.is_null() {
            return core::ptr::null();
        }
        let target = core::slice::from_raw_parts(key, key_len);
        for i in 0..count {
            let e = entries.add(i * 24);
            let kptr = core::ptr::read_unaligned(e as *const u64) as *const u8;
            let klen = core::ptr::read_unaligned(e.add(8) as *const u64) as usize;
            if !kptr.is_null() && klen == key_len && core::slice::from_raw_parts(kptr, klen) == target {
                return e.add(16) as *const u64;
            }
        }
        core::ptr::null()
    };
    let sub_172658 = |idx: u64, len: u64, _loc: u64| -> ! {
        panic!("index out of bounds: the len is {} but the index is {}", len, idx);
    };

    let v4 = sub_a4a440(a1.add(24), a2, a3);
    if v4.is_null() {
        return core::ptr::null_mut();
    }
    let v5 = *v4;
    let v6 = core::ptr::read_unaligned(a1.add(136) as *const u64);
    if v5 >= v6 {
        sub_172658(v5, v6, 0);
    }
    let base = core::ptr::read_unaligned(a1.add(128) as *const u64) as *mut u8;
    base.add(32 * (v5 as usize))
}

// evidence=ida-playable | addr=0xa4fcc0 | size=225B | source=crates/kr-data/src/settings.rs:777
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a4fcc0(a1: *mut u8, a2: *const u8, a3: usize, a4: *mut *mut core::ffi::c_void) {
    extern "C" {
        fn free(ptr: *mut core::ffi::c_void);
    }
    let sub_a4a440 = |map: *const u8, key: *const u8, key_len: usize| -> *const u64 {
        let count = core::ptr::read_unaligned(map.add(8) as *const u64) as usize;
        let entries = core::ptr::read_unaligned(map as *const u64) as *const u8;
        if entries.is_null() || key.is_null() {
            return core::ptr::null();
        }
        let target = core::slice::from_raw_parts(key, key_len);
        for i in 0..count {
            let e = entries.add(i * 24);
            let kptr = core::ptr::read_unaligned(e as *const u64) as *const u8;
            let klen = core::ptr::read_unaligned(e.add(8) as *const u64) as usize;
            if !kptr.is_null() && klen == key_len && core::slice::from_raw_parts(kptr, klen) == target {
                return e.add(16) as *const u64;
            }
        }
        core::ptr::null()
    };
    let sub_172658 = |idx: u64, len: u64, _loc: u64| -> ! {
        panic!("index out of bounds: the len is {} but the index is {}", len, idx);
    };
    let sub_9e0100 = |val: *mut u8| {
        *val = 0;
    };

    let v6 = sub_a4a440(a1.add(24), a2, a3);
    if !v6.is_null() {
        let v7 = *v6;
        let v8 = core::ptr::read_unaligned(a1.add(136) as *const u64);
        if v7 >= v8 {
            sub_172658(v7, v8, 0);
        }
        let base = core::ptr::read_unaligned(a1.add(128) as *const u64) as *mut u8;
        let v9 = base.add(32 * (v7 as usize));
        let tag = *v9;
        let v10: u8 = if tag >= 6 { tag - 6 } else { 4 };
        if v10 >= 3 {
            if v10 == 3 {
                if core::ptr::read_unaligned(v9.add(8) as *const u64) != 0 {
                    free(core::ptr::read_unaligned(v9.add(16) as *const u64) as *mut _);
                }
            } else {
                sub_9e0100(v9);
            }
        }
        let lo = core::ptr::read_unaligned(a4 as *const u128);
        let hi = core::ptr::read_unaligned((a4 as *const u128).add(1));
        core::ptr::write_unaligned(v9.add(16) as *mut u128, hi);
        core::ptr::write_unaligned(v9 as *mut u128, lo);
    } else {
        let tag = *(a4 as *const u8);
        let v11: u8 = if tag >= 6 { tag - 6 } else { 4 };
        if v11 >= 3 {
            if v11 == 3 {
                if !(*a4.add(1)).is_null() {
                    free(*a4.add(2));
                }
            } else {
                sub_9e0100(a4 as *mut u8);
            }
        }
    }
}

#[cfg(test)]
mod tests_settings_accessors {
    use super::{sub_a4dd10, sub_a4f6d0, sub_a4f710, sub_a4fc70, sub_a4fcc0};

    #[test]
    fn test_a4dd10_compiles_image_regex_slot() {
        let mut out = [0u8; 56];
        unsafe {
            assert_eq!(sub_a4dd10(out.as_mut_ptr()), out.as_mut_ptr());
            assert_eq!(u64::from_ne_bytes(out[0..8].try_into().unwrap()), 1);
            assert_eq!(u64::from_ne_bytes(out[16..24].try_into().unwrap()), 29);
        }
    }

    #[test]
    fn test_a4f6d0_a4f710_a4fc70_and_a4fcc0_lookup_and_set() {
        let key = b"mapdet";
        let mut entry = [0u64; 3]; // [ptr, len, idx]
        entry[0] = key.as_ptr() as u64;
        entry[1] = key.len() as u64;
        entry[2] = 1;

        let mut meta_buf = vec![0u8; 504 * 2];
        let mut def_buf = vec![0u8; 32 * 2];
        let mut cur_buf = vec![0u8; 32 * 2];

        let mut state = [0u8; 160];
        unsafe {
            core::ptr::write_unaligned(state.as_mut_ptr().add(8) as *mut u64, meta_buf.as_mut_ptr() as u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(16) as *mut u64, 2u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(24) as *mut u64, entry.as_ptr() as u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(32) as *mut u64, 1u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(104) as *mut u64, def_buf.as_mut_ptr() as u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(112) as *mut u64, 2u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(128) as *mut u64, cur_buf.as_mut_ptr() as u64);
            core::ptr::write_unaligned(state.as_mut_ptr().add(136) as *mut u64, 2u64);

            assert_eq!(sub_a4f6d0(state.as_ptr(), key.as_ptr(), key.len()), meta_buf.as_mut_ptr().add(504));
            assert_eq!(sub_a4f710(state.as_ptr(), key.as_ptr(), key.len()), def_buf.as_mut_ptr().add(32));
            assert_eq!(sub_a4fc70(state.as_ptr(), key.as_ptr(), key.len()), cur_buf.as_mut_ptr().add(32));
            assert!(sub_a4f6d0(state.as_ptr(), b"missing".as_ptr(), 7).is_null());

            let mut new_val = [0u64; 4];
            new_val[0] = 7; // bool tag (6 + 1)
            new_val[1] = 0x1234;
            sub_a4fcc0(state.as_mut_ptr(), key.as_ptr(), key.len(), new_val.as_mut_ptr() as *mut _);
            assert_eq!(cur_buf[32], 7);
            assert_eq!(u64::from_ne_bytes(cur_buf[40..48].try_into().unwrap()), 0x1234);
        }
    }
}

// split-locals | addr=0xa4a930 | source=crates/kr-data/src/settings.rs:782 | blocks=270 | chunks=7
#[allow(dead_code)]
struct LocalsA4A930 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: u64,
    a5: i64,
    a6: u64,
    result: i64,
    v10: i128,
    v11: i64,
    v12: i64,
    v13: u64,
    v14: u64,
    v15: u64,
    v16: i64,
    v17: u64,
    v18: u64,
    v19: u64,
    v20: i64,
    v21: u64,
    v22: u64,
    v23: i64,
    v24: i8,
    v25: i64,
    v26: i32,
    v27: i128,
    v28: i8,
    v29: i8,
    v30: i64,
    v31: i32,
    v32: i128,
    v33: i8,
    v34: i8,
    v35: i64,
    v36: u8,
    v37: bool,
    v38: bool,
    v39: i8,
    v40: i8,
    v41: i8,
    v42: f64,
    v43: f64,
    v44: f64,
    v45: f64,
    v46: i64,
    v47: i8,
    v48: i8,
    v49: i8,
    v50: f64,
    v51: bool,
    v52: i128,
    v54: i8,
    v55: i64,
    v56: i32,
    v57: i16,
    v6: i8,
    v60: i128,
    v61: i64,
    v62: i64,
    v8: i64,
    v9: i128,
    _ret: i64,
}

// split-helper 1/7 | addr=0xa4a930 | source=crates/kr-data/src/settings.rs:782 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4a930_part0(l: &mut LocalsA4A930, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            // __m256i v58;
            // __m256i v59;
            return Some(if ((l.a4 as i64) >= (l.a3 as i64)) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(2);
        }
        2 => {
            l.v6 = ((l.a6 as i64) as i8);
            l.v8 = ((504_i64.wrapping_mul((l.a4 as i64))).wrapping_add(l.a2));
            l.v9 = ((l.a5.wrapping_add(1_i64)) as i128);
            let _ = (0_i64, l.a5);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v9 as i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == 9_i64) { 3 } else { 110 });
        }
        3 => {
            l.v10 = ((0_i64.wrapping_add(2_i64)) as i128);
            return Some(if ((0_i64.wrapping_add(3_i64)) > 0_i64) { 4 } else { 62 });
        }
        4 => {
            l.v13 = (((((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)) & -8_i64).wrapping_sub((0_i64.wrapping_add(2_i64)))) as u64);
            return Some(if ((l.v13 as i64) != 0_i64) { 5 } else { 15 });
        }
        5 => {
            l.v16 = 0_i64;
            return Some(6);
        }
        6 => {
            return Some(if (((0_i64.wrapping_add(2_i64)).wrapping_add(l.v16)) != 60_i64) { 7 } else { 14 });
        }
        7 => {
            return Some(if ((l.v13 as i64) == 0_i64) { 8 } else { 13 });
        }
        8 => {
            l.v14 = (((0_i64.wrapping_add(3_i64)).wrapping_sub(16_i64)) as u64);
            l.v15 = (((((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)) & -8_i64).wrapping_sub((0_i64.wrapping_add(2_i64)))) as u64);
            return Some(if ((l.v13 as i64) <= ((0_i64.wrapping_add(3_i64)).wrapping_sub(16_i64))) { 9 } else { 11 });
        }
        9 => {
            return Some(16);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(22);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(6);
        }
        14 => {
            return Some(61);
        }
        15 => {
            l.v14 = (((0_i64.wrapping_add(3_i64)).wrapping_sub(16_i64)) as u64);
            l.v15 = (0_i64 as u64);
            return Some(16);
        }
        16 => {
            l.a6 = (-9187201950435737472_i64 as u64);
            return Some(17);
        }
        17 => {
            return Some(if ((((((0_i64.wrapping_add(2_i64)).wrapping_add(((l.v15 as i64).wrapping_add(8_i64)))) ^ 4340410370284600380_i64) | (72340172838076672_i64.wrapping_sub((((0_i64.wrapping_add(2_i64)).wrapping_add(((l.v15 as i64).wrapping_add(8_i64)))) ^ 4340410370284600380_i64)))) & ((((0_i64.wrapping_add(2_i64)).wrapping_add((l.v15 as i64))) | (72340172838076672_i64.wrapping_sub((((0_i64.wrapping_add(2_i64)).wrapping_add((l.v15 as i64))) ^ 4340410370284600380_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(21);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v15 = ((l.v15 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v15 as i64) <= (l.v14 as i64)) { 17 } else { 21 });
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v17 = (((0_i64.wrapping_add(3_i64)).wrapping_sub((l.v15 as i64))) as u64);
            return Some(if ((0_i64.wrapping_add(3_i64)) == (l.v15 as i64)) { 23 } else { 53 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if ((((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)) & -8_i64) == (0_i64.wrapping_add(2_i64))) { 25 } else { 42 });
        }
        25 => {
            l.v19 = (((0_i64.wrapping_add(3_i64)).wrapping_sub(16_i64)) as u64);
            l.v13 = (0_i64 as u64);
            return Some(26);
        }
        26 => {
            l.a6 = (72340172838076672_i64 as u64);
            return Some(27);
        }
        27 => {
            return Some(if ((((((0_i64.wrapping_add(2_i64)).wrapping_add(((l.v13 as i64).wrapping_add(8_i64)))) ^ 4485090715960753726_i64) | (72340172838076672_i64.wrapping_sub((((0_i64.wrapping_add(2_i64)).wrapping_add(((l.v13 as i64).wrapping_add(8_i64)))) ^ 4485090715960753726_i64)))) & ((((0_i64.wrapping_add(2_i64)).wrapping_add((l.v13 as i64))) | (72340172838076672_i64.wrapping_sub((((0_i64.wrapping_add(2_i64)).wrapping_add((l.v13 as i64))) ^ 4485090715960753726_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(31);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v13 = ((l.v13 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v13 as i64) <= (l.v19 as i64)) { 27 } else { 31 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v21 = (((0_i64.wrapping_add(3_i64)).wrapping_sub((l.v13 as i64))) as u64);
            return Some(if ((0_i64.wrapping_add(3_i64)) == (l.v13 as i64)) { 33 } else { 35 });
        }
        33 => {
            return Some(84);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v22 = (((0_i64.wrapping_add(2_i64)).wrapping_add((l.v13 as i64))) as u64);
            l.v23 = 0_i64;
            return Some(36);
        }
        36 => {
            return Some(if (((l.v22 as i64).wrapping_add(l.v23)) != 62_i64) { 37 } else { 41 });
        }
        37 => {
            return Some(if ((l.v21 as i64) == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(84);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0xa4a930 | source=crates/kr-data/src/settings.rs:782 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4a930_part1(l: &mut LocalsA4A930, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a4d800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(36);
        }
        41 => {
            return Some(52);
        }
        42 => {
            l.v20 = 0_i64;
            return Some(43);
        }
        43 => {
            return Some(if (((0_i64.wrapping_add(2_i64)).wrapping_add(l.v20)) != 62_i64) { 44 } else { 51 });
        }
        44 => {
            return Some(if ((l.v13 as i64) == 0_i64) { 45 } else { 50 });
        }
        45 => {
            l.v19 = (((0_i64.wrapping_add(3_i64)).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v13 as i64) <= ((0_i64.wrapping_add(3_i64)).wrapping_sub(16_i64))) { 46 } else { 48 });
        }
        46 => {
            return Some(26);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(32);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(43);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(60);
        }
        53 => {
            l.v18 = (((0_i64.wrapping_add(2_i64)).wrapping_add((l.v15 as i64))) as u64);
            l.a6 = (0_i64 as u64);
            return Some(54);
        }
        54 => {
            return Some(if (((l.v18 as i64).wrapping_add((l.a6 as i64))) != 60_i64) { 55 } else { 59 });
        }
        55 => {
            return Some(if ((l.v17 as i64) == 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(24);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(54);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(78);
        }
        62 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(111);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v11 = 0_i64;
            return Some(66);
        }
        66 => {
            return Some(if (((0_i64.wrapping_add(2_i64)).wrapping_add(l.v11)) != 60_i64) { 67 } else { 77 });
        }
        67 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 68 } else { 76 });
        }
        68 => {
            l.v12 = 0_i64;
            return Some(69);
        }
        69 => {
            return Some(if (((0_i64.wrapping_add(2_i64)).wrapping_add(l.v12)) != 62_i64) { 70 } else { 74 });
        }
        70 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(84);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(69);
        }
        74 => {
            return Some(77);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(66);
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = sub_a4d800(&[0_i64, (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)), l.v61);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(3_i64)), (l.v60 as i64));
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub(6_i64)) == 3_i64) { 79 } else { 82 });
        }
        79 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0xa4a930 | source=crates/kr-data/src/settings.rs:782 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4a930_part2(l: &mut LocalsA4A930, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bc97e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4da40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4dbc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(81);
        }
        81 => {
            return Some(83);
        }
        82 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(83);
        }
        83 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 9_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            l.v10 = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)) as i128);
            return Some(84);
        }
        84 => {
            return Some(if (((l.v10 as i64).wrapping_add(1_i64)) == 4_i64) { 85 } else { 90 });
        }
        85 => {
            return Some(if ((l.v10 as i64) == 1702195828_i64) { 86 } else { 89 });
        }
        86 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = free(&[0_i64]);
            return Some(88);
        }
        88 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 263_i64);
            return Some(89);
        }
        89 => {
            return Some(109);
        }
        90 => {
            return Some(if (((l.v10 as i64).wrapping_add(1_i64)) == 5_i64) { 91 } else { 96 });
        }
        91 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 92 } else { 95 });
        }
        92 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 93 } else { 94 });
        }
        93 => {
            let _ = free(&[0_i64]);
            return Some(94);
        }
        94 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 7_i64);
            return Some(95);
        }
        95 => {
            return Some(108);
        }
        96 => {
            return Some(if ((((l.v10 as i64).wrapping_add(1_i64)) == 9_i64) && (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64)) { 97 } else { 107 });
        }
        97 => {
            let _ = sub_a39540(&[0_i64, (0_i64.wrapping_add(320_i64))]);
            l.v24 = (4_i64 as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 6_i64) { 98 } else { 99 });
        }
        98 => {
            l.v24 = (((0_i64.wrapping_add(0_i64)).wrapping_sub(6_i64)) as i8);
            return Some(99);
        }
        99 => {
            return Some(if ((l.v24 as i64) >= 3_i64) { 100 } else { 106 });
        }
        100 => {
            return Some(if ((l.v24 as i64) == 3_i64) { 101 } else { 104 });
        }
        101 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 102 } else { 103 });
        }
        102 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(103);
        }
        103 => {
            return Some(105);
        }
        104 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = (0_i64, 0_i64);
            return Some(107);
        }
        107 => {
            return Some(108);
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
            return Some(if (((l.v6 as i64) != 0_i64) && ((l.v8.wrapping_add(416_i64)) != 0_i64)) { 112 } else { 129 });
        }
        112 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v25 = (0_i64.wrapping_add(1_i64));
            l.v26 = ((0_i64.wrapping_add(4_i64)) as i32);
            let _ = ((l.v27 as i64), sub_a4da40(&[(0_i64.wrapping_add(424_i64))]));
            l.v60 = ((l.v27 as i64) as i128);
            l.v28 = (sub_15bc97e(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(416_i64))]); 0_i64 }).wrapping_add(16_i64)), ({ let _ = (0_i64, [(l.v27 as i64)]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            let _ = sub_a4dbc0(&[0_i64]);
            return Some(if ((l.v28 as i64) != 0_i64) { 113 } else { 116 });
        }
        113 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = free(&[0_i64]);
            return Some(115);
        }
        115 => {
            return Some(128);
        }
        116 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = free(&[0_i64]);
            return Some(118);
        }
        118 => {
            let _ = sub_a39540(&[0_i64, (0_i64.wrapping_add(320_i64))]);
            l.v29 = (4_i64 as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 6_i64) { 119 } else { 120 });
        }
        119 => {
            l.v29 = (((0_i64.wrapping_add(0_i64)).wrapping_sub(6_i64)) as i8);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0xa4a930 | source=crates/kr-data/src/settings.rs:782 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4a930_part3(l: &mut LocalsA4A930, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15bc97e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4da40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4dbc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.v29 as i64) >= 3_i64) { 121 } else { 127 });
        }
        121 => {
            return Some(if ((l.v29 as i64) == 3_i64) { 122 } else { 125 });
        }
        122 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 123 } else { 124 });
        }
        123 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(124);
        }
        124 => {
            return Some(126);
        }
        125 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            let _ = (0_i64, 0_i64);
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(if ((l.v8.wrapping_add(487_i64)) != 0_i64) { 130 } else { 149 });
        }
        130 => {
            return Some(if (0_i64 != 0_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = ((l.v60 as i64), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v60 as i64));
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (l.a6 as i64), (0_i64.wrapping_add(0_i64))]);
            return Some(132);
        }
        132 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v30 = (0_i64.wrapping_add(1_i64));
            l.v31 = ((0_i64.wrapping_add(4_i64)) as i32);
            let _ = ((l.v32 as i64), sub_a4da40(&[0_i64]));
            l.v60 = ((l.v32 as i64) as i128);
            l.v33 = (sub_15bc97e(&[(0_i64.wrapping_add(16_i64)), ({ let _ = (0_i64, [(l.v32 as i64)]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            let _ = sub_a4dbc0(&[0_i64]);
            return Some(if ((l.v33 as i64) != 0_i64) { 133 } else { 136 });
        }
        133 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 134 } else { 135 });
        }
        134 => {
            let _ = free(&[0_i64]);
            return Some(135);
        }
        135 => {
            return Some(148);
        }
        136 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 137 } else { 138 });
        }
        137 => {
            let _ = free(&[0_i64]);
            return Some(138);
        }
        138 => {
            let _ = sub_a39540(&[0_i64, (0_i64.wrapping_add(320_i64))]);
            l.v34 = (4_i64 as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 6_i64) { 139 } else { 140 });
        }
        139 => {
            l.v34 = (((0_i64.wrapping_add(0_i64)).wrapping_sub(6_i64)) as i8);
            return Some(140);
        }
        140 => {
            return Some(if ((l.v34 as i64) >= 3_i64) { 141 } else { 147 });
        }
        141 => {
            return Some(if ((l.v34 as i64) == 3_i64) { 142 } else { 145 });
        }
        142 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 143 } else { 144 });
        }
        143 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(144);
        }
        144 => {
            return Some(146);
        }
        145 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            let _ = (0_i64, 0_i64);
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(if (((l.v8.wrapping_add(200_i64)) != -1_i64) && ((l.v8.wrapping_add(482_i64)) == 1_i64)) { 150 } else { 178 });
        }
        150 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            return Some(if (((0_i64.wrapping_add(2_i64)) != 0_i64) && (((0_i64.wrapping_add(1_i64)) == 35_i64) && (((0_i64.wrapping_add(2_i64)) == 7_i64) || ((0_i64.wrapping_add(2_i64)) == 4_i64)))) { 151 } else { 164 });
        }
        151 => {
            l.v35 = 1_i64;
            return Some(152);
        }
        152 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) != l.v35) { 153 } else { 161 });
        }
        153 => {
            l.v36 = (((0_i64.wrapping_add(1_i64)).wrapping_add(l.v35)) as u8);
            l.v37 = ((if (((l.v36 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v36 as i64) >= 65_i64) { 154 } else { 155 });
        }
        154 => {
            l.v37 = ((if ((l.v36 as i64) < 71_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(155);
        }
        155 => {
            l.v38 = ((if ((l.v36 as i64) < 103_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v36 as i64) < 97_i64) { 156 } else { 157 });
        }
        156 => {
            l.v38 = ((l.v37 as i64) != 0_i64);
            return Some(157);
        }
        157 => {
            l.v35 = (l.v35 as i64).wrapping_add(1_i64) as i64;
            return Some(if (!((l.v38 as i64) != 0_i64)) { 158 } else { 160 });
        }
        158 => {
            return Some(165);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0xa4a930 | source=crates/kr-data/src/settings.rs:782 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4a930_part4(l: &mut LocalsA4A930, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4d800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(152);
        }
        161 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 162 } else { 163 });
        }
        162 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(163);
        }
        163 => {
            return Some(177);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 166 } else { 167 });
        }
        166 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(167);
        }
        167 => {
            let _ = sub_a39540(&[0_i64, (0_i64.wrapping_add(320_i64))]);
            l.v39 = (4_i64 as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 6_i64) { 168 } else { 169 });
        }
        168 => {
            l.v39 = (((0_i64.wrapping_add(0_i64)).wrapping_sub(6_i64)) as i8);
            return Some(169);
        }
        169 => {
            return Some(if ((l.v39 as i64) >= 3_i64) { 170 } else { 176 });
        }
        170 => {
            return Some(if ((l.v39 as i64) == 3_i64) { 171 } else { 174 });
        }
        171 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 172 } else { 173 });
        }
        172 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(173);
        }
        173 => {
            return Some(175);
        }
        174 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            let _ = (0_i64, 0_i64);
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(if ((l.v8.wrapping_add(494_i64)) != 0_i64) { 179 } else { 183 });
        }
        179 => {
            l.v40 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 9_i64) { 180 } else { 182 });
        }
        180 => {
            return Some(199);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(187);
        }
        183 => {
            l.v40 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if (((if ((0_i64.wrapping_add(0_i64)) == 9_i64) { 1_i64 } else { 0_i64 }) & (l.v8.wrapping_add(487_i64))) == 0_i64) { 184 } else { 186 });
        }
        184 => {
            return Some(199);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v40 = (9_i64 as i8);
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 188 } else { 198 });
        }
        188 => {
            let _ = sub_a4d800(&[0_i64, (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64)), 0_i64]);
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(7_i64)), l.v61);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(3_i64)), (l.v60 as i64));
            l.v41 = (4_i64 as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 6_i64) { 189 } else { 190 });
        }
        189 => {
            l.v41 = (((0_i64.wrapping_add(0_i64)).wrapping_sub(6_i64)) as i8);
            return Some(190);
        }
        190 => {
            return Some(if ((l.v41 as i64) >= 3_i64) { 191 } else { 197 });
        }
        191 => {
            return Some(if ((l.v41 as i64) == 3_i64) { 192 } else { 195 });
        }
        192 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 193 } else { 194 });
        }
        193 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(194);
        }
        194 => {
            return Some(196);
        }
        195 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 9_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            return Some(198);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(if (((l.v8 == 1_i64) && ((l.v8.wrapping_add(8_i64)) != ((0.0_f64).to_bits() as i64))) || (((l.v8.wrapping_add(16_i64)) == 1_i64) && ((l.v8.wrapping_add(24_i64)) != ((0.0_f64).to_bits() as i64)))) { 200 } else { 226 });
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0xa4a930 | source=crates/kr-data/src/settings.rs:782 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4a930_part5(l: &mut LocalsA4A930, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v42 = (sub_a32e70(&[0_i64]) as f64);
            l.v43 = (0_i64 as f64);
            return Some(if (l.v8 == 1_i64) { 201 } else { 205 });
        }
        201 => {
            l.v43 = ((l.v8.wrapping_add(8_i64)) as f64);
            l.v44 = (0_i64 as f64);
            return Some(if ((l.v8.wrapping_add(16_i64)) != 1_i64) { 202 } else { 204 });
        }
        202 => {
            return Some(207);
        }
        203 => {
            return Some(204);
        }
        204 => {
            return Some(224);
        }
        205 => {
            l.v44 = (0_i64 as f64);
            return Some(if ((l.v8.wrapping_add(16_i64)) != 1_i64) { 206 } else { 223 });
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v45 = (fmax(&[(l.v43 as i64), (l.v42 as i64)]) as f64);
            l.v46 = (l.v44 as i64);
            return Some(if ((l.v45 as i64) <= (l.v44 as i64)) { 208 } else { 209 });
        }
        208 => {
            l.v46 = (l.v45 as i64);
            return Some(209);
        }
        209 => {
            l.v47 = (4_i64 as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 6_i64) { 210 } else { 211 });
        }
        210 => {
            l.v47 = (((0_i64.wrapping_add(0_i64)).wrapping_sub(6_i64)) as i8);
            return Some(211);
        }
        211 => {
            return Some(if ((l.v47 as i64) < 3_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(217);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(if ((l.v47 as i64) == 3_i64) { 215 } else { 220 });
        }
        215 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 216 } else { 219 });
        }
        216 => {
            return Some(217);
        }
        217 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v46);
            l.v40 = (8_i64 as i8);
            return Some(227);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v62 = l.v46;
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(221);
        }
        220 => {
            l.v62 = l.v46;
            let _ = sub_9e0100(&[0_i64]);
            return Some(221);
        }
        221 => {
            l.v46 = l.v62;
            return Some(217);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v44 = ((l.v8.wrapping_add(24_i64)) as f64);
            return Some(207);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(if ((l.v8.wrapping_add(498_i64)) == 1_i64) { 228 } else { 268 });
        }
        228 => {
            l.v48 = (4_i64 as i8);
            return Some(if ((l.v40 as i64) >= 6_i64) { 229 } else { 230 });
        }
        229 => {
            l.v48 = (((l.v40 as i64).wrapping_sub(6_i64)) as i8);
            return Some(230);
        }
        230 => {
            return Some(match (l.v48 as i64) {
                0_i64 => 232, /* unrecovered variant at 0xa4a930 */
                1_i64 => 234, /* unrecovered variant at 0xa4a930 */
                2_i64 => 236, /* unrecovered variant at 0xa4a930 */
                3_i64 => 242, /* unrecovered variant at 0xa4a930 */
                4_i64 => 246, /* unrecovered variant at 0xa4a930 */
                _ => 267, /* unrecovered default arm at 0xa4a930 */
            });
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(238);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v49 = ((0_i64.wrapping_add(1_i64)) as i8);
            return Some(267);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 237 } else { 239 });
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v49 = (0_i64 as i8);
            return Some(240);
        }
        239 => {
            l.v49 = (1_i64 as i8);
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0xa4a930 | source=crates/kr-data/src/settings.rs:782 | blocks=240..270
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4a930_part6(l: &mut LocalsA4A930, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(267);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v49 = ((if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 243 } else { 244 });
        }
        243 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(244);
        }
        244 => {
            return Some(267);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(match (l.v40 as i64) {
                0_i64 => 248, /* unrecovered variant at 0xa4a930 */
                1_i64 => 250, /* unrecovered variant at 0xa4a930 */
                2_i64 => 252, /* unrecovered variant at 0xa4a930 */
                3_i64 => 260, /* unrecovered variant at 0xa4a930 */
                _ => 263, /* unrecovered default arm at 0xa4a930 */
            });
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.v49 = (0_i64 as i8);
            return Some(265);
        }
        249 => {
            return Some(250);
        }
        250 => {
            l.v49 = ((0_i64.wrapping_add(1_i64)) as i8);
            return Some(265);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 253 } else { 257 });
        }
        253 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) == 1_i64) { 254 } else { 255 });
        }
        254 => {
            l.v50 = ((0_i64.wrapping_add(4_i64)) as f64);
            return Some(256);
        }
        255 => {
            l.v50 = ((0_i64.wrapping_add(2_i64)) as f64);
            return Some(256);
        }
        256 => {
            return Some(258);
        }
        257 => {
            l.v52 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(0_i64.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v50 = (((_mm_unpackhi_pd(&[(l.v52 as i64), (l.v52 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v52 as i64).wrapping_add(0_i64)))) as f64);
            return Some(258);
        }
        258 => {
            l.v51 = ((if ((l.v50 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(261);
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v51 = ((if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(261);
        }
        261 => {
            l.v49 = ((if (l.v51 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(265);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v49 = (1_i64 as i8);
            return Some(265);
        }
        264 => {
            return Some(265);
        }
        265 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(267);
        }
        266 => {
            return Some(267);
        }
        267 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 7_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v49 as i64));
            return Some(268);
        }
        268 => {
            l.result = (0_i64.wrapping_add(0_i64));
            l.v54 = ((0_i64.wrapping_add(1_i64)) as i8);
            l.v55 = (0_i64.wrapping_add(2_i64));
            l.v56 = (((0_i64.wrapping_add(2_i64)).wrapping_add(2_i64)) as i32);
            l.v57 = ((0_i64.wrapping_add(7_i64)) as i16);
            let _ = ((l.a1.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.a1, l.result);
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v54 as i64));
            let _ = ((l.a1.wrapping_add(2_i64)), l.v55);
            let _ = ((l.a1.wrapping_add(10_i64)), (l.v56 as i64));
            let _ = ((l.a1.wrapping_add(14_i64)), (l.v57 as i64));
            l._ret = l.result;
            return None;
        }
        269 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa4a930 | size=2610B | source=crates/kr-data/src/settings.rs:782
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:782 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a4a930(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: u64, mut a5: i64, mut a6: u64) -> i64 {
    let mut l = LocalsA4A930 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        result: 0_i64,
        v10: 0_i128,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i8,
        v25: 0_i64,
        v26: 0_i32,
        v27: 0_i128,
        v28: 0_i8,
        v29: 0_i8,
        v30: 0_i64,
        v31: 0_i32,
        v32: 0_i128,
        v33: 0_i8,
        v34: 0_i8,
        v35: 0_i64,
        v36: 0_u8,
        v37: false,
        v38: false,
        v39: 0_i8,
        v40: 0_i8,
        v41: 0_i8,
        v42: 0.0_f64,
        v43: 0.0_f64,
        v44: 0.0_f64,
        v45: 0.0_f64,
        v46: 0_i64,
        v47: 0_i8,
        v48: 0_i8,
        v49: 0_i8,
        v50: 0.0_f64,
        v51: false,
        v52: 0_i128,
        v54: 0_i8,
        v55: 0_i64,
        v56: 0_i32,
        v57: 0_i16,
        v6: 0_i8,
        v60: 0_i128,
        v61: 0_i64,
        v62: 0_i64,
        v8: 0_i64,
        v9: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a4a930_part0(&mut l, _pc),
            1 => sub_a4a930_part1(&mut l, _pc),
            2 => sub_a4a930_part2(&mut l, _pc),
            3 => sub_a4a930_part3(&mut l, _pc),
            4 => sub_a4a930_part4(&mut l, _pc),
            5 => sub_a4a930_part5(&mut l, _pc),
            6 => sub_a4a930_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=415 | chunks=11
#[allow(dead_code)]
struct LocalsA4B370 {
    a1: i64,
    a2: u64,
    a3: i64,
    v10: bool,
    v100: i128,
    v101: i64,
    v102: u64,
    v104: i64,
    v105: i8,
    v106: i64,
    v107: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: u64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i128,
    v116: i128,
    v117: i64,
    v12: i64,
    v13: u32,
    v14: i8,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i8,
    v20: u32,
    v21: u32,
    v22: i8,
    v23: u32,
    v24: i8,
    v25: i8,
    v26: f64,
    v27: i64,
    v28: f64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: u64,
    v33: i64,
    v34: i64,
    v35: f64,
    v36: f64,
    v37: i128,
    v38: i64,
    v39: i64,
    v4: u64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: u32,
    v44: i8,
    v45: i8,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: u32,
    v52: i8,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i8,
    v57: u64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: f64,
    v61: i64,
    v62: f64,
    v63: i64,
    v64: f64,
    v65: i64,
    v66: f64,
    v67: bool,
    v68: i64,
    v69: f64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: u8,
    v73: i64,
    v74: u64,
    v75: i64,
    v76: i64,
    v77: u64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i128,
    v82: i128,
    v83: i64,
    v84: i64,
    v85: i8,
    v86: i8,
    v87: i8,
    v88: i64,
    v89: i32,
    v9: u64,
    v90: i16,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i8,
    v96: i128,
    v97: i128,
    v98: i128,
    v99: i128,
}

// split-helper 1/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part0(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i ptr;
            // __m256i src;
            l.v4 = ((l.a1.wrapping_add(16_i64)) as u64);
            return Some(if ((l.a2 as i64) >= (l.v4 as i64)) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(2);
        }
        2 => {
            l.v5 = l.a1;
            l.v6 = (l.a1.wrapping_add(8_i64));
            l.v7 = (504_i64.wrapping_mul((l.a2 as i64)));
            l.v8 = (l.v6.wrapping_add(((504_i64.wrapping_mul((l.a2 as i64))).wrapping_add(296_i64))));
            l.v9 = ((l.v8 ^ -9223372036854775808_i64) as u64);
            l.v10 = ((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v11 = 18_i64;
            return Some(if ((l.v10 as i64) != 0_i64) { 3 } else { 4 });
        }
        3 => {
            l.v11 = (l.v9 as i64);
            return Some(4);
        }
        4 => {
            l.v12 = (l.v6.wrapping_add(l.v7));
            return Some(match l.v11 {
                0_i64 => 6, /* unrecovered variant at 0xa4b370 */
                1_i64 => 8, /* unrecovered variant at 0xa4b370 */
                18_i64 => 9, /* unrecovered variant at 0xa4b370 */
                2_i64 => 12, /* unrecovered variant at 0xa4b370 */
                3_i64 => 14, /* unrecovered variant at 0xa4b370 */
                4_i64 => 54, /* unrecovered variant at 0xa4b370 */
                5_i64 => 99, /* unrecovered variant at 0xa4b370 */
                6_i64 => 101, /* unrecovered variant at 0xa4b370 */
                7_i64 => 106, /* unrecovered variant at 0xa4b370 */
                8_i64 => 113, /* unrecovered variant at 0xa4b370 */
                9_i64 => 119, /* unrecovered variant at 0xa4b370 */
                10_i64 => 165, /* unrecovered variant at 0xa4b370 */
                11_i64 => 216, /* unrecovered variant at 0xa4b370 */
                12_i64 => 218, /* unrecovered variant at 0xa4b370 */
                13_i64 => 296, /* unrecovered variant at 0xa4b370 */
                14_i64 => 304, /* unrecovered variant at 0xa4b370 */
                15_i64 => 318, /* unrecovered variant at 0xa4b370 */
                16_i64 => 365, /* unrecovered variant at 0xa4b370 */
                17_i64 => 369, /* unrecovered variant at 0xa4b370 */
                _ => 371, /* unrecovered default arm at 0xa4b370 */
            });
        }
        5 => {
            return Some(6);
        }
        6 => {
            return None;
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            let _ = sub_a39540(&[0_i64, 0_i64]);
            return Some(279);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v26 = ((sub_a32e70(&[0_i64]).wrapping_mul((l.v12.wrapping_add(304_i64)))) as f64);
            return Some(234);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v23 = (l.a3 as u32);
            l.v24 = (4_i64 as i8);
            return Some(if ((l.v23 as i64) >= 6_i64) { 15 } else { 16 });
        }
        15 => {
            l.v24 = (((l.v23 as i64).wrapping_sub(6_i64)) as i8);
            return Some(16);
        }
        16 => {
            return Some(match (l.v24 as i64) {
                0_i64 => 18, /* unrecovered variant at 0xa4b370 */
                1_i64 => 20, /* unrecovered variant at 0xa4b370 */
                2_i64 => 23, /* unrecovered variant at 0xa4b370 */
                3_i64 => 29, /* unrecovered variant at 0xa4b370 */
                4_i64 => 32, /* unrecovered variant at 0xa4b370 */
                _ => 52, /* unrecovered default arm at 0xa4b370 */
            });
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(25);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v25 = ((l.a3.wrapping_add(1_i64)) as i8);
            return Some(52);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 24 } else { 26 });
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v25 = (0_i64 as i8);
            return Some(27);
        }
        26 => {
            l.v25 = (1_i64 as i8);
            return Some(27);
        }
        27 => {
            return Some(52);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v25 = ((if ((l.a3.wrapping_add(3_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(52);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(match l.a3 {
                0_i64 => 34, /* unrecovered variant at 0xa4b370 */
                1_i64 => 36, /* unrecovered variant at 0xa4b370 */
                2_i64 => 38, /* unrecovered variant at 0xa4b370 */
                3_i64 => 46, /* unrecovered variant at 0xa4b370 */
                _ => 48, /* unrecovered default arm at 0xa4b370 */
            });
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(25);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(21);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v61 = (l.a3.wrapping_add(1_i64));
            return Some(if (l.v61 != 0_i64) { 39 } else { 43 });
        }
        39 => {
            return Some(if (l.v61 == 1_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part1(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v62 = ((l.a3.wrapping_add(2_i64)) as f64);
            return Some(42);
        }
        41 => {
            l.v62 = ((l.a3.wrapping_add(2_i64)) as f64);
            return Some(42);
        }
        42 => {
            return Some(44);
        }
        43 => {
            l.v98 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.a3.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v62 = (((_mm_unpackhi_pd(&[(l.v98 as i64), (l.v98 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v98 as i64).wrapping_add(0_i64)))) as f64);
            return Some(44);
        }
        44 => {
            l.v25 = ((if ((l.v62 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(50);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(30);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v25 = (1_i64 as i8);
            return Some(50);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(52);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(94);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v43 = (l.a3 as u32);
            l.v44 = (4_i64 as i8);
            return Some(if ((l.v43 as i64) >= 6_i64) { 55 } else { 56 });
        }
        55 => {
            l.v44 = (((l.v43 as i64).wrapping_sub(6_i64)) as i8);
            return Some(56);
        }
        56 => {
            return Some(match (l.v44 as i64) {
                0_i64 => 58, /* unrecovered variant at 0xa4b370 */
                1_i64 => 60, /* unrecovered variant at 0xa4b370 */
                2_i64 => 63, /* unrecovered variant at 0xa4b370 */
                3_i64 => 69, /* unrecovered variant at 0xa4b370 */
                4_i64 => 73, /* unrecovered variant at 0xa4b370 */
                _ => 93, /* unrecovered default arm at 0xa4b370 */
            });
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(65);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v45 = ((l.a3.wrapping_add(1_i64)) as i8);
            return Some(93);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 64 } else { 66 });
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v45 = (0_i64 as i8);
            return Some(67);
        }
        66 => {
            l.v45 = (1_i64 as i8);
            return Some(67);
        }
        67 => {
            return Some(93);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v67 = ((if ((l.a3.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(71);
        }
        71 => {
            l.v45 = ((if (l.v67 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(93);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(match l.a3 {
                0_i64 => 75, /* unrecovered variant at 0xa4b370 */
                1_i64 => 77, /* unrecovered variant at 0xa4b370 */
                2_i64 => 79, /* unrecovered variant at 0xa4b370 */
                3_i64 => 87, /* unrecovered variant at 0xa4b370 */
                _ => 89, /* unrecovered default arm at 0xa4b370 */
            });
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(65);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(61);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v65 = (l.a3.wrapping_add(1_i64));
            return Some(if (l.v65 != 0_i64) { 80 } else { 84 });
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part2(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (l.v65 == 1_i64) { 81 } else { 82 });
        }
        81 => {
            l.v66 = ((l.a3.wrapping_add(2_i64)) as f64);
            return Some(83);
        }
        82 => {
            l.v66 = ((l.a3.wrapping_add(2_i64)) as f64);
            return Some(83);
        }
        83 => {
            return Some(85);
        }
        84 => {
            l.v99 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.a3.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v66 = (((_mm_unpackhi_pd(&[(l.v99 as i64), (l.v99 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v99 as i64).wrapping_add(0_i64)))) as f64);
            return Some(85);
        }
        85 => {
            l.v67 = ((if ((l.v66 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(71);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(70);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v45 = (1_i64 as i8);
            return Some(91);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(93);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v25 = (((l.v45 as i64) ^ 1_i64) as i8);
            return Some(94);
        }
        94 => {
            let _ = ((l.v106.wrapping_add(0_i64)), (l.v25 as i64));
            l.v105 = (7_i64 as i8);
            l.v56 = (7_i64 as i8);
            l.v57 = ((l.v5.wrapping_add(136_i64)) as u64);
            return Some(if ((l.a2 as i64) >= (l.v57 as i64)) { 95 } else { 97 });
        }
        95 => {
            return Some(231);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(284);
        }
        98 => {
            return Some(99);
        }
        99 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v34 = (0_i64.wrapping_add(1_i64));
            l.v36 = (sub_a33cc0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]) as f64);
            return Some(102);
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v34 = (0_i64.wrapping_add(1_i64));
            l.v36 = (sub_a33850(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]) as f64);
            return Some(102);
        }
        102 => {
            let _ = ((l.v106.wrapping_add(7_i64)), (l.v36 as i64));
            l.v105 = (8_i64 as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 103 } else { 104 });
        }
        103 => {
            let _ = free(&[0_i64]);
            return Some(104);
        }
        104 => {
            return Some(279);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v53 = (0_i64.wrapping_add(1_i64));
            l.v26 = (sub_a33cc0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]) as f64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 107 } else { 108 });
        }
        107 => {
            l.v104 = (l.v26 as i64);
            let _ = free(&[0_i64]);
            l.v26 = (l.v104 as f64);
            return Some(108);
        }
        108 => {
            return Some(if ((l.v26 as i64) == ((0.0_f64).to_bits() as i64)) { 109 } else { 111 });
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v26 = ((l.v12.wrapping_add(304_i64)) as f64);
            return Some(111);
        }
        111 => {
            return Some(234);
        }
        112 => {
            return Some(113);
        }
        113 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v27 = (0_i64.wrapping_add(1_i64));
            l.v28 = (sub_a33cc0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64]) as f64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 114 } else { 115 });
        }
        114 => {
            l.v104 = (l.v28 as i64);
            let _ = free(&[0_i64]);
            l.v28 = (l.v104 as f64);
            return Some(115);
        }
        115 => {
            return Some(if ((l.v28 as i64) == ((0.0_f64).to_bits() as i64)) { 116 } else { 117 });
        }
        116 => {
            l.v28 = ((l.v12.wrapping_add(304_i64)) as f64);
            return Some(117);
        }
        117 => {
            l.v26 = (((l.v28 as i64).wrapping_mul((l.v12.wrapping_add(312_i64)))) as f64);
            return Some(234);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v51 = (l.a3 as u32);
            l.v52 = (4_i64 as i8);
            return Some(if ((l.v51 as i64) >= 6_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part3(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v52 = (((l.v51 as i64).wrapping_sub(6_i64)) as i8);
            return Some(121);
        }
        121 => {
            return Some(match (l.v52 as i64) {
                0_i64 => 123, /* unrecovered variant at 0xa4b370 */
                1_i64 => 125, /* unrecovered variant at 0xa4b370 */
                2_i64 => 131, /* unrecovered variant at 0xa4b370 */
                3_i64 => 136, /* unrecovered variant at 0xa4b370 */
                4_i64 => 142, /* unrecovered variant at 0xa4b370 */
                _ => 164, /* unrecovered default arm at 0xa4b370 */
            });
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(110);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) != 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(10);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(110);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 132 } else { 134 });
        }
        132 => {
            return Some(110);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(10);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(if ((l.a3.wrapping_add(3_i64)) == 0_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(110);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(10);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(match l.a3 {
                0_i64 => 144, /* unrecovered variant at 0xa4b370 */
                1_i64 => 146, /* unrecovered variant at 0xa4b370 */
                2_i64 => 148, /* unrecovered variant at 0xa4b370 */
                3_i64 => 159, /* unrecovered variant at 0xa4b370 */
                _ => 161, /* unrecovered default arm at 0xa4b370 */
            });
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(110);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(126);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v68 = (l.a3.wrapping_add(1_i64));
            return Some(if (l.v68 != 0_i64) { 149 } else { 153 });
        }
        149 => {
            return Some(if (l.v68 == 1_i64) { 150 } else { 151 });
        }
        150 => {
            l.v69 = ((l.a3.wrapping_add(2_i64)) as f64);
            return Some(152);
        }
        151 => {
            l.v69 = ((l.a3.wrapping_add(2_i64)) as f64);
            return Some(152);
        }
        152 => {
            return Some(154);
        }
        153 => {
            l.v100 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.a3.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v69 = (((_mm_unpackhi_pd(&[(l.v100 as i64), (l.v100 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v100 as i64).wrapping_add(0_i64)))) as f64);
            return Some(154);
        }
        154 => {
            return Some(if ((l.v69 as i64) == ((0.0_f64).to_bits() as i64)) { 155 } else { 157 });
        }
        155 => {
            return Some(110);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(10);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(137);
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part4(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(10);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v21 = (l.a3 as u32);
            l.v22 = (4_i64 as i8);
            return Some(if ((l.v21 as i64) >= 6_i64) { 166 } else { 167 });
        }
        166 => {
            l.v22 = (((l.v21 as i64).wrapping_sub(6_i64)) as i8);
            return Some(167);
        }
        167 => {
            return Some(match (l.v22 as i64) {
                0_i64 => 169, /* unrecovered variant at 0xa4b370 */
                1_i64 => 171, /* unrecovered variant at 0xa4b370 */
                2_i64 => 177, /* unrecovered variant at 0xa4b370 */
                3_i64 => 182, /* unrecovered variant at 0xa4b370 */
                4_i64 => 192, /* unrecovered variant at 0xa4b370 */
                _ => 214, /* unrecovered default arm at 0xa4b370 */
            });
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(10);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) == 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(10);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(187);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) { 178 } else { 180 });
        }
        178 => {
            return Some(187);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(10);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(if ((l.a3.wrapping_add(3_i64)) == 0_i64) { 184 } else { 186 });
        }
        184 => {
            return Some(10);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v63 = l.a3;
            l.v64 = (sub_a32e70(&[0_i64]) as f64);
            l.a3 = l.v63;
            return Some(if ((l.v12.wrapping_add(304_i64)) <= (l.v64 as i64)) { 188 } else { 190 });
        }
        188 => {
            return Some(10);
        }
        189 => {
            return Some(190);
        }
        190 => {
            let _ = ((l.v106.wrapping_add(7_i64)), (l.v12.wrapping_add(304_i64)));
            return Some(214);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(match l.a3 {
                0_i64 => 194, /* unrecovered variant at 0xa4b370 */
                1_i64 => 196, /* unrecovered variant at 0xa4b370 */
                2_i64 => 198, /* unrecovered variant at 0xa4b370 */
                3_i64 => 209, /* unrecovered variant at 0xa4b370 */
                _ => 211, /* unrecovered default arm at 0xa4b370 */
            });
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(10);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(172);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v59 = (l.a3.wrapping_add(1_i64));
            return Some(if (l.v59 != 0_i64) { 199 } else { 203 });
        }
        199 => {
            return Some(if (l.v59 == 1_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part5(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a39760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v60 = ((l.a3.wrapping_add(2_i64)) as f64);
            return Some(202);
        }
        201 => {
            l.v60 = ((l.a3.wrapping_add(2_i64)) as f64);
            return Some(202);
        }
        202 => {
            return Some(204);
        }
        203 => {
            l.v97 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.a3.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v60 = (((_mm_unpackhi_pd(&[(l.v97 as i64), (l.v97 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v97 as i64).wrapping_add(0_i64)))) as f64);
            return Some(204);
        }
        204 => {
            return Some(if ((l.v60 as i64) == ((0.0_f64).to_bits() as i64)) { 205 } else { 207 });
        }
        205 => {
            return Some(10);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(187);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(183);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(187);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(235);
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v26 = ((sub_a32e70(&[0_i64]).wrapping_mul(((0.0174532925199433_f64).to_bits() as i64))) as f64);
            return Some(234);
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v46 = (0_i64.wrapping_add(1_i64));
            let _ = sub_a39760(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            l.v50 = (l.v107.wrapping_add(2_i64));
            return Some(if ((l.v107.wrapping_add(2_i64)) >= 384307168202282326_i64) { 219 } else { 220 });
        }
        219 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(220);
        }
        220 => {
            l.v104 = (l.v107.wrapping_add(1_i64));
            l.v31 = (24_i64.wrapping_mul((l.v107.wrapping_add(2_i64))));
            return Some(if ((24_i64.wrapping_mul((l.v107.wrapping_add(2_i64)))) != 0_i64) { 221 } else { 248 });
        }
        221 => {
            l.v54 = sub_308640(&[(0_i64.wrapping_mul((l.v107.wrapping_add(2_i64)))), 0_i64]);
            l.v112 = l.v50;
            l.v109 = l.v54;
            return Some(if (l.v54 == 0_i64) { 222 } else { 247 });
        }
        222 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul(l.v50))]);
            return Some(223);
        }
        223 => {
            l.v29 = 0_i64;
            return Some(224);
        }
        224 => {
            l.v5 = l.v110;
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 225 } else { 226 });
        }
        225 => {
            let _ = free(&[0_i64]);
            return Some(226);
        }
        226 => {
            return Some(if (l.v29 != 0_i64) { 227 } else { 240 });
        }
        227 => {
            l.v55 = (l.v29.wrapping_add(24_i64));
            return Some(if ((l.v55 == 2_i64) || (l.v55 != 1_i64)) { 228 } else { 233 });
        }
        228 => {
            let _ = sub_30da80(&[(0_i64.wrapping_add(7_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v29.wrapping_add(40_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v29.wrapping_add(48_i64))]); 0_i64 })]);
            return Some(229);
        }
        229 => {
            l.v105 = (9_i64 as i8);
            l.v56 = (9_i64 as i8);
            l.v57 = ((l.v5.wrapping_add(136_i64)) as u64);
            return Some(if ((l.a2 as i64) >= (l.v57 as i64)) { 230 } else { 232 });
        }
        230 => {
            return Some(231);
        }
        231 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(232);
        }
        232 => {
            return Some(239);
        }
        233 => {
            l.v26 = ((l.v29.wrapping_add(32_i64)) as f64);
            return Some(234);
        }
        234 => {
            let _ = ((l.v106.wrapping_add(7_i64)), (l.v26 as i64));
            return Some(235);
        }
        235 => {
            l.v105 = (8_i64 as i8);
            l.v56 = (8_i64 as i8);
            l.v57 = ((l.v5.wrapping_add(136_i64)) as u64);
            return Some(if ((l.a2 as i64) >= (l.v57 as i64)) { 236 } else { 238 });
        }
        236 => {
            return Some(231);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(245);
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part6(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a072a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v105 = (6_i64 as i8);
            l.v56 = (6_i64 as i8);
            l.v57 = ((l.v5.wrapping_add(136_i64)) as u64);
            return Some(if ((l.a2 as i64) >= (l.v57 as i64)) { 242 } else { 244 });
        }
        242 => {
            return Some(231);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            return Some(284);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(249);
        }
        248 => {
            l.v109 = 0_i64;
            l.v112 = 0_i64;
            return Some(249);
        }
        249 => {
            l.v113 = l.v46;
            l.v110 = l.v5;
            return Some(if (l.v50 != 0_i64) { 250 } else { 271 });
        }
        250 => {
            l.v111 = ((l.a2 as i64) as u64);
            l.v70 = (l.v109.wrapping_add(16_i64));
            l.v71 = 0_i64;
            return Some(251);
        }
        251 => {
            return Some(if true { 252 } else { 270 });
        }
        252 => {
            l.v72 = ((l.v71.wrapping_add(l.v104)) as u8);
            return Some(if ((l.v72 as i64) > 9_i64) { 253 } else { 257 });
        }
        253 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add((2_i64.wrapping_mul(({ let _d = 100_i64; if _d == 0 { 0_i64 } else { (l.v72 as i64).wrapping_rem(_d) } }))))));
            l.v74 = (2_i64 as u64);
            l.v75 = (0_i64.wrapping_add(1_i64));
            return Some(if ((({ let _d = 100_i64; if _d == 0 { 0_i64 } else { (l.v72 as i64).wrapping_div(_d) } }) == 0_i64) && ((l.v72 as i64) != 0_i64)) { 254 } else { 256 });
        }
        254 => {
            return Some(259);
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v73 = 1_i64;
            // v72 /= 0x64u;
            return Some(258);
        }
        257 => {
            l.v73 = 3_i64;
            return Some(258);
        }
        258 => {
            l.v75 = ((l.v107.wrapping_add(3_i64)).wrapping_add((l.v73.wrapping_add(7_i64))));
            let _ = (((l.v107.wrapping_add(3_i64)).wrapping_add((l.v73.wrapping_add(7_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul((l.v72 as i64))).wrapping_add(1_i64)))));
            l.v74 = ((4_i64.wrapping_sub(l.v73)) as u64);
            return Some(259);
        }
        259 => {
            l.v76 = malloc(&[0_i64]);
            return Some(if (l.v76 == 0_i64) { 260 } else { 262 });
        }
        260 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            let _ = sub_a4c310(&[0_i64, 0_i64]);
            return None;
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v77 = (l.v76 as u64);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.v70.wrapping_sub(2_i64)), (l.v74 as i64));
            let _ = ((l.v70.wrapping_sub(1_i64)), (l.v77 as i64));
            let _ = (l.v70, (l.v74 as i64));
            l.v71 = (l.v71 as i64).wrapping_add(1_i64) as i64;
            l.v70 = (l.v70 as i64).wrapping_add(3_i64);
            return Some(if (l.v50 == l.v71) { 263 } else { 269 });
        }
        263 => {
            l.v78 = l.v109;
            let _ = sub_a072a0(&[(0_i64.wrapping_add(7_i64)), 0_i64, 0_i64]);
            l.v105 = (9_i64 as i8);
            l.v79 = (l.v78.wrapping_add(8_i64));
            l.a2 = ((l.v111 as i64) as u64);
            return Some(264);
        }
        264 => {
            return Some(if ((l.v79.wrapping_sub(1_i64)) != 0_i64) { 265 } else { 266 });
        }
        265 => {
            let _ = free(&[0_i64]);
            return Some(266);
        }
        266 => {
            l.v79 = (l.v79 as i64).wrapping_add(3_i64);
            l.v50 = (l.v50 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v50 != 0_i64) { 264 } else { 267 });
        }
        267 => {
            return Some(272);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(251);
        }
        270 => {
            return Some(271);
        }
        271 => {
            let _ = ((l.v106.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v106.wrapping_add(15_i64)), 1_i64);
            let _ = ((l.v106.wrapping_add(23_i64)), 0_i64);
            l.v105 = (9_i64 as i8);
            return Some(272);
        }
        272 => {
            return Some(if (l.v112 != 0_i64) { 273 } else { 274 });
        }
        273 => {
            let _ = free(&[0_i64]);
            return Some(274);
        }
        274 => {
            l.v5 = l.v110;
            l.v80 = l.v113;
            return Some(if ((l.v107.wrapping_add(0_i64)) != 0_i64) { 275 } else { 276 });
        }
        275 => {
            let _ = free(&[0_i64]);
            return Some(276);
        }
        276 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 277 } else { 278 });
        }
        277 => {
            let _ = free(&[0_i64]);
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v56 = ((l.v105 as i64) as i8);
            return Some(if ((l.v105 as i64) != -1_i64) { 280 } else { 294 });
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part7(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v57 = ((l.v5.wrapping_add(136_i64)) as u64);
            return Some(if ((l.a2 as i64) >= (l.v57 as i64)) { 281 } else { 283 });
        }
        281 => {
            return Some(231);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v94 = ((l.v5.wrapping_add(128_i64)).wrapping_add((32_i64.wrapping_mul((l.a2 as i64)))));
            l.v95 = (4_i64 as i8);
            return Some(if (l.v94 >= 6_i64) { 285 } else { 286 });
        }
        285 => {
            l.v95 = ((l.v94.wrapping_sub(6_i64)) as i8);
            return Some(286);
        }
        286 => {
            return Some(if ((l.v95 as i64) >= 3_i64) { 287 } else { 293 });
        }
        287 => {
            return Some(if ((l.v95 as i64) == 3_i64) { 288 } else { 291 });
        }
        288 => {
            return Some(if ((l.v94.wrapping_add(8_i64)) != 0_i64) { 289 } else { 290 });
        }
        289 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v94.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(290);
        }
        290 => {
            return Some(292);
        }
        291 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(292);
        }
        292 => {
            return Some(293);
        }
        293 => {
            let _ = (l.v94, (l.v56 as i64));
            let _ = qmemcpy(&[(l.v94.wrapping_add(1_i64)), l.v106, 31_i64]);
            return Some(294);
        }
        294 => {
            return None;
        }
        295 => {
            return Some(296);
        }
        296 => {
            let _ = sub_a33020(&[0_i64, 0_i64]);
            l.v15 = malloc(&[0_i64]);
            return Some(if (l.v15 == 0_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(392);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v16 = l.v15;
            l.v111 = ((l.a2 as i64) as u64);
            l.v17 = malloc(&[0_i64]);
            return Some(if (l.v17 == 0_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(392);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(371);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(if ((l.v6.wrapping_add((l.v7.wrapping_add(248_i64)))) == -1_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(241);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v110 = l.v5;
            l.v29 = (l.v12.wrapping_add(256_i64));
            l.v30 = (l.v12.wrapping_add(264_i64));
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v30 == 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(223);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v32 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v33 = (56_i64.wrapping_mul(l.v30));
            return Some(311);
        }
        311 => {
            return Some(if (((l.v29.wrapping_add(16_i64)) != (l.v32 as i64)) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v29.wrapping_add(8_i64))]); 0_i64 }), 0_i64, 0_i64]) != 0_i64)) { 312 } else { 316 });
        }
        312 => {
            l.v29 = (l.v29 as i64).wrapping_add(56_i64);
            l.v33 = (l.v33 as i64).wrapping_sub(56_i64);
            return Some(if (l.v33 == 0_i64) { 313 } else { 315 });
        }
        313 => {
            return Some(223);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(311);
        }
        316 => {
            return Some(224);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v13 = (l.a3 as u32);
            l.v14 = (4_i64 as i8);
            return Some(if ((l.v13 as i64) >= 6_i64) { 319 } else { 320 });
        }
        319 => {
            l.v14 = (((l.v13 as i64).wrapping_sub(6_i64)) as i8);
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part8(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(match (l.v14 as i64) {
                0_i64 => 322, /* unrecovered variant at 0xa4b370 */
                1_i64 => 324, /* unrecovered variant at 0xa4b370 */
                2_i64 => 329, /* unrecovered variant at 0xa4b370 */
                3_i64 => 334, /* unrecovered variant at 0xa4b370 */
                4_i64 => 342, /* unrecovered variant at 0xa4b370 */
                _ => 363, /* unrecovered default arm at 0xa4b370 */
            });
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(339);
        }
        323 => {
            return Some(324);
        }
        324 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) != 1_i64) { 325 } else { 327 });
        }
        325 => {
            return Some(339);
        }
        326 => {
            return Some(327);
        }
        327 => {
            return Some(337);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) { 330 } else { 332 });
        }
        330 => {
            return Some(337);
        }
        331 => {
            return Some(332);
        }
        332 => {
            return Some(339);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(if ((l.a3.wrapping_add(3_i64)) != 0_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v58 = (l.v12.wrapping_add(304_i64));
            return Some(340);
        }
        338 => {
            return Some(339);
        }
        339 => {
            l.v58 = (l.v12.wrapping_add(312_i64));
            return Some(340);
        }
        340 => {
            l.v26 = (l.v58 as f64);
            return Some(363);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(match l.a3 {
                0_i64 => 344, /* unrecovered variant at 0xa4b370 */
                1_i64 => 346, /* unrecovered variant at 0xa4b370 */
                2_i64 => 351, /* unrecovered variant at 0xa4b370 */
                3_i64 => 358, /* unrecovered variant at 0xa4b370 */
                _ => 360, /* unrecovered default arm at 0xa4b370 */
            });
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(339);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) == 0_i64) { 347 } else { 349 });
        }
        347 => {
            return Some(339);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(337);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) != 0_i64) { 352 } else { 353 });
        }
        352 => {
            let _ = JUMPOUT(&[10797417_i64]);
            return Some(353);
        }
        353 => {
            l.v96 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.a3.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            return Some(if (((_mm_unpackhi_pd(&[(l.v96 as i64), (l.v96 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v96 as i64).wrapping_add(0_i64)))) == ((0.0_f64).to_bits() as i64)) { 354 } else { 356 });
        }
        354 => {
            return Some(339);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(337);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(335);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part9(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(337);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(234);
        }
        364 => {
            return Some(365);
        }
        365 => {
            let _ = (((l.v37 as i64).wrapping_add(0_i64)), (sub_a32e70(&[0_i64]).wrapping_mul((l.v12.wrapping_add(304_i64)))));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = sub_a07480(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[l.v107, 0_i64, 24_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v107);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v107.wrapping_add(0_i64)) != 0_i64) { 366 } else { 367 });
        }
        366 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(367);
        }
        367 => {
            let _ = ((l.v106.wrapping_add(7_i64)), (l.v116 as i64));
            let _ = ((l.v106.wrapping_add(23_i64)), l.v117);
            return Some(229);
        }
        368 => {
            return Some(369);
        }
        369 => {
            let _ = ((l.v106.wrapping_add(7_i64)), ((((1.0_f64).to_bits() as i64).wrapping_sub(sub_a32e70(&[0_i64]))).wrapping_add(((1.0_f64).to_bits() as i64))));
            return Some(235);
        }
        370 => {
            return Some(371);
        }
        371 => {
            l.v18 = l.v17;
            l.v19 = ((0_i64.wrapping_add(0_i64)) as i8);
            l.v20 = ((0_i64.wrapping_add(0_i64)) as u32);
            return Some(match (0_i64.wrapping_add(0_i64)) {
                0_i64 => 373, /* unrecovered variant at 0xa4b370 */
                1_i64 => 375, /* unrecovered variant at 0xa4b370 */
                2_i64 => 377, /* unrecovered variant at 0xa4b370 */
                3_i64 => 379, /* unrecovered variant at 0xa4b370 */
                4_i64 => 381, /* unrecovered variant at 0xa4b370 */
                5_i64 => 383, /* unrecovered variant at 0xa4b370 */
                _ => 414, /* unrecovered default arm at 0xa4b370 */
            });
        }
        372 => {
            return Some(373);
        }
        373 => {
            let _ = ((((l.v107.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            return Some(390);
        }
        374 => {
            return Some(375);
        }
        375 => {
            let _ = ((((((l.v107.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), (0_i64.wrapping_add(1_i64)));
            let _ = ((((l.v107.wrapping_add(0_i64)) as u8) as i64), 1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(390);
        }
        376 => {
            return Some(377);
        }
        377 => {
            let _ = ((l.v107.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((((l.v107.wrapping_add(0_i64)) as u8) as i64), 2_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(390);
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v82 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v104 = (((((l.v104 as i64) >> 8) << 8) | (((0_i64.wrapping_add(0_i64)) as u8) as i64)));
            let _ = sub_30da80(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
            let _ = ((((l.v107.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = sub_30da80(&[(0_i64.wrapping_add(1_i64)), 0_i64, ({ let _ = (0_i64, [((l.v82 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v19 = (l.v104 as i8);
            return Some(390);
        }
        380 => {
            return Some(381);
        }
        381 => {
            l.v81 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v104 = (((((l.v104 as i64) >> 8) << 8) | (((0_i64.wrapping_add(0_i64)) as u8) as i64)));
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
            let _ = ((((l.v107.wrapping_add(0_i64)) as u8) as i64), 4_i64);
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), 0_i64, ({ let _ = (0_i64, [((l.v81 as i64).wrapping_add(1_i64))]); 0_i64 })]);
            l.v19 = (l.v104 as i8);
            return Some(390);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 384 } else { 388 });
        }
        384 => {
            l.v104 = (((((l.v104 as i64) >> 8) << 8) | (((0_i64.wrapping_add(0_i64)) as u8) as i64)));
            l.v83 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 385 } else { 387 });
        }
        385 => {
            return Some(413);
        }
        386 => {
            return Some(387);
        }
        387 => {
            l.v84 = (0_i64.wrapping_add(2_i64));
            let _ = sub_a1bef0(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = ((l.v107.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v107.wrapping_add(1_i64)), 0_i64);
            let _ = ((((l.v107.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            let _ = sub_a1bef0(&[0_i64, 0_i64, 0_i64]);
            l.v19 = (l.v104 as i8);
            return Some(389);
        }
        388 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v107.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v107.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((((l.v107.wrapping_add(0_i64)) as u8) as i64), 5_i64);
            l.v114 = 0_i64;
            let _ = (((l.v115 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(389);
        }
        389 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v114);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v115 as i64));
            return Some(390);
        }
        390 => {
            l.v85 = ((l.v19 as i64) as i8);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v19 as i64));
            l.v86 = ((l.v107.wrapping_add(0_i64)) as i8);
            l.v87 = ((((((l.v107.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64) as i8);
            l.v88 = (l.v107.wrapping_add(2_i64));
            l.v89 = (((l.v107.wrapping_add(1_i64)).wrapping_add(2_i64)) as i32);
            l.v90 = ((((((l.v107.wrapping_add(1_i64)) as u64) >> 16) as u16) as i64) as i16);
            let _ = ((l.v18.wrapping_add(1_i64)), (l.v107.wrapping_add(2_i64)));
            let _ = (l.v18, (l.v86 as i64));
            let _ = ((l.v18.wrapping_add(1_i64)), (l.v87 as i64));
            let _ = ((l.v18.wrapping_add(2_i64)), l.v88);
            let _ = ((l.v18.wrapping_add(10_i64)), (l.v89 as i64));
            let _ = ((l.v18.wrapping_add(7_i64)), (l.v90 as i64));
            let _ = ((l.v18.wrapping_add(1_i64)), 0_i64);
            l.v91 = malloc(&[0_i64]);
            return Some(if (l.v91 == 0_i64) { 391 } else { 393 });
        }
        391 => {
            return Some(392);
        }
        392 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(393);
        }
        393 => {
            l.v92 = l.v91;
            l.v93 = (l.v20 as i64);
            l.a2 = ((l.v111 as i64) as u64);
            return Some(match l.v93 {
                0_i64 => 395, /* unrecovered variant at 0xa4b370 */
                1_i64 => 397, /* unrecovered variant at 0xa4b370 */
                2_i64 => 399, /* unrecovered variant at 0xa4b370 */
                3_i64 => 402, /* unrecovered variant at 0xa4b370 */
                4_i64 => 403, /* unrecovered variant at 0xa4b370 */
                5_i64 => 404, /* unrecovered variant at 0xa4b370 */
                _ => 412, /* unrecovered default arm at 0xa4b370 */
            });
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(400);
        }
        396 => {
            return Some(397);
        }
        397 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(400);
        }
        398 => {
            return Some(399);
        }
        399 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0xa4b370 | source=crates/kr-data/src/settings.rs:832 | blocks=400..415
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4b370_part10(l: &mut LocalsA4B370, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v85 as i64));
            let _ = (l.v92, 0_i64);
            let _ = ((l.v92.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v16, 4_i64);
            let _ = ((l.v16.wrapping_add(1_i64)), 2_i64);
            let _ = ((l.v16.wrapping_add(2_i64)), l.v18);
            let _ = ((l.v16.wrapping_add(3_i64)), 2_i64);
            let _ = ((l.v16.wrapping_add(32_i64)), 4_i64);
            let _ = ((l.v16.wrapping_add(5_i64)), 2_i64);
            let _ = ((l.v16.wrapping_add(6_i64)), l.v92);
            let _ = ((l.v16.wrapping_add(7_i64)), 2_i64);
            l.v105 = (4_i64 as i8);
            let _ = ((l.v106.wrapping_add(7_i64)), 2_i64);
            let _ = ((l.v106.wrapping_add(15_i64)), l.v16);
            let _ = ((l.v106.wrapping_add(23_i64)), 2_i64);
            return Some(279);
        }
        401 => {
            return Some(402);
        }
        402 => {
            let _ = JUMPOUT(&[10796967_i64]);
            return Some(403);
        }
        403 => {
            let _ = JUMPOUT(&[10796924_i64]);
            return Some(404);
        }
        404 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 405 } else { 407 });
        }
        405 => {
            let _ = ((l.v107.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v107.wrapping_add(2_i64)), 0_i64);
            return Some(406);
        }
        406 => {
            let _ = JUMPOUT(&[10797063_i64]);
            return Some(407);
        }
        407 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 408 } else { 410 });
        }
        408 => {
            let _ = sub_a1bef0(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(406);
        }
        409 => {
            return Some(410);
        }
        410 => {
            return Some(412);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(413);
        }
        413 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(414);
        }
        414 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa4b370 | size=3989B | source=crates/kr-data/src/settings.rs:832
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:830 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a4b370(mut a1: i64, mut a2: u64, mut a3: i64) {
    let mut l = LocalsA4B370 {
        a1,
        a2,
        a3,
        v10: false,
        v100: 0_i128,
        v101: 0_i64,
        v102: 0_u64,
        v104: 0_i64,
        v105: 0_i8,
        v106: 0_i64,
        v107: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_u64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i128,
        v116: 0_i128,
        v117: 0_i64,
        v12: 0_i64,
        v13: 0_u32,
        v14: 0_i8,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i8,
        v20: 0_u32,
        v21: 0_u32,
        v22: 0_i8,
        v23: 0_u32,
        v24: 0_i8,
        v25: 0_i8,
        v26: 0.0_f64,
        v27: 0_i64,
        v28: 0.0_f64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0.0_f64,
        v36: 0.0_f64,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_u32,
        v44: 0_i8,
        v45: 0_i8,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_u32,
        v52: 0_i8,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i8,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0.0_f64,
        v61: 0_i64,
        v62: 0.0_f64,
        v63: 0_i64,
        v64: 0.0_f64,
        v65: 0_i64,
        v66: 0.0_f64,
        v67: false,
        v68: 0_i64,
        v69: 0.0_f64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u8,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_u64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i8,
        v86: 0_i8,
        v87: 0_i8,
        v88: 0_i64,
        v89: 0_i32,
        v9: 0_u64,
        v90: 0_i16,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i8,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i128,
        v99: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a4b370_part0(&mut l, _pc),
            1 => sub_a4b370_part1(&mut l, _pc),
            2 => sub_a4b370_part2(&mut l, _pc),
            3 => sub_a4b370_part3(&mut l, _pc),
            4 => sub_a4b370_part4(&mut l, _pc),
            5 => sub_a4b370_part5(&mut l, _pc),
            6 => sub_a4b370_part6(&mut l, _pc),
            7 => sub_a4b370_part7(&mut l, _pc),
            8 => sub_a4b370_part8(&mut l, _pc),
            9 => sub_a4b370_part9(&mut l, _pc),
            10 => sub_a4b370_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xa4a610 | size=790B | source=crates/kr-data/src/settings.rs:872
// attributed_module=kr_data::settings | attr_crate=kr-data | attr_source=crates/kr-data/src/settings.rs:866 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a4a610(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: u8, mut a7: i8, mut a8: i64, mut v__: i64) {
    let mut v13: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
    let mut v15: i8 = 0_i8;
    let mut v16: i128 = 0_i128;
    let mut v17: u8 = 0_u8;
    let mut v18: bool = false;
    let mut v19: i8 = 0_i8;
    let mut v20: i8 = 0_i8;
    let mut v21: u64 = 0_u64;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
    let mut v24: u64 = 0_u64;
    let mut v25: i64 = 0_i64;
    let mut v26: i8 = 0_i8;
    let mut v27: i128 = 0_i128;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: u64 = 0_u64;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i8 = 0_i8;
    let mut v43: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4b370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let v37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64, 0_i64, 0_i64, 0_i64]); 0_i64 });
    v38 = a8;
    v13 = sub_a4a440(&[(0_i64.wrapping_add(3_i64)), 0_i64, 0_i64]);
    if (v13 != 0_i64) {
        v36 = a1;
        v14 = (v13 as u64);
        v15 = (a5 as i8);
        let _ = (0_i64, 0_i64);
        if ((v15 as i64) == -1_i64) {
            v21 = ((a2.wrapping_add(14_i64)) as u64);
            if ((v14 as i64) >= (v21 as i64)) {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_a39540(&[0_i64, ((0_i64.wrapping_add(13_i64)).wrapping_add((32_i64.wrapping_mul((v14 as i64)))))]);
        } else {
            v42 = ((v15 as i64) as i8);
            v16 = ((a5.wrapping_add(1_i64)) as i128);
            let _ = ((v43.wrapping_add(0_i64)), (a5.wrapping_add(1_i64)));
            let _ = ((v43.wrapping_add(15_i64)), (v16 as i64));
        }
        v22 = (a2.wrapping_add(1_i64));
        v23 = ((a2.wrapping_add(2_i64)) as u64);
        let _ = sub_a4a930(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, (a6 as i64)]);
        if ((a7 as i64) == 0_i64) {
            let _ = sub_a39540(&[0_i64, 0_i64]);
            v24 = ((a2.wrapping_add(14_i64)) as u64);
            if ((v14 as i64) >= (v24 as i64)) {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            }
            v25 = ((a2.wrapping_add(13_i64)).wrapping_add((32_i64.wrapping_mul((v14 as i64)))));
            v26 = (4_i64 as i8);
            if (v25 >= 6_i64) {
                v26 = ((v25.wrapping_sub(6_i64)) as i8);
            }
            if ((v26 as i64) >= 3_i64) {
                if ((v26 as i64) == 3_i64) {
                    if ((v25.wrapping_add(8_i64)) != 0_i64) {
                        let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v25.wrapping_add(16_i64))]); 0_i64 })]);
                    }
                } else {
                    let _ = sub_9e0100(&[((0_i64.wrapping_add(13_i64)).wrapping_add((32_i64.wrapping_mul((v14 as i64)))))]);
                }
            }
            v27 = ((v34 as i64) as i128);
            let _ = ((v25.wrapping_add(16_i64)), (v35 as i64));
            let _ = (v25, (v27 as i64));
        }
        let _ = sub_a4b370(&[0_i64, 0_i64, 0_i64]);
        if ((v14 as i64) >= (v23 as i64)) {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
        }
        let _ = ((v40.wrapping_add(0_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((v40.wrapping_add(1_i64)), (a2.wrapping_add(15_i64)));
        let _ = v37(&[0_i64, ((0_i64.wrapping_mul((v14 as i64))).wrapping_add(v22)), 0_i64, 0_i64, 0_i64]);
        if ((a7 as i64) == 0_i64) {
            v28 = ((a2.wrapping_add(2_i64)) as u64);
            if ((v14 as i64) >= (v28 as i64)) {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            }
            v29 = ((504_i64.wrapping_mul((v14 as i64))).wrapping_add((a2.wrapping_add(1_i64))));
            let _ = ((v34 as i64), 0_i64);
            let _ = (((v34 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((v35 as i64), (v29.wrapping_add(80_i64)));
            let _ = (((v35 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            v30 = (v41.wrapping_add(1_i64));
            v31 = ((v41.wrapping_add(2_i64)) as u64);
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            let _ = sub_a4c310(&[0_i64, 0_i64]);
            if ((v41.wrapping_add(0_i64)) != 0_i64) {
                let _ = free(&[0_i64]);
            }
        }
        v32 = (v39 as i128);
        v33 = v36;
        let _ = ((v36.wrapping_add(1_i64)), (v39.wrapping_add(2_i64)));
        let _ = (v33, (v32 as i64));
    } else {
        let _ = (a1, -1_i64);
        v17 = (a5 as u8);
        if (a5 != -1_i64) {
            v18 = ((if ((v17 as i64) < 6_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            v19 = (((v17 as i64).wrapping_sub(6_i64)) as i8);
            v20 = (4_i64 as i8);
            if (!((v18 as i64) != 0_i64)) {
                v20 = ((v19 as i64) as i8);
            }
            if ((v20 as i64) >= 3_i64) {
                if ((v20 as i64) == 3_i64) {
                    if ((a5.wrapping_add(1_i64)) != 0_i64) {
                        let _ = free(&[({ let _ = (0_i64, [(a5.wrapping_add(2_i64))]); 0_i64 })]);
                    }
                } else {
                    let _ = sub_9e0100(&[0_i64]);
                }
            }
        }
    }
}

// evidence=ida-playable | addr=0xa4f750 | size=1298B | source=crates/kr-data/src/settings.rs:889
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a4f750(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i8 = 0_i8;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: f64 = 0.0_f64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i128 = 0_i128;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i128 = 0_i128;
    let mut v51: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0420 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e05c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4fc70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v47 = a4;
                v48 = a3;
                v46 = a1;
                let _ = ((v50 as i64), 0_i64);
                v51 = 0_i64;
                v6 = (a2.wrapping_add(2_i64));
                _pc = if (v6 != 0_i64) { 1 } else { 18 };
            }
            1 => {
                a4 = (504_i64.wrapping_mul(v6));
                v7 = (a2.wrapping_add(13_i64));
                v8 = (a2.wrapping_add(14_i64));
                v9 = ((a2.wrapping_add(1_i64)).wrapping_add(320_i64));
                v10 = -1_i64;
                v49 = v8;
                _pc = 2;
            }
            2 => {
                v43 = a4;
                v10 = (v10 as i64).wrapping_add(1_i64) as i64;
                v12 = v8;
                _pc = if (v8 == v10) { 3 } else { 4 };
            }
            3 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 4;
            }
            4 => {
                let _ = sub_a33020(&[0_i64, 0_i64]);
                let _ = sub_a33020(&[0_i64, 0_i64]);
                v13 = (sub_a33260(&[0_i64, 0_i64]) as i8);
                let _ = sub_9e0100(&[0_i64]);
                let _ = sub_9e0100(&[0_i64]);
                v8 = v12;
                v11 = v43;
                _pc = if ((v13 as i64) == 0_i64) { 5 } else { 16 };
            }
            5 => {
                v14 = ((v9.wrapping_sub(224_i64)) as u64);
                _pc = if ((v14 as i64) != 0_i64) { 6 } else { 12 };
            }
            6 => {
                v15 = (v9.wrapping_sub(232_i64));
                v16 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v9.wrapping_sub(224_i64))]); 0_i64 })]);
                _pc = if (v16 == 0_i64) { 7 } else { 11 };
            }
            7 => {
                let _ = sub_16c973(&[0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = sub_16c973(&[0_i64, 0_i64]);
                _pc = 9;
            }
            9 => {
                v30 = (sub_16c973(&[0_i64, 0_i64]) as f64);
                return sub_a4fc70(&[0_i64]);
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v17 = v16;
                let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
                _pc = 13;
            }
            12 => {
                v17 = 1_i64;
                _pc = 13;
            }
            13 => {
                let _ = ((v32 as i64), (v14 as i64));
                let _ = (((v32 as i64).wrapping_add(1_i64)), v17);
                v33 = (v14 as i64);
                let _ = sub_a33020(&[0_i64, 0_i64]);
                let _ = sub_9e05c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if ((((v34.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = sub_9e0100(&[0_i64]);
                _pc = 15;
            }
            15 => {
                v8 = v49;
                v11 = v43;
                _pc = 16;
            }
            16 => {
                v9 = (v9 as i64).wrapping_add(504_i64);
                a4 = (v11.wrapping_sub(504_i64));
                v7 = (v7 as i64).wrapping_add(32_i64);
                _pc = if (a4 != 0_i64) { 2 } else { 17 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v45 = v51;
                v44 = ((v50 as i64) as i128);
                _pc = if (v48 == 1_i64) { 19 } else { 37 };
            }
            19 => {
                v18 = (v48.wrapping_add(8_i64));
                v19 = (v48.wrapping_add(16_i64));
                v20 = (v48.wrapping_add(24_i64));
                _pc = if (v20 != 0_i64) { 20 } else { 26 };
            }
            20 => {
                v21 = malloc(&[0_i64]);
                _pc = if (v21 == 0_i64) { 21 } else { 23 };
            }
            21 => {
                _pc = 8;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                let _ = (v21, 8317145149216812899_i64);
                let _ = ((v32 as i64), 8_i64);
                let _ = (((v32 as i64).wrapping_add(1_i64)), v21);
                v33 = 8_i64;
                let _ = ((v36 as i64), v18);
                let _ = (((v36 as i64).wrapping_add(1_i64)), v19);
                v37 = v20;
                v35 = (((((v35 as i64) >> 8) << 8) | ((5_i64 as u8) as i64)));
                let _ = sub_9e05c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if ((((v34.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 24 } else { 25 };
            }
            24 => {
                let _ = sub_9e0100(&[0_i64]);
                _pc = 25;
            }
            25 => {
                _pc = 36;
            }
            26 => {
                _pc = if (v18 != 0_i64) { 27 } else { 28 };
            }
            27 => {
                let _ = ((v36 as i64), 0_i64);
                let _ = (((v36 as i64).wrapping_add(1_i64)), v18);
                v37 = v19;
                v39 = 0_i64;
                v40 = v18;
                v41 = v19;
                v28 = 1_i64;
                _pc = 29;
            }
            28 => {
                v28 = 0_i64;
                _pc = 29;
            }
            29 => {
                v35 = v28;
                v38 = v28;
                v42 = 0_i64;
                _pc = 30;
            }
            30 => {
                _pc = if true { 31 } else { 35 };
            }
            31 => {
                let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = a3; ({ let _ = a4; ({ let _ = a5; ({ let _ = a6; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = ({ let _ = (0_i64, [((v32 as i64).wrapping_add(1_i64))]); 0_i64 }); 0_i64 }) }) }) }) }) }) }) }) });
                _pc = if ((v34.wrapping_add(0_i64)) == 0_i64) { 32 } else { 34 };
            }
            32 => {
                _pc = 35;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                let _ = sub_9e0420(&[0_i64]);
                _pc = 30;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = if (v47 == 1_i64) { 38 } else { 56 };
            }
            38 => {
                v22 = (v47.wrapping_add(8_i64));
                v23 = (v47.wrapping_add(16_i64));
                v24 = (v47.wrapping_add(24_i64));
                _pc = if (v24 != 0_i64) { 39 } else { 45 };
            }
            39 => {
                v25 = malloc(&[0_i64]);
                _pc = if (v25 == 0_i64) { 40 } else { 42 };
            }
            40 => {
                _pc = 9;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                let _ = (v25, 8820701670644348259_i64);
                let _ = ((v25.wrapping_add(8_i64)), 101_i64);
                let _ = ((v32 as i64), 9_i64);
                let _ = (((v32 as i64).wrapping_add(1_i64)), v25);
                v33 = 9_i64;
                let _ = ((v36 as i64), v22);
                let _ = (((v36 as i64).wrapping_add(1_i64)), v23);
                v37 = v24;
                v35 = (((((v35 as i64) >> 8) << 8) | ((5_i64 as u8) as i64)));
                let _ = sub_9e05c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = if ((((v34.wrapping_add(0_i64)) as u8) as i64) != 255_i64) { 43 } else { 44 };
            }
            43 => {
                let _ = sub_9e0100(&[0_i64]);
                _pc = 44;
            }
            44 => {
                _pc = 55;
            }
            45 => {
                _pc = if (v22 != 0_i64) { 46 } else { 47 };
            }
            46 => {
                let _ = ((v36 as i64), 0_i64);
                let _ = (((v36 as i64).wrapping_add(1_i64)), v22);
                v37 = v23;
                v39 = 0_i64;
                v40 = v22;
                v41 = v23;
                v29 = 1_i64;
                _pc = 48;
            }
            47 => {
                v29 = 0_i64;
                _pc = 48;
            }
            48 => {
                v35 = v29;
                v38 = v29;
                v42 = 0_i64;
                _pc = 49;
            }
            49 => {
                _pc = if true { 50 } else { 54 };
            }
            50 => {
                let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = a3; ({ let _ = a4; ({ let _ = a5; ({ let _ = a6; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = ({ let _ = (0_i64, [((v32 as i64).wrapping_add(1_i64))]); 0_i64 }); 0_i64 }) }) }) }) }) }) }) }) });
                _pc = if ((v34.wrapping_add(0_i64)) == 0_i64) { 51 } else { 53 };
            }
            51 => {
                _pc = 54;
            }
            52 => {
                _pc = 53;
            }
            53 => {
                let _ = sub_9e0420(&[0_i64]);
                _pc = 49;
            }
            54 => {
                _pc = 55;
            }
            55 => {
                _pc = 56;
            }
            56 => {
                v37 = v45;
                v36 = ((v44 as i64) as i128);
                v35 = (((((v35 as i64) >> 8) << 8) | ((5_i64 as u8) as i64)));
                let _ = ((v32 as i64), 0_i64);
                let _ = (((v32 as i64).wrapping_add(1_i64)), 1_i64);
                v33 = 0_i64;
                let _ = ((v34.wrapping_add(2_i64)), 1610612768_i64);
                let _ = ((v34.wrapping_add(0_i64)), (v32 as i64));
                let _ = ((v34.wrapping_add(1_i64)), 0_i64);
                _pc = if (sub_17799b0(&[0_i64, 0_i64]) != 0_i64) { 57 } else { 58 };
            }
            57 => {
                let _ = sub_172770(&[0_i64, 0_i64, (0_i64.wrapping_add(7_i64)), 0_i64, 0_i64]);
                _pc = 58;
            }
            58 => {
                v26 = v46;
                let _ = ((v46.wrapping_add(16_i64)), v33);
                let _ = (v26, (v32 as i64));
                return sub_9e0100(&[0_i64]);
            }
            59 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xa4dd90 | source=crates/kr-data/src/settings.rs:? | blocks=75 | chunks=2
#[allow(dead_code)]
struct LocalsA4DD90 {
    a1: i64,
    a2: i64,
    a3: i64,
    i: u64,
    result: i64,
    v10: u64,
    v11: u64,
    v12: u64,
    v13: u64,
    v14: u64,
    v15: u64,
    v16: u64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i128,
    v27: i64,
    v28: i64,
    v29: i64,
    v31: i128,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i128,
    v37: i128,
    v38: i128,
    v4: i64,
    v40: f64,
    v41: u64,
    v42: i128,
    v43: i64,
    v44: i128,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v5: u64,
    v6: i64,
    v7: u64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/2 | addr=0xa4dd90 | source=crates/kr-data/src/settings.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4dd90_part0(l: &mut LocalsA4DD90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19a9b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a0350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e4280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v4 = (l.a2.wrapping_add(8_i64));
            l.v47 = l.a2;
            l.v5 = ((l.a2.wrapping_add(16_i64)) as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) != 1_i64) { 1 } else { 7 });
        }
        1 => {
            l.v6 = sub_1846ab0(&[l.a1, l.a2, l.a3]);
            l.v7 = ((l.v12 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v12 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            let _ = __writefsqword(&[4294967272_i64, (l.v6.wrapping_add(1_i64))]);
            return Some(if ((l.v5 as i64) != 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(11);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = ((l.v42 as i64), 0_i64);
            let _ = (((l.v42 as i64).wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v43.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v43.wrapping_add(5_i64)), l.v6);
            let _ = ((l.v43.wrapping_add(6_i64)), (l.v7 as i64));
            l.v9 = 0_i64;
            l.v10 = (0_i64 as u64);
            l.v11 = (0_i64 as u64);
            return Some(18);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v6 = __readfsqword(&[4294967272_i64]);
            l.v7 = (__readfsqword(&[4294967280_i64]) as u64);
            let _ = __writefsqword(&[4294967272_i64, (l.v6.wrapping_add(1_i64))]);
            return Some(if ((l.v5 as i64) == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(5);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = sub_9e4280(&[(l.v44 as i64), (l.v5 as i64)]);
            l.v8 = (40_i64.wrapping_mul((l.v5 as i64)));
            l.v9 = malloc(&[(40_i64.wrapping_mul((l.v5 as i64)))]);
            return Some(if (l.v9 == 0_i64) { 12 } else { 15 });
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = sub_16c973(&[8_i64, l.v8]);
            return Some(73);
        }
        14 => {
            return Some(15);
        }
        15 => {
            let _ = ((l.v43.wrapping_add(3_i64)), l.v45);
            let _ = ((l.v43.wrapping_add(1_i64)), (l.v44 as i64));
            let _ = ((l.v42 as i64), (l.v5 as i64));
            let _ = (((l.v42 as i64).wrapping_add(1_i64)), l.v9);
            let _ = ((l.v43.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v43.wrapping_add(5_i64)), l.v6);
            let _ = ((l.v43.wrapping_add(6_i64)), (l.v7 as i64));
            l.v10 = ((l.v45.wrapping_add(0_i64)) as u64);
            l.v11 = (((l.v5 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if ((l.v45.wrapping_add(1_i64)) == 0_i64) { 16 } else { 17 });
        }
        16 => {
            l.v11 = (0_i64 as u64);
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v46 = l.a1;
            l.v13 = ((l.v5 as i64) as u64);
            l.v14 = (((l.v5 as i64).wrapping_sub((l.v11 as i64))) as u64);
            l.v41 = ((l.v13 as i64) as u64);
            return Some(if ((l.v14 as i64) > (l.v10 as i64)) { 19 } else { 27 });
        }
        19 => {
            let _ = sub_1a0350(&[(l.v43.wrapping_add(1_i64)), (l.v14 as i64), l.v9, 0_i64]);
            l.v13 = ((l.v42 as i64) as u64);
            l.v15 = ((l.v43.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v14 as i64) <= ((l.v42 as i64).wrapping_sub((l.v43.wrapping_add(0_i64))))) { 20 } else { 26 });
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v16 = ((l.v41 as i64) as u64);
            return Some(if ((l.v41 as i64) != 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(38);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(65);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(31);
        }
        27 => {
            l.v15 = (0_i64 as u64);
            return Some(if ((l.v14 as i64) <= (l.v13 as i64)) { 28 } else { 30 });
        }
        28 => {
            return Some(21);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v32 = 230584300921369395_i64;
            return Some(if (((l.v43.wrapping_add(4_i64)).wrapping_add((l.v43.wrapping_add(3_i64)))) < 0_i64) { 32 } else { 33 });
        }
        32 => {
            l.v32 = ((l.v43.wrapping_add(4_i64)).wrapping_add((l.v43.wrapping_add(3_i64))));
            return Some(33);
        }
        33 => {
            return Some(if (((l.v32.wrapping_sub((l.v15 as i64))) > (l.v14 as i64)) && (((l.v43.wrapping_add(4_i64)).wrapping_add((l.v43.wrapping_add(3_i64)))) >= (l.v15 as i64))) { 34 } else { 69 });
        }
        34 => {
            let _ = sub_19a9b0(&[(l.v44 as i64), (l.v13 as i64), ((l.v42 as i64).wrapping_add(1_i64)), l.v32, 8_i64, 40_i64]);
            return Some(if ((l.v44 as i64) != 1_i64) { 35 } else { 68 });
        }
        35 => {
            let _ = (((l.v42 as i64).wrapping_add(1_i64)), ((l.v44 as i64).wrapping_add(1_i64)));
            l.v33 = l.v32;
            return Some(36);
        }
        36 => {
            let _ = ((l.v42 as i64), l.v33);
            l.v16 = ((l.v41 as i64) as u64);
            return Some(if ((l.v41 as i64) != 0_i64) { 37 } else { 64 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v17 = (l.v4.wrapping_add(96_i64));
            l.v18 = 0_i64;
            return Some(39);
        }
        39 => {
            l.v8 = l.v17;
            return Some(if (l.v17 != 0_i64) { 40 } else { 45 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xa4dd90 | source=crates/kr-data/src/settings.rs:? | blocks=40..75
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4dd90_part1(l: &mut LocalsA4DD90, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_19a9b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a23330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4e260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v20 = (l.v17.wrapping_sub(1_i64));
            l.v21 = malloc(&[l.v17]);
            return Some(if (l.v21 == 0_i64) { 41 } else { 44 });
        }
        41 => {
            let _ = sub_16c973(&[1_i64, l.v8]);
            return Some(42);
        }
        42 => {
            let _ = sub_16c973(&[8_i64, l.v20]);
            return Some(13);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v19 = l.v21;
            let _ = memcpy(&[l.v21, l.v20, l.v8]);
            l.v16 = ((l.v41 as i64) as u64);
            return Some(46);
        }
        45 => {
            l.v19 = 1_i64;
            return Some(46);
        }
        46 => {
            let _ = ((l.v44 as i64), l.v8);
            let _ = (((l.v44 as i64).wrapping_add(1_i64)), l.v19);
            let _ = ((l.v45.wrapping_add(0_i64)), l.v8);
            let _ = ((l.v45.wrapping_add(1_i64)), l.v18);
            let _ = sub_a23330(&[l.v48, (l.v42 as i64), (l.v44 as i64), 0_i64]);
            l.v17 = (l.v17 as i64).wrapping_add(63_i64);
            return Some(if ((l.v16 as i64) != l.v18) { 39 } else { 47 });
        }
        47 => {
            let _ = qmemcpy(&[l.v45, l.v43, 56_i64]);
            l.v44 = ((l.v42 as i64) as i128);
            l.v22 = ((l.v16 as i64) as u64);
            l.v20 = (32_i64.wrapping_mul((l.v16 as i64)));
            l.v23 = malloc(&[l.v20]);
            return Some(if (l.v23 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(42);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v24 = l.v23;
            l.v25 = (l.v4.wrapping_add(320_i64));
            l.v8 = l.v23;
            return Some(51);
        }
        51 => {
            let _ = sub_a39540(&[(l.v42 as i64), l.v25]);
            l.v26 = ((l.v42 as i64) as i128);
            let _ = ((l.v8.wrapping_add(16_i64)), l.v43);
            let _ = (l.v8, (l.v26 as i64));
            l.v8 = (l.v8 as i64).wrapping_add(32_i64);
            l.v25 = (l.v25 as i64).wrapping_add(504_i64);
            l.v22 = (l.v22 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v22 as i64) != 0_i64) { 51 } else { 52 });
        }
        52 => {
            l.v27 = malloc(&[l.v20]);
            return Some(if (l.v27 == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(42);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v28 = l.v27;
            l.v29 = 0_i64;
            l.i = ((l.v41 as i64) as u64);
            return Some(56);
        }
        56 => {
            return Some(if ((l.i as i64) != 0_i64) { 57 } else { 62 });
        }
        57 => {
            return Some(if (l.v20 == l.v29) { 59 } else { 61 });
        }
        58 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as u64;
            return Some(56);
        }
        59 => {
            return Some(62);
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = sub_a39540(&[(l.v42 as i64), (l.v29.wrapping_add(l.v24))]);
            l.v31 = ((l.v42 as i64) as i128);
            let _ = ((l.v29.wrapping_add((l.v28.wrapping_add(16_i64)))), l.v43);
            let _ = ((l.v29.wrapping_add(l.v28)), (l.v31 as i64));
            l.v29 = (l.v29 as i64).wrapping_add(32_i64);
            return Some(56);
        }
        62 => {
            l.v16 = ((l.v41 as i64) as u64);
            return Some(66);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            let _ = qmemcpy(&[l.v45, l.v43, 56_i64]);
            l.v44 = ((l.v42 as i64) as i128);
            l.v24 = 8_i64;
            l.v28 = 8_i64;
            return Some(66);
        }
        66 => {
            l.v34 = l.v47;
            l.v35 = l.v46;
            let _ = ((l.v46.wrapping_add(16_i64)), (l.v47.wrapping_add(16_i64)));
            let _ = (l.v35, l.v34);
            l.v36 = (l.v45 as i128);
            l.v37 = ((l.v45.wrapping_add(2_i64)) as i128);
            l.v38 = ((l.v45.wrapping_add(4_i64)) as i128);
            let _ = ((l.v35.wrapping_add(24_i64)), (l.v44 as i64));
            let _ = ((l.v35.wrapping_add(40_i64)), (l.v36 as i64));
            let _ = ((l.v35.wrapping_add(56_i64)), (l.v37 as i64));
            let _ = ((l.v35.wrapping_add(72_i64)), (l.v38 as i64));
            l.result = (l.v45.wrapping_add(6_i64));
            let _ = ((l.v35.wrapping_add(88_i64)), (l.v45.wrapping_add(6_i64)));
            let _ = ((l.v35.wrapping_add(96_i64)), (l.v16 as i64));
            let _ = ((l.v35.wrapping_add(104_i64)), l.v24);
            let _ = ((l.v35.wrapping_add(112_i64)), (l.v16 as i64));
            let _ = ((l.v35.wrapping_add(120_i64)), (l.v16 as i64));
            let _ = ((l.v35.wrapping_add(128_i64)), l.v28);
            let _ = ((l.v35.wrapping_add(136_i64)), (l.v16 as i64));
            l._ret = l.result;
            return None;
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v33 = ((l.v14 as i64).wrapping_add((l.v15 as i64)));
            let _ = sub_19a9b0(&[(l.v44 as i64), (l.v13 as i64), ((l.v42 as i64).wrapping_add(1_i64)), l.v33, 8_i64, 40_i64]);
            return Some(if ((l.v44 as i64) != 1_i64) { 70 } else { 72 });
        }
        70 => {
            let _ = (((l.v42 as i64).wrapping_add(1_i64)), ((l.v44 as i64).wrapping_add(1_i64)));
            return Some(36);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v40 = (sub_16c973(&[((l.v44 as i64).wrapping_add(1_i64)), (l.v45.wrapping_add(0_i64))]) as f64);
            l._ret = sub_a4e260(&[(l.v40 as i64)]);
            return None;
        }
        74 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa4dd90 | size=1227B | source=crates/kr-data/src/settings.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a4dd90(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = LocalsA4DD90 {
        a1,
        a2,
        a3,
        i: 0_u64,
        result: 0_i64,
        v10: 0_u64,
        v11: 0_u64,
        v12: 0_u64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i128,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v31: 0_i128,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i128,
        v4: 0_i64,
        v40: 0.0_f64,
        v41: 0_u64,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v5: 0_u64,
        v6: 0_i64,
        v7: 0_u64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a4dd90_part0(&mut l, _pc),
            1 => sub_a4dd90_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xa4e260 | size=742B | source=crates/kr-data/src/settings.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a4e260(mut a1: i64, mut a2: i32, mut a3: i8) -> i64 {
    let mut result: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i8 = 0_i8;
    let mut v12: i64 = 0_i64;
    let mut v13: i8 = 0_i8;
    let mut v14: i64 = 0_i64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: i8 = 0_i8;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v4: u64 = 0_u64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a2e550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4e550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4e900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
                _pc = if ((a2 as i64) == 0_i64) { 1 } else { 21 };
            }
            1 => {
                result = 0_i64;
                _pc = if (0_i64 != 0_i64) { 2 } else { 6 };
            }
            2 => {
                let _ = (0_i64, 0_i64);
                let _ = ((src.wrapping_add(0_i64)), 0_i64);
                v12 = a1;
                v13 = ((a3 as i64) as i8);
                result = sub_225270(&[0_i64, 1_i64, src, 0_i64, 0_i64]);
                a1 = v12;
                a3 = ((v13 as i64) as i8);
                v4 = (0_i64 as u64);
                _pc = if (0_i64 == 0_i64) { 3 } else { 5 };
            }
            3 => {
                _pc = 41;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = 10;
            }
            6 => {
                v4 = (0_i64 as u64);
                _pc = if (0_i64 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 41;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                v17 = a1;
                v16 = ((a3 as i64) as i8);
                v20 = 0_i64;
                v18 = (504_i64.wrapping_mul((v4 as i64)));
                result = malloc(&[(504_i64.wrapping_mul((v4 as i64)))]);
                _pc = if (result != 0_i64) { 11 } else { 18 };
            }
            11 => {
                v5 = result;
                v8 = 0_i64;
                v9 = 0_i64;
                _pc = 12;
            }
            12 => {
                _pc = if (v18 == v8) { 13 } else { 15 };
            }
            13 => {
                _pc = 16;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v9 = (v9 as i64).wrapping_add(1_i64) as i64;
                let _ = sub_a4e900(&[src, (v20.wrapping_add(v8))]);
                result = memcpy(&[(v5.wrapping_add(v8)), src, 504_i64]);
                v8 = (v8 as i64).wrapping_add(504_i64);
                _pc = if ((v4 as i64) != v9) { 12 } else { 16 };
            }
            16 => {
                _pc = 31;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v15 = (sub_16c973(&[8_i64, v18]) as f64);
                return sub_a4e550(&[(v15 as i64)]);
            }
            20 => {
                _pc = 21;
            }
            21 => {
                result = 0_i64;
                _pc = if (0_i64 != 0_i64) { 22 } else { 36 };
            }
            22 => {
                let _ = (0_i64, 0_i64);
                let _ = ((src.wrapping_add(0_i64)), 0_i64);
                v10 = a1;
                v11 = ((a3 as i64) as i8);
                result = sub_225270(&[0_i64, 1_i64, src, 0_i64, 0_i64]);
                a1 = v10;
                a3 = ((v11 as i64) as i8);
                v4 = (0_i64 as u64);
                _pc = if (0_i64 != 0_i64) { 23 } else { 35 };
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v17 = a1;
                v16 = ((a3 as i64) as i8);
                v20 = 0_i64;
                v18 = (504_i64.wrapping_mul((v4 as i64)));
                result = malloc(&[(504_i64.wrapping_mul((v4 as i64)))]);
                _pc = if (result != 0_i64) { 25 } else { 33 };
            }
            25 => {
                v5 = result;
                v6 = 0_i64;
                v7 = 0_i64;
                _pc = 26;
            }
            26 => {
                _pc = if (v18 == v6) { 27 } else { 29 };
            }
            27 => {
                _pc = 30;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v7 = (v7 as i64).wrapping_add(1_i64) as i64;
                let _ = sub_a4e900(&[src, (v20.wrapping_add(v6))]);
                result = memcpy(&[(v5.wrapping_add(v6)), src, 504_i64]);
                v6 = (v6 as i64).wrapping_add(504_i64);
                _pc = if ((v4 as i64) != v7) { 26 } else { 30 };
            }
            30 => {
                _pc = 31;
            }
            31 => {
                a3 = ((v16 as i64) as i8);
                a1 = v17;
                _pc = 42;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                _pc = 19;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 40;
            }
            36 => {
                v4 = (0_i64 as u64);
                _pc = if (0_i64 != 0_i64) { 37 } else { 39 };
            }
            37 => {
                _pc = 24;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                v5 = 8_i64;
                v4 = (0_i64 as u64);
                _pc = 42;
            }
            42 => {
                let _ = (a1, (v4 as i64));
                let _ = ((a1.wrapping_add(1_i64)), v5);
                let _ = ((a1.wrapping_add(2_i64)), (v4 as i64));
                _pc = if ((a3 as i64) != 0_i64) { 43 } else { 54 };
            }
            43 => {
                _pc = if (0_i64 != 0_i64) { 44 } else { 45 };
            }
            44 => {
                let _ = (0_i64, 0_i64);
                let _ = ((src.wrapping_add(0_i64)), 0_i64);
                let _ = sub_225270(&[0_i64, 1_i64, src, 0_i64, 0_i64]);
                _pc = 45;
            }
            45 => {
                result = 0_i64;
                _pc = if (0_i64 < (v4 as i64)) { 46 } else { 47 };
            }
            46 => {
                v4 = (0_i64 as u64);
                _pc = 47;
            }
            47 => {
                _pc = if ((v4 as i64) != 0_i64) { 48 } else { 53 };
            }
            48 => {
                v14 = (0_i64.wrapping_add(88_i64));
                _pc = 49;
            }
            49 => {
                _pc = if ((v14.wrapping_sub(8_i64)) == 1_i64) { 50 } else { 51 };
            }
            50 => {
                result = sub_a2e550(&[v5, v14]);
                _pc = 51;
            }
            51 => {
                v5 = (v5 as i64).wrapping_add(504_i64);
                v14 = (v14 as i64).wrapping_add(568_i64);
                v4 = (v4 as i64).wrapping_sub(1_i64) as u64;
                _pc = if ((v4 as i64) != 0_i64) { 49 } else { 52 };
            }
            52 => {
                _pc = 53;
            }
            53 => {
                _pc = 54;
            }
            54 => {
                return result;
            }
            55 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0xa4e550 | source=crates/kr-data/src/settings.rs:? | blocks=100 | chunks=3
#[allow(dead_code)]
struct LocalsA4E550 {
    a1: i64,
    i: i64,
    v10: i8,
    v11: i8,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: u8,
    v20: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v3: bool,
    v4: i8,
    v5: i8,
    v6: u8,
    v7: i8,
    v8: i8,
    v9: u8,
}

// split-helper 1/3 | addr=0xa4e550 | source=crates/kr-data/src/settings.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4e550_part0(l: &mut LocalsA4E550, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a1.wrapping_add(80_i64)) != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = free(&[(l.a1.wrapping_add(88_i64))]);
            return Some(2);
        }
        2 => {
            return Some(if ((l.a1.wrapping_add(104_i64)) != 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = free(&[(l.a1.wrapping_add(112_i64))]);
            return Some(4);
        }
        4 => {
            return Some(if ((l.a1.wrapping_add(176_i64)) > 0_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = free(&[(l.a1.wrapping_add(184_i64))]);
            return Some(6);
        }
        6 => {
            return Some(if ((l.a1.wrapping_add(128_i64)) != 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = free(&[(l.a1.wrapping_add(136_i64))]);
            return Some(8);
        }
        8 => {
            l.v2 = ((l.a1.wrapping_add(320_i64)) as u8);
            l.v3 = ((if ((l.v2 as i64) < 6_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v4 = (((l.v2 as i64).wrapping_sub(6_i64)) as i8);
            l.v5 = (4_i64 as i8);
            return Some(if (!((l.v3 as i64) != 0_i64)) { 9 } else { 10 });
        }
        9 => {
            l.v5 = ((l.v4 as i64) as i8);
            return Some(10);
        }
        10 => {
            return Some(if ((l.v5 as i64) >= 3_i64) { 11 } else { 17 });
        }
        11 => {
            return Some(if ((l.v5 as i64) == 3_i64) { 12 } else { 15 });
        }
        12 => {
            return Some(if ((l.a1.wrapping_add(328_i64)) != 0_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = free(&[(l.a1.wrapping_add(336_i64))]);
            return Some(14);
        }
        14 => {
            return Some(16);
        }
        15 => {
            let _ = sub_9e0100(&[(l.a1.wrapping_add(320_i64))]);
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if ((l.a1.wrapping_add(200_i64)) > 0_i64) { 18 } else { 19 });
        }
        18 => {
            let _ = free(&[(l.a1.wrapping_add(208_i64))]);
            return Some(19);
        }
        19 => {
            return Some(if ((l.a1.wrapping_add(224_i64)) > 0_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = free(&[(l.a1.wrapping_add(232_i64))]);
            return Some(21);
        }
        21 => {
            l.v6 = ((l.a1.wrapping_add(352_i64)) as u8);
            return Some(if ((l.v6 as i64) != 255_i64) { 22 } else { 32 });
        }
        22 => {
            l.v3 = ((if ((l.v6 as i64) < 6_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v7 = (((l.v6 as i64).wrapping_sub(6_i64)) as i8);
            l.v8 = (4_i64 as i8);
            return Some(if (!((l.v3 as i64) != 0_i64)) { 23 } else { 24 });
        }
        23 => {
            l.v8 = ((l.v7 as i64) as i8);
            return Some(24);
        }
        24 => {
            return Some(if ((l.v8 as i64) >= 3_i64) { 25 } else { 31 });
        }
        25 => {
            return Some(if ((l.v8 as i64) == 3_i64) { 26 } else { 29 });
        }
        26 => {
            return Some(if ((l.a1.wrapping_add(360_i64)) != 0_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = free(&[(l.a1.wrapping_add(368_i64))]);
            return Some(28);
        }
        28 => {
            return Some(30);
        }
        29 => {
            let _ = sub_9e0100(&[(l.a1.wrapping_add(352_i64))]);
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v9 = ((l.a1.wrapping_add(384_i64)) as u8);
            return Some(if ((l.v9 as i64) != 255_i64) { 33 } else { 43 });
        }
        33 => {
            l.v3 = ((if ((l.v9 as i64) < 6_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v10 = (((l.v9 as i64).wrapping_sub(6_i64)) as i8);
            l.v11 = (4_i64 as i8);
            return Some(if (!((l.v3 as i64) != 0_i64)) { 34 } else { 35 });
        }
        34 => {
            l.v11 = ((l.v10 as i64) as i8);
            return Some(35);
        }
        35 => {
            return Some(if ((l.v11 as i64) >= 3_i64) { 36 } else { 42 });
        }
        36 => {
            return Some(if ((l.v11 as i64) == 3_i64) { 37 } else { 40 });
        }
        37 => {
            return Some(if ((l.a1.wrapping_add(392_i64)) != 0_i64) { 38 } else { 39 });
        }
        38 => {
            let _ = free(&[(l.a1.wrapping_add(400_i64))]);
            return Some(39);
        }
        39 => {
            return Some(41);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xa4e550 | source=crates/kr-data/src/settings.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4e550_part1(l: &mut LocalsA4E550, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15c07f9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_9e0100(&[(l.a1.wrapping_add(384_i64))]);
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v12 = (l.a1.wrapping_add(248_i64));
            return Some(if (l.v12 != -1_i64) { 44 } else { 55 });
        }
        44 => {
            l.v13 = (l.a1.wrapping_add(256_i64));
            l.v14 = (l.a1.wrapping_add(264_i64));
            return Some(if (l.v14 != 0_i64) { 45 } else { 52 });
        }
        45 => {
            l.v15 = (l.v13.wrapping_add(5_i64));
            return Some(46);
        }
        46 => {
            return Some(if ((l.v15.wrapping_sub(5_i64)) != 0_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = free(&[(l.v15.wrapping_sub(4_i64))]);
            return Some(48);
        }
        48 => {
            l.v16 = (l.v15.wrapping_sub(2_i64));
            return Some(if (((l.v16 == 0_i64) || (l.v16 != 1_i64)) && ((l.v15.wrapping_sub(1_i64)) != 0_i64)) { 49 } else { 50 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v15 = (l.v15 as i64).wrapping_add(7_i64);
            l.v14 = (l.v14 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v14 != 0_i64) { 46 } else { 51 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if (l.v12 != 0_i64) { 53 } else { 54 });
        }
        53 => {
            let _ = free(&[l.v13]);
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v17 = (l.a1.wrapping_add(48_i64));
            return Some(if ((l.v17 != -1_i64) && (((l.v17 == 0_i64) || (l.v17 != 1_i64)) && ((l.a1.wrapping_add(56_i64)) != 0_i64))) { 56 } else { 57 });
        }
        56 => {
            let _ = free(&[(l.a1.wrapping_add(64_i64))]);
            return Some(57);
        }
        57 => {
            return Some(if ((l.a1.wrapping_add(272_i64)) > 0_i64) { 58 } else { 59 });
        }
        58 => {
            let _ = free(&[(l.a1.wrapping_add(280_i64))]);
            return Some(59);
        }
        59 => {
            l.v18 = (l.a1.wrapping_add(416_i64));
            return Some(if (l.v18 != 0_i64) { 60 } else { 89 });
        }
        60 => {
            return Some(if (_InterlockedDecrement64(&[l.v18]) == 0_i64) { 61 } else { 62 });
        }
        61 => {
            let _ = sub_15c07f9(&[l.v18]);
            return Some(62);
        }
        62 => {
            l.v19 = (l.a1.wrapping_add(456_i64));
            l.v20 = (l.a1.wrapping_add(464_i64));
            return Some(if (l.v20 != 0_i64) { 63 } else { 82 });
        }
        63 => {
            l.i = 0_i64;
            return Some(64);
        }
        64 => {
            return Some(if (l.i != l.v20) { 65 } else { 81 });
        }
        65 => {
            l.v22 = (l.v19.wrapping_add(l.i));
            return Some(if (l.v22 != 0_i64) { 67 } else { 68 });
        }
        66 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(64);
        }
        67 => {
            let _ = free(&[(l.v22.wrapping_add(1_i64))]);
            return Some(68);
        }
        68 => {
            return Some(if ((l.v22.wrapping_add(3_i64)) != 0_i64) { 69 } else { 70 });
        }
        69 => {
            let _ = free(&[(l.v22.wrapping_add(4_i64))]);
            return Some(70);
        }
        70 => {
            return Some(if ((l.v22.wrapping_add(6_i64)) != 0_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = free(&[(l.v22.wrapping_add(7_i64))]);
            return Some(72);
        }
        72 => {
            return Some(if ((l.v22.wrapping_add(10_i64)) != 0_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = free(&[(l.v22.wrapping_add(11_i64))]);
            return Some(74);
        }
        74 => {
            return Some(if ((l.v22.wrapping_add(15_i64)) != 0_i64) { 75 } else { 76 });
        }
        75 => {
            let _ = free(&[(l.v22.wrapping_add(16_i64))]);
            return Some(76);
        }
        76 => {
            return Some(if ((l.v22.wrapping_add(18_i64)) != 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = free(&[(l.v22.wrapping_add(19_i64))]);
            return Some(78);
        }
        78 => {
            return Some(if ((l.v22.wrapping_add(22_i64)) != 0_i64) { 79 } else { 80 });
        }
        79 => {
            let _ = free(&[(l.v22.wrapping_add(23_i64))]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xa4e550 | source=crates/kr-data/src/settings.rs:? | blocks=80..100
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4e550_part2(l: &mut LocalsA4E550, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = free(&[l.v22]);
            return Some(64);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if ((l.a1.wrapping_add(448_i64)) != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = free(&[l.v19]);
            return Some(84);
        }
        84 => {
            l.v23 = (l.a1.wrapping_add(424_i64));
            l.v24 = (l.a1.wrapping_add(432_i64));
            return Some(if (l.v24 != 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = (l.a1.wrapping_add(424_i64));
            return Some(86);
        }
        86 => {
            return Some(if ((l.v24.wrapping_add(8_i64)) != 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = free(&[l.v23]);
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(if (((l.a1.wrapping_add(296_i64)) >= -9223372036854775790_i64) && ((l.a1.wrapping_add(296_i64)) != 0_i64)) { 90 } else { 91 });
        }
        90 => {
            let _ = free(&[(l.a1.wrapping_add(304_i64))]);
            return Some(91);
        }
        91 => {
            l.v25 = (l.a1.wrapping_add(160_i64));
            l.v26 = (l.a1.wrapping_add(168_i64));
            return Some(if (l.v26 != 0_i64) { 92 } else { 97 });
        }
        92 => {
            l.v27 = (l.v25.wrapping_add(1_i64));
            return Some(93);
        }
        93 => {
            return Some(if ((l.v27.wrapping_sub(1_i64)) != 0_i64) { 94 } else { 95 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v27 = (l.v27 as i64).wrapping_add(3_i64);
            l.v26 = (l.v26 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v26 != 0_i64) { 93 } else { 96 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(if ((l.a1.wrapping_add(152_i64)) != 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = free(&[l.v25]);
            return Some(99);
        }
        99 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa4e550 | size=938B | source=crates/kr-data/src/settings.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a4e550(mut a1: i64) {
    let mut l = LocalsA4E550 {
        a1,
        i: 0_i64,
        v10: 0_i8,
        v11: 0_i8,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_u8,
        v20: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v3: false,
        v4: 0_i8,
        v5: 0_i8,
        v6: 0_u8,
        v7: 0_i8,
        v8: 0_i8,
        v9: 0_u8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a4e550_part0(&mut l, _pc),
            1 => sub_a4e550_part1(&mut l, _pc),
            2 => sub_a4e550_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0xa4e900 | source=crates/kr-data/src/settings.rs:? | blocks=223 | chunks=6
#[allow(dead_code)]
struct LocalsA4E900 {
    a1: i64,
    a2: i64,
    dest: u64,
    desta: i32,
    destb: i64,
    result: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: u64,
    v110: i64,
    v111: i64,
    v112: u64,
    v113: u64,
    v114: u64,
    v115: u64,
    v116: u64,
    v117: u64,
    v118: u64,
    v119: u64,
    v12: i64,
    v120: i64,
    v121: i64,
    v123: i32,
    v124: i8,
    v125: i64,
    v126: i8,
    v127: i64,
    v128: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: u64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: u64,
    v3: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: u64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: u64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: u64,
    v57: u64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i8,
    v68: i8,
    v69: i8,
    v7: i64,
    v70: i8,
    v71: i8,
    v72: i8,
    v73: i8,
    v74: i8,
    v75: i8,
    v76: i8,
    v77: i8,
    v78: i64,
    v79: u64,
    v8: i64,
    v80: i64,
    v81: i8,
    v85: u64,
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
    v95: u64,
    v96: i64,
    v97: i64,
    v98: u64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/6 | addr=0xa4e900 | source=crates/kr-data/src/settings.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4e900_part0(l: &mut LocalsA4E900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4f6d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = l.a2;
            l.v4 = ((l.a2.wrapping_add(96_i64)) as u64);
            l.v5 = 1_i64;
            l.v6 = 1_i64;
            return Some(if ((l.v4 as i64) != 0_i64) { 1 } else { 5 });
        }
        1 => {
            l.v7 = (l.a2.wrapping_add(88_i64));
            l.v8 = malloc(&[(l.a2.wrapping_add(96_i64))]);
            return Some(if (l.v8 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(18);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v9 = l.v7;
            l.v10 = l.v8;
            let _ = memcpy(&[l.v8, l.v9, (l.v4 as i64)]);
            l.v6 = l.v10;
            l.v5 = 1_i64;
            return Some(5);
        }
        5 => {
            l.v121 = l.v6;
            l.v11 = ((l.v3.wrapping_add(120_i64)) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 6 } else { 10 });
        }
        6 => {
            l.v12 = (l.v3.wrapping_add(112_i64));
            l.v13 = malloc(&[(l.v3.wrapping_add(120_i64))]);
            return Some(if (l.v13 == 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(204);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v14 = l.v12;
            l.v15 = l.v13;
            let _ = memcpy(&[l.v13, l.v14, (l.v11 as i64)]);
            l.v5 = l.v15;
            return Some(10);
        }
        10 => {
            return Some(if ((l.v3.wrapping_add(176_i64)) == -1_i64) { 11 } else { 12 });
        }
        11 => {
            l.v16 = (-1_i64 as u64);
            return Some(23);
        }
        12 => {
            l.v16 = ((l.v3.wrapping_add(192_i64)) as u64);
            return Some(if ((l.v16 as i64) != 0_i64) { 13 } else { 22 });
        }
        13 => {
            l.v2 = ((l.v11 as i64) as u64);
            l.v17 = l.v5;
            l.v18 = (l.v3.wrapping_add(184_i64));
            l.v19 = malloc(&[(l.v3.wrapping_add(192_i64))]);
            return Some(if (l.v19 != 0_i64) { 14 } else { 16 });
        }
        14 => {
            l.v102 = l.v19;
            let _ = memcpy(&[l.v19, l.v18, (l.v16 as i64)]);
            l.v5 = l.v17;
            l.v11 = ((l.v2 as i64) as u64);
            return Some(24);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            let _ = sub_16c973(&[1_i64, (l.v16 as i64)]);
            return Some(18);
        }
        18 => {
            let _ = sub_16c973(&[1_i64, (l.v4 as i64)]);
            return Some(19);
        }
        19 => {
            let _ = sub_16c973(&[8_i64, l.v94]);
            return Some(20);
        }
        20 => {
            let _ = sub_16c973(&[8_i64, l.v89]);
            l._ret = sub_a4f6d0(&[l.v65, l.v66, l.v64]);
            return None;
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v102 = 1_i64;
            l.v16 = (0_i64 as u64);
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v118 = ((l.v16 as i64) as u64);
            l.v119 = ((l.v11 as i64) as u64);
            l.v120 = l.v5;
            l.v11 = ((l.v3.wrapping_add(144_i64)) as u64);
            l.v117 = ((l.v11 as i64) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 25 } else { 29 });
        }
        25 => {
            l.v20 = (l.v3.wrapping_add(136_i64));
            l.v21 = malloc(&[(l.v11 as i64)]);
            return Some(if (l.v21 == 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(204);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v107 = l.v21;
            let _ = memcpy(&[l.v21, l.v20, (l.v11 as i64)]);
            return Some(30);
        }
        29 => {
            l.v107 = 1_i64;
            return Some(30);
        }
        30 => {
            let _ = sub_a39540(&[l.v128, (l.v3.wrapping_add(320_i64))]);
            return Some(if ((l.v3.wrapping_add(200_i64)) == -1_i64) { 31 } else { 35 });
        }
        31 => {
            l.v11 = (-1_i64 as u64);
            return Some(if (l.v3 == 1_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(41);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(56);
        }
        35 => {
            l.v11 = ((l.v3.wrapping_add(216_i64)) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 36 } else { 51 });
        }
        36 => {
            l.v22 = (l.v3.wrapping_add(208_i64));
            l.v23 = malloc(&[(l.v3.wrapping_add(216_i64))]);
            return Some(if (l.v23 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(204);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v101 = l.v23;
            let _ = memcpy(&[l.v23, l.v22, (l.v11 as i64)]);
            return Some(if (l.v3 == 1_i64) { 40 } else { 50 });
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xa4e900 | source=crates/kr-data/src/settings.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4e900_part1(l: &mut LocalsA4E900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v110 = (l.v3.wrapping_add(8_i64));
            l.v106 = 1_i64;
            return Some(if ((l.v3.wrapping_add(16_i64)) != 1_i64) { 42 } else { 44 });
        }
        42 => {
            return Some(60);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v109 = (l.v3.wrapping_add(24_i64));
            l.v105 = 1_i64;
            return Some(if ((l.v3.wrapping_add(32_i64)) != 1_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(62);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(65);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(55);
        }
        51 => {
            l.v101 = 1_i64;
            l.v11 = (0_i64 as u64);
            return Some(if (l.v3 == 1_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(41);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v106 = 0_i64;
            return Some(if ((l.v3.wrapping_add(16_i64)) == 1_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(45);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v105 = 0_i64;
            return Some(if ((l.v3.wrapping_add(32_i64)) != 1_i64) { 61 } else { 64 });
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v104 = 0_i64;
            return Some(66);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v108 = (l.v3.wrapping_add(40_i64));
            l.v104 = 1_i64;
            return Some(66);
        }
        66 => {
            l.v76 = ((l.v3.wrapping_add(498_i64)) as i8);
            l.v77 = ((l.v3.wrapping_add(480_i64)) as i8);
            l.v116 = ((l.v11 as i64) as u64);
            return Some(if ((l.v3.wrapping_add(224_i64)) == -1_i64) { 67 } else { 68 });
        }
        67 => {
            l.v11 = (-1_i64 as u64);
            return Some(75);
        }
        68 => {
            l.v11 = ((l.v3.wrapping_add(240_i64)) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 69 } else { 73 });
        }
        69 => {
            l.v24 = (l.v3.wrapping_add(232_i64));
            l.v25 = malloc(&[(l.v3.wrapping_add(240_i64))]);
            return Some(if (l.v25 == 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(204);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v100 = l.v25;
            let _ = memcpy(&[l.v25, l.v24, (l.v11 as i64)]);
            return Some(74);
        }
        73 => {
            l.v100 = 1_i64;
            l.v11 = (0_i64 as u64);
            return Some(74);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v115 = ((l.v11 as i64) as u64);
            l.v75 = ((l.v3.wrapping_add(481_i64)) as i8);
            l.v68 = (-1_i64 as i8);
            l.v67 = (-1_i64 as i8);
            return Some(if ((l.v3.wrapping_add(352_i64)) != 255_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = sub_a39540(&[(l.v124 as i64), (l.v3.wrapping_add(352_i64))]);
            l.v67 = ((l.v124 as i64) as i8);
            return Some(77);
        }
        77 => {
            return Some(if ((l.v3.wrapping_add(384_i64)) != 255_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = sub_a39540(&[(l.v126 as i64), (l.v3.wrapping_add(384_i64))]);
            l.v68 = ((l.v126 as i64) as i8);
            return Some(79);
        }
        79 => {
            l.v79 = ((l.v4 as i64) as u64);
            l.v96 = l.v3;
            l.v74 = ((l.v3.wrapping_add(497_i64)) as i8);
            l.v73 = ((l.v3.wrapping_add(482_i64)) as i8);
            return Some(if ((l.v3.wrapping_add(248_i64)) == -1_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0xa4e900 | source=crates/kr-data/src/settings.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4e900_part2(l: &mut LocalsA4E900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v26 = -1_i64;
            return Some(118);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v26 = (l.v3.wrapping_add(264_i64));
            return Some(if (l.v26 == 0_i64) { 83 } else { 85 });
        }
        83 => {
            l.v97 = 0_i64;
            l.v26 = 0_i64;
            return Some(118);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v27 = (l.v3.wrapping_add(256_i64));
            l.v89 = (56_i64.wrapping_mul(l.v26));
            l.v97 = malloc(&[(56_i64.wrapping_mul(l.v26))]);
            return Some(if (l.v97 == 0_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(20);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v30 = (0_i64 as u64);
            l.v31 = l.v27;
            l.v16 = (0_i64 as u64);
            l.v32 = l.v27;
            l.v80 = l.v27;
            l.v90 = l.v26;
            return Some(89);
        }
        89 => {
            return Some(if (l.v89 != (l.v30 as i64)) { 90 } else { 117 });
        }
        90 => {
            l.v2 = ((l.v31.wrapping_add(2_i64)) as u64);
            l.v94 = (l.v2 as i64);
            return Some(if ((l.v2 as i64) != 0_i64) { 91 } else { 105 });
        }
        91 => {
            l.dest = ((l.v16 as i64) as u64);
            l.v33 = ((l.v29 as i64) as u64);
            l.v34 = l.v28;
            l.v35 = l.v31;
            l.v36 = (l.v31.wrapping_add(1_i64));
            l.v37 = malloc(&[(l.v2 as i64)]);
            return Some(if (l.v37 == 0_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(205);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v92 = l.v37;
            let _ = memcpy(&[l.v37, l.v36, (l.v2 as i64)]);
            l.v32 = l.v80;
            l.v28 = l.v34;
            l.v29 = ((l.v33 as i64) as u64);
            l.v16 = ((l.dest as i64) as u64);
            l.v31 = l.v35;
            l.v38 = (l.v35.wrapping_add(3_i64));
            return Some(if (l.v38 == 0_i64) { 95 } else { 104 });
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v11 = ((l.v32.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v30 as i64).wrapping_div(_d) } }).wrapping_add(6_i64)))) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 97 } else { 101 });
        }
        97 => {
            l.v39 = l.v31;
            l.v2 = ((l.v32.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v30 as i64).wrapping_div(_d) } }).wrapping_add(5_i64)))) as u64);
            l.v40 = malloc(&[(l.v32.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v30 as i64).wrapping_div(_d) } }).wrapping_add(6_i64))))]);
            return Some(if (l.v40 == 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(204);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.destb = l.v40;
            let _ = memcpy(&[l.v40, (l.v2 as i64), (l.v11 as i64)]);
            l.v28 = l.destb;
            l.v29 = ((l.v11 as i64) as u64);
            l.v32 = l.v80;
            l.v31 = l.v39;
            return Some(102);
        }
        101 => {
            l.v28 = 1_i64;
            l.v11 = (0_i64 as u64);
            l.v29 = (0_i64 as u64);
            return Some(102);
        }
        102 => {
            return Some(113);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(109);
        }
        105 => {
            l.v92 = 1_i64;
            l.v38 = (l.v31.wrapping_add(3_i64));
            return Some(if (l.v38 == 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(96);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(if (l.v38 != 1_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(96);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v11 = ((l.v32.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v30 as i64).wrapping_div(_d) } }).wrapping_add(4_i64)))) as u64);
            return Some(113);
        }
        113 => {
            l.v31 = (l.v31 as i64).wrapping_add(7_i64);
            l.v16 = (l.v16 as i64).wrapping_add(1_i64) as u64;
            let _ = ((l.v97.wrapping_add((l.v30 as i64))), l.v94);
            let _ = ((l.v97.wrapping_add(((l.v30 as i64).wrapping_add(8_i64)))), l.v92);
            let _ = ((l.v97.wrapping_add(((l.v30 as i64).wrapping_add(16_i64)))), l.v94);
            let _ = ((l.v97.wrapping_add(((l.v30 as i64).wrapping_add(24_i64)))), l.v38);
            let _ = ((l.v97.wrapping_add(((l.v30 as i64).wrapping_add(32_i64)))), (l.v11 as i64));
            let _ = ((l.v97.wrapping_add(((l.v30 as i64).wrapping_add(40_i64)))), l.v28);
            let _ = ((l.v97.wrapping_add(((l.v30 as i64).wrapping_add(48_i64)))), (l.v29 as i64));
            l.v30 = ((l.v30 as i64).wrapping_add(56_i64) as u64);
            l.v26 = l.v90;
            return Some(if (l.v90 == (l.v16 as i64)) { 114 } else { 116 });
        }
        114 => {
            return Some(117);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(89);
        }
        117 => {
            l.v4 = ((l.v79 as i64) as u64);
            l.v3 = l.v96;
            return Some(118);
        }
        118 => {
            l.desta = ((l.v3.wrapping_add(483_i64)) as i32);
            l.v41 = (l.v3.wrapping_add(48_i64));
            return Some(match l.v41 {
                -1_i64 => 120, /* unrecovered variant at 0xa4e900 */
                0_i64 => 122, /* unrecovered variant at 0xa4e900 */
                2_i64 => 123, /* unrecovered variant at 0xa4e900 */
                1_i64 => 219, /* unrecovered variant at 0xa4e900 */
                _ => 221, /* unrecovered default arm at 0xa4e900 */
            });
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xa4e900 | source=crates/kr-data/src/settings.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4e900_part3(l: &mut LocalsA4E900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        120 => {
            return Some(130);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v16 = ((l.v3.wrapping_add(72_i64)) as u64);
            return Some(if ((l.v16 as i64) != 0_i64) { 124 } else { 128 });
        }
        124 => {
            l.v42 = (l.v3.wrapping_add(48_i64));
            l.v43 = (l.v3.wrapping_add(64_i64));
            l.v44 = malloc(&[(l.v3.wrapping_add(72_i64))]);
            return Some(if (l.v44 == 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(17);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v88 = l.v44;
            let _ = memcpy(&[l.v44, l.v43, (l.v16 as i64)]);
            l.v41 = l.v42;
            return Some(129);
        }
        128 => {
            l.v88 = 1_i64;
            return Some(129);
        }
        129 => {
            l.v95 = ((l.v16 as i64) as u64);
            return Some(130);
        }
        130 => {
            l.v81 = ((l.v3.wrapping_add(487_i64)) as i8);
            l.v89 = (((((l.v89 as i64) >> 8) << 8) | (((l.v3.wrapping_add(488_i64)) as u8) as i64)));
            return Some(if ((l.v3.wrapping_add(272_i64)) == -1_i64) { 131 } else { 132 });
        }
        131 => {
            l.v2 = (-1_i64 as u64);
            return Some(139);
        }
        132 => {
            l.v2 = ((l.v3.wrapping_add(288_i64)) as u64);
            return Some(if ((l.v2 as i64) != 0_i64) { 133 } else { 137 });
        }
        133 => {
            l.v45 = ((l.v16 as i64) as u64);
            l.v46 = l.v41;
            l.v47 = (l.v3.wrapping_add(280_i64));
            l.v48 = malloc(&[(l.v3.wrapping_add(288_i64))]);
            return Some(if (l.v48 == 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(205);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v99 = l.v48;
            let _ = memcpy(&[l.v48, l.v47, (l.v2 as i64)]);
            l.v41 = l.v46;
            l.v16 = ((l.v45 as i64) as u64);
            l.v4 = ((l.v79 as i64) as u64);
            return Some(138);
        }
        137 => {
            l.v99 = 1_i64;
            l.v2 = (0_i64 as u64);
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v123 = ((l.v3.wrapping_add(489_i64)) as i32);
            l.v49 = (l.v3.wrapping_add(416_i64));
            l.v114 = ((l.v2 as i64) as u64);
            return Some(if (l.v49 != 0_i64) { 140 } else { 149 });
        }
        140 => {
            return Some(if (_InterlockedIncrement64(&[l.v49]) <= 0_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(206);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v103 = l.v49;
            l.v50 = (l.v3.wrapping_add(416_i64));
            return Some(if (_InterlockedIncrement64(&[l.v50]) <= 0_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(206);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v51 = malloc(&[8_i64]);
            return Some(if (l.v51 == 0_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = sub_16c986(&[8_i64, 8_i64]);
            return Some(148);
        }
        148 => {
            l.v111 = l.v51;
            let _ = (l.v51, l.v50);
            l.v4 = ((l.v79 as i64) as u64);
            return Some(150);
        }
        149 => {
            l.v103 = 0_i64;
            return Some(150);
        }
        150 => {
            l.v2 = (-9223372036854775808_i64 as u64);
            l.v72 = ((l.v3.wrapping_add(493_i64)) as i8);
            l.v71 = ((l.v3.wrapping_add(494_i64)) as i8);
            l.v52 = (18_i64 as u64);
            return Some(if ((l.v3.wrapping_add(296_i64)) < 0_i64) { 151 } else { 152 });
        }
        151 => {
            l.v52 = (((l.v3.wrapping_add(296_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(152);
        }
        152 => {
            l.v70 = ((l.v3.wrapping_add(495_i64)) as i8);
            return Some(match (l.v52 as i64) {
                0_i64 => 154, /* unrecovered variant at 0xa4e900 */
                _ => 217, /* unrecovered default arm at 0xa4e900 */
            });
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(195);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v2 = (-9223372036854775807_i64 as u64);
            return Some(195);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v78 = (l.v3.wrapping_add(304_i64));
            l.v2 = (-9223372036854775806_i64 as u64);
            return Some(195);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0xa4e900 | source=crates/kr-data/src/settings.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4e900_part4(l: &mut LocalsA4E900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v2 = (-9223372036854775805_i64 as u64);
            return Some(195);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v2 = (-9223372036854775804_i64 as u64);
            return Some(195);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v2 = (-9223372036854775803_i64 as u64);
            return Some(195);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v2 = (-9223372036854775802_i64 as u64);
            return Some(195);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v78 = (l.v3.wrapping_add(304_i64));
            l.v2 = (-9223372036854775801_i64 as u64);
            return Some(195);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v78 = (l.v3.wrapping_add(304_i64));
            l.v85 = ((l.v3.wrapping_add(312_i64)) as u64);
            l.v2 = (-9223372036854775800_i64 as u64);
            return Some(195);
        }
        171 => {
            return Some(172);
        }
        172 => {
            let _ = JUMPOUT(&[10809573_i64]);
            return Some(173);
        }
        173 => {
            l.v78 = (l.v3.wrapping_add(304_i64));
            l.v2 = (-9223372036854775798_i64 as u64);
            return Some(195);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v2 = (-9223372036854775797_i64 as u64);
            return Some(195);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v2 = (-9223372036854775796_i64 as u64);
            return Some(195);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v2 = (-9223372036854775795_i64 as u64);
            return Some(195);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v2 = (-9223372036854775794_i64 as u64);
            return Some(195);
        }
        182 => {
            return Some(183);
        }
        183 => {
            let _ = JUMPOUT(&[10809624_i64]);
            return Some(184);
        }
        184 => {
            l.v78 = (l.v3.wrapping_add(304_i64));
            l.v2 = (-9223372036854775792_i64 as u64);
            return Some(195);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v2 = (-9223372036854775791_i64 as u64);
            return Some(195);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v2 = ((l.v3.wrapping_add(312_i64)) as u64);
            return Some(if ((l.v2 as i64) != 0_i64) { 189 } else { 193 });
        }
        189 => {
            l.v87 = l.v41;
            l.v62 = (l.v3.wrapping_add(304_i64));
            l.v63 = malloc(&[(l.v2 as i64)]);
            return Some(if (l.v63 == 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(205);
        }
        191 => {
            return Some(192);
        }
        192 => {
            l.v78 = l.v63;
            let _ = memcpy(&[l.v63, l.v62, (l.v2 as i64)]);
            l.v85 = ((l.v2 as i64) as u64);
            l.v41 = l.v87;
            return Some(194);
        }
        193 => {
            l.v78 = 1_i64;
            l.v85 = (0_i64 as u64);
            l.v2 = (0_i64 as u64);
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v113 = ((l.v2 as i64) as u64);
            l.v69 = ((l.v3.wrapping_add(496_i64)) as i8);
            l.v2 = ((l.v3.wrapping_add(168_i64)) as u64);
            l.v112 = ((l.v2 as i64) as u64);
            return Some(if ((l.v2 as i64) != 0_i64) { 196 } else { 214 });
        }
        196 => {
            l.v98 = ((l.v16 as i64) as u64);
            l.v86 = l.v41;
            l.v91 = l.v26;
            l.v53 = (l.v3.wrapping_add(160_i64));
            l.v94 = (24_i64.wrapping_mul((l.v2 as i64)));
            l.v54 = malloc(&[(24_i64.wrapping_mul((l.v2 as i64)))]);
            return Some(if (l.v54 == 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(19);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v55 = l.v54;
            l.v11 = (0_i64 as u64);
            l.v56 = ((l.v2 as i64) as u64);
            l.v93 = l.v54;
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xa4e900 | source=crates/kr-data/src/settings.rs:? | blocks=200..223
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a4e900_part5(l: &mut LocalsA4E900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        200 => {
            return Some(if (l.v94 != (l.v11 as i64)) { 201 } else { 213 });
        }
        201 => {
            l.v57 = ((l.v53.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v57 as i64) != 0_i64) { 202 } else { 208 });
        }
        202 => {
            l.v58 = (l.v53.wrapping_add(8_i64));
            l.v59 = malloc(&[(l.v53.wrapping_add(16_i64))]);
            return Some(if (l.v59 == 0_i64) { 203 } else { 207 });
        }
        203 => {
            let _ = sub_16c973(&[1_i64, (l.v57 as i64)]);
            return Some(204);
        }
        204 => {
            let _ = sub_16c973(&[1_i64, (l.v11 as i64)]);
            return Some(205);
        }
        205 => {
            let _ = sub_16c973(&[1_i64, (l.v2 as i64)]);
            return Some(206);
        }
        206 => {
            let _ = BUG(&[]);
            return Some(207);
        }
        207 => {
            l.v2 = (l.v59 as u64);
            let _ = memcpy(&[l.v59, l.v58, (l.v57 as i64)]);
            l.v3 = l.v96;
            l.v55 = l.v93;
            return Some(209);
        }
        208 => {
            l.v2 = (1_i64 as u64);
            return Some(209);
        }
        209 => {
            l.v56 = (l.v56 as i64).wrapping_sub(1_i64) as u64;
            l.v53 = (l.v53 as i64).wrapping_add(24_i64);
            let _ = ((l.v55.wrapping_add((l.v11 as i64))), (l.v57 as i64));
            let _ = ((l.v55.wrapping_add(((l.v11 as i64).wrapping_add(8_i64)))), (l.v2 as i64));
            let _ = ((l.v55.wrapping_add(((l.v11 as i64).wrapping_add(16_i64)))), (l.v57 as i64));
            l.v11 = ((l.v11 as i64).wrapping_add(24_i64) as u64);
            return Some(if ((l.v56 as i64) == 0_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(213);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(200);
        }
        213 => {
            l.v4 = ((l.v79 as i64) as u64);
            l.v26 = l.v91;
            l.v41 = l.v86;
            l.v16 = ((l.v98 as i64) as u64);
            return Some(215);
        }
        214 => {
            l.v55 = 8_i64;
            return Some(215);
        }
        215 => {
            l.v60 = (l.v3.wrapping_add(472_i64));
            let _ = ((l.a1.wrapping_add(80_i64)), (l.v4 as i64));
            let _ = ((l.a1.wrapping_add(88_i64)), l.v121);
            let _ = ((l.a1.wrapping_add(96_i64)), (l.v4 as i64));
            let _ = ((l.a1.wrapping_add(104_i64)), (l.v119 as i64));
            let _ = ((l.a1.wrapping_add(112_i64)), l.v120);
            let _ = ((l.a1.wrapping_add(120_i64)), (l.v119 as i64));
            let _ = ((l.a1.wrapping_add(176_i64)), (l.v118 as i64));
            let _ = ((l.a1.wrapping_add(184_i64)), l.v102);
            let _ = ((l.a1.wrapping_add(192_i64)), (l.v118 as i64));
            let _ = ((l.a1.wrapping_add(128_i64)), (l.v117 as i64));
            let _ = ((l.a1.wrapping_add(136_i64)), l.v107);
            let _ = ((l.a1.wrapping_add(144_i64)), (l.v117 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(320_i64)), l.v128, 32_i64]);
            let _ = ((l.a1.wrapping_add(200_i64)), (l.v116 as i64));
            let _ = ((l.a1.wrapping_add(208_i64)), l.v101);
            let _ = ((l.a1.wrapping_add(216_i64)), (l.v116 as i64));
            let _ = ((l.a1.wrapping_add(498_i64)), (l.v76 as i64));
            let _ = (l.a1, l.v106);
            let _ = ((l.a1.wrapping_add(8_i64)), l.v110);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v105);
            let _ = ((l.a1.wrapping_add(24_i64)), l.v109);
            let _ = ((l.a1.wrapping_add(32_i64)), l.v104);
            let _ = ((l.a1.wrapping_add(40_i64)), l.v108);
            let _ = ((l.a1.wrapping_add(480_i64)), (l.v77 as i64));
            let _ = ((l.a1.wrapping_add(224_i64)), (l.v115 as i64));
            let _ = ((l.a1.wrapping_add(232_i64)), l.v100);
            let _ = ((l.a1.wrapping_add(240_i64)), (l.v115 as i64));
            let _ = ((l.a1.wrapping_add(481_i64)), (l.v75 as i64));
            let _ = ((l.a1.wrapping_add(352_i64)), (l.v67 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(353_i64)), l.v125, 31_i64]);
            let _ = ((l.a1.wrapping_add(384_i64)), (l.v68 as i64));
            let _ = qmemcpy(&[(l.a1.wrapping_add(385_i64)), l.v127, 31_i64]);
            let _ = ((l.a1.wrapping_add(497_i64)), (l.v74 as i64));
            let _ = ((l.a1.wrapping_add(482_i64)), (l.v73 as i64));
            let _ = ((l.a1.wrapping_add(248_i64)), l.v26);
            let _ = ((l.a1.wrapping_add(256_i64)), l.v97);
            let _ = ((l.a1.wrapping_add(264_i64)), l.v26);
            let _ = ((l.a1.wrapping_add(483_i64)), (l.desta as i64));
            let _ = ((l.a1.wrapping_add(48_i64)), l.v41);
            let _ = ((l.a1.wrapping_add(56_i64)), (l.v95 as i64));
            let _ = ((l.a1.wrapping_add(64_i64)), l.v88);
            let _ = ((l.a1.wrapping_add(72_i64)), (l.v16 as i64));
            let _ = ((l.a1.wrapping_add(487_i64)), (l.v81 as i64));
            let _ = ((l.a1.wrapping_add(488_i64)), l.v89);
            let _ = ((l.a1.wrapping_add(272_i64)), (l.v114 as i64));
            let _ = ((l.a1.wrapping_add(280_i64)), l.v99);
            let _ = ((l.a1.wrapping_add(288_i64)), (l.v114 as i64));
            let _ = ((l.a1.wrapping_add(489_i64)), (l.v123 as i64));
            let _ = ((l.a1.wrapping_add(416_i64)), l.v103);
            let _ = ((l.a1.wrapping_add(424_i64)), l.v111);
            let _ = ((l.a1.wrapping_add(432_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(440_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(444_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(448_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(456_i64)), 8_i64);
            let _ = ((l.a1.wrapping_add(464_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(493_i64)), (l.v72 as i64));
            let _ = ((l.a1.wrapping_add(494_i64)), (l.v71 as i64));
            let _ = ((l.a1.wrapping_add(495_i64)), (l.v70 as i64));
            let _ = ((l.a1.wrapping_add(296_i64)), (l.v113 as i64));
            let _ = ((l.a1.wrapping_add(304_i64)), l.v78);
            let _ = ((l.a1.wrapping_add(312_i64)), (l.v85 as i64));
            let _ = ((l.a1.wrapping_add(496_i64)), (l.v69 as i64));
            let _ = ((l.a1.wrapping_add(152_i64)), (l.v112 as i64));
            let _ = ((l.a1.wrapping_add(160_i64)), l.v55);
            let _ = ((l.a1.wrapping_add(168_i64)), (l.v112 as i64));
            let _ = ((l.a1.wrapping_add(472_i64)), l.v60);
            l.result = (l.v112 as i64);
            return Some(217);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(221);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v95 = ((l.v3.wrapping_add(56_i64)) as u64);
            return Some(130);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l._ret = l.result;
            return None;
        }
        222 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa4e900 | size=3522B | source=crates/kr-data/src/settings.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a4e900(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = LocalsA4E900 {
        a1,
        a2,
        dest: 0_u64,
        desta: 0_i32,
        destb: 0_i64,
        result: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_u64,
        v114: 0_u64,
        v115: 0_u64,
        v116: 0_u64,
        v117: 0_u64,
        v118: 0_u64,
        v119: 0_u64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v123: 0_i32,
        v124: 0_i8,
        v125: 0_i64,
        v126: 0_i8,
        v127: 0_i64,
        v128: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_u64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u64,
        v3: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_u64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i8,
        v68: 0_i8,
        v69: 0_i8,
        v7: 0_i64,
        v70: 0_i8,
        v71: 0_i8,
        v72: 0_i8,
        v73: 0_i8,
        v74: 0_i8,
        v75: 0_i8,
        v76: 0_i8,
        v77: 0_i8,
        v78: 0_i64,
        v79: 0_u64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i8,
        v85: 0_u64,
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
        v95: 0_u64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a4e900_part0(&mut l, _pc),
            1 => sub_a4e900_part1(&mut l, _pc),
            2 => sub_a4e900_part2(&mut l, _pc),
            3 => sub_a4e900_part3(&mut l, _pc),
            4 => sub_a4e900_part4(&mut l, _pc),
            5 => sub_a4e900_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
