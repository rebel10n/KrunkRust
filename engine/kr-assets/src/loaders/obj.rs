// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/loaders/obj.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x9886b0 | size=585B | source=crates/kr-assets/src/loaders/obj.rs:69
// attributed_module=kr_assets::loaders::obj | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/obj.rs:69 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9886b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut si128: i128 = 0_i128;
    let mut src: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i8 = 0_i8;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v4: u128 = 0_u128;
    let mut v5: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1939b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v4 = (((a2.wrapping_add(5_i64)).wrapping_mul(-6148914691236517205_i64)) as u128);
                v5 = a1;
                v6 = ((a2.wrapping_add(17_i64)) as u64);
                v21 = a2;
                _pc = if ((v6 as i64) == 0_i64) { 1 } else { 6 };
            }
            1 => {
                let _ = ((a1.wrapping_add(0_i64)), -1_i64);
                _pc = 2;
            }
            2 => {
                v19 = ((v21.wrapping_add(146_i64)) as i8);
                _pc = if ((v21.wrapping_add(15_i64)) == 0_i64) { 3 } else { 4 };
            }
            3 => {
                let _ = sub_1939b0(&[(v21.wrapping_add(15_i64)), a2, ((v4 as i64).wrapping_add(1_i64)), a4]);
                _pc = 4;
            }
            4 => {
                v20 = ((v21.wrapping_add(16_i64)) as u64);
                let _ = ((v20 as i64), 0_i64);
                let _ = (((v20 as i64).wrapping_add(8_i64)), 1_i64);
                let _ = (((v20 as i64).wrapping_add(16_i64)), 0_i64);
                // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
                let _ = (((v20 as i64).wrapping_add(32_i64)), 0_i64);
                let _ = (((v20 as i64).wrapping_add(40_i64)), -1_i64);
                let _ = (((v20 as i64).wrapping_add(56_i64)), (v19 as i64));
                let _ = (((v20 as i64).wrapping_add(57_i64)), 0_i64);
                let _ = ((v21.wrapping_add(17_i64)), 1_i64);
                return;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v7 = ((a2.wrapping_add(16_i64)) as u64);
                a2 = ((v6 as i64).wrapping_shl((6_i64 as u32)));
                v8 = (((v7 as i64).wrapping_add(((v6 as i64).wrapping_shl((6_i64 as u32))))) as u64);
                v9 = ((v8 as i64).wrapping_sub(24_i64));
                _pc = if (v9 == -1_i64) { 7 } else { 13 };
            }
            7 => {
                v14 = (((v4 as i64).wrapping_add(1_i64)).wrapping_shr((1_i64 as u32)));
                let _ = (((v8 as i64).wrapping_sub(24_i64)), v14);
                let _ = (((v8 as i64).wrapping_sub(16_i64)), (v14.wrapping_sub(((v8 as i64).wrapping_sub(32_i64)))));
                let _ = (((v8 as i64).wrapping_sub(7_i64)), 0_i64);
                v9 = v14;
                v10 = (((v8 as i64).wrapping_sub(48_i64)) as u64);
                si128 = (_mm_loadu_si128(&[((v8 as i64).wrapping_sub(48_i64))]) as i128);
                _pc = if ((v10 as i64) != 0_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 17;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v13 = 1_i64;
                _pc = 21;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v10 = (((v8 as i64).wrapping_sub(48_i64)) as u64);
                si128 = (_mm_loadu_si128(&[((v8 as i64).wrapping_sub(48_i64))]) as i128);
                _pc = if ((v10 as i64) == 0_i64) { 14 } else { 16 };
            }
            14 => {
                _pc = 11;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = ((v24.wrapping_add(0_i64)), (si128 as i64));
                v23 = v9;
                src = ((v8 as i64).wrapping_sub(56_i64));
                v12 = malloc(&[(v10 as i64)]);
                _pc = if (v12 == 0_i64) { 18 } else { 20 };
            }
            18 => {
                let _ = sub_16c973(&[1_i64, (v10 as i64)]);
                _pc = 19;
            }
            19 => {
                let _ = sub_16cbb7(&[v5, (v6 as i64), 0_i64]);
                _pc = 20;
            }
            20 => {
                v13 = v12;
                let _ = memcpy(&[v12, src, (v10 as i64)]);
                a2 = ((v6 as i64).wrapping_shl((6_i64 as u32)));
                v9 = v23;
                si128 = (_mm_load_si128(&[v24]) as i128);
                _pc = 21;
            }
            21 => {
                let _ = ((v5.wrapping_add(0_i64)), (v10 as i64));
                let _ = ((v5.wrapping_add(1_i64)), v13);
                v4 = ((((((v4 as i64) >> 16) << 16) | ((((v8 as i64).wrapping_sub(8_i64)) as u16) as i64))) as u128);
                a4 = ((v8 as i64).wrapping_sub(32_i64));
                let _ = (((v4 as i64).wrapping_add(1_i64)), ((v8 as i64).wrapping_sub(16_i64)));
                let _ = ((v5.wrapping_add(1_i64)), (si128 as i64));
                let _ = (((v5.wrapping_add(2_i64)).wrapping_add(0_i64)), a4);
                let _ = (((v5.wrapping_add(2_i64)).wrapping_add(1_i64)), v9);
                let _ = (((v5.wrapping_add(3_i64)).wrapping_add(0_i64)), ((v4 as i64).wrapping_add(1_i64)));
                let _ = (((v5.wrapping_add(3_i64)).wrapping_add(4_i64)), (v4 as i64));
                _pc = if ((v6 as i64) != 1_i64) { 22 } else { 37 };
            }
            22 => {
                v15 = ((v6 as i64).wrapping_neg());
                v5 = ((v6 as i64).wrapping_sub(1_i64));
                v16 = (a2.wrapping_add(((v7 as i64).wrapping_sub(64_i64))));
                _pc = 23;
            }
            23 => {
                _pc = if (v5 >= (v6 as i64)) { 24 } else { 25 };
            }
            24 => {
                let _ = sub_172658(&[v5, (v6 as i64), 0_i64]);
                _pc = 25;
            }
            25 => {
                _pc = if ((v16.wrapping_add(6_i64)) <= 0_i64) { 26 } else { 32 };
            }
            26 => {
                v17 = v16;
                v18 = (v16.wrapping_add(1_i64));
                let _ = memmove(&[v16, (v16.wrapping_add(8_i64)), (((v6 as i64).wrapping_add(v15)).wrapping_shl((6_i64 as u32)))]);
                let _ = ((v21.wrapping_add(17_i64)), (((v6 as i64).wrapping_neg()).wrapping_neg()));
                _pc = if (v17 != 0_i64) { 27 } else { 31 };
            }
            27 => {
                _pc = if (v17 == -1_i64) { 28 } else { 30 };
            }
            28 => {
                _pc = 19;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                let _ = free(&[v18]);
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v5 = (v5.wrapping_sub(1_i64));
                v16 = (v16 as i64).wrapping_sub(8_i64);
                v15 = (v15 as i64).wrapping_add(1_i64) as i64;
                _pc = if (v15 != 0_i64) { 23 } else { 33 };
            }
            33 => {
                _pc = if ((v6 as i64) == 0_i64) { 34 } else { 36 };
            }
            34 => {
                _pc = 2;
            }
            35 => {
                _pc = 36;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1352 | chunks=34
#[allow(dead_code)]
struct Locals917C20 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    dest: i64,
    i: i64,
    n: u64,
    s2: i64,
    si128: i128,
    size: i128,
    src: i64,
    v10: u64,
    v100: bool,
    v101: i64,
    v102: bool,
    v103: u64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: u64,
    v108: i64,
    v109: i8,
    v11: i128,
    v110: i8,
    v111: u32,
    v112: i32,
    v113: i32,
    v114: i32,
    v115: i64,
    v116: i64,
    v117: u64,
    v118: i64,
    v119: i64,
    v12: i128,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i128,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: u64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: u64,
    v138: i64,
    v139: i64,
    v140: i64,
    v141: u64,
    v142: i64,
    v143: i64,
    v144: u64,
    v145: i64,
    v146: i64,
    v147: bool,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: u64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: u64,
    v155: i64,
    v156: u64,
    v157: i64,
    v158: i64,
    v159: u64,
    v16: u64,
    v160: u64,
    v161: i64,
    v162: u64,
    v163: u64,
    v164: u64,
    v165: i64,
    v166: u64,
    v167: f32,
    v168: f32,
    v169: f32,
    v17: u64,
    v170: u64,
    v171: u64,
    v172: u64,
    v173: i64,
    v174: f32,
    v175: f32,
    v176: f32,
    v177: u64,
    v178: u64,
    v179: f32,
    v18: u64,
    v180: f32,
    v181: i32,
    v182: i32,
    v183: u64,
    v184: u64,
    v185: i64,
    v186: i32,
    v187: u64,
    v188: bool,
    v189: i64,
    v19: i64,
    v190: u64,
    v191: i64,
    v192: u64,
    v193: u64,
    v194: i64,
    v195: i32,
    v196: i32,
    v197: i32,
    v198: i64,
    v199: u64,
    v20: i64,
    v200: u64,
    v201: u64,
    v202: i32,
    v203: i32,
    v204: i64,
    v205: i64,
    v206: i128,
    v207: i8,
    v208: u64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: bool,
    v214: u64,
    v215: i64,
    v216: i64,
    v217: u64,
    v218: u64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: u64,
    v226: u64,
    v227: i64,
    v228: i64,
    v229: u64,
    v23: i64,
    v230: i64,
    v231: u64,
    v232: u64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: u64,
    v241: i64,
    v242: u64,
    v243: u64,
    v244: i32,
    v245: i32,
    v246: i64,
    v247: i64,
    v248: i32,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: f32,
    v255: f32,
    v256: f32,
    v257: f32,
    v258: f32,
    v259: f32,
    v26: i64,
    v260: f32,
    v261: f32,
    v262: f32,
    v263: f32,
    v264: f32,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i8,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i32,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: u64,
    v289: i64,
    v29: i64,
    v290: f64,
    v291: f64,
    v292: f64,
    v293: f64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i32,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: f64,
    v303: f64,
    v304: u64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: f64,
    v309: f64,
    v31: i64,
    v310: u64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: u64,
    v316: u64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i8,
    v320: i64,
    v321: u32,
    v322: i64,
    v323: i64,
    v324: i8,
    v325: u64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: f64,
    v335: f64,
    v336: f64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: u8,
    v340: i64,
    v341: i64,
    v342: f64,
    v343: f64,
    v344: f64,
    v345: f64,
    v346: f32,
    v347: i64,
    v348: i64,
    v349: u64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: u64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: u64,
    v362: i64,
    v363: i64,
    v364: i64,
    v365: u64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: u32,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: u64,
    v374: u64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: u64,
    v38: i32,
    v380: i128,
    v381: i64,
    v382: u64,
    v383: i64,
    v384: u64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i32,
    v390: u64,
    v391: i64,
    v392: u64,
    v393: u64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: u64,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: i32,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: u64,
    v404: u64,
    v405: i64,
    v406: i64,
    v407: u64,
    v408: u64,
    v409: i64,
    v41: u32,
    v410: i64,
    v411: u64,
    v412: i64,
    v413: u64,
    v414: i8,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i8,
    v42: i32,
    v420: i8,
    v421: i64,
    v422: u64,
    v423: f64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: i64,
    v428: u64,
    v429: u64,
    v43: i32,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: u64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: u64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i64,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: i64,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: u64,
    v479: u64,
    v48: i128,
    v480: i64,
    v481: i64,
    v482: i128,
    v483: i128,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i128,
    v489: i64,
    v49: i64,
    v490: f64,
    v491: i128,
    v492: i64,
    v493: u64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: i8,
    v498: i8,
    v499: i64,
    v5: i128,
    v50: u64,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: i128,
    v504: i64,
    v506: i64,
    v508: i8,
    v509: i32,
    v51: i64,
    v510: i64,
    v511: i64,
    v512: u64,
    v513: i64,
    v514: u64,
    v515: u64,
    v516: i64,
    v517: i64,
    v518: i64,
    v519: i32,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i64,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i64,
    v529: i64,
    v53: i128,
    v530: i64,
    v531: i64,
    v532: u64,
    v533: u64,
    v534: i64,
    v535: i32,
    v536: i32,
    v537: i32,
    v538: i64,
    v539: i64,
    v54: u64,
    v540: i64,
    v541: u64,
    v542: u64,
    v543: i64,
    v544: i128,
    v545: i32,
    v546: i128,
    v547: i128,
    v548: i128,
    v549: i64,
    v55: i64,
    v550: i64,
    v551: i128,
    v552: u64,
    v553: i64,
    v554: u64,
    v555: i64,
    v556: i64,
    v557: u64,
    v558: i32,
    v559: i128,
    v56: u64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: i64,
    v569: i64,
    v57: i128,
    v570: i64,
    v571: i64,
    v572: i64,
    v573: i64,
    v575: i128,
    v577: i64,
    v578: u64,
    v579: i64,
    v58: i128,
    v580: i64,
    v581: i64,
    v582: i64,
    v583: i64,
    v584: i64,
    v585: u64,
    v587: u32,
    v589: i64,
    v59: i64,
    v590: i64,
    v591: f32,
    v592: i64,
    v593: i64,
    v594: i64,
    v596: i64,
    v597: i64,
    v598: f32,
    v599: f32,
    v6: i128,
    v60: i64,
    v600: f32,
    v601: f32,
    v602: f32,
    v603: i128,
    v604: i64,
    v605: i64,
    v606: i64,
    v607: u64,
    v608: i32,
    v609: i32,
    v61: i64,
    v610: i64,
    v611: i64,
    v612: i64,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: u64,
    v617: i64,
    v618: u32,
    v619: i128,
    v62: i64,
    v620: i128,
    v621: i64,
    v622: u64,
    v623: i128,
    v624: i64,
    v625: i64,
    v626: i64,
    v627: u64,
    v628: i64,
    v629: i64,
    v63: i64,
    v630: i32,
    v631: u32,
    v632: i32,
    v633: i32,
    v634: i32,
    v635: i64,
    v636: i64,
    v637: i128,
    v638: i64,
    v639: i128,
    v64: i64,
    v640: i64,
    v641: i128,
    v642: i64,
    v643: i128,
    v644: i64,
    v645: u64,
    v646: i64,
    v647: u64,
    v648: i64,
    v649: i64,
    v65: i64,
    v650: i64,
    v651: i128,
    v652: u64,
    v653: i64,
    v654: u64,
    v655: i64,
    v656: i128,
    v657: i64,
    v659: i64,
    v66: i8,
    v660: i128,
    v661: i64,
    v662: i128,
    v663: i64,
    v664: i128,
    v665: i64,
    v666: i128,
    v667: i64,
    v668: i64,
    v669: i32,
    v67: i64,
    v670: i8,
    v671: i64,
    v673: i128,
    v674: i64,
    v675: i8,
    v676: i16,
    v677: i64,
    v678: i64,
    v679: i64,
    v68: i64,
    v680: i64,
    v681: i128,
    v682: i64,
    v683: i128,
    v684: i64,
    v685: i128,
    v686: i64,
    v687: i128,
    v688: i64,
    v689: i64,
    v69: u8,
    v690: i16,
    v691: i8,
    v692: i8,
    v693: i8,
    v694: i128,
    v695: i64,
    v696: i64,
    v697: i64,
    v698: i64,
    v699: i64,
    v7: i64,
    v70: i64,
    v700: i64,
    v701: u64,
    v702: i64,
    v71: i64,
    v72: u32,
    v73: i32,
    v74: i32,
    v75: i32,
    v76: u32,
    v77: u64,
    v78: f64,
    v79: u64,
    v8: u64,
    v80: i64,
    v81: i64,
    v82: i8,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i32,
    v87: i32,
    v88: i32,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: u64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: f64,
    v97: f64,
    v98: i64,
    v99: i64,
}

// split-helper 1/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part0(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_972030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_988350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // core::panic::Location *v586;
            l.dest = l.a1;
            let _ = sub_30b8b0(&[l.v671, l.a2, l.a3, l.a4]);
            l.v9 = (l.v671.wrapping_add(1_i64));
            l.v10 = ((l.size as i64) as u64);
            return Some(if ((l.v671.wrapping_add(0_i64)) == -1_i64) { 1 } else { 11 });
        }
        1 => {
            return Some(if ((l.size as i64) < 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(1141);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(if ((l.size as i64) != 0_i64) { 5 } else { 9 });
        }
        5 => {
            l.v549 = (l.v671.wrapping_add(1_i64));
            l.v550 = malloc(&[(l.size as i64)]);
            return Some(if (l.v550 == 0_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(1138);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v9 = l.v550;
            let _ = memcpy(&[l.v550, l.v549, (l.v10 as i64)]);
            l.v614 = (l.v10 as i64);
            return Some(10);
        }
        9 => {
            l.v9 = 1_i64;
            l.v10 = (0_i64 as u64);
            l.v614 = 0_i64;
            return Some(10);
        }
        10 => {
            return Some(12);
        }
        11 => {
            l.v614 = (l.v671.wrapping_add(0_i64));
            return Some(12);
        }
        12 => {
            return Some(if (sub_906540(&[0_i64, 2_i64, l.v9]) != 0_i64) { 13 } else { 16 });
        }
        13 => {
            let _ = sub_972030(&[l.v671, l.v9, (l.v10 as i64), 0_i64, 2_i64, 0_i64, 1_i64]);
            return Some(if (l.v614 != 0_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = free(&[l.v9]);
            return Some(15);
        }
        15 => {
            l.v614 = (l.v671.wrapping_add(0_i64));
            l.v9 = (l.v671.wrapping_add(1_i64));
            l.v10 = ((l.size as i64) as u64);
            return Some(16);
        }
        16 => {
            return Some(if (sub_906540(&[0_i64, 2_i64, l.v9]) != 0_i64) { 17 } else { 20 });
        }
        17 => {
            let _ = sub_972030(&[l.v671, l.v9, (l.v10 as i64), 0_i64, 2_i64, 1_i64, 0_i64]);
            return Some(if (l.v614 != 0_i64) { 18 } else { 19 });
        }
        18 => {
            let _ = free(&[l.v9]);
            return Some(19);
        }
        19 => {
            l.v614 = (l.v671.wrapping_add(0_i64));
            l.v9 = (l.v671.wrapping_add(1_i64));
            l.v10 = ((l.size as i64) as u64);
            return Some(20);
        }
        20 => {
            l.v635 = 0_i64;
            l.v636 = 0_i64;
            l.v637 = (0_i64 as i128);
            l.v638 = 0_i64;
            l.v639 = (0_i64 as i128);
            l.v640 = 0_i64;
            l.v641 = (0_i64 as i128);
            l.v642 = 0_i64;
            l.v643 = (0_i64 as i128);
            l.v644 = 0_i64;
            l.v645 = (0_i64 as u64);
            let _ = sub_988350(&[l.v635, 1_i64, 0_i64, 0_i64]);
            l.v654 = (0_i64 as u64);
            l.v655 = (l.v10 as i64);
            l.v702 = l.v9;
            let _ = ((l.v656 as i64), l.v9);
            let _ = (((l.v656 as i64).wrapping_add(1_i64)), (l.v10 as i64));
            l.v657 = 0_i64;
            let _ = ((l.s2.wrapping_add(0_i64)), (l.v10 as i64));
            let _ = ((l.s2.wrapping_add(1_i64)), 42949672970_i64);
            l.v659 = (((((l.v659 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v660 = ((((((l.v660 as i64) >> 16) << 16) | ((1_i64 as u16) as i64))) as i128);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(21);
        }
        21 => {
            return Some(if (2_i64 != 0_i64) { 22 } else { 1176 });
        }
        22 => {
            let _ = ((l.v605.wrapping_add(0_i64)), ((l.v656 as i64).wrapping_add(1_i64)));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v656 as i64));
            l.v15 = (l.s2.wrapping_add(0_i64));
            l.n = (l.v659 as u64);
            l.v594 = (((((l.v594 as i64) >> 8) << 8) | (((l.v660 as i64) as u8) as i64)));
            l.v16 = ((l.v654 as i64) as u64);
            l.v590 = l.v655;
            l.v17 = (l.v657 as u64);
            return Some(23);
        }
        23 => {
            return Some(if true { 24 } else { 92 });
        }
        24 => {
            l.v18 = ((l.v16 as i64) as u64);
            return Some(if ((l.v15 > (l.v605.wrapping_add(0_i64))) || (l.v15 < (l.v17 as i64))) { 25 } else { 34 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = ((((((l.v660 as i64) as u64) >> 8) as u8) as i64), 1_i64);
            l.v9 = (((((l.v9 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (l.v594 != 0_i64) { 27 } else { 28 });
        }
        27 => {
            l.v16 = ((l.v18 as i64) as u64);
            l.v25 = l.v590;
            return Some(33);
        }
        28 => {
            l.v16 = ((l.v18 as i64) as u64);
            l.v25 = l.v590;
            return Some(if (l.v590 == (l.v18 as i64)) { 29 } else { 32 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v657 = (l.v17 as i64);
            return Some(756);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(84);
        }
        34 => {
            l.v9 = (l.s2.wrapping_add(((l.n as i64).wrapping_add(7_i64))));
            l.v11 = ((72340172838076673_i64.wrapping_mul(l.v9)) as i128);
            l.v13 = (_mm_shuffle_epi32(&[(l.v11 as i64), 68_i64]) as i128);
            return Some(35);
        }
        35 => {
            return Some(if true { 36 } else { 83 });
        }
        36 => {
            l.v19 = (l.v15.wrapping_add(((l.v17 as i64).wrapping_neg())));
            let _ = ((l.v6 as i64), ((l.src.wrapping_add(0_i64)).wrapping_add((l.v17 as i64))));
            return Some(if ((l.v15.wrapping_add(((l.v17 as i64).wrapping_neg()))) > 15_i64) { 37 } else { 63 });
        }
        37 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ((((l.v6 as i64).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.v6 as i64))));
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) == 0_i64) { 38 } else { 40 });
        }
        38 => {
            l.v21 = (l.v19.wrapping_sub(16_i64));
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(48);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part1(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v20 = 0_i64;
            return Some(41);
        }
        41 => {
            return Some(if (((l.v6 as i64).wrapping_add(l.v20)) == l.v9) { 42 } else { 44 });
        }
        42 => {
            return Some(74);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v20 = (l.v20 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) != l.v20) { 41 } else { 45 });
        }
        45 => {
            l.v21 = (l.v19.wrapping_sub(16_i64));
            return Some(46);
        }
        46 => {
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) <= l.v21) { 47 } else { 52 });
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v11 = (_mm_xor_si128(&[_mm_loadu_si128(&[((l.v6 as i64).wrapping_add(((l.v6 as i64).wrapping_add(1_i64))))]), (l.v13 as i64)]) as i128);
            l.v12 = (_mm_or_si128(&[_mm_sub_epi64(&[(l.si128 as i64), (l.v11 as i64)]), (l.v11 as i64)]) as i128);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (_mm_shuffle_epi32(&[(l.v12 as i64), 238_i64]).wrapping_add(0_i64)));
            return Some(if ((((l.v12 as i64).wrapping_add(0_i64)) & (-9187201950435737472_i64 & ((l.v11 as i64).wrapping_add(0_i64)))) != -9187201950435737472_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(52);
        }
        50 => {
            return Some(51);
        }
        51 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 16_i64);
            return Some(46);
        }
        52 => {
            return Some(if (l.v19 == ((l.v6 as i64).wrapping_add(1_i64))) { 53 } else { 56 });
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v17 = (l.v15 as u64);
            return Some(26);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v22 = (((l.v6 as i64).wrapping_add(1_i64)).wrapping_add((l.v6 as i64)));
            l.v23 = 0_i64;
            return Some(57);
        }
        57 => {
            return Some(if ((l.v22.wrapping_add(l.v23)) != l.v9) { 58 } else { 62 });
        }
        58 => {
            return Some(if ((l.v15.wrapping_add(((((l.v6 as i64).wrapping_add(1_i64)).wrapping_neg()).wrapping_sub((l.v17 as i64))))) == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(54);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(57);
        }
        62 => {
            l.v20 = (((l.v6 as i64).wrapping_add(1_i64)).wrapping_add(l.v23));
            return Some(73);
        }
        63 => {
            return Some(if (l.v15 == (l.v17 as i64)) { 64 } else { 66 });
        }
        64 => {
            return Some(54);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v20 = 0_i64;
            return Some(67);
        }
        67 => {
            return Some(if (((l.v6 as i64).wrapping_add(l.v20)) != l.v9) { 68 } else { 72 });
        }
        68 => {
            return Some(if (l.v19 == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(54);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(67);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v17 = ((l.v17 as i64).wrapping_add((l.v20.wrapping_add(1_i64))) as u64);
            let _ = (BYTE8(&[(l.v6 as i64)]), (if ((l.v17 as i64) <= (l.v605.wrapping_add(0_i64))) { 1_i64 } else { 0_i64 }));
            return Some(if (((l.v17 as i64) <= (l.v605.wrapping_add(0_i64))) && ((l.v17 as i64) >= (l.n as i64))) { 75 } else { 79 });
        }
        75 => {
            l.v4 = (l.v18 as i64);
            l.v24 = (((l.v17 as i64).wrapping_sub((l.n as i64))) as u64);
            let _ = (l.v589, (l.v13 as i64));
            l.v6 = ((((((l.v6 as i64) >> 32) << 32) | ((bcmp(&[((l.src.wrapping_add(0_i64)).wrapping_add(((l.v17 as i64).wrapping_sub((l.n as i64))))), (l.s2.wrapping_add(1_i64)), (l.n as i64)]) as u32) as i64))) as i128);
            l.v13 = (_mm_load_si128(&[l.v589]) as i128);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v18 = (l.v4 as u64);
            return Some(if ((l.v6 as i64) == 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(83);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(if (l.v15 < (l.v17 as i64)) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part2(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c44bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(26);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(35);
        }
        83 => {
            l.v25 = (l.v24 as i64);
            l.v9 = (((((l.v9 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v16 = ((l.v17 as i64) as u64);
            return Some(84);
        }
        84 => {
            let _ = ((l.v6 as i64), sub_c44bd0(&[((l.src.wrapping_add(0_i64)).wrapping_add((l.v18 as i64))), (l.v25.wrapping_sub((l.v18 as i64)))]));
            l.v26 = 4294983168_i64;
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) != 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(92);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if (l.v9 != 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(30);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(23);
        }
        92 => {
            l.v27 = ((l.v6 as i64) as i8);
            return Some(match (l.v6 as i64) {
                0_i64 => 94, /* serde enum PrefabGen::CustomAsset */
                _ => 1087, /* unrecovered default arm at 0x917c20 */
            });
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = ((((l.v653.wrapping_add(0_i64)) as u32) as i64), l.v9);
            return Some(if ((((l.v6 as i64).wrapping_add(1_i64)) != 1_i64) && (((l.v6 as i64).wrapping_add(1_i64)) < -64_i64)) { 95 } else { 97 });
        }
        95 => {
            let _ = (0_i64, 0_i64);
            return Some(729);
        }
        96 => {
            return Some(97);
        }
        97 => {
            let _ = ((l.v6 as i64), sub_a05910(&[((l.v6 as i64).wrapping_add(1_i64)), (((l.v6 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64))]));
            let _ = ((l.v593.wrapping_add(0_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            l.v4 = ((l.v6 as i64).wrapping_add(((l.v6 as i64).wrapping_add(1_i64))));
            l.v29 = 0_i64;
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), 0_i64);
            l.v30 = (l.v6 as i64);
            let _ = ((l.v589.wrapping_add(0_i64)), 0_i64);
            l.v617 = (l.v6 as i64);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (l.v6 as i64));
            l.v31 = 0_i64;
            l.v32 = (0_i64 as i8);
            l.v33 = 4294983168_i64;
            return Some(98);
        }
        98 => {
            return Some(if (((l.v32 as i64) & 1_i64) == 0_i64) { 99 } else { 589 });
        }
        99 => {
            let _ = ((l.v6 as i64), l.v31);
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) == l.v4) { 100 } else { 102 });
        }
        100 => {
            l.v28 = (((((l.v28 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), l.v28);
            return Some(145);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(if true { 104 } else { 588 });
        }
        104 => {
            l.v35 = ((l.v6 as i64).wrapping_add(1_i64));
            l.v36 = l.v29;
            l.v37 = (((l.v6 as i64).wrapping_add(1_i64)) as u32);
            return Some(if (((l.v37 as i64) & 128_i64) != 0_i64) { 105 } else { 112 });
        }
        105 => {
            l.v38 = (((l.v37 as i64) & 31_i64) as i32);
            l.v39 = (((((l.v6 as i64).wrapping_add(1_i64)).wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v37 as i64) <= 223_i64) { 106 } else { 107 });
        }
        106 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 2_i64);
            l.v37 = (((l.v39 as i64) | ((l.v38 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(111);
        }
        107 => {
            l.v40 = ((((l.v39 as i64).wrapping_shl((6_i64 as u32))) | ((((l.v6 as i64).wrapping_add(1_i64)).wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v37 as i64) < 240_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 3_i64);
            l.v37 = ((((l.v38 as i64).wrapping_shl((12_i64 as u32))) | (l.v40 as i64)) as u32);
            return Some(110);
        }
        109 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 4_i64);
            l.v37 = (((((l.v37 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v40 as i64).wrapping_shl((6_i64 as u32))) | ((l.v35.wrapping_add(3_i64)) & 63_i64))) as u32);
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(113);
        }
        112 => {
            let _ = ({ let _ = (0_i64, [((l.v6 as i64).wrapping_add(1_i64))]); 0_i64 });
            return Some(113);
        }
        113 => {
            l.v29 = (l.v29 as i64).wrapping_add((((l.v6 as i64).wrapping_add(1_i64)).wrapping_sub(l.v35)));
            return Some(if (((l.v37 as i64) <= 32_i64) && (_bittest64(&[l.v33, (l.v37 as i64)]) != 0_i64)) { 114 } else { 120 });
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v32 = (0_i64 as i8);
            l.v30 = ((l.v6 as i64).wrapping_add(1_i64));
            let _ = ((l.v589.wrapping_add(0_i64)), l.v29);
            l.v31 = l.v29;
            l.v28 = (l.v36.wrapping_sub((l.v6 as i64)));
            return Some(if (l.v28 != 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(147);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(98);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part3(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_988a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if ((l.v37 as i64) < 133_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(143);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v41 = (((l.v37 as i64).wrapping_shr((8_i64 as u32))) as u32);
            return Some(if (((l.v37 as i64).wrapping_shr((8_i64 as u32))) > 31_i64) { 124 } else { 131 });
        }
        124 => {
            return Some(if ((l.v41 as i64) == 32_i64) { 125 } else { 127 });
        }
        125 => {
            l.v34 = (((0_i64.wrapping_add((l.v37 as i64))).wrapping_shr((1_i64 as u32))) as u8);
            return Some(133);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(if ((l.v41 as i64) == 48_i64) { 128 } else { 130 });
        }
        128 => {
            l.v34 = ((if ((l.v37 as i64) == 12288_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(133);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(142);
        }
        131 => {
            return Some(if ((l.v41 as i64) == 0_i64) { 132 } else { 138 });
        }
        132 => {
            l.v34 = ((0_i64.wrapping_add((l.v37 as i64))) as u8);
            return Some(133);
        }
        133 => {
            return Some(if (((l.v34 as i64) & 1_i64) != 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(115);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(143);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(if ((l.v41 as i64) == 22_i64) { 139 } else { 141 });
        }
        139 => {
            l.v34 = ((if ((l.v37 as i64) == 5760_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(133);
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
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) == l.v4) { 144 } else { 587 });
        }
        144 => {
            l.v36 = (((((l.v36 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), l.v36);
            l.v30 = l.v4;
            return Some(145);
        }
        145 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), l.v4);
            l.v31 = (l.v6 as i64);
            l.v32 = (1_i64 as i8);
            l.v28 = ((l.v593.wrapping_add(0_i64)).wrapping_sub((l.v6 as i64)));
            return Some(if ((l.v593.wrapping_add(0_i64)) != (l.v6 as i64)) { 146 } else { 585 });
        }
        146 => {
            return Some(147);
        }
        147 => {
            let _ = ((l.v671.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v671.wrapping_add(1_i64)), l.v28);
            let _ = ((l.size as i64), (l.v617.wrapping_add((l.v6 as i64))));
            let _ = (((l.size as i64).wrapping_add(1_i64)), l.v28);
            let _ = ((l.v673 as i64), 0_i64);
            let _ = (((l.v673 as i64).wrapping_add(1_i64)), l.v28);
            l.v674 = 201863462959_i64;
            l.v675 = (1_i64 as i8);
            l.v676 = (1_i64 as i16);
            let _ = sub_988a30(&[(l.v619 as i64), l.v671]);
            return Some(if ((l.v619 as i64) == -1_i64) { 148 } else { 150 });
        }
        148 => {
            return Some(588);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v657 = (l.v17 as i64);
            l.v654 = ((l.v16 as i64) as u64);
            let _ = ((l.v6 as i64), malloc(&[96_i64]));
            return Some(if ((l.v6 as i64) != 0_i64) { 151 } else { 582 });
        }
        151 => {
            l.v106 = (l.v6 as i64);
            let _ = (((l.v6 as i64).wrapping_add(16_i64)), ((l.v620 as i64).wrapping_add(0_i64)));
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (l.v619 as i64));
            let _ = ((l.v6 as i64), (l.v619 as i64));
            let _ = ((l.v606.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v606.wrapping_add(1_i64)), (l.v6 as i64));
            l.v607 = (1_i64 as u64);
            l.v107 = (1_i64 as u64);
            l.v108 = 4294983168_i64;
            l.v109 = (((l.v603 as i64).wrapping_add(0_i64)) as i8);
            return Some(152);
        }
        152 => {
            return Some(if true { 153 } else { 215 });
        }
        153 => {
            l.v8 = ((l.v589.wrapping_add(0_i64)) as u64);
            l.v110 = ((l.v109 as i64) as i8);
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(if (2_i64 != 0_i64) { 156 } else { 208 });
        }
        156 => {
            return Some(if (((l.v110 as i64) & 1_i64) != 0_i64) { 157 } else { 159 });
        }
        157 => {
            l.v44 = (l.v606.wrapping_add(0_i64));
            return Some(216);
        }
        158 => {
            return Some(159);
        }
        159 => {
            let _ = ((l.v6 as i64), (l.v8 as i64));
            l.v110 = (1_i64 as i8);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part4(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if (l.v30 != l.v4) { 161 } else { 203 });
        }
        161 => {
            l.v7 = l.v30;
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), l.v29);
            l.v111 = (l.v30 as u32);
            return Some(if (((l.v111 as i64) & 128_i64) != 0_i64) { 162 } else { 169 });
        }
        162 => {
            l.v112 = (((l.v111 as i64) & 31_i64) as i32);
            l.v113 = (((l.v30.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v111 as i64) <= 223_i64) { 163 } else { 164 });
        }
        163 => {
            l.v30 = (l.v30 as i64).wrapping_add(2_i64);
            l.v111 = (((l.v113 as i64) | ((l.v112 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(168);
        }
        164 => {
            l.v114 = ((((l.v113 as i64).wrapping_shl((6_i64 as u32))) | ((l.v30.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v111 as i64) < 240_i64) { 165 } else { 166 });
        }
        165 => {
            l.v30 = (l.v30 as i64).wrapping_add(3_i64);
            l.v111 = ((((l.v112 as i64).wrapping_shl((12_i64 as u32))) | (l.v114 as i64)) as u32);
            return Some(167);
        }
        166 => {
            l.v30 = (l.v30 as i64).wrapping_add(4_i64);
            l.v111 = (((((l.v111 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v114 as i64).wrapping_shl((6_i64 as u32))) | ((l.v7.wrapping_add(3_i64)) & 63_i64))) as u32);
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(170);
        }
        169 => {
            l.v30 = (l.v30 as i64).wrapping_add(1_i64) as i64;
            return Some(170);
        }
        170 => {
            l.v29 = (l.v29 as i64).wrapping_add((l.v30.wrapping_add((l.v7.wrapping_neg()))));
            return Some(if ((l.v111 as i64) <= 32_i64) { 171 } else { 179 });
        }
        171 => {
            l.v7 = (l.v111 as i64);
            return Some(if (_bittest64(&[l.v108, (l.v111 as i64)]) != 0_i64) { 172 } else { 178 });
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v110 = (0_i64 as i8);
            let _ = ((l.v589.wrapping_add(0_i64)), l.v29);
            l.v8 = (l.v29 as u64);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (l.v6 as i64));
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) == 0_i64) { 174 } else { 176 });
        }
        174 => {
            return Some(154);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(209);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(if ((l.v111 as i64) >= 133_i64) { 180 } else { 202 });
        }
        180 => {
            l.v7 = ((l.v111 as i64).wrapping_shr((8_i64 as u32)));
            return Some(if (((l.v111 as i64).wrapping_shr((8_i64 as u32))) > 31_i64) { 181 } else { 191 });
        }
        181 => {
            return Some(if (l.v7 == 32_i64) { 182 } else { 186 });
        }
        182 => {
            l.v7 = 0_i64;
            return Some(if (((0_i64.wrapping_add((l.v111 as i64))) & 2_i64) != 0_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(173);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(190);
        }
        186 => {
            return Some(if ((l.v7 == 48_i64) && ((l.v111 as i64) == 12288_i64)) { 187 } else { 189 });
        }
        187 => {
            return Some(173);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(201);
        }
        191 => {
            return Some(if (l.v7 != 0_i64) { 192 } else { 196 });
        }
        192 => {
            return Some(if ((l.v7 == 22_i64) && ((l.v111 as i64) == 5760_i64)) { 193 } else { 195 });
        }
        193 => {
            return Some(173);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(200);
        }
        196 => {
            l.v7 = 0_i64;
            return Some(if (((0_i64.wrapping_add((l.v111 as i64))) & 1_i64) != 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(173);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part5(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_988a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(160);
        }
        203 => {
            l.v109 = (1_i64 as i8);
            l.v8 = ((l.v6 as i64) as u64);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ((l.v593.wrapping_add(0_i64)).wrapping_sub((l.v6 as i64))));
            return Some(if ((l.v593.wrapping_add(0_i64)) == (l.v6 as i64)) { 204 } else { 206 });
        }
        204 => {
            return Some(155);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(208);
        }
        207 => {
            return Some(155);
        }
        208 => {
            return Some(209);
        }
        209 => {
            let _ = ((l.v671.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v671.wrapping_add(1_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            let _ = ((l.size as i64), (l.v617.wrapping_add((l.v6 as i64))));
            let _ = (((l.size as i64).wrapping_add(1_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            let _ = ((l.v673 as i64), 0_i64);
            let _ = (((l.v673 as i64).wrapping_add(1_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            l.v674 = 201863462959_i64;
            l.v675 = (1_i64 as i8);
            l.v676 = (1_i64 as i16);
            let _ = sub_988a30(&[l.v646, l.v671]);
            return Some(if ((l.v646.wrapping_add(0_i64)) == -1_i64) { 210 } else { 212 });
        }
        210 => {
            return Some(215);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(if ((l.v107 as i64) == (l.v606.wrapping_add(0_i64))) { 213 } else { 214 });
        }
        213 => {
            let _ = sub_1925a0(&[l.v606, (l.v107 as i64), 1_i64, 8_i64, 24_i64]);
            l.v106 = (l.v606.wrapping_add(1_i64));
            return Some(214);
        }
        214 => {
            l.v115 = (3_i64.wrapping_mul((l.v107 as i64)));
            let _ = ((l.v106.wrapping_add((l.v115.wrapping_add(2_i64)))), (l.v647 as i64));
            l.v11 = (_mm_loadu_si128(&[l.v646]) as i128);
            let _ = ((l.v106.wrapping_add(l.v115)), (l.v11 as i64));
            l.v607 = (0_i64 as u64);
            l.v108 = 4294983168_i64;
            return Some(152);
        }
        215 => {
            l.v44 = (l.v606.wrapping_add(0_i64));
            return Some(216);
        }
        216 => {
            l.v9 = (l.v606.wrapping_add(1_i64));
            l.v116 = ((l.v623 as i64).wrapping_add(0_i64));
            return Some(if ((l.v107 as i64) < 3_i64) { 217 } else { 224 });
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = (((l.v623 as i64).wrapping_add(0_i64)), l.v116);
            l.v295 = (l.v9.wrapping_add(8_i64));
            return Some(219);
        }
        219 => {
            return Some(if ((l.v295.wrapping_sub(1_i64)) != 0_i64) { 220 } else { 221 });
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v295 = (l.v295 as i64).wrapping_add(3_i64);
            l.v107 = (l.v107 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v107 as i64) != 0_i64) { 219 } else { 222 });
        }
        222 => {
            return Some(1343);
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v117 = (1_i64 as u64);
            return Some(225);
        }
        225 => {
            return Some(if (2_i64 != 0_i64) { 226 } else { 581 });
        }
        226 => {
            return Some(if ((l.v9.wrapping_add(16_i64)) != 0_i64) { 227 } else { 237 });
        }
        227 => {
            l.v4 = l.v44;
            l.v118 = (l.v9.wrapping_add(8_i64));
            l.v44 = (l.v118.wrapping_add(1_i64));
            return Some(if (l.v44 < 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(1141);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(if (l.v44 != 0_i64) { 231 } else { 235 });
        }
        231 => {
            let _ = ((l.v589.wrapping_add(0_i64)), (l.v117 as i64));
            l.v119 = l.v116;
            l.v120 = l.v118;
            l.v121 = sub_308640(&[l.v44, 1_i64]);
            return Some(if (l.v121 == 0_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(823);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v122 = l.v120;
            l.v123 = l.v121;
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), l.v44);
            let _ = memcpy(&[l.v121, l.v122, l.v44]);
            let _ = ((l.v6 as i64), l.v123);
            l.v116 = l.v119;
            l.v117 = ((l.v589.wrapping_add(0_i64)) as u64);
            return Some(236);
        }
        235 => {
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v6 as i64), 1_i64);
            return Some(236);
        }
        236 => {
            l.v44 = l.v4;
            return Some(238);
        }
        237 => {
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v6 as i64), 1_i64);
            return Some(238);
        }
        238 => {
            let _ = ((l.v605.wrapping_add(0_i64)), (l.v6 as i64));
            let _ = ((l.v589.wrapping_add(0_i64)), (l.v117 as i64));
            l.v124 = (3_i64.wrapping_mul((l.v117 as i64)));
            let _ = ((l.src.wrapping_add(0_i64)), l.v9);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v125 = (l.v9.wrapping_add((24_i64.wrapping_mul((l.v117 as i64)))));
            return Some(if ((l.v125.wrapping_add(2_i64)) == 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(250);
        }
        _ => None,
    }
}

// split-helper 7/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part6(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            let _ = ((l.v6 as i64), (l.v125.wrapping_add(1_i64)));
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ((l.v6 as i64).wrapping_add(8_i64)));
            let _ = ((l.v593.wrapping_add(0_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            return Some(if ((l.v6 as i64) < 0_i64) { 242 } else { 244 });
        }
        242 => {
            return Some(1141);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) != 0_i64) { 245 } else { 249 });
        }
        245 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v594 = (l.v9.wrapping_add((24_i64.wrapping_mul((l.v117 as i64)))));
            l.v4 = l.v44;
            l.v126 = l.v116;
            l.v127 = (l.v6 as i64);
            l.v44 = (l.v593.wrapping_add(0_i64));
            l.v128 = sub_308640(&[(l.v593.wrapping_add(0_i64)), 1_i64]);
            return Some(if (l.v128 == 0_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(823);
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.n = (l.v128 as u64);
            let _ = memcpy(&[l.v128, l.v127, l.v44]);
            l.v116 = l.v126;
            l.v44 = l.v4;
            l.v125 = l.v594;
            return Some(251);
        }
        249 => {
            return Some(250);
        }
        250 => {
            let _ = ((l.v593.wrapping_add(0_i64)), 0_i64);
            l.n = (1_i64 as u64);
            return Some(251);
        }
        251 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v7 = ((l.src.wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v124)).wrapping_add(24_i64))));
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add((l.v124.wrapping_add(5_i64)))) == 0_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(263);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v129 = ((l.src.wrapping_add(0_i64)).wrapping_add((l.v124.wrapping_add(4_i64))));
            l.v9 = (l.v129.wrapping_add(8_i64));
            return Some(if (l.v9 < 0_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(1141);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(if (l.v9 != 0_i64) { 258 } else { 262 });
        }
        258 => {
            l.v594 = l.v125;
            l.v4 = l.v44;
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v44 = ((l.src.wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v124)).wrapping_add(24_i64))));
            l.v130 = l.v116;
            l.v131 = l.v129;
            l.v132 = sub_308640(&[l.v9, 1_i64]);
            return Some(if (l.v132 == 0_i64) { 259 } else { 261 });
        }
        259 => {
            return Some(605);
        }
        260 => {
            return Some(261);
        }
        261 => {
            let _ = ((l.v653.wrapping_add(0_i64)), l.v132);
            let _ = memcpy(&[l.v132, l.v131, l.v9]);
            l.v116 = l.v130;
            l.v8 = (l.v9 as u64);
            l.v7 = l.v44;
            l.v44 = l.v4;
            l.v125 = l.v594;
            return Some(264);
        }
        262 => {
            return Some(263);
        }
        263 => {
            let _ = ((l.v653.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v8 = (0_i64 as u64);
            return Some(264);
        }
        264 => {
            l.v594 = -1_i64;
            l.v29 = -1_i64;
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add(2_i64)) >= 2_i64) { 265 } else { 275 });
        }
        265 => {
            let _ = ((l.v6 as i64), ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ((l.v6 as i64).wrapping_add(24_i64)));
            l.v616 = (((l.v6 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v6 as i64) < 0_i64) { 266 } else { 268 });
        }
        266 => {
            return Some(1141);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) != 0_i64) { 269 } else { 273 });
        }
        269 => {
            l.v590 = l.v44;
            l.v17 = (l.v7 as u64);
            l.v133 = ((l.v8 as i64) as u64);
            let _ = (((l.v623 as i64).wrapping_add(0_i64)), l.v116);
            l.v134 = ((l.v6 as i64).wrapping_add(16_i64));
            l.v29 = (l.v616 as i64);
            l.v135 = sub_308640(&[(l.v616 as i64), 1_i64]);
            return Some(if (l.v135 == 0_i64) { 270 } else { 272 });
        }
        270 => {
            return Some(583);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v615 = l.v135;
            let _ = memcpy(&[l.v135, l.v134, l.v29]);
            l.v116 = ((l.v623 as i64).wrapping_add(0_i64));
            l.v8 = ((l.v133 as i64) as u64);
            l.v7 = (l.v17 as i64);
            l.v44 = l.v590;
            return Some(274);
        }
        273 => {
            l.v615 = (0_i64.wrapping_add(1_i64));
            l.v616 = (0_i64 as u64);
            l.v29 = 0_i64;
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v617 = l.v29;
            return Some(if ((l.v125.wrapping_add(2_i64)) >= 2_i64) { 276 } else { 286 });
        }
        276 => {
            l.v136 = (l.v125.wrapping_add(1_i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v29 = (l.v136.wrapping_add(24_i64));
            return Some(if (l.v29 < 0_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(1141);
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(if (l.v29 != 0_i64) { 280 } else { 284 });
        }
        _ => None,
    }
}

// split-helper 8/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part7(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v590 = l.v44;
            l.v17 = (l.v7 as u64);
            l.v137 = ((l.v8 as i64) as u64);
            let _ = (((l.v623 as i64).wrapping_add(0_i64)), l.v116);
            l.v138 = (l.v136.wrapping_add(16_i64));
            l.v139 = sub_308640(&[l.v29, 1_i64]);
            return Some(if (l.v139 == 0_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(583);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v613 = l.v139;
            let _ = memcpy(&[l.v139, l.v138, l.v29]);
            l.v698 = l.v29;
            l.v594 = l.v29;
            l.v116 = ((l.v623 as i64).wrapping_add(0_i64));
            l.v8 = ((l.v137 as i64) as u64);
            l.v7 = (l.v17 as i64);
            l.v44 = l.v590;
            return Some(285);
        }
        284 => {
            l.v613 = (0_i64.wrapping_add(1_i64));
            l.v698 = 0_i64;
            l.v594 = 0_i64;
            return Some(285);
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.v596 = -1_i64;
            let _ = ((l.v6 as i64), -1_i64);
            return Some(if ((l.v7.wrapping_add(16_i64)) >= 2_i64) { 287 } else { 297 });
        }
        287 => {
            l.v140 = (l.v7.wrapping_add(8_i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v29 = (l.v140.wrapping_add(24_i64));
            return Some(if (l.v29 < 0_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(1141);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(if (l.v29 != 0_i64) { 291 } else { 295 });
        }
        291 => {
            l.v590 = l.v44;
            l.v17 = (l.v7 as u64);
            l.v141 = ((l.v8 as i64) as u64);
            l.v142 = (l.v140.wrapping_add(16_i64));
            l.v143 = sub_308640(&[l.v29, 1_i64]);
            return Some(if (l.v143 == 0_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(583);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v626 = l.v143;
            let _ = memcpy(&[l.v143, l.v142, l.v29]);
            let _ = ((l.v6 as i64), l.v29);
            l.v116 = l.v29;
            l.v8 = ((l.v141 as i64) as u64);
            l.v7 = (l.v17 as i64);
            l.v44 = l.v590;
            return Some(296);
        }
        295 => {
            l.v626 = (0_i64.wrapping_add(1_i64));
            l.v116 = 0_i64;
            let _ = ((l.v6 as i64), 0_i64);
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v629 = (l.v6 as i64);
            return Some(if (((l.src.wrapping_add(0_i64)).wrapping_add(2_i64)) >= 3_i64) { 298 } else { 308 });
        }
        298 => {
            let _ = ((l.v6 as i64), ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ((l.v6 as i64).wrapping_add(40_i64)));
            l.v627 = (((l.v6 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v6 as i64) < 0_i64) { 299 } else { 301 });
        }
        299 => {
            return Some(1141);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) != 0_i64) { 302 } else { 306 });
        }
        302 => {
            l.v590 = l.v44;
            l.v17 = (l.v7 as u64);
            l.v144 = ((l.v8 as i64) as u64);
            let _ = (((l.v623 as i64).wrapping_add(0_i64)), l.v116);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v145 = ((l.v6 as i64).wrapping_add(32_i64));
            l.v29 = (l.v627 as i64);
            l.v146 = sub_308640(&[(l.v627 as i64), 1_i64]);
            return Some(if (l.v146 == 0_i64) { 303 } else { 305 });
        }
        303 => {
            return Some(583);
        }
        304 => {
            return Some(305);
        }
        305 => {
            l.v625 = l.v146;
            let _ = memcpy(&[l.v146, l.v145, l.v29]);
            l.v596 = l.v29;
            l.v116 = ((l.v623 as i64).wrapping_add(0_i64));
            l.v8 = ((l.v144 as i64) as u64);
            l.v7 = (l.v17 as i64);
            l.v44 = l.v590;
            return Some(307);
        }
        306 => {
            l.v625 = (0_i64.wrapping_add(1_i64));
            l.v627 = (0_i64 as u64);
            l.v596 = 0_i64;
            return Some(307);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v628 = -1_i64;
            l.v147 = ((if ((l.v125.wrapping_add(2_i64)) < 3_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v612 = -1_i64;
            return Some(if (!((l.v147 as i64) != 0_i64)) { 309 } else { 319 });
        }
        309 => {
            l.v148 = (l.v125.wrapping_add(1_i64));
            l.v4 = (l.v148.wrapping_add(40_i64));
            return Some(if (l.v4 < 0_i64) { 310 } else { 312 });
        }
        310 => {
            return Some(1141);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(if (l.v4 != 0_i64) { 313 } else { 317 });
        }
        313 => {
            l.v590 = l.v44;
            l.v149 = l.v7;
            l.v150 = ((l.v8 as i64) as u64);
            l.v151 = l.v116;
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v152 = (l.v148.wrapping_add(32_i64));
            l.v153 = sub_308640(&[l.v4, 1_i64]);
            return Some(if (l.v153 == 0_i64) { 314 } else { 316 });
        }
        314 => {
            return Some(824);
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v624 = l.v153;
            let _ = memcpy(&[l.v153, l.v152, l.v4]);
            l.v697 = l.v4;
            l.v612 = l.v4;
            l.v116 = l.v151;
            l.v8 = ((l.v150 as i64) as u64);
            l.v7 = l.v149;
            l.v44 = l.v590;
            return Some(318);
        }
        317 => {
            l.v624 = (0_i64.wrapping_add(1_i64));
            l.v697 = 0_i64;
            l.v612 = 0_i64;
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v154 = ((l.v593.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v7.wrapping_add(16_i64)) >= 3_i64) { 320 } else { 330 });
        }
        _ => None,
    }
}

// split-helper 9/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part8(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_989070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v155 = (l.v7.wrapping_add(8_i64));
            l.v9 = (l.v155.wrapping_add(40_i64));
            return Some(if (l.v9 < 0_i64) { 321 } else { 323 });
        }
        321 => {
            return Some(1141);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(if (l.v9 != 0_i64) { 324 } else { 328 });
        }
        324 => {
            l.v156 = ((l.v8 as i64) as u64);
            l.v4 = l.v116;
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v157 = (l.v155.wrapping_add(32_i64));
            l.v158 = sub_308640(&[(l.v155.wrapping_add(40_i64)), 1_i64]);
            return Some(if (l.v158 == 0_i64) { 325 } else { 327 });
        }
        325 => {
            return Some(605);
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v611 = l.v158;
            let _ = memcpy(&[l.v158, l.v157, l.v9]);
            l.v696 = l.v9;
            l.v628 = l.v9;
            l.v116 = l.v4;
            l.v154 = ((l.v593.wrapping_add(0_i64)) as u64);
            l.v8 = ((l.v156 as i64) as u64);
            return Some(329);
        }
        328 => {
            l.v611 = (0_i64.wrapping_add(1_i64));
            l.v696 = 0_i64;
            l.v628 = 0_i64;
            return Some(329);
        }
        329 => {
            return Some(330);
        }
        330 => {
            let _ = (((l.v623 as i64).wrapping_add(0_i64)), l.v116);
            l.v159 = ((l.v639 as i64) as u64);
            l.v160 = ((l.v8 as i64) as u64);
            l.v161 = sub_989070(&[(l.v605.wrapping_add(0_i64)), ((l.v603 as i64).wrapping_add(0_i64))]);
            l.v162 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v159 as i64).wrapping_div(_d) } }) as u64);
            l.v163 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v159 as i64).wrapping_div(_d) } }) as u64);
            return Some(if (l.v161 >= 0_i64) { 331 } else { 332 });
        }
        331 => {
            l.v163 = (-1_i64 as u64);
            return Some(332);
        }
        332 => {
            l.v597 = (3_i64.wrapping_mul((l.v161.wrapping_add((l.v163 as i64)))));
            l.v590 = sub_989070(&[(l.n as i64), (l.v154 as i64)]);
            l.v164 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v159 as i64).wrapping_div(_d) } }) as u64);
            return Some(if (l.v590 >= 0_i64) { 333 } else { 334 });
        }
        333 => {
            l.v164 = (-1_i64 as u64);
            return Some(334);
        }
        334 => {
            l.v701 = ((l.v160 as i64) as u64);
            l.v165 = sub_989070(&[(l.v653.wrapping_add(0_i64)), (l.v160 as i64)]);
            l.v166 = ((l.v159 as i64) as u64);
            return Some(if (l.v165 >= 0_i64) { 335 } else { 336 });
        }
        335 => {
            l.v162 = (-1_i64 as u64);
            return Some(336);
        }
        336 => {
            l.v167 = (0_i64 as f32);
            l.v168 = (0_i64 as f32);
            l.v169 = (0_i64 as f32);
            l.v170 = ((l.v616 as i64) as u64);
            l.v171 = ((l.v589.wrapping_add(0_i64)) as u64);
            return Some(if (l.v597 >= 0_i64) { 337 } else { 357 });
        }
        337 => {
            l.v167 = (0_i64 as f32);
            return Some(if (l.v597 >= (l.v166 as i64)) { 338 } else { 347 });
        }
        338 => {
            l.v168 = (0_i64 as f32);
            return Some(if ((l.v597.wrapping_add(1_i64)) < (l.v166 as i64)) { 339 } else { 341 });
        }
        339 => {
            return Some(351);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(if ((l.v597.wrapping_add(2_i64)) < (l.v166 as i64)) { 343 } else { 345 });
        }
        343 => {
            return Some(355);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(346);
        }
        346 => {
            l.v169 = (0_i64 as f32);
            return Some(356);
        }
        347 => {
            l.v167 = ((l.v638.wrapping_add(l.v597)) as f32);
            l.v168 = (0_i64 as f32);
            return Some(if ((l.v597.wrapping_add(1_i64)) >= (l.v166 as i64)) { 348 } else { 350 });
        }
        348 => {
            return Some(342);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(351);
        }
        351 => {
            l.v168 = ((l.v638.wrapping_add((l.v597.wrapping_add(1_i64)))) as f32);
            return Some(if ((l.v597.wrapping_add(2_i64)) >= (l.v166 as i64)) { 352 } else { 354 });
        }
        352 => {
            return Some(346);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(355);
        }
        355 => {
            l.v169 = ((l.v638.wrapping_add((l.v597.wrapping_add(2_i64)))) as f32);
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v172 = ((l.v590.wrapping_add((l.v164 as i64))) as u64);
            l.v173 = (3_i64.wrapping_mul((l.v172 as i64)));
            l.v174 = (0_i64 as f32);
            l.v175 = (0_i64 as f32);
            l.v176 = (0_i64 as f32);
            return Some(if (((3_i64.wrapping_mul((l.v172 as i64))) & -9223372036854775808_i64) == 0_i64) { 358 } else { 378 });
        }
        358 => {
            l.v174 = (0_i64 as f32);
            return Some(if (l.v173 >= (l.v166 as i64)) { 359 } else { 368 });
        }
        359 => {
            l.v175 = (0_i64 as f32);
            return Some(if ((l.v173.wrapping_add(1_i64)) < (l.v166 as i64)) { 360 } else { 362 });
        }
        _ => None,
    }
}

// split-helper 10/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part9(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(372);
        }
        361 => {
            return Some(362);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(if ((l.v173.wrapping_add(2_i64)) < (l.v166 as i64)) { 364 } else { 366 });
        }
        364 => {
            return Some(376);
        }
        365 => {
            return Some(366);
        }
        366 => {
            return Some(367);
        }
        367 => {
            l.v176 = (0_i64 as f32);
            return Some(377);
        }
        368 => {
            l.v174 = ((l.v638.wrapping_add((3_i64.wrapping_mul((l.v172 as i64))))) as f32);
            l.v175 = (0_i64 as f32);
            return Some(if ((l.v173.wrapping_add(1_i64)) >= (l.v166 as i64)) { 369 } else { 371 });
        }
        369 => {
            return Some(363);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(372);
        }
        372 => {
            l.v175 = ((l.v638.wrapping_add(((3_i64.wrapping_mul((l.v172 as i64))).wrapping_add(1_i64)))) as f32);
            return Some(if ((l.v173.wrapping_add(2_i64)) >= (l.v166 as i64)) { 373 } else { 375 });
        }
        373 => {
            return Some(367);
        }
        374 => {
            return Some(375);
        }
        375 => {
            return Some(376);
        }
        376 => {
            l.v176 = ((l.v638.wrapping_add(((3_i64.wrapping_mul((l.v172 as i64))).wrapping_add(2_i64)))) as f32);
            return Some(377);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v177 = ((l.v165.wrapping_add((l.v162 as i64))) as u64);
            l.v178 = ((3_i64.wrapping_mul((l.v177 as i64))) as u64);
            l.v179 = (0_i64 as f32);
            l.v180 = (0_i64 as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), 2143289344_i64);
            return Some(if (((3_i64.wrapping_mul((l.v177 as i64))) & -9223372036854775808_i64) == 0_i64) { 379 } else { 399 });
        }
        379 => {
            l.v179 = (0_i64 as f32);
            return Some(if ((l.v178 as i64) >= (l.v166 as i64)) { 380 } else { 389 });
        }
        380 => {
            l.v180 = (0_i64 as f32);
            return Some(if (((l.v178 as i64).wrapping_add(1_i64)) < (l.v166 as i64)) { 381 } else { 383 });
        }
        381 => {
            return Some(393);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(if (((l.v178 as i64).wrapping_add(2_i64)) < (l.v166 as i64)) { 385 } else { 387 });
        }
        385 => {
            return Some(397);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), 2143289344_i64);
            return Some(398);
        }
        389 => {
            l.v179 = ((l.v638.wrapping_add((3_i64.wrapping_mul((l.v177 as i64))))) as f32);
            l.v180 = (0_i64 as f32);
            return Some(if (((l.v178 as i64).wrapping_add(1_i64)) >= (l.v166 as i64)) { 390 } else { 392 });
        }
        390 => {
            return Some(384);
        }
        391 => {
            return Some(392);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v180 = ((l.v638.wrapping_add(((3_i64.wrapping_mul((l.v177 as i64))).wrapping_add(1_i64)))) as f32);
            return Some(if (((l.v178 as i64).wrapping_add(2_i64)) >= (l.v166 as i64)) { 394 } else { 396 });
        }
        394 => {
            return Some(388);
        }
        395 => {
            return Some(396);
        }
        396 => {
            return Some(397);
        }
        397 => {
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), (((l.v638.wrapping_add(((3_i64.wrapping_mul((l.v177 as i64))).wrapping_add(2_i64)))) as u32) as i64));
            return Some(398);
        }
        398 => {
            return Some(399);
        }
        399 => {
            l.v181 = (0_i64 as i32);
            l.v182 = (0_i64 as i32);
            return Some(if ((l.v597 >= 0_i64) && (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { l.v597.wrapping_div(_d) } }) < (l.v643 as i64))) { 400 } else { 401 });
        }
        _ => None,
    }
}

// split-helper 11/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part10(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_989070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v183 = ((16_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { l.v597.wrapping_div(_d) } }))) as u64);
            l.v182 = ((l.v642.wrapping_add((l.v183 as i64))) as i32);
            let _ = ((l.v606.wrapping_add(0_i64)), (l.v642.wrapping_add(((l.v183 as i64).wrapping_add(4_i64)))));
            let _ = ((((l.v606.wrapping_add(1_i64)) as u32) as i64), (l.v642.wrapping_add(((l.v183 as i64).wrapping_add(12_i64)))));
            return Some(401);
        }
        401 => {
            return Some(if (l.v173 >= 0_i64) { 402 } else { 405 });
        }
        402 => {
            l.v184 = ((3_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v172 as i64).wrapping_div(_d) } }))) as u64);
            return Some(if ((l.v184 as i64) < (l.v643 as i64)) { 403 } else { 404 });
        }
        403 => {
            l.v185 = (16_i64.wrapping_mul((l.v184 as i64)));
            l.v181 = ((l.v642.wrapping_add(l.v185)) as i32);
            let _ = ((l.v619 as i64), (l.v642.wrapping_add((l.v185.wrapping_add(4_i64)))));
            let _ = (DWORD2(&[(l.v619 as i64)]), (l.v642.wrapping_add((l.v185.wrapping_add(12_i64)))));
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v186 = (0_i64 as i32);
            return Some(if ((((l.v178 as i64) & -9223372036854775808_i64) == 0_i64) && (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v178 as i64).wrapping_div(_d) } }) < (l.v643 as i64))) { 406 } else { 407 });
        }
        406 => {
            l.v187 = ((16_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v178 as i64).wrapping_div(_d) } }))) as u64);
            l.v186 = ((l.v642.wrapping_add((l.v187 as i64))) as i32);
            let _ = ((l.v646.wrapping_add(0_i64)), (l.v642.wrapping_add(((l.v187 as i64).wrapping_add(4_i64)))));
            let _ = ((((l.v646.wrapping_add(1_i64)) as u32) as i64), (l.v642.wrapping_add(((l.v187 as i64).wrapping_add(12_i64)))));
            return Some(407);
        }
        407 => {
            let _ = ((((l.v671.wrapping_add(0_i64)) as u32) as i64), (l.v182 as i64));
            let _ = (((((l.v671.wrapping_add(1_i64)) as u64) >> 32) as i64), (l.v606.wrapping_add(1_i64)));
            let _ = ((l.v671.wrapping_add(4_i64)), (l.v606.wrapping_add(0_i64)));
            l.size = ((((((l.size as i64) >> 32) << 32) | (((l.v181 as i64) as u32) as i64))) as i128);
            l.size = ((((l.size as u32) as i64) | (DWORD2(&[(l.v619 as i64)]).wrapping_shl(32))) as i128);
            l.v7 = (l.v619 as i64);
            let _ = (((l.size as i64).wrapping_add(4_i64)), (l.v619 as i64));
            l.v673 = ((((((l.v673 as i64) >> 32) << 32) | (((l.v186 as i64) as u32) as i64))) as i128);
            l.v673 = ((((l.v673 as u32) as i64) | ((l.v646.wrapping_add(1_i64)).wrapping_shl(32))) as i128);
            let _ = (((l.v673 as i64).wrapping_add(4_i64)), (l.v646.wrapping_add(0_i64)));
            l.v188 = ((if ((l.v596 != -1_i64) && ((l.v625 != 0_i64) && (((l.v612.wrapping_add(1_i64)) != 0_i64) && ((l.v624 != 0_i64) && ((l.v628 != -1_i64) && ((l.v611 != 0_i64) && ((l.v627 as i64) != 0_i64))))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (l.v597, (l.v168 as i64));
            l.v604 = (((((l.v604 as i64) >> 32) << 32) | ((((l.v13 as i64).wrapping_add(0_i64)) as u32) as i64)));
            let _ = (l.v590, (l.v167 as i64));
            l.v591 = ((l.v169 as i64) as f32);
            l.v602 = ((l.v174 as i64) as f32);
            l.v601 = ((l.v175 as i64) as f32);
            l.v600 = ((l.v176 as i64) as f32);
            l.v599 = ((l.v179 as i64) as f32);
            l.v598 = ((l.v180 as i64) as f32);
            return Some(if ((l.v188 as i64) != 0_i64) { 408 } else { 479 });
        }
        408 => {
            l.v189 = l.v640;
            l.v190 = ((l.v641 as i64) as u64);
            l.v191 = sub_989070(&[l.v625, (l.v627 as i64)]);
            l.v192 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v190 as i64).wrapping_div(_d) } }) as u64);
            l.v193 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v190 as i64).wrapping_div(_d) } }) as u64);
            return Some(if (l.v191 >= 0_i64) { 409 } else { 410 });
        }
        409 => {
            l.v193 = (-1_i64 as u64);
            return Some(410);
        }
        410 => {
            l.v194 = (3_i64.wrapping_mul((l.v191.wrapping_add((l.v193 as i64)))));
            l.v195 = (2143289344_i64 as i32);
            l.v196 = (2143289344_i64 as i32);
            l.v197 = (2143289344_i64 as i32);
            return Some(if (l.v194 >= 0_i64) { 411 } else { 431 });
        }
        411 => {
            l.v195 = (2143289344_i64 as i32);
            return Some(if (l.v194 >= (l.v190 as i64)) { 412 } else { 421 });
        }
        412 => {
            l.v196 = (2143289344_i64 as i32);
            return Some(if ((l.v194.wrapping_add(1_i64)) < (l.v190 as i64)) { 413 } else { 415 });
        }
        413 => {
            return Some(425);
        }
        414 => {
            return Some(415);
        }
        415 => {
            return Some(416);
        }
        416 => {
            return Some(if ((l.v194.wrapping_add(2_i64)) < (l.v190 as i64)) { 417 } else { 419 });
        }
        417 => {
            return Some(429);
        }
        418 => {
            return Some(419);
        }
        419 => {
            return Some(420);
        }
        420 => {
            l.v197 = (2143289344_i64 as i32);
            return Some(430);
        }
        421 => {
            l.v195 = ((l.v189.wrapping_add(l.v194)) as i32);
            l.v196 = (2143289344_i64 as i32);
            return Some(if ((l.v194.wrapping_add(1_i64)) >= (l.v190 as i64)) { 422 } else { 424 });
        }
        422 => {
            return Some(416);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v196 = ((l.v189.wrapping_add((l.v194.wrapping_add(1_i64)))) as i32);
            return Some(if ((l.v194.wrapping_add(2_i64)) >= (l.v190 as i64)) { 426 } else { 428 });
        }
        426 => {
            return Some(420);
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(429);
        }
        429 => {
            l.v197 = ((l.v189.wrapping_add((l.v194.wrapping_add(2_i64)))) as i32);
            return Some(430);
        }
        430 => {
            return Some(431);
        }
        431 => {
            l.v632 = ((l.v197 as i64) as i32);
            l.v633 = ((l.v196 as i64) as i32);
            l.v634 = ((l.v195 as i64) as i32);
            l.v198 = sub_989070(&[l.v624, l.v697]);
            l.v199 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v190 as i64).wrapping_div(_d) } }) as u64);
            return Some(if (l.v198 >= 0_i64) { 432 } else { 433 });
        }
        432 => {
            l.v199 = (-1_i64 as u64);
            return Some(433);
        }
        433 => {
            l.v200 = ((l.v198.wrapping_add((l.v199 as i64))) as u64);
            l.v201 = ((3_i64.wrapping_mul((l.v200 as i64))) as u64);
            l.v609 = (2143289344_i64 as i32);
            l.v202 = (2143289344_i64 as i32);
            l.v203 = (2143289344_i64 as i32);
            return Some(if (((3_i64.wrapping_mul((l.v200 as i64))) & -9223372036854775808_i64) == 0_i64) { 434 } else { 454 });
        }
        434 => {
            l.v609 = (2143289344_i64 as i32);
            return Some(if ((l.v201 as i64) >= (l.v190 as i64)) { 435 } else { 444 });
        }
        435 => {
            l.v202 = (2143289344_i64 as i32);
            return Some(if (((l.v201 as i64).wrapping_add(1_i64)) < (l.v190 as i64)) { 436 } else { 438 });
        }
        436 => {
            return Some(448);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(439);
        }
        439 => {
            return Some(if (((l.v201 as i64).wrapping_add(2_i64)) < (l.v190 as i64)) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part11(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_989070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(452);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            l.v203 = (2143289344_i64 as i32);
            return Some(453);
        }
        444 => {
            l.v609 = ((l.v189.wrapping_add((3_i64.wrapping_mul((l.v200 as i64))))) as i32);
            l.v202 = (2143289344_i64 as i32);
            return Some(if (((l.v201 as i64).wrapping_add(1_i64)) >= (l.v190 as i64)) { 445 } else { 447 });
        }
        445 => {
            return Some(439);
        }
        446 => {
            return Some(447);
        }
        447 => {
            return Some(448);
        }
        448 => {
            l.v202 = ((l.v189.wrapping_add(((3_i64.wrapping_mul((l.v200 as i64))).wrapping_add(1_i64)))) as i32);
            return Some(if (((l.v201 as i64).wrapping_add(2_i64)) >= (l.v190 as i64)) { 449 } else { 451 });
        }
        449 => {
            return Some(443);
        }
        450 => {
            return Some(451);
        }
        451 => {
            return Some(452);
        }
        452 => {
            l.v203 = ((l.v189.wrapping_add(((3_i64.wrapping_mul((l.v200 as i64))).wrapping_add(2_i64)))) as i32);
            return Some(453);
        }
        453 => {
            return Some(454);
        }
        454 => {
            l.v630 = ((l.v203 as i64) as i32);
            l.v631 = ((l.v202 as i64) as u32);
            l.v204 = sub_989070(&[l.v611, l.v696]);
            return Some(if (l.v204 >= 0_i64) { 455 } else { 456 });
        }
        455 => {
            l.v192 = (-1_i64 as u64);
            return Some(456);
        }
        456 => {
            l.v205 = (3_i64.wrapping_mul((l.v204.wrapping_add((l.v192 as i64)))));
            l.v206 = (_mm_cvtsi32_si128(&[2143289344_i64]) as i128);
            return Some(if (l.v205 < 0_i64) { 457 } else { 458 });
        }
        457 => {
            l.v608 = (_mm_cvtsi128_si32(&[(l.v206 as i64)]) as i32);
            l.v5 = ((l.v206 as i64) as i128);
            l.v618 = ((l.v608 as i64) as u32);
            l.v170 = ((l.v616 as i64) as u64);
            l.v171 = ((l.v589.wrapping_add(0_i64)) as u64);
            l.v168 = (l.v597 as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v167 = (l.v590 as f32);
            l.v169 = ((l.v591 as i64) as f32);
            l.v174 = ((l.v602 as i64) as f32);
            l.v175 = ((l.v601 as i64) as f32);
            l.v176 = ((l.v600 as i64) as f32);
            l.v179 = ((l.v599 as i64) as f32);
            l.v180 = ((l.v598 as i64) as f32);
            return Some(478);
        }
        458 => {
            l.v608 = (_mm_cvtsi128_si32(&[(l.v206 as i64)]) as i32);
            l.v170 = ((l.v616 as i64) as u64);
            l.v171 = ((l.v589.wrapping_add(0_i64)) as u64);
            l.v168 = (l.v597 as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v167 = (l.v590 as f32);
            l.v169 = ((l.v591 as i64) as f32);
            l.v174 = ((l.v602 as i64) as f32);
            l.v175 = ((l.v601 as i64) as f32);
            l.v176 = ((l.v600 as i64) as f32);
            l.v179 = ((l.v599 as i64) as f32);
            l.v180 = ((l.v598 as i64) as f32);
            return Some(if (l.v205 < (l.v190 as i64)) { 459 } else { 469 });
        }
        459 => {
            l.v608 = ((l.v189.wrapping_add(l.v205)) as i32);
            l.v5 = ((l.v206 as i64) as i128);
            return Some(if ((l.v205.wrapping_add(1_i64)) >= (l.v190 as i64)) { 460 } else { 462 });
        }
        460 => {
            return Some(473);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(463);
        }
        463 => {
            l.v5 = (_mm_cvtsi32_si128(&[(l.v189.wrapping_add((l.v205.wrapping_add(1_i64))))]) as i128);
            return Some(if ((l.v205.wrapping_add(2_i64)) >= (l.v190 as i64)) { 464 } else { 466 });
        }
        464 => {
            return Some(477);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v206 = (_mm_cvtsi32_si128(&[(l.v189.wrapping_add((l.v205.wrapping_add(2_i64))))]) as i128);
            return Some(477);
        }
        468 => {
            return Some(469);
        }
        469 => {
            l.v5 = ((l.v206 as i64) as i128);
            return Some(if ((l.v205.wrapping_add(1_i64)) < (l.v190 as i64)) { 470 } else { 472 });
        }
        470 => {
            return Some(463);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(if ((l.v205.wrapping_add(2_i64)) < (l.v190 as i64)) { 474 } else { 476 });
        }
        474 => {
            return Some(467);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(477);
        }
        477 => {
            l.v618 = (_mm_cvtsi128_si32(&[(l.v206 as i64)]) as u32);
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            l.v7 = (((((l.v7 as i64) >> 8) << 8) | (((if ((l.v617 != -1_i64) && (l.v615 != 0_i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v207 = ((l.v7 & ((if (((l.v594.wrapping_add(1_i64)) != 0_i64) && (l.v613 != 0_i64)) { 1_i64 } else { 0_i64 }) & (if ((l.v629 != -1_i64) && ((l.v626 != 0_i64) && ((l.v170 as i64) != 0_i64))) { 1_i64 } else { 0_i64 }))) as i8);
            return Some(if ((l.v207 as i64) == 1_i64) { 480 } else { 507 });
        }
        _ => None,
    }
}

// split-helper 13/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part12(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_989070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v587 = (_mm_cvtsi128_si32(&[(l.v5 as i64)]) as u32);
            l.v592 = (((((l.v592 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v610 = l.v644;
            l.v208 = ((l.v645 as i64) as u64);
            l.v209 = sub_989070(&[l.v615, (l.v170 as i64)]);
            l.v210 = ((l.v208 as i64).wrapping_shr((1_i64 as u32)));
            l.v211 = ((l.v208 as i64).wrapping_shr((1_i64 as u32)));
            return Some(if (l.v209 >= 0_i64) { 481 } else { 482 });
        }
        481 => {
            l.v211 = -1_i64;
            return Some(482);
        }
        482 => {
            l.v212 = (l.v209.wrapping_add(l.v211));
            l.v213 = ((if ((l.v212 & 4611686018427387904_i64) != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v214 = ((2_i64.wrapping_mul(l.v212)) as u64);
            return Some(if ((l.v213 as i64) != 0_i64) { 483 } else { 484 });
        }
        483 => {
            l.v219 = 9205357640488583168_i64;
            l.v216 = l.v613;
            return Some(489);
        }
        484 => {
            l.v215 = 2143289344_i64;
            l.v216 = l.v613;
            return Some(if ((l.v214 as i64) < (l.v208 as i64)) { 485 } else { 486 });
        }
        485 => {
            l.v215 = (l.v610.wrapping_add((l.v214 as i64)));
            return Some(486);
        }
        486 => {
            l.v217 = (((l.v214 as i64).wrapping_add(1_i64)) as u64);
            l.v218 = (9205357638345293824_i64 as u64);
            return Some(if ((l.v217 as i64) < (l.v208 as i64)) { 487 } else { 488 });
        }
        487 => {
            l.v218 = (((l.v610.wrapping_add((l.v217 as i64))).wrapping_shl((32_i64 as u32))) as u64);
            return Some(488);
        }
        488 => {
            l.v219 = (l.v215 | (l.v218 as i64));
            return Some(489);
        }
        489 => {
            l.v220 = sub_989070(&[l.v216, l.v698]);
            l.v221 = ((l.v208 as i64).wrapping_shr((1_i64 as u32)));
            return Some(if (l.v220 >= 0_i64) { 490 } else { 491 });
        }
        490 => {
            l.v221 = -1_i64;
            return Some(491);
        }
        491 => {
            l.v222 = (2_i64.wrapping_mul((l.v220.wrapping_add(l.v221))));
            l.v223 = 9205357640488583168_i64;
            return Some(if (l.v222 >= 0_i64) { 492 } else { 497 });
        }
        492 => {
            l.v224 = 2143289344_i64;
            return Some(if (l.v222 < (l.v208 as i64)) { 493 } else { 494 });
        }
        493 => {
            l.v224 = (l.v610.wrapping_add(l.v222));
            return Some(494);
        }
        494 => {
            l.v225 = ((l.v222.wrapping_add(1_i64)) as u64);
            l.v226 = (9205357638345293824_i64 as u64);
            return Some(if ((l.v225 as i64) < (l.v208 as i64)) { 495 } else { 496 });
        }
        495 => {
            l.v226 = (((l.v610.wrapping_add((l.v225 as i64))).wrapping_shl((32_i64 as u32))) as u64);
            return Some(496);
        }
        496 => {
            l.v223 = (l.v224 | (l.v226 as i64));
            return Some(497);
        }
        497 => {
            l.v699 = l.v223;
            l.v700 = l.v219;
            l.v227 = sub_989070(&[l.v626, ((l.v623 as i64).wrapping_add(0_i64))]);
            return Some(if (l.v227 >= 0_i64) { 498 } else { 499 });
        }
        498 => {
            l.v210 = -1_i64;
            return Some(499);
        }
        499 => {
            l.v228 = (l.v227.wrapping_add(l.v210));
            l.v213 = ((if ((l.v228 & 4611686018427387904_i64) != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v229 = ((2_i64.wrapping_mul(l.v228)) as u64);
            return Some(if ((l.v213 as i64) != 0_i64) { 500 } else { 501 });
        }
        500 => {
            l.v171 = ((l.v589.wrapping_add(0_i64)) as u64);
            l.v168 = (l.v597 as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v167 = (l.v590 as f32);
            l.v169 = ((l.v591 as i64) as f32);
            l.v174 = ((l.v602 as i64) as f32);
            l.v175 = ((l.v601 as i64) as f32);
            l.v176 = ((l.v600 as i64) as f32);
            l.v179 = ((l.v599 as i64) as f32);
            l.v180 = ((l.v598 as i64) as f32);
            l.v7 = 9205357640488583168_i64;
            l.v207 = (l.v592 as i8);
            l.v5 = (_mm_cvtsi32_si128(&[(l.v587 as i64)]) as i128);
            return Some(506);
        }
        501 => {
            l.v230 = 2143289344_i64;
            l.v168 = (l.v597 as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v167 = (l.v590 as f32);
            l.v169 = ((l.v591 as i64) as f32);
            l.v174 = ((l.v602 as i64) as f32);
            l.v175 = ((l.v601 as i64) as f32);
            l.v176 = ((l.v600 as i64) as f32);
            l.v179 = ((l.v599 as i64) as f32);
            l.v180 = ((l.v598 as i64) as f32);
            l.v207 = (l.v592 as i8);
            l.v5 = (_mm_cvtsi32_si128(&[(l.v587 as i64)]) as i128);
            return Some(if ((l.v229 as i64) < (l.v208 as i64)) { 502 } else { 503 });
        }
        502 => {
            l.v230 = (l.v610.wrapping_add((l.v229 as i64)));
            return Some(503);
        }
        503 => {
            l.v231 = (((l.v229 as i64).wrapping_add(1_i64)) as u64);
            l.v232 = (9205357638345293824_i64 as u64);
            return Some(if ((l.v231 as i64) < (l.v208 as i64)) { 504 } else { 505 });
        }
        504 => {
            l.v232 = (((l.v610.wrapping_add((l.v231 as i64))).wrapping_shl((32_i64 as u32))) as u64);
            return Some(505);
        }
        505 => {
            l.v7 = (l.v230 | (l.v232 as i64));
            l.v171 = ((l.v589.wrapping_add(0_i64)) as u64);
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            return Some(if ((l.v637 as i64) == 0_i64) { 508 } else { 510 });
        }
        508 => {
            return Some(1168);
        }
        509 => {
            return Some(510);
        }
        510 => {
            l.v233 = (l.v636.wrapping_add((19_i64.wrapping_mul((l.v637 as i64)))));
            l.v234 = (l.v233.wrapping_sub(14_i64));
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ((l.v233.wrapping_sub(16_i64)).wrapping_sub(l.v234)));
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) <= 2_i64) { 511 } else { 512 });
        }
        511 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(16_i64)), l.v234, 3_i64, 4_i64, 4_i64]);
            l.v5 = (_mm_cvtsi32_si128(&[_mm_cvtsi128_si32(&[(l.v5 as i64)])]) as i128);
            l.v7 = l.v592;
            l.v180 = ((l.v598 as i64) as f32);
            l.v179 = ((l.v599 as i64) as f32);
            l.v176 = ((l.v600 as i64) as f32);
            l.v175 = ((l.v601 as i64) as f32);
            l.v174 = ((l.v602 as i64) as f32);
            l.v169 = ((l.v591 as i64) as f32);
            l.v167 = (l.v590 as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v168 = (l.v597 as f32);
            l.v234 = (l.v233.wrapping_sub(14_i64));
            return Some(512);
        }
        512 => {
            l.v235 = (l.v233.wrapping_sub(15_i64));
            let _ = ((l.v235.wrapping_add((4_i64.wrapping_mul(l.v234)))), (l.v167 as i64));
            let _ = ((l.v235.wrapping_add(((4_i64.wrapping_mul(l.v234)).wrapping_add(4_i64)))), (l.v168 as i64));
            let _ = ((l.v235.wrapping_add(((4_i64.wrapping_mul(l.v234)).wrapping_add(8_i64)))), (l.v169 as i64));
            l.v236 = (l.v234.wrapping_add(3_i64));
            let _ = ((l.v233.wrapping_sub(14_i64)), l.v236);
            return Some(if (((l.v233.wrapping_sub(16_i64)).wrapping_sub(l.v236)) <= 2_i64) { 513 } else { 514 });
        }
        513 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(16_i64)), l.v236, 3_i64, 4_i64, 4_i64]);
            l.v5 = (_mm_cvtsi32_si128(&[_mm_cvtsi128_si32(&[(l.v5 as i64)])]) as i128);
            l.v7 = l.v592;
            l.v180 = ((l.v598 as i64) as f32);
            l.v179 = ((l.v599 as i64) as f32);
            l.v176 = ((l.v600 as i64) as f32);
            l.v175 = ((l.v601 as i64) as f32);
            l.v174 = ((l.v602 as i64) as f32);
            l.v169 = ((l.v591 as i64) as f32);
            l.v167 = (l.v590 as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v168 = (l.v597 as f32);
            l.v236 = (l.v233.wrapping_sub(14_i64));
            return Some(514);
        }
        514 => {
            l.v237 = (l.v233.wrapping_sub(15_i64));
            let _ = ((l.v237.wrapping_add((4_i64.wrapping_mul(l.v236)))), (l.v174 as i64));
            let _ = ((l.v237.wrapping_add(((4_i64.wrapping_mul(l.v236)).wrapping_add(4_i64)))), (l.v175 as i64));
            let _ = ((l.v237.wrapping_add(((4_i64.wrapping_mul(l.v236)).wrapping_add(8_i64)))), (l.v176 as i64));
            l.v238 = (l.v236.wrapping_add(3_i64));
            let _ = ((l.v233.wrapping_sub(14_i64)), l.v238);
            return Some(if (((l.v233.wrapping_sub(16_i64)).wrapping_sub(l.v238)) <= 2_i64) { 515 } else { 516 });
        }
        515 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(16_i64)), l.v238, 3_i64, 4_i64, 4_i64]);
            l.v5 = (_mm_cvtsi32_si128(&[_mm_cvtsi128_si32(&[(l.v5 as i64)])]) as i128);
            l.v7 = l.v592;
            l.v180 = ((l.v598 as i64) as f32);
            l.v179 = ((l.v599 as i64) as f32);
            l.v176 = ((l.v600 as i64) as f32);
            l.v175 = ((l.v601 as i64) as f32);
            l.v174 = ((l.v602 as i64) as f32);
            l.v169 = ((l.v591 as i64) as f32);
            l.v167 = (l.v590 as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v168 = (l.v597 as f32);
            l.v238 = (l.v233.wrapping_sub(14_i64));
            return Some(516);
        }
        516 => {
            l.v610 = ((l.v171 as i64).wrapping_add(1_i64));
            l.v239 = (l.v233.wrapping_sub(15_i64));
            let _ = ((l.v239.wrapping_add((4_i64.wrapping_mul(l.v238)))), (l.v179 as i64));
            let _ = ((l.v239.wrapping_add(((4_i64.wrapping_mul(l.v238)).wrapping_add(4_i64)))), (l.v180 as i64));
            let _ = ((l.v239.wrapping_add(((4_i64.wrapping_mul(l.v238)).wrapping_add(8_i64)))), ((l.v13 as i64).wrapping_add(0_i64)));
            let _ = ((l.v233.wrapping_sub(14_i64)), (l.v238.wrapping_add(3_i64)));
            l.i = 0_i64;
            return Some(517);
        }
        517 => {
            return Some(if (l.i != 6_i64) { 518 } else { 528 });
        }
        518 => {
            return Some(520);
        }
        519 => {
            l.i = (l.i as i64).wrapping_add(2_i64);
            return Some(517);
        }
        _ => None,
    }
}

// split-helper 14/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part13(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(if ((((l.v671.wrapping_add(l.i)) as u8) as i64) == 0_i64) { 521 } else { 525 });
        }
        521 => {
            l.i = (l.i as i64).wrapping_add(2_i64);
            return Some(if (l.i == 6_i64) { 522 } else { 524 });
        }
        522 => {
            return Some(529);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(520);
        }
        525 => {
            l.v252 = (l.v233.wrapping_sub(8_i64));
            return Some(if (((l.v233.wrapping_sub(10_i64)).wrapping_sub(l.v252)) <= 2_i64) { 526 } else { 527 });
        }
        526 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(10_i64)), l.v252, 3_i64, 4_i64, 4_i64]);
            l.v5 = (_mm_cvtsi32_si128(&[_mm_cvtsi128_si32(&[(l.v5 as i64)])]) as i128);
            l.v7 = l.v592;
            l.v180 = ((l.v598 as i64) as f32);
            l.v179 = ((l.v599 as i64) as f32);
            l.v176 = ((l.v600 as i64) as f32);
            l.v175 = ((l.v601 as i64) as f32);
            l.v174 = ((l.v602 as i64) as f32);
            l.v169 = ((l.v591 as i64) as f32);
            l.v167 = (l.v590 as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v168 = (l.v597 as f32);
            l.v252 = (l.v233.wrapping_sub(8_i64));
            return Some(527);
        }
        527 => {
            l.v253 = (l.v233.wrapping_sub(9_i64));
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ((((l.v671.wrapping_add((l.i.wrapping_add(1_i64)))) as u64) >> 32) as i64));
            let _ = ((l.v253.wrapping_add(((4_i64.wrapping_mul(l.v252)).wrapping_add(8_i64)))), DWORD2(&[(l.v6 as i64)]));
            let _ = ((l.v253.wrapping_add((4_i64.wrapping_mul(l.v252)))), ((l.v671.wrapping_add(l.i)).wrapping_add(4_i64)));
            let _ = ((l.v233.wrapping_sub(8_i64)), (l.v252.wrapping_add(3_i64)));
            return Some(517);
        }
        528 => {
            return Some(529);
        }
        529 => {
            l.v590 = l.v44;
            return Some(if ((l.v188 as i64) != 0_i64) { 530 } else { 537 });
        }
        530 => {
            l.v241 = (l.v233.wrapping_sub(11_i64));
            l.v4 = (l.src.wrapping_add(0_i64));
            l.v242 = (((l.v107 as i64).wrapping_sub(2_i64)) as u64);
            l.v243 = ((l.v593.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v233.wrapping_sub(13_i64)).wrapping_sub(l.v241)) < 3_i64) { 531 } else { 532 });
        }
        531 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(13_i64)), l.v241, 3_i64, 4_i64, 4_i64]);
            l.v5 = (_mm_cvtsi32_si128(&[_mm_cvtsi128_si32(&[(l.v5 as i64)])]) as i128);
            l.v7 = l.v592;
            l.v241 = (l.v233.wrapping_sub(11_i64));
            return Some(532);
        }
        532 => {
            l.v244 = ((l.v633 as i64) as i32);
            l.v245 = ((l.v632 as i64) as i32);
            l.v246 = (l.v233.wrapping_sub(12_i64));
            let _ = ((l.v246.wrapping_add((4_i64.wrapping_mul(l.v241)))), (l.v634 as i64));
            let _ = ((l.v246.wrapping_add(((4_i64.wrapping_mul(l.v241)).wrapping_add(4_i64)))), (l.v244 as i64));
            let _ = ((l.v246.wrapping_add(((4_i64.wrapping_mul(l.v241)).wrapping_add(8_i64)))), (l.v245 as i64));
            l.v247 = (l.v241.wrapping_add(3_i64));
            let _ = ((l.v233.wrapping_sub(11_i64)), l.v247);
            return Some(if (((l.v233.wrapping_sub(13_i64)).wrapping_sub(l.v247)) <= 2_i64) { 533 } else { 534 });
        }
        533 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(13_i64)), l.v247, 3_i64, 4_i64, 4_i64]);
            l.v5 = (_mm_cvtsi32_si128(&[_mm_cvtsi128_si32(&[(l.v5 as i64)])]) as i128);
            l.v7 = l.v592;
            l.v247 = (l.v233.wrapping_sub(11_i64));
            return Some(534);
        }
        534 => {
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (l.v631 as i64));
            l.v248 = ((l.v630 as i64) as i32);
            l.v249 = (l.v233.wrapping_sub(12_i64));
            let _ = ((l.v249.wrapping_add((4_i64.wrapping_mul(l.v247)))), (l.v609 as i64));
            let _ = ((l.v249.wrapping_add(((4_i64.wrapping_mul(l.v247)).wrapping_add(4_i64)))), ((l.v12 as i64).wrapping_add(0_i64)));
            let _ = ((l.v249.wrapping_add(((4_i64.wrapping_mul(l.v247)).wrapping_add(8_i64)))), (l.v248 as i64));
            l.v250 = (l.v247.wrapping_add(3_i64));
            let _ = ((l.v233.wrapping_sub(11_i64)), l.v250);
            return Some(if (((l.v233.wrapping_sub(13_i64)).wrapping_sub(l.v250)) <= 2_i64) { 535 } else { 536 });
        }
        535 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(13_i64)), l.v250, 3_i64, 4_i64, 4_i64]);
            l.v5 = (_mm_cvtsi32_si128(&[_mm_cvtsi128_si32(&[(l.v5 as i64)])]) as i128);
            l.v7 = l.v592;
            l.v250 = (l.v233.wrapping_sub(11_i64));
            return Some(536);
        }
        536 => {
            l.v251 = (l.v233.wrapping_sub(12_i64));
            let _ = ((l.v251.wrapping_add((4_i64.wrapping_mul(l.v250)))), (l.v608 as i64));
            let _ = ((l.v251.wrapping_add(((4_i64.wrapping_mul(l.v250)).wrapping_add(4_i64)))), _mm_cvtsi128_si32(&[(l.v5 as i64)]));
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (l.v618 as i64));
            let _ = ((l.v251.wrapping_add(((4_i64.wrapping_mul(l.v250)).wrapping_add(8_i64)))), (l.v618 as i64));
            return Some(547);
        }
        537 => {
            l.v254 = (((l.v179 as i64).wrapping_sub((l.v174 as i64))) as f32);
            l.v255 = (((l.v180 as i64).wrapping_sub((l.v175 as i64))) as f32);
            l.v256 = (((l.v13 as i64).wrapping_sub((l.v176 as i64))) as f32);
            l.v257 = (((l.v167 as i64).wrapping_sub((l.v174 as i64))) as f32);
            l.v258 = (((l.v168 as i64).wrapping_sub((l.v175 as i64))) as f32);
            l.v259 = (((l.v169 as i64).wrapping_sub((l.v176 as i64))) as f32);
            l.v260 = ((((l.v259 as i64).wrapping_mul((l.v255 as i64))).wrapping_sub(((l.v258 as i64).wrapping_mul((l.v256 as i64))))) as f32);
            l.v261 = ((((l.v256 as i64).wrapping_mul((l.v257 as i64))).wrapping_sub(((l.v259 as i64).wrapping_mul((l.v254 as i64))))) as f32);
            l.v262 = ((((l.v258 as i64).wrapping_mul((l.v254 as i64))).wrapping_sub(((l.v257 as i64).wrapping_mul((l.v255 as i64))))) as f32);
            let _ = (((l.v12 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v12 as i64), fsqrt(&[(((l.v262 as i64).wrapping_mul((l.v262 as i64))).wrapping_add((((l.v261 as i64).wrapping_mul((l.v261 as i64))).wrapping_add(((l.v260 as i64).wrapping_mul((l.v260 as i64)))))))]));
            l.v11 = (1065353216_i64 as i128);
            let _ = ((l.v11 as i64), ({ let _d = (l.v12 as i64); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }));
            l.v6 = ((((((l.v6 as i64) >> 32) << 32) | ((_mm_cvtsi128_si32(&[(l.v11 as i64)]) as u32) as i64))) as i128);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (((l.v6 as i64) & 2147483647_i64).wrapping_sub(8388608_i64)));
            let _ = (BYTE8(&[(l.v6 as i64)]), (if (((l.v6 as i64) >= 0_i64) && (DWORD2(&[(l.v6 as i64)]) < 2130706432_i64)) { 1_i64 } else { 0_i64 }));
            l.v4 = (l.src.wrapping_add(0_i64));
            l.v242 = (((l.v107 as i64).wrapping_sub(2_i64)) as u64);
            l.v243 = ((l.v593.wrapping_add(0_i64)) as u64);
            return Some(if ((BYTE8(&[(l.v6 as i64)]) | (if (((l.v6 as i64).wrapping_sub(1_i64)) < 8388607_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 538 } else { 539 });
        }
        538 => {
            l.v263 = (((l.v260 as i64).wrapping_mul((l.v11 as i64))) as f32);
            let _ = ((l.v13 as i64), ((l.v261 as i64).wrapping_mul((l.v11 as i64))));
            l.v264 = (((l.v262 as i64).wrapping_mul((l.v11 as i64))) as f32);
            return Some(540);
        }
        539 => {
            l.v263 = (((0.0_f64).to_bits() as i64) as f32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), 0_i64);
            l.v264 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(540);
        }
        540 => {
            l.v265 = (l.v233.wrapping_sub(11_i64));
            return Some(if (((l.v233.wrapping_sub(13_i64)).wrapping_sub(l.v265)) <= 2_i64) { 541 } else { 542 });
        }
        541 => {
            l.v592 = l.v7;
            let _ = (l.v597, (l.v264 as i64));
            l.v604 = (((((l.v604 as i64) >> 32) << 32) | ((((l.v13 as i64).wrapping_add(0_i64)) as u32) as i64)));
            l.v591 = ((l.v263 as i64) as f32);
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(13_i64)), l.v265, 3_i64, 4_i64, 4_i64]);
            l.v263 = ((l.v591 as i64) as f32);
            l.v7 = l.v592;
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v264 = (l.v597 as f32);
            l.v265 = (l.v233.wrapping_sub(11_i64));
            return Some(542);
        }
        542 => {
            l.v266 = (l.v233.wrapping_sub(12_i64));
            let _ = ((l.v266.wrapping_add((4_i64.wrapping_mul(l.v265)))), (l.v263 as i64));
            let _ = ((l.v266.wrapping_add(((4_i64.wrapping_mul(l.v265)).wrapping_add(4_i64)))), ((l.v13 as i64).wrapping_add(0_i64)));
            let _ = ((l.v266.wrapping_add(((4_i64.wrapping_mul(l.v265)).wrapping_add(8_i64)))), (l.v264 as i64));
            l.v267 = (l.v265.wrapping_add(3_i64));
            let _ = ((l.v233.wrapping_sub(11_i64)), l.v267);
            return Some(if (((l.v233.wrapping_sub(13_i64)).wrapping_sub(l.v267)) <= 2_i64) { 543 } else { 544 });
        }
        543 => {
            l.v592 = l.v7;
            let _ = (l.v597, (l.v264 as i64));
            l.v604 = (((((l.v604 as i64) >> 32) << 32) | ((((l.v13 as i64).wrapping_add(0_i64)) as u32) as i64)));
            l.v591 = ((l.v263 as i64) as f32);
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(13_i64)), l.v267, 3_i64, 4_i64, 4_i64]);
            l.v263 = ((l.v591 as i64) as f32);
            l.v7 = l.v592;
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v264 = (l.v597 as f32);
            l.v267 = (l.v233.wrapping_sub(11_i64));
            return Some(544);
        }
        544 => {
            l.v268 = (l.v233.wrapping_sub(12_i64));
            let _ = ((l.v268.wrapping_add((4_i64.wrapping_mul(l.v267)))), (l.v263 as i64));
            let _ = ((l.v268.wrapping_add(((4_i64.wrapping_mul(l.v267)).wrapping_add(4_i64)))), ((l.v13 as i64).wrapping_add(0_i64)));
            let _ = ((l.v268.wrapping_add(((4_i64.wrapping_mul(l.v267)).wrapping_add(8_i64)))), (l.v264 as i64));
            l.v250 = (l.v267.wrapping_add(3_i64));
            let _ = ((l.v233.wrapping_sub(11_i64)), l.v250);
            return Some(if (((l.v233.wrapping_sub(13_i64)).wrapping_sub(l.v250)) <= 2_i64) { 545 } else { 546 });
        }
        545 => {
            l.v592 = l.v7;
            let _ = (l.v597, (l.v264 as i64));
            l.v604 = (((((l.v604 as i64) >> 32) << 32) | ((((l.v13 as i64).wrapping_add(0_i64)) as u32) as i64)));
            l.v591 = ((l.v263 as i64) as f32);
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(13_i64)), l.v250, 3_i64, 4_i64, 4_i64]);
            l.v263 = ((l.v591 as i64) as f32);
            l.v7 = l.v592;
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), l.v604);
            l.v264 = (l.v597 as f32);
            l.v250 = (l.v233.wrapping_sub(11_i64));
            return Some(546);
        }
        546 => {
            l.v269 = (l.v233.wrapping_sub(12_i64));
            let _ = ((l.v269.wrapping_add((4_i64.wrapping_mul(l.v250)))), (l.v263 as i64));
            let _ = ((l.v269.wrapping_add(((4_i64.wrapping_mul(l.v250)).wrapping_add(4_i64)))), ((l.v13 as i64).wrapping_add(0_i64)));
            let _ = ((l.v269.wrapping_add(((4_i64.wrapping_mul(l.v250)).wrapping_add(8_i64)))), (l.v264 as i64));
            return Some(547);
        }
        547 => {
            let _ = ((l.v233.wrapping_sub(11_i64)), (l.v250.wrapping_add(3_i64)));
            return Some(if ((l.v207 as i64) != 0_i64) { 548 } else { 555 });
        }
        548 => {
            l.v270 = (l.v233.wrapping_sub(5_i64));
            l.v116 = ((l.v623 as i64).wrapping_add(0_i64));
            return Some(if (((l.v233.wrapping_sub(7_i64)).wrapping_sub(l.v270)) < 2_i64) { 549 } else { 550 });
        }
        549 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(7_i64)), l.v270, 2_i64, 4_i64, 4_i64]);
            l.v7 = l.v592;
            l.v270 = (l.v233.wrapping_sub(5_i64));
            return Some(550);
        }
        550 => {
            let _ = (((l.v233.wrapping_sub(6_i64)).wrapping_add((4_i64.wrapping_mul(l.v270)))), l.v700);
            l.v271 = (l.v270.wrapping_add(2_i64));
            let _ = ((l.v233.wrapping_sub(5_i64)), l.v271);
            return Some(if (((l.v233.wrapping_sub(7_i64)).wrapping_sub(l.v271)) <= 1_i64) { 551 } else { 552 });
        }
        551 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(7_i64)), l.v271, 2_i64, 4_i64, 4_i64]);
            l.v7 = l.v592;
            l.v271 = (l.v233.wrapping_sub(5_i64));
            return Some(552);
        }
        552 => {
            let _ = (((l.v233.wrapping_sub(6_i64)).wrapping_add((4_i64.wrapping_mul(l.v271)))), l.v699);
            l.v272 = (l.v271.wrapping_add(2_i64));
            let _ = ((l.v233.wrapping_sub(5_i64)), l.v272);
            return Some(if (((l.v233.wrapping_sub(7_i64)).wrapping_sub(l.v272)) <= 1_i64) { 553 } else { 554 });
        }
        553 => {
            l.v592 = l.v7;
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(7_i64)), l.v272, 2_i64, 4_i64, 4_i64]);
            l.v7 = l.v592;
            l.v272 = (l.v233.wrapping_sub(5_i64));
            return Some(554);
        }
        554 => {
            let _ = (((l.v233.wrapping_sub(6_i64)).wrapping_add((4_i64.wrapping_mul(l.v272)))), l.v7);
            l.v8 = ((l.v272.wrapping_add(2_i64)) as u64);
            let _ = ((l.v233.wrapping_sub(5_i64)), (l.v8 as i64));
            let _ = ((l.v233.wrapping_sub(7_i64)), 1_i64);
            return Some(558);
        }
        555 => {
            l.v273 = (l.v233.wrapping_sub(5_i64));
            l.v116 = ((l.v623 as i64).wrapping_add(0_i64));
            return Some(if (((l.v233.wrapping_sub(7_i64)).wrapping_sub(l.v273)) <= 5_i64) { 556 } else { 557 });
        }
        556 => {
            let _ = sub_1925a0(&[(l.v233.wrapping_sub(7_i64)), l.v273, 6_i64, 4_i64, 4_i64]);
            l.v273 = (l.v233.wrapping_sub(5_i64));
            return Some(557);
        }
        557 => {
            l.v274 = (l.v233.wrapping_sub(6_i64));
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v274.wrapping_add((4_i64.wrapping_mul(l.v273)))), 0_i64);
            let _ = ((l.v274.wrapping_add(((4_i64.wrapping_mul(l.v273)).wrapping_add(16_i64)))), 0_i64);
            l.v8 = ((l.v273.wrapping_add(6_i64)) as u64);
            let _ = ((l.v233.wrapping_sub(5_i64)), (l.v8 as i64));
            return Some(558);
        }
        558 => {
            return Some(if (l.v628 > 0_i64) { 559 } else { 560 });
        }
        559 => {
            let _ = free(&[l.v611]);
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part14(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16cbb7 = |_a: &[i64]| -> i64 { panic!("slice index out of bounds") };
    #[allow(non_snake_case)] let sub_988350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(if (l.v612 > 0_i64) { 561 } else { 562 });
        }
        561 => {
            let _ = free(&[l.v624]);
            return Some(562);
        }
        562 => {
            return Some(if (l.v596 > 0_i64) { 563 } else { 564 });
        }
        563 => {
            let _ = free(&[l.v625]);
            return Some(564);
        }
        564 => {
            return Some(if (l.v629 > 0_i64) { 565 } else { 566 });
        }
        565 => {
            let _ = free(&[l.v626]);
            return Some(566);
        }
        566 => {
            return Some(if (l.v594 > 0_i64) { 567 } else { 568 });
        }
        567 => {
            let _ = free(&[l.v613]);
            return Some(568);
        }
        568 => {
            return Some(if (l.v617 > 0_i64) { 569 } else { 570 });
        }
        569 => {
            let _ = free(&[l.v615]);
            return Some(570);
        }
        570 => {
            return Some(if ((l.v701 as i64) != 0_i64) { 571 } else { 572 });
        }
        571 => {
            let _ = free(&[(l.v653.wrapping_add(0_i64))]);
            return Some(572);
        }
        572 => {
            return Some(if ((l.v243 as i64) != 0_i64) { 573 } else { 574 });
        }
        573 => {
            let _ = free(&[(l.n as i64)]);
            return Some(574);
        }
        574 => {
            l.v44 = l.v590;
            return Some(if (((l.v603 as i64).wrapping_add(0_i64)) != 0_i64) { 575 } else { 576 });
        }
        575 => {
            let _ = free(&[(l.v605.wrapping_add(0_i64))]);
            return Some(576);
        }
        576 => {
            l.v102 = ((if ((l.v589.wrapping_add(0_i64)) == (l.v242 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v117 = (l.v610 as u64);
            l.v9 = l.v4;
            return Some(if ((l.v102 as i64) != 0_i64) { 577 } else { 579 });
        }
        577 => {
            return Some(218);
        }
        578 => {
            return Some(579);
        }
        579 => {
            return Some(225);
        }
        580 => {
            return Some(225);
        }
        581 => {
            return Some(582);
        }
        582 => {
            let _ = sub_16c973(&[8_i64, 96_i64]);
            return Some(583);
        }
        583 => {
            let _ = sub_16c973(&[1_i64, l.v29]);
            return Some(584);
        }
        584 => {
            let _ = sub_16cbb7(&[(l.v589.wrapping_add(0_i64)), (l.v17 as i64), 0_i64]);
            return Some(585);
        }
        585 => {
            return Some(98);
        }
        586 => {
            return Some(587);
        }
        587 => {
            return Some(103);
        }
        588 => {
            return Some(589);
        }
        589 => {
            l.v9 = (((((l.v9 as i64) >> 32) << 32) | (((l.v653.wrapping_add(0_i64)) as u32) as i64)));
            return Some(88);
        }
        590 => {
            return Some(591);
        }
        591 => {
            return Some(592);
        }
        592 => {
            l.v657 = (l.v17 as i64);
            l.v654 = ((l.v16 as i64) as u64);
            return Some(if ((((l.v6 as i64).wrapping_add(1_i64)) != 1_i64) && (((l.v6 as i64).wrapping_add(1_i64)) <= -65_i64)) { 593 } else { 595 });
        }
        593 => {
            return Some(1230);
        }
        594 => {
            return Some(595);
        }
        595 => {
            let _ = ((l.v6 as i64), sub_a05910(&[((l.v6 as i64).wrapping_add(1_i64)), (((l.v6 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64))]));
            return Some(if ((l.v6 as i64) < 0_i64) { 596 } else { 598 });
        }
        596 => {
            return Some(1141);
        }
        597 => {
            return Some(598);
        }
        598 => {
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) == 0_i64) { 599 } else { 601 });
        }
        599 => {
            let _ = sub_988350(&[l.v635, 1_i64, 0_i64, 1_i64]);
            return Some(752);
        }
        _ => None,
    }
}

// split-helper 16/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part15(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_988350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_988a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            l.v9 = ((l.v6 as i64).wrapping_add(1_i64));
            l.v44 = (l.v6 as i64);
            l.v45 = malloc(&[((l.v6 as i64).wrapping_add(1_i64))]);
            return Some(if (l.v45 != 0_i64) { 602 } else { 604 });
        }
        602 => {
            l.v46 = l.v45;
            let _ = memcpy(&[l.v45, l.v44, l.v9]);
            let _ = sub_988350(&[l.v635, l.v46, l.v9, 1_i64]);
            l.v47 = l.v46;
            return Some(750);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return Some(605);
        }
        605 => {
            let _ = sub_16c973(&[1_i64, l.v9]);
            return Some(823);
        }
        606 => {
            return Some(607);
        }
        607 => {
            return Some(608);
        }
        608 => {
            return Some(609);
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(611);
        }
        611 => {
            return Some(612);
        }
        612 => {
            return Some(613);
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(615);
        }
        615 => {
            return Some(616);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(1091);
        }
        618 => {
            return Some(619);
        }
        619 => {
            l.v657 = (l.v17 as i64);
            l.v654 = ((l.v16 as i64) as u64);
            return Some(if ((((l.v6 as i64).wrapping_add(1_i64)) != 1_i64) && (((l.v6 as i64).wrapping_add(1_i64)) < -64_i64)) { 620 } else { 622 });
        }
        620 => {
            let _ = (0_i64, 0_i64);
            return Some(729);
        }
        621 => {
            return Some(622);
        }
        622 => {
            l.v57 = ((l.v6 as i64) as i128);
            let _ = ((l.v58 as i64), sub_a05910(&[((l.v6 as i64).wrapping_add(1_i64)), (((l.v6 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64))]));
            let _ = ((l.v671.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v671.wrapping_add(1_i64)), ((l.v58 as i64).wrapping_add(1_i64)));
            l.size = ((l.v58 as i64) as i128);
            let _ = ((l.v673 as i64), 0_i64);
            let _ = (((l.v673 as i64).wrapping_add(1_i64)), ((l.v58 as i64).wrapping_add(1_i64)));
            l.v674 = 137438953504_i64;
            l.v675 = (1_i64 as i8);
            l.v676 = (1_i64 as i16);
            let _ = sub_988a30(&[(l.v651 as i64), l.v671]);
            let _ = ((l.v606.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v606.wrapping_add(1_i64)), 0_i64);
            l.v607 = (0_i64 as u64);
            let _ = ((l.v619 as i64), 0_i64);
            let _ = (((l.v619 as i64).wrapping_add(1_i64)), 8_i64);
            let _ = (((l.v620 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (((l.v57 as i64).wrapping_add(1_i64)) <= 15_i64) { 623 } else { 631 });
        }
        623 => {
            l.v59 = 0_i64;
            return Some(624);
        }
        624 => {
            return Some(if (((l.v57 as i64).wrapping_add(l.v59)) != 47_i64) { 625 } else { 629 });
        }
        625 => {
            return Some(if (((l.v57 as i64).wrapping_add(1_i64)) == 0_i64) { 626 } else { 628 });
        }
        626 => {
            return Some(647);
        }
        627 => {
            return Some(628);
        }
        628 => {
            return Some(624);
        }
        629 => {
            return Some(656);
        }
        630 => {
            return Some(631);
        }
        631 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ((((l.v57 as i64).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.v57 as i64))));
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) != 0_i64) { 632 } else { 639 });
        }
        632 => {
            l.v294 = 0_i64;
            return Some(633);
        }
        633 => {
            return Some(if (((l.v57 as i64).wrapping_add(l.v294)) == 47_i64) { 634 } else { 636 });
        }
        634 => {
            return Some(656);
        }
        635 => {
            return Some(636);
        }
        636 => {
            l.v294 = (l.v294 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) != l.v294) { 633 } else { 637 });
        }
        637 => {
            l.v103 = ((((l.v57 as i64).wrapping_add(1_i64)).wrapping_sub(16_i64)) as u64);
            return Some(644);
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v103 = ((((l.v57 as i64).wrapping_add(1_i64)).wrapping_sub(16_i64)) as u64);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part16(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_193a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_988a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(if ((((((l.v57 as i64).wrapping_add((((l.v6 as i64).wrapping_add(1_i64)).wrapping_add(8_i64)))) ^ 3399988123389603631_i64) | (72340172838076672_i64.wrapping_sub((((l.v57 as i64).wrapping_add((((l.v6 as i64).wrapping_add(1_i64)).wrapping_add(8_i64)))) ^ 3399988123389603631_i64)))) & ((((l.v57 as i64).wrapping_add(((l.v6 as i64).wrapping_add(1_i64)))) | (72340172838076672_i64.wrapping_sub((((l.v57 as i64).wrapping_add(((l.v6 as i64).wrapping_add(1_i64)))) ^ 3399988123389603631_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 641 } else { 643 });
        }
        641 => {
            return Some(645);
        }
        642 => {
            return Some(643);
        }
        643 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 16_i64);
            return Some(644);
        }
        644 => {
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) <= (l.v103 as i64)) { 640 } else { 645 });
        }
        645 => {
            let _ = ((l.v6 as i64), (((l.v57 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v6 as i64).wrapping_add(1_i64)))));
            return Some(if (((l.v57 as i64).wrapping_add(1_i64)) == ((l.v6 as i64).wrapping_add(1_i64))) { 646 } else { 649 });
        }
        646 => {
            return Some(647);
        }
        647 => {
            l.v356 = ((l.v652 as i64) as u64);
            l.v607 = ((l.v652 as i64) as u64);
            l.v11 = (_mm_loadu_si128(&[(l.v651 as i64)]) as i128);
            let _ = (l.v606, (l.v11 as i64));
            return Some(678);
        }
        648 => {
            return Some(649);
        }
        649 => {
            l.v355 = (((l.v6 as i64).wrapping_add(1_i64)).wrapping_add((l.v57 as i64)));
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(650);
        }
        650 => {
            return Some(if ((l.v355.wrapping_add(((l.v6 as i64).wrapping_add(1_i64)))) != 47_i64) { 651 } else { 655 });
        }
        651 => {
            return Some(if ((l.v6 as i64) == ({ let _ = (0_i64, [((l.v6 as i64).wrapping_add(1_i64))]); 0_i64 })) { 652 } else { 654 });
        }
        652 => {
            return Some(647);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(650);
        }
        655 => {
            return Some(656);
        }
        656 => {
            l.v357 = ((l.v651 as i64).wrapping_add(1_i64));
            let _ = ((l.v605.wrapping_add(0_i64)), ((l.v651 as i64).wrapping_add(1_i64)));
            let _ = ((l.v593.wrapping_add(0_i64)), ((l.v651 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v652 as i64) != 0_i64) { 657 } else { 674 });
        }
        657 => {
            l.v358 = (((l.v651 as i64).wrapping_add(1_i64)).wrapping_add((16_i64.wrapping_mul((l.v652 as i64)))));
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(658);
        }
        658 => {
            l.v359 = l.v357;
            l.v360 = (l.v357.wrapping_add(1_i64));
            let _ = ((l.v671.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v671.wrapping_add(1_i64)), l.v360);
            let _ = ((l.size as i64), l.v359);
            let _ = (((l.size as i64).wrapping_add(1_i64)), l.v360);
            let _ = ((l.v673 as i64), 0_i64);
            let _ = (((l.v673 as i64).wrapping_add(1_i64)), l.v360);
            l.v674 = 201863462959_i64;
            l.v675 = (1_i64 as i8);
            l.v676 = (1_i64 as i16);
            let _ = sub_988a30(&[l.v646, l.v671]);
            l.v361 = ((l.v647 as i64) as u64);
            return Some(if ((l.v647 as i64) == 0_i64) { 659 } else { 660 });
        }
        659 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(660);
        }
        660 => {
            l.v362 = (l.v646.wrapping_add(1_i64));
            l.v363 = ((l.v646.wrapping_add(1_i64)).wrapping_add(1_i64));
            return Some(if (l.v363 != 0_i64) { 661 } else { 664 });
        }
        661 => {
            l.v364 = (l.v646.wrapping_add(1_i64));
            l.v365 = (((l.v603 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.v603 as i64).wrapping_add(0_i64)) == (l.v606.wrapping_add(0_i64))) { 662 } else { 663 });
        }
        662 => {
            let _ = ((l.v589.wrapping_add(0_i64)), (l.v646.wrapping_add(1_i64)));
            let _ = sub_193a90(&[l.v606]);
            l.v362 = (l.v589.wrapping_add(0_i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v606.wrapping_add(1_i64)));
            return Some(663);
        }
        663 => {
            l.v366 = (16_i64.wrapping_mul((l.v365 as i64)));
            l.v367 = (l.src.wrapping_add(0_i64));
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(l.v366)), l.v364);
            let _ = ((l.v367.wrapping_add((l.v366.wrapping_add(8_i64)))), l.v363);
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), ((l.v365 as i64).wrapping_add(1_i64)));
            l.v607 = (((l.v365 as i64).wrapping_add(1_i64)) as u64);
            return Some(664);
        }
        664 => {
            return Some(if ((l.v361 as i64) != 1_i64) { 665 } else { 670 });
        }
        665 => {
            l.v368 = (l.v362.wrapping_add(3_i64));
            return Some(if (l.v368 != 0_i64) { 666 } else { 669 });
        }
        666 => {
            l.v369 = (l.v362.wrapping_add(2_i64));
            l.v370 = ((l.v620 as i64).wrapping_add(0_i64));
            return Some(if (((l.v620 as i64).wrapping_add(0_i64)) == (l.v619 as i64)) { 667 } else { 668 });
        }
        667 => {
            let _ = ((l.v589.wrapping_add(0_i64)), l.v362);
            let _ = sub_193a90(&[(l.v619 as i64)]);
            l.v362 = (l.v589.wrapping_add(0_i64));
            return Some(668);
        }
        668 => {
            l.v371 = ((l.v619 as i64).wrapping_add(1_i64));
            l.v372 = (16_i64.wrapping_mul(l.v370));
            let _ = ((((l.v619 as i64).wrapping_add(1_i64)).wrapping_add(l.v372)), l.v369);
            let _ = ((l.v371.wrapping_add((l.v372.wrapping_add(8_i64)))), l.v368);
            let _ = (((l.v620 as i64).wrapping_add(0_i64)), (l.v370.wrapping_add(1_i64)));
            return Some(669);
        }
        669 => {
            return Some(670);
        }
        670 => {
            return Some(if ((l.v646.wrapping_add(0_i64)) != 0_i64) { 671 } else { 672 });
        }
        671 => {
            let _ = free(&[l.v362]);
            return Some(672);
        }
        672 => {
            l.v357 = (l.v357 as i64).wrapping_add(2_i64);
            return Some(if (l.v357 != l.v358) { 658 } else { 673 });
        }
        673 => {
            return Some(675);
        }
        674 => {
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(675);
        }
        675 => {
            return Some(if ((l.v593.wrapping_add(0_i64)) != 0_i64) { 676 } else { 677 });
        }
        676 => {
            let _ = free(&[(l.v605.wrapping_add(0_i64))]);
            return Some(677);
        }
        677 => {
            l.v356 = (((l.v603 as i64).wrapping_add(0_i64)) as u64);
            return Some(678);
        }
        678 => {
            l.n = ((l.v606.wrapping_add(1_i64)) as u64);
            l.v594 = ((l.v619 as i64).wrapping_add(1_i64));
            let _ = ((l.v593.wrapping_add(0_i64)), ((l.v620 as i64).wrapping_add(0_i64)));
            let _ = ((l.v589.wrapping_add(0_i64)), (l.v645 as i64));
            l.v373 = ((12_i64.wrapping_mul((l.v356 as i64))) as u64);
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            l.v9 = 0_i64;
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), (l.v356 as i64));
            let _ = ((l.v605.wrapping_add(0_i64)), (12_i64.wrapping_mul((l.v356 as i64))));
            return Some(if ((l.v356 as i64) == 0_i64) { 679 } else { 681 });
        }
        679 => {
            return Some(711);
        }
        _ => None,
    }
}

// split-helper 18/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part17(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_989070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            l.v374 = ((l.v639 as i64) as u64);
            l.v375 = malloc(&[(l.v373 as i64)]);
            return Some(if (l.v375 == 0_i64) { 682 } else { 684 });
        }
        682 => {
            let _ = sub_16c973(&[4_i64, (l.v605.wrapping_add(0_i64))]);
            return Some(727);
        }
        683 => {
            return Some(684);
        }
        684 => {
            l.v9 = l.v375;
            l.v376 = l.v638;
            l.v377 = (l.v375.wrapping_add(8_i64));
            l.v378 = ((l.n as i64).wrapping_add(8_i64));
            l.v379 = (((l.v603 as i64).wrapping_add(0_i64)) as u64);
            return Some(685);
        }
        685 => {
            l.v381 = sub_989070(&[(l.v378.wrapping_sub(1_i64)), l.v378]);
            l.v382 = (-1_i64 as u64);
            return Some(if (l.v381 < 0_i64) { 686 } else { 687 });
        }
        686 => {
            l.v382 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v374 as i64).wrapping_div(_d) } }) as u64);
            return Some(687);
        }
        687 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (l.v381.wrapping_add((l.v382 as i64))));
            let _ = ((l.v6 as i64), (3_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64)))));
            l.v13 = (_mm_cvtsi32_si128(&[2143289344_i64]) as i128);
            l.v11 = ((l.v13 as i64) as i128);
            l.v12 = ((l.v13 as i64) as i128);
            l.v380 = ((l.v13 as i64) as i128);
            return Some(if ((3_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64)))) >= 0_i64) { 688 } else { 708 });
        }
        688 => {
            l.v11 = ((l.v13 as i64) as i128);
            return Some(if ((l.v6 as i64) >= (l.v374 as i64)) { 689 } else { 698 });
        }
        689 => {
            l.v12 = ((l.v13 as i64) as i128);
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) >= (l.v374 as i64)) { 690 } else { 697 });
        }
        690 => {
            return Some(691);
        }
        691 => {
            return Some(if (((l.v6 as i64).wrapping_add(2_i64)) < (l.v374 as i64)) { 692 } else { 694 });
        }
        692 => {
            return Some(704);
        }
        693 => {
            return Some(694);
        }
        694 => {
            return Some(695);
        }
        695 => {
            l.v380 = ((l.v13 as i64) as i128);
            return Some(709);
        }
        696 => {
            return Some(697);
        }
        697 => {
            return Some(702);
        }
        698 => {
            l.v11 = (_mm_cvtsi32_si128(&[(((l.v376.wrapping_add((3_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64)))))) as u32) as i64)]) as i128);
            l.v12 = ((l.v13 as i64) as i128);
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) >= (l.v374 as i64)) { 699 } else { 701 });
        }
        699 => {
            return Some(691);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(702);
        }
        702 => {
            l.v12 = (_mm_cvtsi32_si128(&[(((l.v376.wrapping_add(((3_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64)))).wrapping_add(1_i64)))) as u32) as i64)]) as i128);
            return Some(if (((l.v6 as i64).wrapping_add(2_i64)) < (l.v374 as i64)) { 703 } else { 706 });
        }
        703 => {
            return Some(704);
        }
        704 => {
            l.v380 = (_mm_cvtsi32_si128(&[(((l.v376.wrapping_add(((3_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64)))).wrapping_add(2_i64)))) as u32) as i64)]) as i128);
            return Some(709);
        }
        705 => {
            return Some(706);
        }
        706 => {
            return Some(695);
        }
        707 => {
            return Some(708);
        }
        708 => {
            return Some(709);
        }
        709 => {
            let _ = ((l.v377.wrapping_sub(2_i64)), _mm_cvtsi128_si32(&[(l.v11 as i64)]));
            let _ = ((l.v377.wrapping_sub(1_i64)), _mm_cvtsi128_si32(&[(l.v12 as i64)]));
            let _ = (l.v377, _mm_cvtsi128_si32(&[(l.v380 as i64)]));
            l.v377 = (l.v377 as i64).wrapping_add(3_i64);
            l.v378 = (l.v378 as i64).wrapping_add(2_i64);
            l.v379 = (l.v379 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v379 as i64) != 0_i64) { 685 } else { 710 });
        }
        710 => {
            l.v373 = ((l.v605.wrapping_add(0_i64)) as u64);
            return Some(711);
        }
        711 => {
            l.v374 = ((8_i64.wrapping_mul((l.v593.wrapping_add(0_i64)))) as u64);
            return Some(if ((l.v593.wrapping_add(0_i64)) != 0_i64) { 712 } else { 730 });
        }
        712 => {
            let _ = ((l.src.wrapping_add(0_i64)), malloc(&[(8_i64.wrapping_mul((l.v593.wrapping_add(0_i64))))]));
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 713 } else { 726 });
        }
        713 => {
            l.v383 = l.v644;
            l.v384 = (((l.v589.wrapping_add(0_i64)).wrapping_shr((1_i64 as u32))) as u64);
            l.v385 = (l.v594.wrapping_add(8_i64));
            l.v386 = 0_i64;
            return Some(714);
        }
        714 => {
            l.v387 = sub_989070(&[(l.v385.wrapping_sub(1_i64)), l.v385]);
            l.v388 = (l.v384 as i64);
            return Some(if (l.v387 >= 0_i64) { 715 } else { 716 });
        }
        715 => {
            l.v388 = -1_i64;
            return Some(716);
        }
        716 => {
            l.v389 = (l.v387.wrapping_add(l.v388));
            l.v213 = ((if ((l.v389 & 4611686018427387904_i64) != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v390 = ((2_i64.wrapping_mul(l.v389)) as u64);
            return Some(if ((l.v213 as i64) != 0_i64) { 717 } else { 718 });
        }
        717 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 9205357640488583168_i64);
            return Some(723);
        }
        718 => {
            l.v391 = 2143289344_i64;
            return Some(if ((l.v390 as i64) < (l.v589.wrapping_add(0_i64))) { 719 } else { 720 });
        }
        719 => {
            l.v391 = (l.v383.wrapping_add((l.v390 as i64)));
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part18(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9886b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v392 = (((l.v390 as i64).wrapping_add(1_i64)) as u64);
            l.v393 = (9205357638345293824_i64 as u64);
            return Some(if ((l.v392 as i64) < (l.v589.wrapping_add(0_i64))) { 721 } else { 722 });
        }
        721 => {
            l.v393 = (((l.v383.wrapping_add((l.v392 as i64))).wrapping_shl((32_i64 as u32))) as u64);
            return Some(722);
        }
        722 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (l.v391 | (l.v393 as i64)));
            return Some(723);
        }
        723 => {
            let _ = (((l.src.wrapping_add(0_i64)).wrapping_add(0_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            l.v385 = (l.v385 as i64).wrapping_add(2_i64);
            return Some(if ((l.v593.wrapping_add(0_i64)) != l.v386) { 714 } else { 724 });
        }
        724 => {
            l.v373 = ((l.v605.wrapping_add(0_i64)) as u64);
            return Some(731);
        }
        725 => {
            return Some(726);
        }
        726 => {
            return Some(727);
        }
        727 => {
            let _ = ((l.v11 as i64), sub_16c973(&[4_i64, (l.v374 as i64)]));
            return Some(728);
        }
        728 => {
            let _ = (0_i64, 0_i64);
            return Some(729);
        }
        729 => {
            let _ = sub_1726a0(&[(l.v6 as i64), ((l.v6 as i64).wrapping_add(1_i64)), 1_i64, ((l.v6 as i64).wrapping_add(1_i64)), 0_i64, (l.v11 as i64)]);
            return Some(730);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(if ((l.v637 as i64) == 0_i64) { 732 } else { 734 });
        }
        732 => {
            return Some(1168);
        }
        733 => {
            return Some(734);
        }
        734 => {
            l.v4 = (l.v636.wrapping_add((19_i64.wrapping_mul((l.v637 as i64)))));
            let _ = ((l.v4.wrapping_sub(5_i64)), 1_i64);
            return Some(if (((l.v603 as i64).wrapping_add(0_i64)) != 0_i64) { 735 } else { 740 });
        }
        735 => {
            l.v394 = (l.v4.wrapping_sub(112_i64));
            l.v395 = 0_i64;
            return Some(736);
        }
        736 => {
            let _ = ((((l.v671.wrapping_add(1_i64)) as u32) as i64), (l.v9.wrapping_add((l.v395.wrapping_add(8_i64)))));
            let _ = ((l.v671.wrapping_add(0_i64)), (l.v9.wrapping_add(l.v395)));
            return Some(if (((l.v4.wrapping_sub(128_i64)).wrapping_sub(l.v394)) <= 2_i64) { 737 } else { 738 });
        }
        737 => {
            l.v397 = ((l.v373 as i64) as u64);
            let _ = sub_1925a0(&[(l.v4.wrapping_sub(128_i64)), l.v394, 3_i64, 4_i64, 4_i64]);
            l.v373 = ((l.v397 as i64) as u64);
            l.v394 = (l.v4.wrapping_sub(112_i64));
            return Some(738);
        }
        738 => {
            l.v396 = (l.v4.wrapping_sub(120_i64));
            let _ = ((l.v396.wrapping_add(((4_i64.wrapping_mul(l.v394)).wrapping_add(8_i64)))), (l.v671.wrapping_add(1_i64)));
            let _ = ((l.v396.wrapping_add((4_i64.wrapping_mul(l.v394)))), (l.v671.wrapping_add(0_i64)));
            l.v394 = (l.v394 as i64).wrapping_add(3_i64);
            let _ = ((l.v4.wrapping_sub(112_i64)), l.v394);
            l.v395 = (l.v395 as i64).wrapping_add(12_i64);
            return Some(if ((l.v373 as i64) != l.v395) { 736 } else { 739 });
        }
        739 => {
            let _ = free(&[l.v9]);
            return Some(740);
        }
        740 => {
            return Some(if ((l.v593.wrapping_add(0_i64)) != 0_i64) { 741 } else { 746 });
        }
        741 => {
            l.v398 = (l.v4.wrapping_sub(40_i64));
            l.v399 = 0_i64;
            return Some(742);
        }
        742 => {
            l.v9 = ((l.src.wrapping_add(0_i64)).wrapping_add(l.v399));
            return Some(if (((l.v4.wrapping_sub(56_i64)).wrapping_sub(l.v398)) <= 1_i64) { 743 } else { 744 });
        }
        743 => {
            let _ = sub_1925a0(&[(l.v4.wrapping_sub(56_i64)), l.v398, 2_i64, 4_i64, 4_i64]);
            l.v398 = (l.v4.wrapping_sub(40_i64));
            return Some(744);
        }
        744 => {
            let _ = (((l.v4.wrapping_sub(48_i64)).wrapping_add((4_i64.wrapping_mul(l.v398)))), l.v9);
            l.v398 = (l.v398 as i64).wrapping_add(2_i64);
            let _ = ((l.v4.wrapping_sub(40_i64)), l.v398);
            l.v399 = (l.v399 as i64).wrapping_add(8_i64);
            return Some(if ((l.v374 as i64) != l.v399) { 742 } else { 745 });
        }
        745 => {
            let _ = free(&[(l.src.wrapping_add(0_i64))]);
            return Some(746);
        }
        746 => {
            return Some(if ((l.v619 as i64) != 0_i64) { 747 } else { 748 });
        }
        747 => {
            let _ = free(&[l.v594]);
            return Some(748);
        }
        748 => {
            return Some(if ((l.v606.wrapping_add(0_i64)) != 0_i64) { 749 } else { 751 });
        }
        749 => {
            l.v47 = (l.n as i64);
            return Some(750);
        }
        750 => {
            let _ = free(&[l.v47]);
            return Some(751);
        }
        751 => {
            return Some(752);
        }
        752 => {
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if ((((((l.v660 as i64) as u64) >> 8) as u8) as i64) == 0_i64) { 753 } else { 755 });
        }
        753 => {
            return Some(21);
        }
        754 => {
            return Some(755);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(if ((l.v637 as i64) != 0_i64) { 757 } else { 760 });
        }
        757 => {
            let _ = sub_9886b0(&[l.v671, (l.v636.wrapping_add(((19_i64.wrapping_mul((l.v637 as i64))).wrapping_sub(19_i64)))), ((l.v6 as i64).wrapping_add(1_i64)), (l.v11 as i64), (l.v12 as i64), (l.si128 as i64)]);
            return Some(if ((l.v671.wrapping_add(0_i64)) > 0_i64) { 758 } else { 759 });
        }
        758 => {
            let _ = free(&[(l.v671.wrapping_add(1_i64))]);
            return Some(759);
        }
        759 => {
            l.v400 = (l.v637 as i64);
            return Some(761);
        }
        _ => None,
    }
}

// split-helper 20/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part19(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1938d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v400 = 0_i64;
            return Some(761);
        }
        761 => {
            l.v401 = l.v636;
            l.v402 = ((l.v637 as i64).wrapping_add(1_i64));
            l.v615 = l.v638;
            l.v403 = ((l.v639 as i64) as u64);
            l.v611 = l.v642;
            l.v404 = ((l.v643 as i64) as u64);
            l.v670 = (0_i64 as i8);
            l.v669 = (0_i64 as i32);
            l.v654 = (0_i64 as u64);
            l.v655 = 4_i64;
            l.v656 = (0_i64 as i128);
            l.v657 = 16_i64;
            let _ = (l.s2, 0_i64);
            l.v659 = 16_i64;
            l.v660 = (0_i64 as i128);
            l.v661 = 8_i64;
            l.v662 = (0_i64 as i128);
            l.v663 = 8_i64;
            l.v664 = (0_i64 as i128);
            l.v665 = 16_i64;
            l.v666 = (0_i64 as i128);
            l.v667 = 8_i64;
            l.v668 = 0_i64;
            l.v629 = l.v400;
            l.v612 = l.v636;
            l.v597 = l.v644;
            l.v627 = (((l.v643 as i64).wrapping_add(1_i64)) as u64);
            l.v613 = ((l.v641 as i64).wrapping_add(1_i64));
            l.v604 = l.v640;
            l.v626 = ((l.v639 as i64).wrapping_add(1_i64));
            l.v625 = ((l.v637 as i64).wrapping_add(1_i64));
            l.v624 = l.v635;
            return Some(if (l.v400 == 1_i64) { 762 } else { 806 });
        }
        762 => {
            l.v405 = (l.v636.wrapping_add(5_i64));
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 763 } else { 764 });
        }
        763 => {
            l.v406 = __readfsqword(&[4294967272_i64]);
            l.v407 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(765);
        }
        764 => {
            l.v585 = ((l.v643 as i64) as u64);
            l.v406 = sub_1846ab0(&[((l.v639 as i64).wrapping_add(1_i64)), (l.v643 as i64), ((l.v641 as i64).wrapping_add(1_i64))]);
            l.v404 = ((l.v585 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v407 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(765);
        }
        765 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v406.wrapping_add(1_i64))]);
            l.v619 = (0_i64 as i128);
            l.v620 = (_mm_load_si128(&[(0_i64.wrapping_add(1_i64))]) as i128);
            l.v621 = l.v406;
            l.v622 = ((l.v407 as i64) as u64);
            return Some(if (l.v405 == 0_i64) { 766 } else { 805 });
        }
        766 => {
            return Some(if ((l.v403 as i64) == 0_i64) { 767 } else { 769 });
        }
        767 => {
            return Some(970);
        }
        768 => {
            return Some(769);
        }
        769 => {
            l.v408 = (-6148914691236517205_i64 as u64);
            return Some(if ((l.v404 as i64) != 0_i64) { 770 } else { 771 });
        }
        770 => {
            l.v409 = l.v611;
            return Some(772);
        }
        771 => {
            l.v409 = 0_i64;
            return Some(772);
        }
        772 => {
            l.v679 = 0_i64;
            l.v680 = 4_i64;
            let _ = (((l.v551 as i64).wrapping_add(0_i64)), 0_i64);
            l.v681 = (0_i64 as i128);
            l.v682 = 4_i64;
            l.v683 = (0_i64 as i128);
            l.v684 = 4_i64;
            l.v685 = (0_i64 as i128);
            l.v677 = -1_i64;
            l.v686 = 1_i64;
            l.v687 = (0_i64 as i128);
            l.v690 = (2_i64 as i16);
            l.v691 = (0_i64 as i8);
            l.v692 = (l.v409 as i8);
            l.v678 = -1_i64;
            l.v688 = 8_i64;
            l.v689 = 0_i64;
            l.v693 = (0_i64 as i8);
            let _ = ((((l.v605.wrapping_add(0_i64)) as u32) as i64), l.v409);
            return Some(if ((l.v403 as i64) < 3_i64) { 773 } else { 774 });
        }
        773 => {
            l.v560 = 0_i64;
            return Some(794);
        }
        774 => {
            l.v552 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v403 as i64).wrapping_div(_d) } }) as u64);
            l.v553 = 4_i64;
            l.v554 = (0_i64 as u64);
            l.v551 = (_mm_load_si128(&[0_i64]) as i128);
            l.v12 = (_mm_cvtsi32_si128(&[1065353216_i64]) as i128);
            l.v555 = l.v611;
            l.v556 = 0_i64;
            l.v557 = (0_i64 as u64);
            l.n = ((l.v404 as i64) as u64);
            return Some(775);
        }
        775 => {
            l.si128 = ((l.v12 as i64) as i128);
            l.v13 = ((l.v551 as i64) as i128);
            return Some(if (l.v409 != 0_i64) { 776 } else { 781 });
        }
        776 => {
            return Some(if ((l.v557 as i64) >= (l.v404 as i64)) { 777 } else { 778 });
        }
        777 => {
            let _ = sub_172658(&[(l.v557 as i64), (l.v404 as i64), 0_i64]);
            return Some(778);
        }
        778 => {
            l.si128 = ((l.v12 as i64) as i128);
            l.v13 = ((l.v551 as i64) as i128);
            return Some(if ((l.v555 & 1_i64) != 0_i64) { 779 } else { 780 });
        }
        779 => {
            l.si128 = (_mm_cvtsi32_si128(&[(l.v555.wrapping_add(3_i64))]) as i128);
            l.v13 = (_mm_loadl_epi64(&[(l.v555.wrapping_add(4_i64))]) as i128);
            return Some(780);
        }
        780 => {
            return Some(781);
        }
        781 => {
            return Some(if ((l.v554 as i64) >= (l.v403 as i64)) { 782 } else { 783 });
        }
        782 => {
            let _ = sub_172658(&[(l.v554 as i64), (l.v403 as i64), 0_i64]);
            return Some(783);
        }
        783 => {
            return Some(if (((l.v554 as i64).wrapping_add(1_i64)) >= (l.v403 as i64)) { 784 } else { 785 });
        }
        784 => {
            let _ = sub_172658(&[((l.v554 as i64).wrapping_add(1_i64)), (l.v403 as i64), 0_i64]);
            return Some(785);
        }
        785 => {
            return Some(if ((l.v552 as i64) == (l.v557 as i64)) { 786 } else { 787 });
        }
        786 => {
            let _ = sub_172658(&[((l.v554 as i64).wrapping_add(2_i64)), (l.v403 as i64), 0_i64]);
            return Some(787);
        }
        787 => {
            l.v558 = ((l.v615.wrapping_add((l.v554 as i64))) as i32);
            l.v559 = ((l.v615.wrapping_add(((4_i64.wrapping_mul((l.v554 as i64))).wrapping_add(4_i64)))) as i128);
            let _ = ((((l.v646.wrapping_add(1_i64)) as u32) as i64), 0_i64);
            let _ = ((l.v646.wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v557 as i64) == l.v679) { 788 } else { 789 });
        }
        788 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), _mm_cvtsi128_si32(&[(l.si128 as i64)]));
            let _ = (l.v589, (l.v13 as i64));
            let _ = ((((l.v593.wrapping_add(0_i64)) as u32) as i64), (l.v558 as i64));
            l.v603 = ((l.v559 as i64) as i128);
            let _ = sub_193520(&[l.v679]);
            l.v559 = ((l.v603 as i64) as i128);
            l.v558 = ((l.v593.wrapping_add(0_i64)) as i32);
            let _ = (((l.v13 as i64).wrapping_add(0_i64)), (_mm_load_si128(&[l.v589]).wrapping_add(0_i64)));
            l.si128 = (_mm_cvtsi32_si128(&[(l.src.wrapping_add(0_i64))]) as i128);
            l.v12 = (_mm_cvtsi32_si128(&[1065353216_i64]) as i128);
            l.v551 = (_mm_load_si128(&[0_i64]) as i128);
            l.v409 = (((l.v605.wrapping_add(0_i64)) as u32) as i64);
            l.v404 = ((l.n as i64) as u64);
            l.v553 = l.v680;
            return Some(789);
        }
        789 => {
            l.v557 = (l.v557 as i64).wrapping_add(1_i64) as u64;
            let _ = ((l.v553.wrapping_add(l.v556)), (l.v558 as i64));
            let _ = _mm_storel_ps(&[(l.v553.wrapping_add((l.v556.wrapping_add(4_i64)))), (l.v559 as i64)]);
            let _ = ((l.v553.wrapping_add((l.v556.wrapping_add(12_i64)))), (l.v646.wrapping_add(0_i64)));
            l.v408 = ((((l.v646.wrapping_add(1_i64)) as u32) as i64) as u64);
            let _ = ((l.v553.wrapping_add((l.v556.wrapping_add(20_i64)))), (l.v646.wrapping_add(1_i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v553.wrapping_add((l.v556.wrapping_add(24_i64)))), 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v553.wrapping_add((l.v556.wrapping_add(32_i64)))), ((l.v13 as i64).wrapping_add(0_i64)));
            let _ = ((l.v553.wrapping_add((l.v556.wrapping_add(40_i64)))), _mm_cvtsi128_si32(&[(l.si128 as i64)]));
            let _ = ((l.v553.wrapping_add((l.v556.wrapping_add(44_i64)))), 1065353216_i64);
            let _ = ((l.v681 as i64), (l.v557 as i64));
            l.v556 = (l.v556 as i64).wrapping_add(48_i64);
            l.v555 = (l.v555 as i64).wrapping_add(16_i64);
            l.v554 = ((l.v554 as i64).wrapping_add(3_i64) as u64);
            return Some(if ((l.v552 as i64) != (l.v557 as i64)) { 775 } else { 790 });
        }
        790 => {
            l.v560 = (l.v662 as i64);
            return Some(if ((l.v662 as i64) != ((l.v660 as i64).wrapping_add(1_i64))) { 791 } else { 793 });
        }
        791 => {
            return Some(795);
        }
        792 => {
            return Some(793);
        }
        793 => {
            return Some(794);
        }
        794 => {
            let _ = sub_193b70(&[((l.v660 as i64).wrapping_add(8_i64)), (l.v404 as i64), l.v409, (l.v408 as i64), l.v402, l.v401, (l.v551 as i64), (l.v12 as i64), (l.si128 as i64), (l.v13 as i64)]);
            l.v409 = (((((l.v409 as i64) >> 8) << 8) | (((l.v605.wrapping_add(0_i64)) as u8) as i64)));
            return Some(795);
        }
        795 => {
            l.v561 = l.v661;
            l.v562 = (488_i64.wrapping_mul(l.v560));
            let _ = ((l.v661.wrapping_add(l.v562)), 0_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(8_i64)))), 1_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(16_i64)))), 0_i64);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(24_i64)))), 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(32_i64)))), 0_i64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(48_i64)))), 4575657222473777152_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(90_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(126_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(162_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(198_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(234_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(270_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(306_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(342_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(378_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(414_i64)))), 2_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(416_i64)))), 0_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(432_i64)))), 0_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(448_i64)))), 0_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(464_i64)))), 0_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(480_i64)))), 0_i64);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(482_i64)))), l.v409);
            let _ = ((l.v561.wrapping_add((l.v562.wrapping_add(483_i64)))), 0_i64);
            let _ = ((l.v662 as i64), (l.v560.wrapping_add(1_i64)));
            l.v563 = (l.v660 as i64);
            return Some(if ((l.v660 as i64) == (l.s2.wrapping_add(1_i64))) { 796 } else { 797 });
        }
        796 => {
            let _ = sub_1938d0(&[(l.s2.wrapping_add(1_i64))]);
            return Some(797);
        }
        797 => {
            let _ = memcpy(&[(l.v659.wrapping_add((368_i64.wrapping_mul(l.v563)))), l.v671, 368_i64]);
            let _ = ((l.v660 as i64), (l.v563.wrapping_add(1_i64)));
            l.v564 = malloc(&[4_i64]);
            return Some(if (l.v564 == 0_i64) { 798 } else { 799 });
        }
        798 => {
            let _ = sub_16c986(&[4_i64, 4_i64]);
            return Some(799);
        }
        799 => {
            let _ = (l.v564, 0_i64);
            l.v565 = (l.s2.wrapping_add(0_i64));
            return Some(if ((l.s2.wrapping_add(0_i64)) == ((l.v656 as i64).wrapping_add(1_i64))) { 800 } else { 801 });
        }
        _ => None,
    }
}

// split-helper 21/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part20(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193be0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v584 = l.v564;
            let _ = sub_193be0(&[((l.v656 as i64).wrapping_add(8_i64))]);
            l.v564 = l.v584;
            return Some(801);
        }
        801 => {
            l.v566 = l.v657;
            l.v567 = (208_i64.wrapping_mul(l.v565));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v657.wrapping_add((l.v567.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v566.wrapping_add(l.v567)), _mm_load_si128(&[0_i64]));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(56_i64)))), 1_i64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(64_i64)))), 0_i64);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(72_i64)))), 0_i64);
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(80_i64)))), 1_i64);
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(88_i64)))), 0_i64);
            // field: Geometry::skin_weights_len (usize @ +104)
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(104_i64)))), 4_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(112_i64)))), 0_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(120_i64)))), 1_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(128_i64)))), l.v564);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(136_i64)))), 1_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(144_i64)))), 0_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(152_i64)))), 4_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(160_i64)))), 0_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(176_i64)))), 8_i64);
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(184_i64)))), 0_i64);
            let _ = ((l.v566.wrapping_add((l.v567.wrapping_add(192_i64)))), 2_i64);
            let _ = ((l.s2.wrapping_add(0_i64)), (l.v565.wrapping_add(1_i64)));
            l.v568 = (l.v656 as i64);
            return Some(if ((l.v656 as i64) == (l.v654 as i64)) { 802 } else { 803 });
        }
        802 => {
            let _ = sub_44f42a(&[(l.v654 as i64)]);
            return Some(803);
        }
        803 => {
            let _ = ((l.v655.wrapping_add((4_i64.wrapping_mul(l.v568)))), 0_i64);
            let _ = ((l.v656 as i64), (l.v568.wrapping_add(1_i64)));
            return Some(970);
        }
        804 => {
            return Some(805);
        }
        805 => {
            return Some(813);
        }
        806 => {
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 807 } else { 808 });
        }
        807 => {
            l.v410 = __readfsqword(&[4294967272_i64]);
            l.v411 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(809);
        }
        808 => {
            l.v410 = sub_1846ab0(&[((l.v639 as i64).wrapping_add(1_i64)), (l.v643 as i64), ((l.v641 as i64).wrapping_add(1_i64))]);
            let _ = __writefsqword(&[4294967280_i64, (l.v411 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(809);
        }
        809 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v410.wrapping_add(1_i64))]);
            l.v619 = (0_i64 as i128);
            l.v620 = (_mm_load_si128(&[(0_i64.wrapping_add(1_i64))]) as i128);
            l.v621 = l.v410;
            l.v622 = ((l.v411 as i64) as u64);
            return Some(if (l.v400 == 0_i64) { 810 } else { 812 });
        }
        810 => {
            return Some(970);
        }
        811 => {
            return Some(812);
        }
        812 => {
            return Some(813);
        }
        813 => {
            l.v412 = l.v612;
            l.v628 = (l.v612.wrapping_add((152_i64.wrapping_mul(l.v629))));
            return Some(814);
        }
        814 => {
            return Some(if (2_i64 != 0_i64) { 815 } else { 969 });
        }
        815 => {
            l.v413 = ((l.v412.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v413 as i64) == 0_i64) { 816 } else { 818 });
        }
        816 => {
            return Some(964);
        }
        817 => {
            return Some(818);
        }
        818 => {
            l.v596 = l.v412;
            l.v4 = ((-6148914691236517205_i64.wrapping_mul((l.v413 as i64))).wrapping_shr((64_i64 as u32)));
            let _ = (((l.v651 as i64).wrapping_add(0_i64)), (if ((l.v412.wrapping_add(11_i64)) != 0_i64) { 1_i64 } else { 0_i64 }));
            l.v414 = (((l.v651 as i64).wrapping_add(0_i64)) as i8);
            l.v44 = (l.v412.wrapping_add(2_i64));
            return Some(if (l.v44 != 0_i64) { 819 } else { 826 });
        }
        819 => {
            l.v415 = (l.v412.wrapping_add(1_i64));
            l.v416 = malloc(&[(l.v412.wrapping_add(2_i64))]);
            return Some(if (l.v416 != 0_i64) { 820 } else { 822 });
        }
        820 => {
            l.v417 = l.v416;
            let _ = memcpy(&[l.v416, l.v415, l.v44]);
            l.v412 = l.v596;
            return Some(827);
        }
        821 => {
            return Some(822);
        }
        822 => {
            return Some(823);
        }
        823 => {
            let _ = sub_16c973(&[1_i64, l.v44]);
            return Some(824);
        }
        824 => {
            let _ = sub_16c973(&[1_i64, l.v4]);
            return Some(825);
        }
        825 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(826);
        }
        826 => {
            l.v417 = 1_i64;
            return Some(827);
        }
        827 => {
            let _ = (((l.v685 as i64).wrapping_add(1_i64)), l.v44);
            l.v686 = l.v417;
            l.v687 = (l.v44 as i128);
            l.v418 = l.v412;
            l.v419 = ((l.v412.wrapping_add(145_i64)) as i8);
            l.v420 = ((l.v418.wrapping_add(147_i64)) as i8);
            l.v102 = ((if ((l.v418.wrapping_add(8_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v679 = 0_i64;
            l.v680 = 4_i64;
            l.v681 = (0_i64 as i128);
            l.v682 = 4_i64;
            l.v683 = (0_i64 as i128);
            l.v684 = 4_i64;
            let _ = ((l.v685 as i64), 0_i64);
            l.v677 = -1_i64;
            l.v690 = ((((((l.v690 as i64) >> 8) << 8) | (((l.v420 as i64) as u8) as i64))) as i16);
            let _ = ((((((l.v690 as i64) as u64) >> 8) as u8) as i64), (if (l.v102 as i64) == 0_i64 { 1_i64 } else { 0_i64 }));
            l.v691 = ((l.v419 as i64) as i8);
            l.v692 = ((l.v414 as i64) as i8);
            l.v678 = -1_i64;
            l.v688 = 8_i64;
            l.v689 = 0_i64;
            l.v693 = (0_i64 as i8);
            return Some(if ((l.v413 as i64) >= 3_i64) { 828 } else { 848 });
        }
        828 => {
            let _ = sub_1925a0(&[l.v679, 0_i64, ({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v413 as i64).wrapping_div(_d) } }), 4_i64, 48_i64]);
            l.v532 = (2_i64 as u64);
            l.v533 = (0_i64 as u64);
            return Some(829);
        }
        829 => {
            l.v541 = ((l.v418.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v533 as i64) >= (l.v541 as i64)) { 830 } else { 832 });
        }
        830 => {
            return Some(1139);
        }
        831 => {
            return Some(832);
        }
        832 => {
            return Some(if (((l.v533 as i64).wrapping_add(1_i64)) >= (l.v541 as i64)) { 833 } else { 834 });
        }
        833 => {
            let _ = sub_172658(&[((l.v533 as i64).wrapping_add(1_i64)), (l.v541 as i64), 0_i64]);
            return Some(834);
        }
        834 => {
            return Some(if (((l.v533 as i64).wrapping_add(2_i64)) >= (l.v541 as i64)) { 835 } else { 836 });
        }
        835 => {
            let _ = sub_172658(&[((l.v533 as i64).wrapping_add(2_i64)), (l.v541 as i64), 0_i64]);
            return Some(836);
        }
        836 => {
            l.v542 = (((l.v533 as i64).wrapping_add(3_i64)) as u64);
            l.v548 = (0_i64 as i128);
            l.v547 = (0_i64 as i128);
            l.v546 = (0_i64 as i128);
            l.v543 = l.v596;
            return Some(if ((l.v596.wrapping_add(64_i64)) >= ((l.v533 as i64).wrapping_add(3_i64))) { 837 } else { 838 });
        }
        837 => {
            l.v546 = (_mm_loadl_epi64(&[((l.v596.wrapping_add(56_i64)).wrapping_add((4_i64.wrapping_mul((l.v533 as i64)))))]) as i128);
            l.v547 = (_mm_cvtsi32_si128(&[((l.v596.wrapping_add(56_i64)).wrapping_add(((4_i64.wrapping_mul((l.v533 as i64))).wrapping_add(8_i64))))]) as i128);
            l.v543 = l.v596;
            return Some(838);
        }
        838 => {
            return Some(if (((l.v543.wrapping_add(145_i64)) == 1_i64) && ((l.v543.wrapping_add(112_i64)) >= (l.v532 as i64))) { 839 } else { 840 });
        }
        839 => {
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v548 = (_mm_loadl_epi64(&[((l.v596.wrapping_add(104_i64)).wrapping_add(((4_i64.wrapping_mul((l.v532 as i64))).wrapping_sub(8_i64))))]) as i128);
            l.v543 = l.v596;
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part21(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            l.v545 = (1065353216_i64 as i32);
            l.v544 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if (((l.v651 as i64).wrapping_add(0_i64)) == 1_i64) { 841 } else { 844 });
        }
        841 => {
            l.v545 = (1065353216_i64 as i32);
            l.v544 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(if ((l.v543.wrapping_add(88_i64)) >= (l.v542 as i64)) { 842 } else { 843 });
        }
        842 => {
            // field: Geometry::skin_indices_len (usize @ +80)
            l.v544 = (_mm_loadl_epi64(&[((l.v596.wrapping_add(80_i64)).wrapping_add((4_i64.wrapping_mul((l.v533 as i64)))))]) as i128);
            // field: Geometry::skin_indices_len (usize @ +80)
            l.v545 = (((l.v596.wrapping_add(80_i64)).wrapping_add(((4_i64.wrapping_mul((l.v533 as i64))).wrapping_add(8_i64)))) as i32);
            l.v543 = l.v596;
            return Some(843);
        }
        843 => {
            return Some(844);
        }
        844 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v534 = (l.v543.wrapping_add(32_i64));
            l.v535 = ((l.v534.wrapping_add((4_i64.wrapping_mul((l.v533 as i64))))) as i32);
            l.v536 = ((l.v534.wrapping_add(((4_i64.wrapping_mul((l.v533 as i64))).wrapping_add(4_i64)))) as i32);
            l.v537 = ((l.v534.wrapping_add(((4_i64.wrapping_mul((l.v533 as i64))).wrapping_add(8_i64)))) as i32);
            l.v538 = (l.v681 as i64);
            return Some(if ((l.v681 as i64) == l.v679) { 845 } else { 846 });
        }
        845 => {
            let _ = (l.src, (l.v548 as i64));
            let _ = ((((l.v589.wrapping_add(0_i64)) as u32) as i64), _mm_cvtsi128_si32(&[(l.v547 as i64)]));
            let _ = (l.v593, (l.v546 as i64));
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), (l.v545 as i64));
            let _ = (l.v605, (l.v544 as i64));
            l.n = ((((((l.n as i64) >> 32) << 32) | (((l.v535 as i64) as u32) as i64))) as u64);
            l.v594 = (((((l.v594 as i64) >> 32) << 32) | (((l.v536 as i64) as u32) as i64)));
            l.v590 = (((((l.v590 as i64) >> 32) << 32) | (((l.v537 as i64) as u32) as i64)));
            let _ = sub_193520(&[l.v679]);
            l.v537 = (l.v590 as i32);
            l.v536 = (l.v594 as i32);
            l.v535 = ((l.n as i64) as i32);
            l.v544 = (_mm_load_si128(&[l.v605]) as i128);
            l.v545 = (((l.v603 as i64).wrapping_add(0_i64)) as i32);
            let _ = (((l.v546 as i64).wrapping_add(0_i64)), (_mm_load_si128(&[l.v593]).wrapping_add(0_i64)));
            l.v547 = (_mm_cvtsi32_si128(&[(l.v589.wrapping_add(0_i64))]) as i128);
            l.v548 = (_mm_load_si128(&[l.src]) as i128);
            return Some(846);
        }
        846 => {
            l.v539 = l.v680;
            l.v540 = (48_i64.wrapping_mul(l.v538));
            let _ = ((l.v680.wrapping_add(l.v540)), (l.v535 as i64));
            let _ = ((l.v539.wrapping_add((l.v540.wrapping_add(4_i64)))), (l.v536 as i64));
            let _ = ((l.v539.wrapping_add((l.v540.wrapping_add(8_i64)))), (l.v537 as i64));
            let _ = ((l.v539.wrapping_add((l.v540.wrapping_add(12_i64)))), ((l.v546 as i64).wrapping_add(0_i64)));
            let _ = ((l.v539.wrapping_add((l.v540.wrapping_add(20_i64)))), _mm_cvtsi128_si32(&[(l.v547 as i64)]));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v539.wrapping_add((l.v540.wrapping_add(24_i64)))), _mm_unpacklo_epi64(&[(l.v548 as i64), (l.v544 as i64)]));
            let _ = ((l.v539.wrapping_add((l.v540.wrapping_add(40_i64)))), (l.v545 as i64));
            let _ = ((l.v539.wrapping_add((l.v540.wrapping_add(44_i64)))), 1065353216_i64);
            let _ = ((l.v681 as i64), (l.v538.wrapping_add(1_i64)));
            l.v532 = ((l.v532 as i64).wrapping_add(2_i64) as u64);
            l.v533 = ((l.v542 as i64) as u64);
            l.v102 = ((if ((3_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v413 as i64).wrapping_div(_d) } }))) == (l.v542 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v418 = l.v596;
            return Some(if (!((l.v102 as i64) != 0_i64)) { 829 } else { 847 });
        }
        847 => {
            return Some(848);
        }
        848 => {
            let _ = (((l.v694 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v694 as i64).wrapping_add(1_i64)), 4_i64);
            l.v695 = 0_i64;
            l.v421 = (l.v418.wrapping_add(17_i64));
            return Some(if (l.v421 == 0_i64) { 849 } else { 851 });
        }
        849 => {
            return Some(946);
        }
        850 => {
            return Some(851);
        }
        851 => {
            l.v422 = ((l.v596.wrapping_add(128_i64)) as u64);
            let _ = ((l.v605.wrapping_add(0_i64)), ((l.v422 as i64).wrapping_add((l.v421.wrapping_shl((6_i64 as u32))))));
            l.v616 = ((((((l.v616 as i64) >> 32) << 32) | (((3_i64.wrapping_mul((if ((l.v690 as i64) != 0_i64) { 1_i64 } else { 0_i64 }))) as u32) as i64))) as u64);
            l.v44 = 0_i64;
            return Some(852);
        }
        852 => {
            return Some(if (2_i64 != 0_i64) { 853 } else { 935 });
        }
        853 => {
            let _ = ((l.v646.wrapping_add(0_i64)), (l.v422 as i64));
            let _ = ((l.v646.wrapping_add(1_i64)), 0_i64);
            l.v647 = (((l.v422 as i64).wrapping_add(56_i64)) as u64);
            l.v648 = 0_i64;
            l.v649 = (l.v651 as i64);
            l.v650 = 0_i64;
            let _ = sub_30d440(&[l.v606, 0_i64, l.v646]);
            l.v424 = (l.v621 ^ 8317987319222330741_i64);
            l.v425 = ((l.v622 as i64) ^ 7237128888997146477_i64);
            l.v426 = (l.v621 ^ 7816392313619706465_i64);
            l.v427 = ((l.v622 as i64) ^ 8387220255154660723_i64);
            l.v4 = (l.v606.wrapping_add(1_i64));
            l.v428 = (((l.v607 as i64) & -8_i64) as u64);
            return Some(if (((l.v607 as i64) & -8_i64) != 0_i64) { 854 } else { 857 });
        }
        854 => {
            l.v429 = (0_i64 as u64);
            return Some(855);
        }
        855 => {
            l.v430 = ((l.v606.wrapping_add(1_i64)).wrapping_add((l.v429 as i64)));
            l.v431 = (l.v430 ^ l.v427);
            l.v432 = (l.v425.wrapping_add(l.v424));
            l.v433 = (l.v431.wrapping_add(l.v426));
            l.v434 = (l.v432 ^ ((l.v425 as u64).rotate_left(13_i64 as u32) as i64));
            l.v435 = (l.v433 ^ ((l.v431 as u64).rotate_left(16_i64 as u32) as i64));
            l.v436 = (l.v434.wrapping_add(l.v433));
            l.v437 = (l.v435.wrapping_add(((l.v432 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v425 = (l.v436 ^ ((l.v434 as u64).rotate_left(17_i64 as u32) as i64));
            l.v426 = ((l.v436 as u64).rotate_left(32_i64 as u32) as i64);
            l.v427 = (l.v437 ^ ((l.v435 as u64).rotate_left(21_i64 as u32) as i64));
            l.v424 = (l.v430 ^ l.v437);
            l.v429 = ((l.v429 as i64).wrapping_add(8_i64) as u64);
            return Some(if ((l.v429 as i64) < (l.v428 as i64)) { 855 } else { 856 });
        }
        856 => {
            return Some(857);
        }
        857 => {
            l.v438 = (((l.v607 as i64) & 7_i64) as u64);
            return Some(if ((l.v438 as i64) < 4_i64) { 858 } else { 863 });
        }
        858 => {
            l.v440 = 0_i64;
            l.v439 = 0_i64;
            return Some(if ((l.v438 as i64) <= 1_i64) { 859 } else { 861 });
        }
        859 => {
            return Some(867);
        }
        860 => {
            return Some(861);
        }
        861 => {
            return Some(865);
        }
        862 => {
            return Some(863);
        }
        863 => {
            l.v439 = ((l.v606.wrapping_add(1_i64)).wrapping_add((l.v428 as i64)));
            l.v440 = 4_i64;
            return Some(if ((l.v438 as i64) > 5_i64) { 864 } else { 866 });
        }
        864 => {
            return Some(865);
        }
        865 => {
            l.v439 = ((l.v439 as i64) | (((l.v606.wrapping_add(1_i64)).wrapping_add(((l.v428 as i64).wrapping_add(l.v440)))).wrapping_shl(((8_i64.wrapping_mul(l.v440)) as u32))));
            l.v440 = ((l.v440 as i64) | 0_i64);
            return Some(866);
        }
        866 => {
            return Some(867);
        }
        867 => {
            let _ = ((l.v589.wrapping_add(0_i64)), (l.v607 as i64));
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), ((l.v422 as i64).wrapping_add(56_i64)));
            return Some(if (l.v440 >= (l.v438 as i64)) { 868 } else { 872 });
        }
        868 => {
            l.v441 = (((l.v607 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v607 as i64) & 7_i64) != 0_i64) { 869 } else { 871 });
        }
        869 => {
            return Some(873);
        }
        870 => {
            return Some(871);
        }
        871 => {
            l.v442 = 255_i64;
            return Some(876);
        }
        872 => {
            l.v439 = ((l.v439 as i64) | (((l.v606.wrapping_add(1_i64)).wrapping_add((l.v440.wrapping_add((l.v428 as i64))))).wrapping_shl(((8_i64.wrapping_mul(l.v440)) as u32))));
            l.v441 = (((l.v607 as i64).wrapping_add(1_i64)) as u64);
            return Some(873);
        }
        873 => {
            l.v442 = (l.v439 | (255_i64.wrapping_shl(((8_i64.wrapping_mul((l.v438 as i64))) as u32))));
            return Some(if ((l.v438 as i64) == 7_i64) { 874 } else { 875 });
        }
        874 => {
            l.v443 = (l.v442 ^ l.v427);
            l.v444 = (l.v425.wrapping_add(l.v424));
            l.v445 = (l.v443.wrapping_add(l.v426));
            l.v446 = (l.v444 ^ ((l.v425 as u64).rotate_left(13_i64 as u32) as i64));
            l.v447 = (l.v445 ^ ((l.v443 as u64).rotate_left(16_i64 as u32) as i64));
            l.v448 = (l.v446.wrapping_add(l.v445));
            l.v449 = (l.v447.wrapping_add(((l.v444 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v425 = (l.v448 ^ ((l.v446 as u64).rotate_left(17_i64 as u32) as i64));
            l.v427 = (l.v449 ^ ((l.v447 as u64).rotate_left(21_i64 as u32) as i64));
            l.v426 = ((l.v448 as u64).rotate_left(32_i64 as u32) as i64);
            l.v424 = (l.v442 ^ l.v449);
            l.v442 = 0_i64;
            return Some(875);
        }
        875 => {
            return Some(876);
        }
        876 => {
            let _ = ((l.v593.wrapping_add(0_i64)), (l.v422 as i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.src.wrapping_add(0_i64)), ((l.v422 as i64).wrapping_add(64_i64)));
            let _ = (0_i64, (l.v442 | ((l.v441 as i64).wrapping_shl((56_i64 as u32)))));
            l.v451 = (0_i64 ^ l.v427);
            l.v452 = (l.v425.wrapping_add(l.v424));
            l.v453 = (l.v451.wrapping_add(l.v426));
            l.v454 = (l.v452 ^ ((l.v425 as u64).rotate_left(13_i64 as u32) as i64));
            l.v455 = (l.v453 ^ ((l.v451 as u64).rotate_left(16_i64 as u32) as i64));
            l.v456 = (l.v454.wrapping_add(l.v453));
            l.v457 = (l.v455.wrapping_add(((l.v452 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v458 = (l.v456 ^ ((l.v454 as u64).rotate_left(17_i64 as u32) as i64));
            l.v459 = (l.v457 ^ ((l.v455 as u64).rotate_left(21_i64 as u32) as i64));
            l.v460 = (l.v458.wrapping_add((0_i64 ^ l.v457)));
            l.v461 = (l.v459.wrapping_add((((l.v456 as u64).rotate_left(32_i64 as u32) as i64) ^ 255_i64)));
            l.v462 = (l.v460 ^ ((l.v458 as u64).rotate_left(13_i64 as u32) as i64));
            l.v463 = (l.v461 ^ ((l.v459 as u64).rotate_left(16_i64 as u32) as i64));
            l.v464 = (l.v462.wrapping_add(l.v461));
            l.v465 = (l.v463.wrapping_add(((l.v460 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v466 = (l.v464 ^ ((l.v462 as u64).rotate_left(17_i64 as u32) as i64));
            l.v467 = (l.v465 ^ ((l.v463 as u64).rotate_left(21_i64 as u32) as i64));
            l.v468 = (l.v466.wrapping_add(l.v465));
            l.v469 = (l.v467.wrapping_add(((l.v464 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v470 = (l.v468 ^ ((l.v466 as u64).rotate_left(13_i64 as u32) as i64));
            l.v471 = (l.v469 ^ ((l.v467 as u64).rotate_left(16_i64 as u32) as i64));
            l.v472 = (l.v470.wrapping_add(l.v469));
            l.v473 = (l.v471.wrapping_add(((l.v468 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v474 = (l.v472 ^ ((l.v470 as u64).rotate_left(17_i64 as u32) as i64));
            l.v475 = (l.v473 ^ ((l.v471 as u64).rotate_left(21_i64 as u32) as i64));
            l.v476 = (l.v475.wrapping_add(((l.v472 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v477 = ((l.v474.wrapping_add(l.v473)) ^ ((l.v474 as u64).rotate_left(13_i64 as u32) as i64));
            l.v478 = (((l.v477.wrapping_add(l.v476)) ^ ((((l.v476 ^ ((l.v475 as u64).rotate_left(16_i64 as u32) as i64)) as u64).rotate_left(21_i64 as u32) as i64) ^ (((l.v477 as u64).rotate_left(17_i64 as u32) as i64) ^ (((l.v477.wrapping_add(l.v476)) as u64).rotate_left(32_i64 as u32) as i64)))) as u64);
            l.v479 = (((l.v478 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v480 = ((l.v619 as i64).wrapping_add(1_i64));
            l.v481 = (l.v619 as i64);
            l.v482 = (_mm_cvtsi32_si128(&[((l.v478 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v483 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v482 as i64), (l.v482 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v484 = 0_i64;
            l.v485 = (l.v478 as i64);
            return Some(877);
        }
        877 => {
            return Some(if true { 878 } else { 897 });
        }
        878 => {
            l.v486 = (l.v480 & l.v485);
            l.v487 = (_mm_loadu_si128(&[(l.v481.wrapping_add(l.v486))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v487 as i64), (l.v483 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 879 } else { 892 });
        }
        879 => {
            l.n = ((l.v479 as i64) as u64);
            l.v594 = l.v481;
            l.v590 = l.v480;
            let _ = (l.v653, (l.v483 as i64));
            l.v617 = l.v484;
            l.v623 = ((l.v487 as i64) as i128);
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part22(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18e730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(if true { 881 } else { 888 });
        }
        881 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v489 = (l.v481.wrapping_add((-32_i64.wrapping_mul((l.v480 & (l.v486.wrapping_add(0_i64)))))));
            return Some(if (((l.v489.wrapping_sub(2_i64)) == (l.v589.wrapping_add(0_i64))) && (bcmp(&[(l.v489.wrapping_sub(3_i64)), l.v4, (l.v589.wrapping_add(0_i64))]) == 0_i64)) { 882 } else { 884 });
        }
        882 => {
            return Some(888);
        }
        883 => {
            return Some(884);
        }
        884 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v479 = ((l.n as i64) as u64);
            l.v481 = l.v594;
            l.v480 = l.v590;
            l.v483 = (_mm_load_si128(&[l.v653]) as i128);
            l.v484 = l.v617;
            l.v487 = (_mm_load_si128(&[(l.v623 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 885 } else { 887 });
        }
        885 => {
            return Some(893);
        }
        886 => {
            return Some(887);
        }
        887 => {
            return Some(880);
        }
        888 => {
            return Some(if ((l.v606.wrapping_add(0_i64)) != 0_i64) { 889 } else { 890 });
        }
        889 => {
            let _ = free(&[l.v4]);
            return Some(890);
        }
        890 => {
            return Some(903);
        }
        891 => {
            return Some(892);
        }
        892 => {
            return Some(893);
        }
        893 => {
            l.v490 = (0_i64 as f64);
            l.v491 = (_mm_cmpeq_epi8(&[(l.v487 as i64), -1_i64]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v491 as i64)]));
            return Some(if (0_i64 != 0_i64) { 894 } else { 896 });
        }
        894 => {
            return Some(897);
        }
        895 => {
            return Some(896);
        }
        896 => {
            l.v485 = (l.v484.wrapping_add((l.v486.wrapping_add(16_i64))));
            l.v484 = (l.v484 as i64).wrapping_add(16_i64);
            return Some(877);
        }
        897 => {
            return Some(if (((l.v620 as i64).wrapping_add(0_i64)) != 0_i64) { 898 } else { 907 });
        }
        898 => {
            l.v492 = (l.v606.wrapping_add(0_i64));
            return Some(if ((l.v606.wrapping_add(0_i64)) != -1_i64) { 899 } else { 901 });
        }
        899 => {
            return Some(911);
        }
        900 => {
            return Some(901);
        }
        901 => {
            return Some(902);
        }
        902 => {
            l.v489 = l.v4;
            return Some(903);
        }
        903 => {
            l.v506 = (l.v605.wrapping_add(0_i64));
            l.v511 = (l.src.wrapping_add(0_i64));
            l.v509 = ((l.v489.wrapping_sub(2_i64)) as i32);
            return Some(if (l.v44 == ((l.v694 as i64).wrapping_add(0_i64))) { 904 } else { 906 });
        }
        904 => {
            return Some(928);
        }
        905 => {
            return Some(906);
        }
        906 => {
            return Some(930);
        }
        907 => {
            l.v512 = ((l.v479 as i64) as u64);
            let _ = sub_18e730(&[(l.v619 as i64), l.v621]);
            l.v479 = ((l.v512 as i64) as u64);
            l.v492 = (l.v606.wrapping_add(0_i64));
            return Some(if ((l.v606.wrapping_add(0_i64)) == -1_i64) { 908 } else { 910 });
        }
        908 => {
            return Some(902);
        }
        909 => {
            return Some(910);
        }
        910 => {
            return Some(911);
        }
        911 => {
            l.v9 = ((l.v593.wrapping_add(0_i64)).wrapping_add(16_i64));
            return Some(if (l.v9 != 0_i64) { 912 } else { 916 });
        }
        912 => {
            l.v594 = l.v492;
            l.v493 = ((l.v479 as i64) as u64);
            l.v494 = ((l.v593.wrapping_add(0_i64)).wrapping_add(8_i64));
            l.v495 = malloc(&[l.v9]);
            return Some(if (l.v495 == 0_i64) { 913 } else { 915 });
        }
        913 => {
            return Some(605);
        }
        914 => {
            return Some(915);
        }
        915 => {
            l.v496 = l.v495;
            let _ = memcpy(&[l.v495, l.v494, l.v9]);
            l.v479 = ((l.v493 as i64) as u64);
            l.v492 = l.v594;
            return Some(917);
        }
        916 => {
            l.v496 = 1_i64;
            return Some(917);
        }
        917 => {
            l.v497 = (((l.v603 as i64).wrapping_add(0_i64)) as i8);
            l.v498 = (((l.v651 as i64).wrapping_add(0_i64)) as i8);
            l.v499 = (l.v662 as i64);
            return Some(if ((l.v662 as i64) == ((l.v660 as i64).wrapping_add(1_i64))) { 918 } else { 919 });
        }
        918 => {
            l.n = ((l.v479 as i64) as u64);
            l.v594 = l.v492;
            let _ = ((((l.v593.wrapping_add(0_i64)) as u8) as i64), ((l.v651 as i64).wrapping_add(0_i64)));
            let _ = sub_193b70(&[((l.v660 as i64).wrapping_add(8_i64)), ((l.v651 as i64).wrapping_add(0_i64)), l.v484, l.v480, (l.v479 as i64), l.v492, (l.v490 as i64), (l.v483 as i64), (l.v491 as i64), (l.v423 as i64)]);
            l.v498 = ((l.v593.wrapping_add(0_i64)) as i8);
            l.v492 = l.v594;
            l.v479 = ((((((l.v479 as i64) >> 8) << 8) | (((l.n as i64) as u8) as i64))) as u64);
            return Some(919);
        }
        919 => {
            l.v500 = l.v661;
            l.v501 = (488_i64.wrapping_mul(l.v499));
            let _ = ((l.v661.wrapping_add(l.v501)), l.v9);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(8_i64)))), l.v496);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(16_i64)))), l.v9);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(24_i64)))), 0_i64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(32_i64)))), 0_i64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(48_i64)))), 4575657222473777152_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(90_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(126_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(162_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(198_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(234_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(270_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(306_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(342_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(378_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(414_i64)))), 2_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(416_i64)))), 0_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(432_i64)))), 0_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(448_i64)))), 0_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(464_i64)))), 0_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(480_i64)))), 0_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(482_i64)))), (l.v498 as i64));
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(483_i64)))), ((l.v497 as i64) ^ 1_i64));
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(484_i64)))), 1_i64);
            let _ = ((l.v500.wrapping_add((l.v501.wrapping_add(486_i64)))), (l.v616 as i64));
            l.v502 = (l.v499.wrapping_add(1_i64));
            let _ = ((l.v662 as i64), l.v502);
            l.v503 = ((l.v619 as i64) as i128);
            l.v504 = (((l.v619 as i64).wrapping_add(1_i64)) & (l.v478 as i64));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((l.v619 as i64).wrapping_add(l.v504))])]));
            return Some(if (0_i64 != 0_i64) { 920 } else { 921 });
        }
        _ => None,
    }
}

// split-helper 24/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part23(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1936e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1938d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193be0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            l.v506 = (l.v605.wrapping_add(0_i64));
            return Some(924);
        }
        921 => {
            l.v513 = 16_i64;
            l.v506 = (l.v605.wrapping_add(0_i64));
            return Some(922);
        }
        922 => {
            l.v504 = (((l.v619 as i64).wrapping_add(1_i64)) & (l.v513.wrapping_add(l.v504)));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((l.v619 as i64).wrapping_add(l.v504))])]));
            l.v513 = (l.v513 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 922 } else { 923 });
        }
        923 => {
            return Some(924);
        }
        924 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (((l.v619 as i64).wrapping_add(1_i64)) & (l.v504.wrapping_add(0_i64))));
            l.v508 = (((l.v619 as i64).wrapping_add(0_i64)) as i8);
            return Some(if ((l.v508 as i64) >= 0_i64) { 925 } else { 926 });
        }
        925 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[(l.v619 as i64)])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v508 = (((l.v619 as i64).wrapping_add(0_i64)) as i8);
            return Some(926);
        }
        926 => {
            l.v509 = ((l.v502.wrapping_sub(1_i64)) as i32);
            let _ = (((l.v619 as i64).wrapping_add(0_i64)), (l.v479 as i64));
            let _ = (((l.v503 as i64).wrapping_add(((((l.v503 as i64).wrapping_add(1_i64)) & (0_i64.wrapping_sub(16_i64))).wrapping_add(16_i64)))), (l.v479 as i64));
            l.v510 = ((l.v503 as i64).wrapping_sub((32_i64.wrapping_mul(0_i64))));
            let _ = ((l.v510.wrapping_sub(32_i64)), l.v492);
            let _ = ((l.v510.wrapping_sub(24_i64)), l.v4);
            let _ = ((l.v510.wrapping_sub(16_i64)), (l.v589.wrapping_add(0_i64)));
            let _ = ((l.v510.wrapping_sub(8_i64)), (l.v509 as i64));
            l.v620 = (_mm_sub_epi64(&[_mm_load_si128(&[(l.v620 as i64)]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v508 as i64) & 1_i64)]), 0_i64, 2_i64])]) as i128);
            l.v44 = l.v695;
            l.v511 = (l.src.wrapping_add(0_i64));
            return Some(if (l.v695 == ((l.v694 as i64).wrapping_add(0_i64))) { 927 } else { 929 });
        }
        927 => {
            return Some(928);
        }
        928 => {
            let _ = sub_44f42a(&[(l.v694 as i64)]);
            return Some(929);
        }
        929 => {
            return Some(930);
        }
        930 => {
            let _ = ((((l.v694 as i64).wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v509 as i64));
            l.v695 = l.v44;
            l.v422 = (l.v511 as u64);
            return Some(if (l.v511 != l.v506) { 931 } else { 933 });
        }
        931 => {
            return Some(852);
        }
        932 => {
            return Some(933);
        }
        933 => {
            return Some(935);
        }
        934 => {
            return Some(852);
        }
        935 => {
            l.v514 = ((l.v596.wrapping_add(136_i64)) as u64);
            return Some(if ((l.v514 as i64) > 1_i64) { 936 } else { 945 });
        }
        936 => {
            l.v515 = ((l.v596.wrapping_add(128_i64)) as u64);
            l.v516 = ((l.v514 as i64).wrapping_shl((6_i64 as u32)));
            l.v517 = (l.v685 as i64);
            l.v518 = ((12_i64.wrapping_mul((l.v685 as i64))).wrapping_add(8_i64));
            l.v519 = (0_i64 as i32);
            l.v520 = 0_i64;
            let _ = ((l.src.wrapping_add(0_i64)), l.v516);
            let _ = ((l.v589.wrapping_add(0_i64)), (l.v515 as i64));
            return Some(937);
        }
        937 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v522 = (l.v520.wrapping_add(((l.v515 as i64).wrapping_add(32_i64))));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v523 = (l.v520.wrapping_add(((l.v515 as i64).wrapping_add(48_i64))));
            return Some(if (l.v522 <= 0_i64) { 938 } else { 939 });
        }
        938 => {
            l.v522 = (((((l.v522 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(939);
        }
        939 => {
            return Some(if (l.v523 <= 0_i64) { 940 } else { 941 });
        }
        940 => {
            l.v523 = (((((l.v523 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(941);
        }
        941 => {
            return Some(if (l.v517 == ((l.v683 as i64).wrapping_add(1_i64))) { 942 } else { 943 });
        }
        942 => {
            let _ = sub_1936e0(&[((l.v683 as i64).wrapping_add(8_i64))]);
            l.v515 = ((l.v589.wrapping_add(0_i64)) as u64);
            l.v516 = (l.src.wrapping_add(0_i64));
            return Some(943);
        }
        943 => {
            l.v521 = l.v684;
            let _ = ((l.v684.wrapping_add((l.v518.wrapping_sub(8_i64)))), l.v522);
            let _ = ((l.v521.wrapping_add((l.v518.wrapping_sub(4_i64)))), l.v523);
            let _ = ((l.v521.wrapping_add(l.v518)), (l.v519 as i64));
            let _ = ((l.v685 as i64), 0_i64);
            l.v518 = (l.v518 as i64).wrapping_add(12_i64);
            l.v520 = (l.v520 as i64).wrapping_add(64_i64);
            l.v519 = (l.v519 as i64).wrapping_add(1_i64) as i32;
            return Some(if (l.v516 != l.v520) { 937 } else { 944 });
        }
        944 => {
            return Some(945);
        }
        945 => {
            return Some(946);
        }
        946 => {
            l.v524 = (l.v660 as i64);
            return Some(if ((l.v660 as i64) == (l.s2.wrapping_add(1_i64))) { 947 } else { 948 });
        }
        947 => {
            let _ = sub_1938d0(&[(l.s2.wrapping_add(1_i64))]);
            return Some(948);
        }
        948 => {
            let _ = memcpy(&[(l.v659.wrapping_add((368_i64.wrapping_mul(l.v524)))), l.v671, 368_i64]);
            let _ = ((l.v660 as i64), (l.v524.wrapping_add(1_i64)));
            l.v525 = (l.s2.wrapping_add(0_i64));
            l.v4 = (l.v596.wrapping_add(16_i64));
            return Some(if (l.v4 == 0_i64) { 949 } else { 954 });
        }
        949 => {
            l.v528 = 1_i64;
            return Some(if ((l.s2.wrapping_add(0_i64)) == ((l.v656 as i64).wrapping_add(1_i64))) { 950 } else { 952 });
        }
        950 => {
            return Some(959);
        }
        951 => {
            return Some(952);
        }
        952 => {
            return Some(961);
        }
        953 => {
            return Some(954);
        }
        954 => {
            l.v526 = (l.v596.wrapping_add(8_i64));
            l.v527 = malloc(&[(l.v596.wrapping_add(16_i64))]);
            return Some(if (l.v527 == 0_i64) { 955 } else { 957 });
        }
        955 => {
            return Some(824);
        }
        956 => {
            return Some(957);
        }
        957 => {
            l.v528 = l.v527;
            let _ = memcpy(&[l.v527, l.v526, l.v4]);
            return Some(if (l.v525 == ((l.v656 as i64).wrapping_add(1_i64))) { 958 } else { 960 });
        }
        958 => {
            return Some(959);
        }
        959 => {
            let _ = sub_193be0(&[((l.v656 as i64).wrapping_add(8_i64))]);
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part24(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(961);
        }
        961 => {
            l.v529 = l.v657;
            l.v530 = (208_i64.wrapping_mul(l.v525));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v657.wrapping_add((l.v530.wrapping_add(32_i64)))), 0_i64);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(16_i64)))), 0_i64);
            let _ = ((l.v529.wrapping_add(l.v530)), 0_i64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(48_i64)))), 0_i64);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(56_i64)))), 1_i64);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(60_i64)))), l.v524);
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(64_i64)))), 0_i64);
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(72_i64)))), l.v4);
            // field: Geometry::skin_indices_len (usize @ +80)
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(80_i64)))), l.v528);
            // field: Geometry::skin_weights_cap (usize @ +88)
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(88_i64)))), l.v4);
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(96_i64)))), 0_i64);
            // field: Geometry::skin_weights_len (usize @ +104)
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(104_i64)))), 4_i64);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(112_i64)))), 0_i64);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(120_i64)))), _mm_loadu_si128(&[(l.v694 as i64)]));
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(136_i64)))), l.v695);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(144_i64)))), 0_i64);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(152_i64)))), 4_i64);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(160_i64)))), 0_i64);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(176_i64)))), 8_i64);
            // field: Geometry::skinning_niche (i64 @ +184)
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(184_i64)))), 0_i64);
            let _ = ((l.v529.wrapping_add((l.v530.wrapping_add(192_i64)))), 2_i64);
            let _ = ((l.s2.wrapping_add(0_i64)), (l.v525.wrapping_add(1_i64)));
            l.v531 = (l.v656 as i64);
            return Some(if ((l.v656 as i64) == (l.v654 as i64)) { 962 } else { 963 });
        }
        962 => {
            let _ = sub_44f42a(&[(l.v654 as i64)]);
            return Some(963);
        }
        963 => {
            let _ = ((l.v655.wrapping_add((4_i64.wrapping_mul(l.v531)))), l.v525);
            let _ = ((l.v656 as i64), (l.v531.wrapping_add(1_i64)));
            l.v412 = l.v596;
            return Some(964);
        }
        964 => {
            l.v412 = (l.v412 as i64).wrapping_add(19_i64);
            return Some(if (l.v412 != l.v628) { 965 } else { 967 });
        }
        965 => {
            return Some(814);
        }
        966 => {
            return Some(967);
        }
        967 => {
            return Some(969);
        }
        968 => {
            return Some(814);
        }
        969 => {
            return Some(970);
        }
        970 => {
            let _ = memcpy(&[l.dest, (l.v654 as i64), 184_i64]);
            l.v569 = ((l.v619 as i64).wrapping_add(1_i64));
            l.v570 = l.v629;
            return Some(if (((l.v619 as i64).wrapping_add(1_i64)) != 0_i64) { 971 } else { 984 });
        }
        971 => {
            l.v571 = ((l.v620 as i64).wrapping_add(1_i64));
            return Some(if (((l.v620 as i64).wrapping_add(1_i64)) != 0_i64) { 972 } else { 981 });
        }
        972 => {
            l.v572 = (l.v619 as i64);
            l.v573 = ((l.v619 as i64).wrapping_add(16_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[(l.v619 as i64)])])));
            return Some(973);
        }
        973 => {
            return Some(974);
        }
        974 => {
            return Some(if (0_i64 == 0_i64) { 975 } else { 977 });
        }
        975 => {
            l.v575 = (_mm_load_si128(&[l.v573]) as i128);
            l.v572 = (l.v572 as i64).wrapping_sub(512_i64);
            l.v573 = (l.v573 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v575 as i64)]));
            return Some(974);
        }
        976 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(974);
        }
        977 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v577 = (l.v572.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v577.wrapping_sub(32_i64)) != 0_i64) { 978 } else { 979 });
        }
        978 => {
            let _ = free(&[(l.v577.wrapping_sub(24_i64))]);
            return Some(979);
        }
        979 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v571 = (l.v571 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v571 != 0_i64) { 973 } else { 980 });
        }
        980 => {
            return Some(981);
        }
        981 => {
            return Some(if ((33_i64.wrapping_mul(l.v569)) != -49_i64) { 982 } else { 983 });
        }
        982 => {
            let _ = free(&[((l.v619 as i64).wrapping_sub(((32_i64.wrapping_mul(l.v569)).wrapping_sub(32_i64))))]);
            return Some(983);
        }
        983 => {
            return Some(984);
        }
        984 => {
            l.v102 = ((if (l.v570 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v578 = ((l.v627 as i64) as u64);
            return Some(if (!((l.v102 as i64) != 0_i64)) { 985 } else { 1006 });
        }
        985 => {
            l.v579 = 0_i64;
            return Some(986);
        }
        986 => {
            l.v580 = (l.v612.wrapping_add((152_i64.wrapping_mul(l.v579))));
            return Some(if (l.v580 != 0_i64) { 987 } else { 988 });
        }
        987 => {
            let _ = free(&[(l.v580.wrapping_add(1_i64))]);
            return Some(988);
        }
        988 => {
            return Some(if ((l.v580.wrapping_add(3_i64)) != 0_i64) { 989 } else { 990 });
        }
        989 => {
            let _ = free(&[(l.v580.wrapping_add(4_i64))]);
            return Some(990);
        }
        990 => {
            return Some(if ((l.v580.wrapping_add(6_i64)) != 0_i64) { 991 } else { 992 });
        }
        991 => {
            let _ = free(&[(l.v580.wrapping_add(7_i64))]);
            return Some(992);
        }
        992 => {
            return Some(if ((l.v580.wrapping_add(9_i64)) != 0_i64) { 993 } else { 994 });
        }
        993 => {
            let _ = free(&[(l.v580.wrapping_add(10_i64))]);
            return Some(994);
        }
        994 => {
            return Some(if ((l.v580.wrapping_add(12_i64)) != 0_i64) { 995 } else { 996 });
        }
        995 => {
            let _ = free(&[(l.v580.wrapping_add(13_i64))]);
            return Some(996);
        }
        996 => {
            l.v581 = (l.v580.wrapping_add(16_i64));
            l.v582 = (l.v580.wrapping_add(17_i64));
            return Some(if (l.v582 != 0_i64) { 997 } else { 1002 });
        }
        997 => {
            l.v583 = (l.v581.wrapping_add(1_i64));
            return Some(998);
        }
        998 => {
            return Some(if ((l.v583.wrapping_sub(1_i64)) != 0_i64) { 999 } else { 1000 });
        }
        999 => {
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part25(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193ef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_988a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_989070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            l.v583 = (l.v583 as i64).wrapping_add(8_i64);
            l.v582 = (l.v582 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v582 != 0_i64) { 998 } else { 1001 });
        }
        1001 => {
            return Some(1002);
        }
        1002 => {
            return Some(if ((l.v580.wrapping_add(15_i64)) != 0_i64) { 1003 } else { 1004 });
        }
        1003 => {
            let _ = free(&[l.v581]);
            return Some(1004);
        }
        1004 => {
            l.v579 = (l.v579 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v579 != l.v629) { 986 } else { 1005 });
        }
        1005 => {
            return Some(1006);
        }
        1006 => {
            return Some(if (l.v624 != 0_i64) { 1007 } else { 1008 });
        }
        1007 => {
            let _ = free(&[l.v612]);
            return Some(1008);
        }
        1008 => {
            return Some(if (l.v625 != 0_i64) { 1009 } else { 1010 });
        }
        1009 => {
            let _ = free(&[l.v615]);
            return Some(1010);
        }
        1010 => {
            return Some(if (l.v626 != 0_i64) { 1011 } else { 1012 });
        }
        1011 => {
            let _ = free(&[l.v604]);
            return Some(1012);
        }
        1012 => {
            return Some(if (l.v613 != 0_i64) { 1013 } else { 1014 });
        }
        1013 => {
            let _ = free(&[l.v611]);
            return Some(1014);
        }
        1014 => {
            return Some(if ((l.v578 as i64) != 0_i64) { 1015 } else { 1016 });
        }
        1015 => {
            let _ = free(&[l.v597]);
            return Some(1016);
        }
        1016 => {
            return Some(if (l.v614 != 0_i64) { 1017 } else { 1018 });
        }
        1017 => {
            let _ = free(&[l.v702]);
            return Some(1018);
        }
        1018 => {
            return None;
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            l.v657 = (l.v17 as i64);
            l.v654 = ((l.v16 as i64) as u64);
            return Some(if ((((l.v6 as i64).wrapping_add(1_i64)) != 1_i64) && (((l.v6 as i64).wrapping_add(1_i64)) < -64_i64)) { 1021 } else { 1023 });
        }
        1021 => {
            return Some(728);
        }
        1022 => {
            return Some(1023);
        }
        1023 => {
            let _ = ((l.v48 as i64), sub_a05910(&[((l.v6 as i64).wrapping_add(1_i64)), (((l.v6 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64))]));
            let _ = ((l.v671.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v671.wrapping_add(1_i64)), ((l.v48 as i64).wrapping_add(1_i64)));
            l.size = ((l.v48 as i64) as i128);
            let _ = ((l.v673 as i64), 0_i64);
            let _ = (((l.v673 as i64).wrapping_add(1_i64)), ((l.v48 as i64).wrapping_add(1_i64)));
            l.v674 = 137438953504_i64;
            l.v675 = (1_i64 as i8);
            l.v676 = (1_i64 as i16);
            let _ = sub_988a30(&[l.v646, l.v671]);
            l.v49 = (l.v646.wrapping_add(1_i64));
            l.v50 = ((l.v639 as i64) as u64);
            let _ = ((l.v671.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v671.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.size as i64), 0_i64);
            return Some(if ((l.v647 as i64) == 0_i64) { 1024 } else { 1026 });
        }
        1024 => {
            l.v9 = 0_i64;
            return Some(1038);
        }
        1025 => {
            return Some(1026);
        }
        1026 => {
            let _ = ((l.v589.wrapping_add(0_i64)), l.v638);
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), l.v642);
            let _ = ((l.v593.wrapping_add(0_i64)), (l.v643 as i64));
            l.v51 = 0_i64;
            l.v52 = 0_i64;
            l.v9 = 0_i64;
            let _ = ((l.src.wrapping_add(0_i64)), ((l.v646.wrapping_add(1_i64)).wrapping_add((16_i64.wrapping_mul((l.v647 as i64))))));
            return Some(1027);
        }
        1027 => {
            return Some(if true { 1028 } else { 1063 });
        }
        1028 => {
            l.v54 = ((l.v50 as i64) as u64);
            l.v55 = sub_989070(&[l.v49, (l.v49.wrapping_add(1_i64))]);
            l.v50 = ((l.v54 as i64) as u64);
            l.v56 = (-1_i64 as u64);
            return Some(if (l.v55 < 0_i64) { 1029 } else { 1030 });
        }
        1029 => {
            l.v56 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v54 as i64).wrapping_div(_d) } }) as u64);
            return Some(1030);
        }
        1030 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (l.v55.wrapping_add((l.v56 as i64))));
            let _ = ((l.v6 as i64), (3_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64)))));
            l.v4 = 0_i64;
            l.v11 = (_mm_cvtsi32_si128(&[2143289344_i64]) as i128);
            return Some(if ((3_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64)))) >= 0_i64) { 1031 } else { 1033 });
        }
        1031 => {
            return Some(1063);
        }
        1032 => {
            return Some(1033);
        }
        1033 => {
            l.v13 = ((l.v11 as i64) as i128);
            l.v53 = ((l.v11 as i64) as i128);
            l.v12 = ((l.v11 as i64) as i128);
            return Some(1034);
        }
        1034 => {
            let _ = ((((l.v606.wrapping_add(1_i64)) as u32) as i64), DWORD2(&[(l.v619 as i64)]));
            let _ = ((l.v606.wrapping_add(0_i64)), (l.v619 as i64));
            return Some(if (l.v9 == (l.v671.wrapping_add(0_i64))) { 1035 } else { 1036 });
        }
        1035 => {
            let _ = ((((l.v605.wrapping_add(0_i64)) as u32) as i64), _mm_cvtsi128_si32(&[(l.v12 as i64)]));
            l.n = ((((((l.n as i64) >> 32) << 32) | ((_mm_cvtsi128_si32(&[(l.v53 as i64)]) as u32) as i64))) as u64);
            l.v594 = (((((l.v594 as i64) >> 32) << 32) | ((_mm_cvtsi128_si32(&[(l.v13 as i64)]) as u32) as i64)));
            let _ = sub_193ef0(&[l.v671, (l.v54 as i64)]);
            l.v13 = (_mm_cvtsi32_si128(&[l.v594]) as i128);
            l.v53 = (_mm_cvtsi32_si128(&[(l.n as i64)]) as i128);
            l.v12 = (_mm_cvtsi32_si128(&[(l.v605.wrapping_add(0_i64))]) as i128);
            l.v50 = ((l.v54 as i64) as u64);
            l.v51 = (l.v671.wrapping_add(1_i64));
            return Some(1036);
        }
        1036 => {
            let _ = ((l.v51.wrapping_add(l.v52)), _mm_cvtsi128_si32(&[(l.v12 as i64)]));
            let _ = ((l.v51.wrapping_add((l.v52.wrapping_add(4_i64)))), _mm_cvtsi128_si32(&[(l.v53 as i64)]));
            let _ = ((l.v51.wrapping_add((l.v52.wrapping_add(8_i64)))), _mm_cvtsi128_si32(&[(l.v13 as i64)]));
            let _ = ((l.v51.wrapping_add((l.v52.wrapping_add(12_i64)))), l.v4);
            let _ = ((l.v51.wrapping_add((l.v52.wrapping_add(16_i64)))), (l.v606.wrapping_add(0_i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v51.wrapping_add((l.v52.wrapping_add(24_i64)))), (l.v606.wrapping_add(1_i64)));
            let _ = ((l.size as i64), 0_i64);
            l.v52 = (l.v52 as i64).wrapping_add(28_i64);
            l.v49 = (l.v49 as i64).wrapping_add(2_i64);
            return Some(if (l.v49 == (l.src.wrapping_add(0_i64))) { 1037 } else { 1062 });
        }
        1037 => {
            return Some(1038);
        }
        1038 => {
            return Some(if ((l.v637 as i64) != 0_i64) { 1039 } else { 1060 });
        }
        1039 => {
            l.v275 = l.v636;
            l.v276 = (19_i64.wrapping_mul((l.v637 as i64)));
            let _ = ((((((l.v636.wrapping_add(((19_i64.wrapping_mul((l.v637 as i64))).wrapping_sub(1_i64)))) as u64) >> 24) as u8) as i64), 2_i64);
            l.v277 = (l.v671.wrapping_add(0_i64));
            l.v278 = (l.v671.wrapping_add(1_i64));
            return Some(if (l.v9 != 0_i64) { 1040 } else { 1052 });
        }
        _ => None,
    }
}

// split-helper 27/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part26(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            l.v279 = (l.v275.wrapping_add(l.v276));
            l.v4 = (28_i64.wrapping_mul(l.v9));
            l.v9 = ((l.v671.wrapping_add(1_i64)).wrapping_add(16_i64));
            l.v280 = 0_i64;
            return Some(1041);
        }
        1041 => {
            l.v282 = ((l.v9.wrapping_add((l.v280.wrapping_sub(4_i64)))) as i32);
            return Some(if ((l.v282 as i64) == 2_i64) { 1042 } else { 1044 });
        }
        1042 => {
            return Some(1051);
        }
        1043 => {
            return Some(1044);
        }
        1044 => {
            l.v283 = (l.v9.wrapping_add((l.v280.wrapping_sub(16_i64))));
            let _ = (((l.v651 as i64).wrapping_add(2_i64)), (l.v283.wrapping_add(8_i64)));
            let _ = (((l.v651 as i64).wrapping_add(0_i64)), l.v283);
            let _ = ((((l.v606.wrapping_add(1_i64)) as u32) as i64), (l.v9.wrapping_add((l.v280.wrapping_add(8_i64)))));
            let _ = ((l.v606.wrapping_add(0_i64)), (l.v9.wrapping_add(l.v280)));
            l.v284 = (l.v279.wrapping_sub(14_i64));
            return Some(if (((l.v279.wrapping_sub(16_i64)).wrapping_sub(l.v284)) <= 2_i64) { 1045 } else { 1046 });
        }
        1045 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v278);
            let _ = sub_1925a0(&[(l.v279.wrapping_sub(16_i64)), l.v284, 3_i64, 4_i64, 4_i64]);
            l.v278 = (l.src.wrapping_add(0_i64));
            l.v284 = (l.v279.wrapping_sub(14_i64));
            return Some(1046);
        }
        1046 => {
            l.v285 = (l.v279.wrapping_sub(15_i64));
            let _ = ((l.v285.wrapping_add(((4_i64.wrapping_mul(l.v284)).wrapping_add(8_i64)))), ((l.v651 as i64).wrapping_add(2_i64)));
            let _ = ((l.v285.wrapping_add((4_i64.wrapping_mul(l.v284)))), ((l.v651 as i64).wrapping_add(0_i64)));
            let _ = ((l.v279.wrapping_sub(14_i64)), (l.v284.wrapping_add(3_i64)));
            return Some(if (((l.v282 as i64) & 1_i64) != 0_i64) { 1047 } else { 1050 });
        }
        1047 => {
            l.v286 = (l.v279.wrapping_sub(8_i64));
            return Some(if (((l.v279.wrapping_sub(10_i64)).wrapping_sub(l.v286)) <= 2_i64) { 1048 } else { 1049 });
        }
        1048 => {
            l.v287 = l.v278;
            let _ = sub_1925a0(&[(l.v279.wrapping_sub(10_i64)), l.v286, 3_i64, 4_i64, 4_i64]);
            l.v278 = l.v287;
            l.v286 = (l.v279.wrapping_sub(8_i64));
            return Some(1049);
        }
        1049 => {
            l.v281 = (l.v279.wrapping_sub(9_i64));
            let _ = ((l.v281.wrapping_add(((4_i64.wrapping_mul(l.v286)).wrapping_add(8_i64)))), (l.v606.wrapping_add(1_i64)));
            let _ = ((l.v281.wrapping_add((4_i64.wrapping_mul(l.v286)))), (l.v606.wrapping_add(0_i64)));
            let _ = ((l.v279.wrapping_sub(8_i64)), (l.v286.wrapping_add(3_i64)));
            return Some(1050);
        }
        1050 => {
            l.v280 = (l.v280 as i64).wrapping_add(28_i64);
            return Some(if (l.v4 != l.v280) { 1041 } else { 1051 });
        }
        1051 => {
            return Some(1052);
        }
        1052 => {
            return Some(if (l.v277 != 0_i64) { 1053 } else { 1054 });
        }
        1053 => {
            let _ = free(&[l.v278]);
            return Some(1054);
        }
        1054 => {
            return Some(if ((l.v646.wrapping_add(0_i64)) == 0_i64) { 1055 } else { 1057 });
        }
        1055 => {
            return Some(752);
        }
        1056 => {
            return Some(1057);
        }
        1057 => {
            return Some(1058);
        }
        1058 => {
            l.v47 = (l.v646.wrapping_add(1_i64));
            return Some(750);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            return Some(1168);
        }
        1061 => {
            return Some(1062);
        }
        1062 => {
            return Some(1027);
        }
        1063 => {
            l.v12 = ((l.v11 as i64) as i128);
            return Some(if ((l.v6 as i64) >= (l.v54 as i64)) { 1064 } else { 1072 });
        }
        1064 => {
            l.v53 = ((l.v11 as i64) as i128);
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) >= (l.v54 as i64)) { 1065 } else { 1071 });
        }
        1065 => {
            return Some(1066);
        }
        1066 => {
            l.v13 = ((l.v11 as i64) as i128);
            return Some(if (((l.v6 as i64).wrapping_add(2_i64)) >= (l.v54 as i64)) { 1067 } else { 1069 });
        }
        1067 => {
            return Some(1078);
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            return Some(1083);
        }
        1070 => {
            return Some(1071);
        }
        1071 => {
            return Some(1076);
        }
        1072 => {
            l.v12 = (_mm_cvtsi32_si128(&[((l.v589.wrapping_add(0_i64)).wrapping_add((12_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64))))))]) as i128);
            l.v53 = ((l.v11 as i64) as i128);
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) >= (l.v54 as i64)) { 1073 } else { 1075 });
        }
        1073 => {
            return Some(1066);
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            return Some(1076);
        }
        1076 => {
            l.v53 = (_mm_cvtsi32_si128(&[((l.v589.wrapping_add(0_i64)).wrapping_add(((12_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64)))).wrapping_add(4_i64))))]) as i128);
            l.v13 = ((l.v11 as i64) as i128);
            return Some(if (((l.v6 as i64).wrapping_add(2_i64)) >= (l.v54 as i64)) { 1077 } else { 1082 });
        }
        1077 => {
            return Some(1078);
        }
        1078 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v6 as i64).wrapping_div(_d) } }));
            return Some(if (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v6 as i64).wrapping_div(_d) } }) < (l.v593.wrapping_add(0_i64))) { 1079 } else { 1080 });
        }
        1079 => {
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 16_i64);
            l.v4 = (((l.v603 as i64).wrapping_add(0_i64)).wrapping_add(((l.v6 as i64).wrapping_add(1_i64))));
            let _ = (DWORD2(&[(l.v619 as i64)]), (((l.v603 as i64).wrapping_add(0_i64)).wrapping_add((((l.v6 as i64).wrapping_add(1_i64)).wrapping_add(12_i64)))));
            let _ = ((l.v619 as i64), (((l.v603 as i64).wrapping_add(0_i64)).wrapping_add((((l.v6 as i64).wrapping_add(1_i64)).wrapping_add(4_i64)))));
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part27(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(1034);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            l.v13 = (_mm_cvtsi32_si128(&[((l.v589.wrapping_add(0_i64)).wrapping_add(((12_i64.wrapping_mul(((l.v6 as i64).wrapping_add(1_i64)))).wrapping_add(8_i64))))]) as i128);
            return Some(1078);
        }
        1084 => {
            return Some(1085);
        }
        1085 => {
            l.v657 = (l.v17 as i64);
            l.v654 = ((l.v16 as i64) as u64);
            l.v60 = ((l.v6 as i64).wrapping_add(((l.v6 as i64).wrapping_add(1_i64))));
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            l.v61 = 0_i64;
            l.v62 = (l.v6 as i64);
            l.v4 = 0_i64;
            l.v63 = 0_i64;
            l.v64 = (l.v6 as i64);
            l.v65 = 0_i64;
            l.v66 = (0_i64 as i8);
            return Some(1174);
        }
        1086 => {
            return Some(1087);
        }
        1087 => {
            return Some(if ((l.v6 as i64) == 35_i64) { 1088 } else { 1090 });
        }
        1088 => {
            return Some(88);
        }
        1089 => {
            return Some(1090);
        }
        1090 => {
            return Some(1091);
        }
        1091 => {
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) < 7_i64) { 1092 } else { 1094 });
        }
        1092 => {
            return Some(1147);
        }
        1093 => {
            return Some(1094);
        }
        1094 => {
            let _ = ((l.v589.wrapping_add(0_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            l.v4 = (l.v6 as i64);
            return Some(if (bcmp(&[("usemtl mtllib usemap ".as_ptr() as i64), (l.v6 as i64), 7_i64]) == 0_i64) { 1095 } else { 1142 });
        }
        1095 => {
            l.v657 = (l.v17 as i64);
            l.v654 = ((l.v16 as i64) as u64);
            let _ = ((l.v6 as i64), sub_a05910(&[(l.v4.wrapping_add(7_i64)), ((l.v589.wrapping_add(0_i64)).wrapping_sub(7_i64))]));
            return Some(if ((l.v6 as i64) >= 0_i64) { 1096 } else { 1140 });
        }
        1096 => {
            l.v10 = (((l.v6 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) == 0_i64) { 1097 } else { 1134 });
        }
        1097 => {
            let _ = ((l.src.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(1098);
        }
        1098 => {
            return Some(if ((l.v637 as i64) == 0_i64) { 1099 } else { 1101 });
        }
        1099 => {
            return Some(1168);
        }
        1100 => {
            return Some(1101);
        }
        1101 => {
            l.v310 = (l.v636 as u64);
            l.v313 = (152_i64.wrapping_mul((l.v637 as i64)));
            l.v311 = (l.v636.wrapping_add((19_i64.wrapping_mul((l.v637 as i64)))));
            l.v6 = (((l.v311.wrapping_sub(14_i64)).wrapping_mul(-6148914691236517205_i64)) as i128);
            l.v17 = ((l.v311.wrapping_sub(2_i64)) as u64);
            l.v312 = -1_i64;
            l.v313 = (((((l.v313 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if ((l.v17 as i64) != 0_i64) { 1102 } else { 1116 });
        }
        1102 => {
            l.v314 = (l.v311.wrapping_sub(3_i64));
            l.v315 = ((l.v314.wrapping_add(((l.v17 as i64).wrapping_shl((6_i64 as u32))))) as u64);
            return Some(if (((l.v315 as i64).wrapping_sub(24_i64)) == -1_i64) { 1103 } else { 1104 });
        }
        1103 => {
            l.v316 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v311.wrapping_sub(14_i64)).wrapping_div(_d) } }) as u64);
            let _ = (((l.v315 as i64).wrapping_sub(24_i64)), (l.v316 as i64));
            let _ = (((l.v315 as i64).wrapping_sub(16_i64)), ((l.v316 as i64).wrapping_sub(((l.v315 as i64).wrapping_sub(32_i64)))));
            let _ = (((l.v315 as i64).wrapping_sub(7_i64)), 0_i64);
            return Some(1104);
        }
        1104 => {
            let _ = ((l.v589.wrapping_add(0_i64)), ((l.v315 as i64).wrapping_sub(40_i64)));
            let _ = sub_30da80(&[l.v671, ((l.v315 as i64).wrapping_sub(56_i64)), ((l.v315 as i64).wrapping_sub(48_i64))]);
            l.v310 = (((l.v315 as i64).wrapping_sub(8_i64)) as u64);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), ((l.v315 as i64).wrapping_sub(24_i64)));
            return Some(if ((l.v671.wrapping_add(0_i64)) == -1_i64) { 1105 } else { 1106 });
        }
        1105 => {
            l.v313 = (((((l.v313 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(1115);
        }
        1106 => {
            return Some(if (((((l.v315 as i64).wrapping_sub(16_i64)) <= 0_i64) || (((l.v315 as i64).wrapping_sub(7_i64)) != 0_i64)) && ((l.v589.wrapping_add(0_i64)) < (l.v17 as i64))) { 1107 } else { 1113 });
        }
        1107 => {
            l.v317 = (l.v671.wrapping_add(0_i64));
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), (l.v310 as i64));
            let _ = ((l.v593.wrapping_add(0_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            l.v318 = (l.v314.wrapping_add(((l.v589.wrapping_add(0_i64)).wrapping_shl((6_i64 as u32)))));
            let _ = ((l.v605.wrapping_add(0_i64)), (l.v314.wrapping_add((((l.v589.wrapping_add(0_i64)).wrapping_shl((6_i64 as u32))).wrapping_add(8_i64)))));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = memmove(&[({ let _ = (l.v314.wrapping_add(((l.v589.wrapping_add(0_i64)).wrapping_shl((6_i64 as u32))))); ({ let _ = (l.v314.wrapping_add((((l.v589.wrapping_add(0_i64)).wrapping_shl((6_i64 as u32))).wrapping_add(64_i64)))); (((l.v17 as i64).wrapping_add((!(l.v589.wrapping_add(0_i64))))).wrapping_shl((6_i64 as u32))) }) })]);
            let _ = ((l.v311.wrapping_sub(2_i64)), (((l.v17 as i64).wrapping_neg()).wrapping_neg()));
            return Some(if (l.v318 != 0_i64) { 1108 } else { 1112 });
        }
        1108 => {
            return Some(if (l.v318 == -1_i64) { 1109 } else { 1111 });
        }
        1109 => {
            return Some(584);
        }
        1110 => {
            return Some(1111);
        }
        1111 => {
            let _ = free(&[(l.v605.wrapping_add(0_i64))]);
            return Some(1112);
        }
        1112 => {
            l.v313 = 0_i64;
            l.v312 = l.v317;
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (l.v593.wrapping_add(0_i64)));
            l.v310 = (((l.v603 as i64).wrapping_add(0_i64)) as u64);
            return Some(1114);
        }
        1113 => {
            l.v313 = 0_i64;
            l.v312 = (l.v671.wrapping_add(0_i64));
            return Some(1114);
        }
        1114 => {
            return Some(1115);
        }
        1115 => {
            return Some(1117);
        }
        1116 => {
            l.v17 = (0_i64 as u64);
            return Some(1117);
        }
        1117 => {
            return Some(if ((l.v10 as i64) != 0_i64) { 1118 } else { 1122 });
        }
        1118 => {
            let _ = ((((l.v593.wrapping_add(0_i64)) as u32) as i64), l.v313);
            let _ = ((l.v589.wrapping_add(0_i64)), (l.v17 as i64));
            l.v319 = l.v312;
            l.v320 = l.v311;
            l.v321 = ((l.v310 as i64) as u32);
            l.v322 = ((l.v6 as i64).wrapping_add(1_i64));
            l.v323 = sub_308640(&[(l.v10 as i64), 1_i64]);
            return Some(if (l.v323 == 0_i64) { 1119 } else { 1121 });
        }
        1119 => {
            return Some(1138);
        }
        _ => None,
    }
}

// split-helper 29/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part28(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1939b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_988a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1121);
        }
        1121 => {
            l.v4 = l.v323;
            let _ = memcpy(&[l.v323, (l.src.wrapping_add(0_i64)), (l.v10 as i64)]);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), l.v322);
            l.v310 = ((l.v321 as i64) as u64);
            l.v311 = l.v320;
            l.v312 = l.v319;
            l.v17 = ((l.v589.wrapping_add(0_i64)) as u64);
            l.v313 = (((l.v593.wrapping_add(0_i64)) as u32) as i64);
            return Some(1123);
        }
        1122 => {
            l.v4 = 1_i64;
            return Some(1123);
        }
        1123 => {
            l.v324 = ((l.v310 as i64) as i8);
            return Some(if (l.v313 != 0_i64) { 1124 } else { 1125 });
        }
        1124 => {
            l.v324 = ((l.v311.wrapping_sub(6_i64)) as i8);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(1125);
        }
        1125 => {
            return Some(if ((l.v17 as i64) == (l.v311.wrapping_sub(4_i64))) { 1126 } else { 1127 });
        }
        1126 => {
            let _ = ((l.v593.wrapping_add(0_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            let _ = sub_1939b0(&[(l.v311.wrapping_sub(4_i64)), l.v313, ((l.v6 as i64).wrapping_add(1_i64)), (l.v310 as i64)]);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (l.v593.wrapping_add(0_i64)));
            return Some(1127);
        }
        1127 => {
            let _ = ((l.v6 as i64), (l.v311.wrapping_sub(3_i64)));
            l.v325 = (((l.v17 as i64).wrapping_shl((6_i64 as u32))) as u64);
            let _ = (((l.v6 as i64).wrapping_add((l.v325 as i64))), (l.v10 as i64));
            let _ = (((l.v6 as i64).wrapping_add(((l.v325 as i64).wrapping_add(8_i64)))), l.v4);
            let _ = (((l.v6 as i64).wrapping_add(((l.v325 as i64).wrapping_add(16_i64)))), (l.v10 as i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = (((l.v6 as i64).wrapping_add(((l.v325 as i64).wrapping_add(24_i64)))), (l.v17 as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = (((l.v6 as i64).wrapping_add(((l.v325 as i64).wrapping_add(32_i64)))), ((l.v6 as i64).wrapping_add(1_i64)));
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), -1_i64);
            let _ = (((l.v6 as i64).wrapping_add(((l.v325 as i64).wrapping_add(40_i64)))), -1_i64);
            let _ = (((l.v6 as i64).wrapping_add(((l.v325 as i64).wrapping_add(56_i64)))), (l.v324 as i64));
            let _ = (((l.v6 as i64).wrapping_add(((l.v325 as i64).wrapping_add(57_i64)))), 0_i64);
            let _ = ((l.v311.wrapping_sub(2_i64)), ((l.v17 as i64).wrapping_add(1_i64)));
            l.v9 = (l.v312.wrapping_sub(1_i64));
            return Some(if (l.v9 <= -3_i64) { 1128 } else { 1129 });
        }
        1128 => {
            let _ = free(&[(l.v671.wrapping_add(1_i64))]);
            return Some(1129);
        }
        1129 => {
            return Some(if ((l.v10 as i64) != 0_i64) { 1130 } else { 1132 });
        }
        1130 => {
            l.v47 = (l.src.wrapping_add(0_i64));
            return Some(750);
        }
        1131 => {
            return Some(1132);
        }
        1132 => {
            return Some(752);
        }
        1133 => {
            return Some(1134);
        }
        1134 => {
            l.v104 = (l.v6 as i64);
            l.v105 = sub_308640(&[((l.v6 as i64).wrapping_add(1_i64)), 1_i64]);
            return Some(if (l.v105 != 0_i64) { 1135 } else { 1137 });
        }
        1135 => {
            let _ = ((l.src.wrapping_add(0_i64)), l.v105);
            let _ = memcpy(&[l.v105, l.v104, (l.v10 as i64)]);
            return Some(1098);
        }
        1136 => {
            return Some(1137);
        }
        1137 => {
            return Some(1138);
        }
        1138 => {
            let _ = sub_16c973(&[1_i64, (l.v10 as i64)]);
            return Some(1139);
        }
        1139 => {
            let _ = sub_172658(&[(l.v533 as i64), (l.v541 as i64), 0_i64]);
            return Some(1140);
        }
        1140 => {
            return Some(1141);
        }
        1141 => {
            let _ = sub_16c9a0(&[l.v7, (l.v8 as i64), ((l.v6 as i64).wrapping_add(1_i64))]);
            return Some(1142);
        }
        1142 => {
            let _ = ((l.v593.wrapping_add(0_i64)), (l.v16 as i64));
            l.v6 = ((((((l.v6 as i64) >> 32) << 32) | ((bcmp(&[("mtllib usemap ".as_ptr() as i64), l.v4, 7_i64]) as u32) as i64))) as i128);
            l.v16 = ((l.v593.wrapping_add(0_i64)) as u64);
            return Some(if (((l.v6 as i64) == 0_i64) || ({ let _ = ({ l.v42 = (bcmp(&[("usemap ".as_ptr() as i64), l.v4, 7_i64]) as i32); (l.v42 as i64) }); ({ let _ = ({ let _ = ((l.v6 as i64).wrapping_add(1_i64)); (l.v589.wrapping_add(0_i64)) }); ({ let _ = ({ l.v43 = ((l.v42 as i64) as i32); (l.v43 as i64) }); ({ let _ = ({ let _ = (l.v6 as i64); l.v4 }); ((l.v43 as i64) == 0_i64) }) }) }) })) { 1143 } else { 1146 });
        }
        1143 => {
            return Some(1144);
        }
        1144 => {
            l.v657 = (l.v17 as i64);
            l.v654 = ((l.v16 as i64) as u64);
            return Some(752);
        }
        1145 => {
            return Some(1146);
        }
        1146 => {
            return Some(1147);
        }
        1147 => {
            return Some(if ((l.v27 as i64) == 115_i64) { 1148 } else { 1169 });
        }
        1148 => {
            l.v657 = (l.v17 as i64);
            l.v654 = ((l.v16 as i64) as u64);
            let _ = ((l.v671.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v671.wrapping_add(1_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            l.size = ((l.v6 as i64) as i128);
            let _ = ((l.v673 as i64), 0_i64);
            let _ = (((l.v673 as i64).wrapping_add(1_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            l.v674 = 137438953504_i64;
            l.v675 = (1_i64 as i8);
            l.v676 = (1_i64 as i16);
            let _ = sub_988a30(&[l.v646, l.v671]);
            l.v100 = (1_i64 != 0_i64);
            return Some(if ((l.v647 as i64) > 1_i64) { 1149 } else { 1159 });
        }
        1149 => {
            l.v101 = sub_a05910(&[((l.v646.wrapping_add(1_i64)).wrapping_add(2_i64)), ((l.v646.wrapping_add(1_i64)).wrapping_add(3_i64))]);
            let _ = sub_30bae0(&[l.v671, l.v101]);
            return Some(if ((l.size as i64) == 3_i64) { 1150 } else { 1152 });
        }
        1150 => {
            l.v102 = ((if (bcmp(&[(l.v671.wrapping_add(1_i64)), 0_i64, 3_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1151);
        }
        1151 => {
            l.v100 = ((if (l.v102 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1156);
        }
        1152 => {
            l.v100 = (1_i64 != 0_i64);
            return Some(if ((l.size as i64) == 1_i64) { 1153 } else { 1155 });
        }
        1153 => {
            l.v102 = ((if ((l.v671.wrapping_add(1_i64)) == 48_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(1151);
        }
        1154 => {
            return Some(1155);
        }
        1155 => {
            return Some(1156);
        }
        1156 => {
            return Some(if ((l.v671.wrapping_add(0_i64)) != 0_i64) { 1157 } else { 1158 });
        }
        1157 => {
            let _ = free(&[(l.v671.wrapping_add(1_i64))]);
            return Some(1158);
        }
        1158 => {
            return Some(1159);
        }
        1159 => {
            l.v296 = (l.v637 as i64);
            return Some(if ((l.v637 as i64) != 0_i64) { 1160 } else { 1167 });
        }
        _ => None,
    }
}

// split-helper 30/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part29(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            let _ = ((l.v6 as i64), l.v636);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (152_i64.wrapping_mul((l.v637 as i64))));
            let _ = ((((((l.v636.wrapping_add(((19_i64.wrapping_mul((l.v637 as i64))).wrapping_sub(1_i64)))) as u64) >> 16) as u8) as i64), (l.v100 as i64));
            l.v297 = ((l.v6 as i64).wrapping_add(((152_i64.wrapping_mul(l.v296)).wrapping_sub(16_i64))));
            return Some(if (l.v297 != 0_i64) { 1161 } else { 1162 });
        }
        1161 => {
            let _ = (((((l.v6 as i64).wrapping_add(1_i64)).wrapping_add(((l.v6 as i64).wrapping_sub(24_i64)))).wrapping_add(((l.v297.wrapping_shl((6_i64 as u32))).wrapping_sub(8_i64)))), (l.v100 as i64));
            return Some(1162);
        }
        1162 => {
            return Some(if ((l.v646.wrapping_add(0_i64)) == 0_i64) { 1163 } else { 1165 });
        }
        1163 => {
            return Some(752);
        }
        1164 => {
            return Some(1165);
        }
        1165 => {
            return Some(1058);
        }
        1166 => {
            return Some(1167);
        }
        1167 => {
            return Some(1168);
        }
        1168 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1169);
        }
        1169 => {
            return Some(if ((((l.v6 as i64).wrapping_add(1_i64)) != 1_i64) || ((l.v27 as i64) != 0_i64)) { 1170 } else { 1172 });
        }
        1170 => {
            return Some(1144);
        }
        1171 => {
            return Some(1172);
        }
        1172 => {
            return Some(88);
        }
        1173 => {
            return Some(1174);
        }
        1174 => {
            return Some(1176);
        }
        1175 => {
            return Some(21);
        }
        1176 => {
            return Some(1177);
        }
        1177 => {
            return Some(if (((l.v66 as i64) & 1_i64) != 0_i64) { 1178 } else { 1180 });
        }
        1178 => {
            return Some(825);
        }
        1179 => {
            return Some(1180);
        }
        1180 => {
            l.v68 = l.v65;
            return Some(if (l.v64 == l.v60) { 1181 } else { 1183 });
        }
        1181 => {
            l.v64 = (((((l.v64 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = ((l.src.wrapping_add(0_i64)), l.v64);
            return Some(1226);
        }
        1182 => {
            return Some(1183);
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            return Some(if true { 1185 } else { 1351 });
        }
        1185 => {
            l.v70 = l.v64;
            l.v71 = l.v63;
            l.v72 = (l.v64 as u32);
            return Some(if (((l.v72 as i64) & 128_i64) != 0_i64) { 1186 } else { 1193 });
        }
        1186 => {
            l.v73 = (((l.v72 as i64) & 31_i64) as i32);
            l.v74 = (((l.v64.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v72 as i64) <= 223_i64) { 1187 } else { 1188 });
        }
        1187 => {
            l.v64 = (l.v64 as i64).wrapping_add(2_i64);
            l.v72 = (((l.v74 as i64) | ((l.v73 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(1192);
        }
        1188 => {
            l.v75 = ((((l.v74 as i64).wrapping_shl((6_i64 as u32))) | ((l.v64.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v72 as i64) < 240_i64) { 1189 } else { 1190 });
        }
        1189 => {
            l.v64 = (l.v64 as i64).wrapping_add(3_i64);
            l.v72 = ((((l.v73 as i64).wrapping_shl((12_i64 as u32))) | (l.v75 as i64)) as u32);
            return Some(1191);
        }
        1190 => {
            l.v64 = (l.v64 as i64).wrapping_add(4_i64);
            l.v72 = (((((l.v72 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v75 as i64).wrapping_shl((6_i64 as u32))) | ((l.v70.wrapping_add(3_i64)) & 63_i64))) as u32);
            return Some(1191);
        }
        1191 => {
            return Some(1192);
        }
        1192 => {
            return Some(1194);
        }
        1193 => {
            l.v64 = (l.v64 as i64).wrapping_add(1_i64) as i64;
            return Some(1194);
        }
        1194 => {
            l.v63 = (l.v71.wrapping_add((l.v64.wrapping_sub(l.v70))));
            return Some(if (((l.v72 as i64) <= 32_i64) && (_bittest64(&[l.v26, (l.v72 as i64)]) != 0_i64)) { 1195 } else { 1201 });
        }
        1195 => {
            return Some(1196);
        }
        1196 => {
            l.v66 = (0_i64 as i8);
            l.v61 = l.v63;
            l.v62 = l.v64;
            l.v4 = l.v63;
            l.v65 = l.v63;
            l.v67 = (l.v71.wrapping_sub(l.v68));
            return Some(if (l.v67 != 0_i64) { 1197 } else { 1199 });
        }
        1197 => {
            return Some(1228);
        }
        1198 => {
            return Some(1199);
        }
        1199 => {
            return Some(1177);
        }
        _ => None,
    }
}

// split-helper 31/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part30(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        1200 => {
            return Some(1201);
        }
        1201 => {
            return Some(if ((l.v72 as i64) < 133_i64) { 1202 } else { 1204 });
        }
        1202 => {
            return Some(1224);
        }
        1203 => {
            return Some(1204);
        }
        1204 => {
            l.v76 = (((l.v72 as i64).wrapping_shr((8_i64 as u32))) as u32);
            return Some(if (((l.v72 as i64).wrapping_shr((8_i64 as u32))) > 31_i64) { 1205 } else { 1212 });
        }
        1205 => {
            return Some(if ((l.v76 as i64) == 32_i64) { 1206 } else { 1208 });
        }
        1206 => {
            l.v69 = (((0_i64.wrapping_add((l.v72 as i64))).wrapping_shr((1_i64 as u32))) as u8);
            return Some(1214);
        }
        1207 => {
            return Some(1208);
        }
        1208 => {
            return Some(if ((l.v76 as i64) == 48_i64) { 1209 } else { 1211 });
        }
        1209 => {
            l.v69 = ((if ((l.v72 as i64) == 12288_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(1214);
        }
        1210 => {
            return Some(1211);
        }
        1211 => {
            return Some(1223);
        }
        1212 => {
            return Some(if ((l.v76 as i64) == 0_i64) { 1213 } else { 1219 });
        }
        1213 => {
            l.v69 = ((0_i64.wrapping_add((l.v72 as i64))) as u8);
            return Some(1214);
        }
        1214 => {
            return Some(if (((l.v69 as i64) & 1_i64) != 0_i64) { 1215 } else { 1217 });
        }
        1215 => {
            return Some(1196);
        }
        1216 => {
            return Some(1217);
        }
        1217 => {
            return Some(1224);
        }
        1218 => {
            return Some(1219);
        }
        1219 => {
            return Some(if ((l.v76 as i64) == 22_i64) { 1220 } else { 1222 });
        }
        1220 => {
            l.v69 = ((if ((l.v72 as i64) == 5760_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(1214);
        }
        1221 => {
            return Some(1222);
        }
        1222 => {
            return Some(1223);
        }
        1223 => {
            return Some(1224);
        }
        1224 => {
            return Some(if (l.v64 == l.v60) { 1225 } else { 1350 });
        }
        1225 => {
            l.v64 = (((((l.v64 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = ((l.src.wrapping_add(0_i64)), l.v64);
            l.v61 = l.v63;
            l.v62 = ((l.v6 as i64).wrapping_add(((l.v6 as i64).wrapping_add(1_i64))));
            return Some(1226);
        }
        1226 => {
            l.v64 = ((l.v6 as i64).wrapping_add(((l.v6 as i64).wrapping_add(1_i64))));
            l.v65 = l.v68;
            l.v66 = (1_i64 as i8);
            l.v67 = (((l.v6 as i64).wrapping_add(1_i64)).wrapping_sub(l.v68));
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) != l.v68) { 1227 } else { 1348 });
        }
        1227 => {
            return Some(1228);
        }
        1228 => {
            let _ = ((l.v589.wrapping_add(0_i64)), ((l.v6 as i64).wrapping_add(1_i64)));
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), (l.v6 as i64));
            let _ = ((l.v6 as i64), malloc(&[64_i64]));
            return Some(if ((l.v6 as i64) == 0_i64) { 1229 } else { 1232 });
        }
        1229 => {
            let _ = ((l.v11 as i64), sub_16c973(&[8_i64, 64_i64]));
            return Some(1230);
        }
        1230 => {
            let _ = (0_i64, 0_i64);
            return Some(729);
        }
        1231 => {
            return Some(1232);
        }
        1232 => {
            l.v79 = (((l.v603 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((l.v6 as i64), (l.v68.wrapping_add(((l.v603 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v6 as i64).wrapping_add(8_i64)), l.v67);
            let _ = ((l.v671.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v671.wrapping_add(1_i64)), (l.v6 as i64));
            let _ = ((l.size as i64), 1_i64);
            let _ = ((l.v593.wrapping_add(0_i64)), 1_i64);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (l.v589.wrapping_add(0_i64)));
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), 2143289344_i64);
            l.v80 = 4294983168_i64;
            return Some(1233);
        }
        1233 => {
            l.v81 = l.v4;
            l.v82 = ((l.src.wrapping_add(0_i64)) as i8);
            return Some(1234);
        }
        1234 => {
            return Some(1235);
        }
        1235 => {
            return Some(if (((l.v82 as i64) & 1_i64) == 0_i64) { 1236 } else { 1287 });
        }
        1236 => {
            l.v84 = l.v81;
            l.v82 = (1_i64 as i8);
            return Some(1237);
        }
        1237 => {
            return Some(if (l.v62 != l.v60) { 1238 } else { 1280 });
        }
        1238 => {
            l.v77 = (l.v62 as u64);
            l.v85 = l.v61;
            l.v81 = l.v62;
            return Some(if ((l.v81 & 128_i64) != 0_i64) { 1239 } else { 1246 });
        }
        1239 => {
            l.v86 = ((l.v81 & 31_i64) as i32);
            l.v87 = (((l.v62.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if (l.v81 <= 223_i64) { 1240 } else { 1241 });
        }
        _ => None,
    }
}

// split-helper 32/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part31(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            l.v62 = (l.v62 as i64).wrapping_add(2_i64);
            l.v81 = ((l.v87 as i64) | ((l.v86 as i64).wrapping_shl((6_i64 as u32))));
            return Some(1245);
        }
        1241 => {
            l.v88 = ((((l.v87 as i64).wrapping_shl((6_i64 as u32))) | ((l.v62.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if (l.v81 < 240_i64) { 1242 } else { 1243 });
        }
        1242 => {
            l.v62 = (l.v62 as i64).wrapping_add(3_i64);
            l.v81 = (((l.v86 as i64).wrapping_shl((12_i64 as u32))) | (l.v88 as i64));
            return Some(1244);
        }
        1243 => {
            l.v62 = (l.v62 as i64).wrapping_add(4_i64);
            l.v81 = (((l.v81 & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v88 as i64).wrapping_shl((6_i64 as u32))) | (((l.v77 as i64).wrapping_add(3_i64)) & 63_i64)));
            return Some(1244);
        }
        1244 => {
            return Some(1245);
        }
        1245 => {
            l.v80 = 4294983168_i64;
            return Some(1247);
        }
        1246 => {
            l.v62 = (l.v62 as i64).wrapping_add(1_i64) as i64;
            return Some(1247);
        }
        1247 => {
            l.v61 = (l.v62.wrapping_add((l.v61.wrapping_sub((l.v77 as i64)))));
            return Some(if (l.v81 <= 32_i64) { 1248 } else { 1256 });
        }
        1248 => {
            l.v77 = (l.v81 as u64);
            return Some(if (_bittest64(&[l.v80, l.v81]) != 0_i64) { 1249 } else { 1255 });
        }
        1249 => {
            return Some(1250);
        }
        1250 => {
            l.v82 = (0_i64 as i8);
            l.v4 = l.v61;
            l.v81 = l.v61;
            l.v83 = (l.v85.wrapping_sub(l.v84));
            return Some(if (l.v83 != 0_i64) { 1251 } else { 1253 });
        }
        1251 => {
            return Some(1282);
        }
        1252 => {
            return Some(1253);
        }
        1253 => {
            return Some(1234);
        }
        1254 => {
            return Some(1255);
        }
        1255 => {
            return Some(1256);
        }
        1256 => {
            return Some(if (l.v81 >= 133_i64) { 1257 } else { 1279 });
        }
        1257 => {
            l.v77 = ((l.v81.wrapping_shr((8_i64 as u32))) as u64);
            return Some(if ((l.v81.wrapping_shr((8_i64 as u32))) > 31_i64) { 1258 } else { 1268 });
        }
        1258 => {
            return Some(if ((l.v77 as i64) == 32_i64) { 1259 } else { 1263 });
        }
        1259 => {
            l.v77 = (0_i64 as u64);
            l.v81 = (0_i64.wrapping_add(l.v81));
            return Some(if ((l.v81 & 2_i64) != 0_i64) { 1260 } else { 1262 });
        }
        1260 => {
            return Some(1250);
        }
        1261 => {
            return Some(1262);
        }
        1262 => {
            return Some(1267);
        }
        1263 => {
            return Some(if (((l.v77 as i64) == 48_i64) && (l.v81 == 12288_i64)) { 1264 } else { 1266 });
        }
        1264 => {
            return Some(1250);
        }
        1265 => {
            return Some(1266);
        }
        1266 => {
            return Some(1267);
        }
        1267 => {
            return Some(1278);
        }
        1268 => {
            return Some(if ((l.v77 as i64) != 0_i64) { 1269 } else { 1273 });
        }
        1269 => {
            return Some(if (((l.v77 as i64) == 22_i64) && (l.v81 == 5760_i64)) { 1270 } else { 1272 });
        }
        1270 => {
            return Some(1250);
        }
        1271 => {
            return Some(1272);
        }
        1272 => {
            return Some(1277);
        }
        1273 => {
            l.v77 = (0_i64 as u64);
            l.v81 = (0_i64.wrapping_add(l.v81));
            return Some(if ((l.v81 & 1_i64) != 0_i64) { 1274 } else { 1276 });
        }
        1274 => {
            return Some(1250);
        }
        1275 => {
            return Some(1276);
        }
        1276 => {
            return Some(1277);
        }
        1277 => {
            return Some(1278);
        }
        1278 => {
            return Some(1279);
        }
        1279 => {
            return Some(1237);
        }
        _ => None,
    }
}

// split-helper 33/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part32(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let powf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_988900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            l.v81 = (((((l.v81 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = ((l.src.wrapping_add(0_i64)), l.v81);
            l.v81 = l.v84;
            l.v83 = (((l.v6 as i64).wrapping_add(1_i64)).wrapping_sub(l.v84));
            return Some(if (((l.v6 as i64).wrapping_add(1_i64)) != l.v84) { 1281 } else { 1286 });
        }
        1281 => {
            return Some(1282);
        }
        1282 => {
            l.v89 = ((l.v593.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v593.wrapping_add(0_i64)) == (l.v671.wrapping_add(0_i64))) { 1283 } else { 1284 });
        }
        1283 => {
            let _ = sub_1925a0(&[l.v671, (l.v593.wrapping_add(0_i64)), 1_i64, 8_i64, 16_i64]);
            l.v89 = ((l.v593.wrapping_add(0_i64)) as u64);
            l.v80 = 4294983168_i64;
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), 2143289344_i64);
            l.v79 = (((l.v603 as i64).wrapping_add(0_i64)) as u64);
            let _ = (((l.v6 as i64).wrapping_add(1_i64)), (l.v589.wrapping_add(0_i64)));
            let _ = ((l.v6 as i64), (l.v671.wrapping_add(1_i64)));
            return Some(1284);
        }
        1284 => {
            l.v90 = (16_i64.wrapping_mul((l.v89 as i64)));
            let _ = (((l.v6 as i64).wrapping_add(l.v90)), (l.v84.wrapping_add((l.v79 as i64))));
            let _ = (((l.v6 as i64).wrapping_add((l.v90.wrapping_add(8_i64)))), l.v83);
            let _ = ((l.v593.wrapping_add(0_i64)), ((l.v89 as i64).wrapping_add(1_i64)));
            let _ = ((l.size as i64), ((l.v89 as i64).wrapping_add(1_i64)));
            return Some(1233);
        }
        1285 => {
            return Some(1286);
        }
        1286 => {
            return Some(1235);
        }
        1287 => {
            l.v44 = (l.v671.wrapping_add(0_i64));
            l.v9 = (l.v671.wrapping_add(1_i64));
            l.v91 = ((l.v671.wrapping_add(1_i64)).wrapping_add(1_i64));
            return Some(if (l.v91 == 1_i64) { 1288 } else { 1317 });
        }
        1288 => {
            l.v288 = ((l.v593.wrapping_add(0_i64)) as u64);
            return Some(if ((l.v671.wrapping_add(1_i64)) == 118_i64) { 1289 } else { 1316 });
        }
        1289 => {
            l.v289 = 2143289344_i64;
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), 2143289344_i64);
            return Some(if ((l.v593.wrapping_add(0_i64)) != 1_i64) { 1290 } else { 1297 });
        }
        1290 => {
            l.v290 = (sub_988900(&[((l.v671.wrapping_add(1_i64)).wrapping_add(2_i64)), ((l.v671.wrapping_add(1_i64)).wrapping_add(3_i64)), ((l.v6 as i64).wrapping_add(1_i64)), (l.v593.wrapping_add(0_i64)), (l.v77 as i64), 4294983168_i64, 2143289344_i64, 2143289344_i64, 2143289344_i64]) as f64);
            l.v288 = ((l.v593.wrapping_add(0_i64)) as u64);
            let _ = ((l.v12 as i64), (l.v290 as i64));
            return Some(if ((l.v593.wrapping_add(0_i64)) < 3_i64) { 1291 } else { 1292 });
        }
        1291 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), 2143289344_i64);
            l.v289 = 2143289344_i64;
            return Some(1296);
        }
        1292 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), (((l.v290 as i64) as u32) as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v292 = (sub_988900(&[(l.v9.wrapping_add(32_i64)), (l.v9.wrapping_add(40_i64)), ((l.v6 as i64).wrapping_add(1_i64)), (l.v593.wrapping_add(0_i64)), (l.v77 as i64), l.v80, (l.v290 as i64), (l.v290 as i64), (l.v291 as i64)]) as f64);
            l.v288 = ((l.v593.wrapping_add(0_i64)) as u64);
            l.v289 = (l.v292 as i64);
            return Some(if ((l.v593.wrapping_add(0_i64)) == 3_i64) { 1293 } else { 1294 });
        }
        1293 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), 2143289344_i64);
            return Some(1295);
        }
        1294 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v326 = (l.v9.wrapping_add(48_i64));
            l.v327 = (l.v9.wrapping_add(56_i64));
            let _ = ((((l.v589.wrapping_add(0_i64)) as u32) as i64), (((l.v292 as i64) as u32) as i64));
            let _ = ((l.v11 as i64), sub_988900(&[l.v326, l.v327, ((l.v6 as i64).wrapping_add(1_i64)), (l.v593.wrapping_add(0_i64)), (l.v77 as i64), l.v80, (l.v292 as i64), (l.v293 as i64), (l.v292 as i64)]));
            l.v289 = (((l.v589.wrapping_add(0_i64)) as u32) as i64);
            l.v288 = ((l.v593.wrapping_add(0_i64)) as u64);
            return Some(1295);
        }
        1295 => {
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (((l.src.wrapping_add(0_i64)) as u32) as i64));
            return Some(1296);
        }
        1296 => {
            return Some(1297);
        }
        1297 => {
            l.v328 = (l.v639 as i64);
            return Some(if ((((l.v637 as i64).wrapping_add(1_i64)).wrapping_sub((l.v639 as i64))) <= 2_i64) { 1298 } else { 1299 });
        }
        1298 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), ((l.v12 as i64).wrapping_add(0_i64)));
            let _ = ((((l.v589.wrapping_add(0_i64)) as u32) as i64), l.v289);
            let _ = (((l.v603 as i64).wrapping_add(0_i64)), ((l.v11 as i64).wrapping_add(0_i64)));
            let _ = sub_1925a0(&[((l.v637 as i64).wrapping_add(8_i64)), (l.v639 as i64), 3_i64, 4_i64, 4_i64]);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), ((l.v603 as i64).wrapping_add(0_i64)));
            l.v289 = (((l.v589.wrapping_add(0_i64)) as u32) as i64);
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (((l.src.wrapping_add(0_i64)) as u32) as i64));
            l.v288 = ((l.v593.wrapping_add(0_i64)) as u64);
            l.v328 = (l.v639 as i64);
            return Some(1299);
        }
        1299 => {
            l.v329 = l.v638;
            let _ = ((l.v638.wrapping_add(l.v328)), (l.v12 as i64));
            let _ = ((((l.v329.wrapping_add((l.v328.wrapping_add(1_i64)))) as u32) as i64), l.v289);
            let _ = ((l.v329.wrapping_add((l.v328.wrapping_add(2_i64)))), (l.v11 as i64));
            let _ = ((l.v639 as i64), (l.v328.wrapping_add(3_i64)));
            return Some(if ((l.v288 as i64) <= 6_i64) { 1300 } else { 1303 });
        }
        1300 => {
            l.v337 = (l.v643 as i64);
            return Some(if ((l.v643 as i64) == ((l.v641 as i64).wrapping_add(1_i64))) { 1301 } else { 1302 });
        }
        1301 => {
            let _ = sub_193670(&[((l.v641 as i64).wrapping_add(8_i64))]);
            return Some(1302);
        }
        1302 => {
            let _ = ((l.v642.wrapping_add((16_i64.wrapping_mul(l.v337)))), 0_i64);
            return Some(1315);
        }
        1303 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v334 = (sub_988900(&[(l.v9.wrapping_add(64_i64)), (l.v9.wrapping_add(72_i64)), ((l.v6 as i64).wrapping_add(1_i64)), (l.v288 as i64), (l.v77 as i64), l.v80, (l.v11 as i64), (l.v12 as i64), l.v289]) as f64);
            let _ = ((l.v336 as i64), 1025879782_i64);
            return Some(if ((l.v334 as i64) >= ((0.040449999_f64).to_bits() as i64)) { 1304 } else { 1305 });
        }
        1304 => {
            let _ = ((l.v336 as i64), powf(&[(((l.v334 as i64).wrapping_mul(((0.94786727_f64).to_bits() as i64))).wrapping_add(((0.0521327_f64).to_bits() as i64))), ((2.4000001_f64).to_bits() as i64)]));
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), (((l.v336 as i64) as u32) as i64));
            return Some(1306);
        }
        1305 => {
            let _ = ((l.v334 as i64), ((l.v334 as i64).wrapping_mul(((0.077399381_f64).to_bits() as i64))));
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), (((l.v334 as i64) as u32) as i64));
            return Some(1306);
        }
        1306 => {
            // field: Geometry::skin_indices_len (usize @ +80)
            l.v342 = (sub_988900(&[(l.v9.wrapping_add(80_i64)), (l.v9.wrapping_add(88_i64)), l.v330, l.v331, l.v332, l.v333, (l.v336 as i64), (l.v334 as i64), (l.v335 as i64)]) as f64);
            let _ = ((l.v344 as i64), 1025879782_i64);
            return Some(if ((l.v342 as i64) >= ((0.040449999_f64).to_bits() as i64)) { 1307 } else { 1308 });
        }
        1307 => {
            let _ = ((l.v344 as i64), powf(&[(((l.v342 as i64).wrapping_mul(((0.94786727_f64).to_bits() as i64))).wrapping_add(((0.0521327_f64).to_bits() as i64))), ((2.4000001_f64).to_bits() as i64)]));
            let _ = ((((l.v589.wrapping_add(0_i64)) as u32) as i64), (((l.v344 as i64) as u32) as i64));
            return Some(1309);
        }
        1308 => {
            let _ = ((l.v342 as i64), ((l.v342 as i64).wrapping_mul(((0.077399381_f64).to_bits() as i64))));
            let _ = ((((l.v589.wrapping_add(0_i64)) as u32) as i64), (((l.v342 as i64) as u32) as i64));
            return Some(1309);
        }
        1309 => {
            // field: Geometry::skin_weights_ptr (*mut [f32; 4] @ +96)
            l.v345 = (sub_988900(&[(l.v9.wrapping_add(96_i64)), (l.v9.wrapping_add(104_i64)), l.v338, l.v339, l.v340, l.v341, (l.v344 as i64), (l.v342 as i64), (l.v343 as i64)]) as f64);
            return Some(if ((l.v345 as i64) >= ((0.040449999_f64).to_bits() as i64)) { 1310 } else { 1311 });
        }
        1310 => {
            l.v346 = (powf(&[(((l.v345 as i64).wrapping_mul(((0.94786727_f64).to_bits() as i64))).wrapping_add(((0.0521327_f64).to_bits() as i64))), ((2.4000001_f64).to_bits() as i64)]) as f32);
            return Some(1312);
        }
        1311 => {
            l.v346 = (((l.v345 as i64).wrapping_mul(((0.077399381_f64).to_bits() as i64))) as f32);
            return Some(1312);
        }
        1312 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.src.wrapping_add(0_i64)) as u32) as i64));
            l.v337 = (l.v643 as i64);
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (((l.v589.wrapping_add(0_i64)) as u32) as i64));
            return Some(if ((l.v643 as i64) == ((l.v641 as i64).wrapping_add(1_i64))) { 1313 } else { 1314 });
        }
        1313 => {
            let _ = (l.v593, (l.v346 as i64));
            let _ = sub_193670(&[((l.v641 as i64).wrapping_add(8_i64))]);
            l.v346 = (l.v593 as f32);
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (((l.v589.wrapping_add(0_i64)) as u32) as i64));
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.src.wrapping_add(0_i64)) as u32) as i64));
            return Some(1314);
        }
        1314 => {
            l.v347 = l.v642;
            l.v348 = (16_i64.wrapping_mul(l.v337));
            let _ = ((l.v642.wrapping_add(l.v348)), 1_i64);
            let _ = ((l.v347.wrapping_add((l.v348.wrapping_add(4_i64)))), ((l.v11 as i64).wrapping_add(0_i64)));
            let _ = ((l.v347.wrapping_add((l.v348.wrapping_add(8_i64)))), ((l.v12 as i64).wrapping_add(0_i64)));
            let _ = ((l.v347.wrapping_add((l.v348.wrapping_add(12_i64)))), (l.v346 as i64));
            return Some(1315);
        }
        1315 => {
            let _ = ((l.v643 as i64), (l.v337.wrapping_add(1_i64)));
            return Some(1316);
        }
        1316 => {
            return Some(1342);
        }
        1317 => {
            return Some(if (l.v91 == 2_i64) { 1318 } else { 1341 });
        }
        1318 => {
            return Some(if ((l.v671.wrapping_add(1_i64)) == 28278_i64) { 1319 } else { 1330 });
        }
        1319 => {
            l.v298 = (2143289344_i64 as i32);
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), 2143289344_i64);
            return Some(if ((l.v593.wrapping_add(0_i64)) != 1_i64) { 1320 } else { 1327 });
        }
        _ => None,
    }
}

// split-helper 34/34 | addr=0x917c20 | source=crates/kr-assets/src/loaders/obj.rs:120 | blocks=1320..1352
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917c20_part33(l: &mut Locals917C20, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_988900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            l.v302 = (sub_988900(&[((l.v671.wrapping_add(1_i64)).wrapping_add(2_i64)), ((l.v671.wrapping_add(1_i64)).wrapping_add(3_i64)), ((l.v6 as i64).wrapping_add(1_i64)), (l.v593.wrapping_add(0_i64)), (l.v77 as i64), 4294983168_i64, 2143289344_i64, 2143289344_i64, 2143289344_i64]) as f64);
            let _ = ((l.v12 as i64), (l.v302 as i64));
            return Some(if ((l.v593.wrapping_add(0_i64)) < 3_i64) { 1321 } else { 1322 });
        }
        1321 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), 2143289344_i64);
            l.v298 = (2143289344_i64 as i32);
            return Some(1326);
        }
        1322 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), (((l.v302 as i64) as u32) as i64));
            l.v304 = ((l.v593.wrapping_add(0_i64)) as u64);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v308 = (sub_988900(&[(l.v9.wrapping_add(32_i64)), (l.v9.wrapping_add(40_i64)), ((l.v6 as i64).wrapping_add(1_i64)), l.v299, l.v300, l.v301, (l.v302 as i64), (l.v302 as i64), (l.v303 as i64)]) as f64);
            l.v298 = ((((l.v308 as i64) as u32) as i64) as i32);
            return Some(if ((l.v304 as i64) == 3_i64) { 1323 } else { 1324 });
        }
        1323 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), 2143289344_i64);
            return Some(1325);
        }
        1324 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v351 = (l.v9.wrapping_add(48_i64));
            l.v352 = (l.v9.wrapping_add(56_i64));
            let _ = ((((l.v589.wrapping_add(0_i64)) as u32) as i64), (((l.v308 as i64) as u32) as i64));
            let _ = ((l.v11 as i64), sub_988900(&[l.v351, l.v352, ((l.v6 as i64).wrapping_add(1_i64)), l.v305, l.v306, l.v307, (l.v308 as i64), (l.v309 as i64), (l.v308 as i64)]));
            l.v298 = ((l.v589.wrapping_add(0_i64)) as i32);
            return Some(1325);
        }
        1325 => {
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (((l.src.wrapping_add(0_i64)) as u32) as i64));
            return Some(1326);
        }
        1326 => {
            return Some(1327);
        }
        1327 => {
            l.v353 = (l.v641 as i64);
            return Some(if ((((l.v639 as i64).wrapping_add(1_i64)).wrapping_sub((l.v641 as i64))) <= 2_i64) { 1328 } else { 1329 });
        }
        1328 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), ((l.v12 as i64).wrapping_add(0_i64)));
            let _ = ((((l.v589.wrapping_add(0_i64)) as u32) as i64), (l.v298 as i64));
            let _ = ((((l.v593.wrapping_add(0_i64)) as u32) as i64), ((l.v11 as i64).wrapping_add(0_i64)));
            let _ = sub_1925a0(&[((l.v639 as i64).wrapping_add(8_i64)), (l.v641 as i64), 3_i64, 4_i64, 4_i64]);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.v593.wrapping_add(0_i64)) as u32) as i64));
            l.v298 = ((l.v589.wrapping_add(0_i64)) as i32);
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (((l.src.wrapping_add(0_i64)) as u32) as i64));
            l.v353 = (l.v641 as i64);
            return Some(1329);
        }
        1329 => {
            l.v354 = l.v640;
            let _ = ((l.v640.wrapping_add(l.v353)), ((l.v12 as i64).wrapping_add(0_i64)));
            let _ = ((l.v354.wrapping_add((l.v353.wrapping_add(1_i64)))), (l.v298 as i64));
            let _ = ((l.v354.wrapping_add((l.v353.wrapping_add(2_i64)))), ((l.v11 as i64).wrapping_add(0_i64)));
            let _ = ((l.v641 as i64), (l.v353.wrapping_add(3_i64)));
            return Some(1340);
        }
        1330 => {
            return Some(if ((l.v671.wrapping_add(1_i64)) == 29814_i64) { 1331 } else { 1339 });
        }
        1331 => {
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), 2143289344_i64);
            return Some(if ((l.v593.wrapping_add(0_i64)) != 1_i64) { 1332 } else { 1336 });
        }
        1332 => {
            l.v92 = ((l.v593.wrapping_add(0_i64)) as u64);
            l.v96 = (sub_988900(&[((l.v671.wrapping_add(1_i64)).wrapping_add(2_i64)), ((l.v671.wrapping_add(1_i64)).wrapping_add(3_i64)), ((l.v6 as i64).wrapping_add(1_i64)), (l.v593.wrapping_add(0_i64)), (l.v77 as i64), 4294983168_i64, 2143289344_i64, 2143289344_i64, (l.v78 as i64)]) as f64);
            let _ = ((l.v12 as i64), (l.v96 as i64));
            return Some(if ((l.v92 as i64) < 3_i64) { 1333 } else { 1334 });
        }
        1333 => {
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), 2143289344_i64);
            return Some(1335);
        }
        1334 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v98 = (l.v9.wrapping_add(32_i64));
            l.v99 = (l.v9.wrapping_add(40_i64));
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), (((l.v96 as i64) as u32) as i64));
            let _ = ((l.v11 as i64), sub_988900(&[l.v98, l.v99, ((l.v6 as i64).wrapping_add(1_i64)), l.v93, l.v94, l.v95, (l.v96 as i64), (l.v96 as i64), (l.v97 as i64)]));
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (((l.src.wrapping_add(0_i64)) as u32) as i64));
            return Some(1335);
        }
        1335 => {
            return Some(1336);
        }
        1336 => {
            l.v349 = ((l.v645 as i64) as u64);
            return Some(if ((((l.v643 as i64).wrapping_add(1_i64)).wrapping_sub((l.v645 as i64))) <= 1_i64) { 1337 } else { 1338 });
        }
        1337 => {
            let _ = ((((l.src.wrapping_add(0_i64)) as u32) as i64), ((l.v12 as i64).wrapping_add(0_i64)));
            let _ = ((((l.v589.wrapping_add(0_i64)) as u32) as i64), ((l.v11 as i64).wrapping_add(0_i64)));
            let _ = sub_1925a0(&[((l.v643 as i64).wrapping_add(8_i64)), (l.v645 as i64), 2_i64, 4_i64, 4_i64]);
            let _ = (((l.v11 as i64).wrapping_add(0_i64)), (((l.v589.wrapping_add(0_i64)) as u32) as i64));
            let _ = (((l.v12 as i64).wrapping_add(0_i64)), (((l.src.wrapping_add(0_i64)) as u32) as i64));
            l.v349 = ((l.v645 as i64) as u64);
            return Some(1338);
        }
        1338 => {
            l.v350 = l.v644;
            let _ = ((l.v644.wrapping_add((l.v349 as i64))), ((l.v12 as i64).wrapping_add(0_i64)));
            let _ = ((l.v350.wrapping_add(((l.v349 as i64).wrapping_add(1_i64)))), ((l.v11 as i64).wrapping_add(0_i64)));
            l.v645 = (((l.v349 as i64).wrapping_add(2_i64)) as u64);
            return Some(1339);
        }
        1339 => {
            return Some(1340);
        }
        1340 => {
            return Some(1341);
        }
        1341 => {
            return Some(1342);
        }
        1342 => {
            return Some(1343);
        }
        1343 => {
            return Some(if (l.v44 != 0_i64) { 1344 } else { 1346 });
        }
        1344 => {
            l.v47 = l.v9;
            return Some(750);
        }
        1345 => {
            return Some(1346);
        }
        1346 => {
            return Some(752);
        }
        1347 => {
            return Some(1348);
        }
        1348 => {
            return Some(1177);
        }
        1349 => {
            return Some(1350);
        }
        1350 => {
            return Some(1184);
        }
        1351 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x917c20 | size=23510B | source=crates/kr-assets/src/loaders/obj.rs:120
// attributed_module=kr_assets::loaders::obj | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/obj.rs:93 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_917c20(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = Locals917C20 {
        a1,
        a2,
        a3,
        a4,
        dest: 0_i64,
        i: 0_i64,
        n: 0_u64,
        s2: 0_i64,
        si128: 0_i128,
        size: 0_i128,
        src: 0_i64,
        v10: 0_u64,
        v100: false,
        v101: 0_i64,
        v102: false,
        v103: 0_u64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_u64,
        v108: 0_i64,
        v109: 0_i8,
        v11: 0_i128,
        v110: 0_i8,
        v111: 0_u32,
        v112: 0_i32,
        v113: 0_i32,
        v114: 0_i32,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_u64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i128,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i128,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_u64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i64,
        v140: 0_i64,
        v141: 0_u64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_u64,
        v145: 0_i64,
        v146: 0_i64,
        v147: false,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_u64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_u64,
        v155: 0_i64,
        v156: 0_u64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_u64,
        v16: 0_u64,
        v160: 0_u64,
        v161: 0_i64,
        v162: 0_u64,
        v163: 0_u64,
        v164: 0_u64,
        v165: 0_i64,
        v166: 0_u64,
        v167: 0.0_f32,
        v168: 0.0_f32,
        v169: 0.0_f32,
        v17: 0_u64,
        v170: 0_u64,
        v171: 0_u64,
        v172: 0_u64,
        v173: 0_i64,
        v174: 0.0_f32,
        v175: 0.0_f32,
        v176: 0.0_f32,
        v177: 0_u64,
        v178: 0_u64,
        v179: 0.0_f32,
        v18: 0_u64,
        v180: 0.0_f32,
        v181: 0_i32,
        v182: 0_i32,
        v183: 0_u64,
        v184: 0_u64,
        v185: 0_i64,
        v186: 0_i32,
        v187: 0_u64,
        v188: false,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_u64,
        v191: 0_i64,
        v192: 0_u64,
        v193: 0_u64,
        v194: 0_i64,
        v195: 0_i32,
        v196: 0_i32,
        v197: 0_i32,
        v198: 0_i64,
        v199: 0_u64,
        v20: 0_i64,
        v200: 0_u64,
        v201: 0_u64,
        v202: 0_i32,
        v203: 0_i32,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i128,
        v207: 0_i8,
        v208: 0_u64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: false,
        v214: 0_u64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_u64,
        v218: 0_u64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_u64,
        v226: 0_u64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_u64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_u64,
        v232: 0_u64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_u64,
        v241: 0_i64,
        v242: 0_u64,
        v243: 0_u64,
        v244: 0_i32,
        v245: 0_i32,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i32,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0.0_f32,
        v255: 0.0_f32,
        v256: 0.0_f32,
        v257: 0.0_f32,
        v258: 0.0_f32,
        v259: 0.0_f32,
        v26: 0_i64,
        v260: 0.0_f32,
        v261: 0.0_f32,
        v262: 0.0_f32,
        v263: 0.0_f32,
        v264: 0.0_f32,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i8,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i32,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_u64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0.0_f64,
        v291: 0.0_f64,
        v292: 0.0_f64,
        v293: 0.0_f64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i32,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0.0_f64,
        v303: 0.0_f64,
        v304: 0_u64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0.0_f64,
        v309: 0.0_f64,
        v31: 0_i64,
        v310: 0_u64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_u64,
        v316: 0_u64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i8,
        v320: 0_i64,
        v321: 0_u32,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i8,
        v325: 0_u64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0.0_f64,
        v335: 0.0_f64,
        v336: 0.0_f64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_u8,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0.0_f64,
        v343: 0.0_f64,
        v344: 0.0_f64,
        v345: 0.0_f64,
        v346: 0.0_f32,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_u64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_u64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_u64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_u64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_u32,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_u64,
        v374: 0_u64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_u64,
        v38: 0_i32,
        v380: 0_i128,
        v381: 0_i64,
        v382: 0_u64,
        v383: 0_i64,
        v384: 0_u64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i32,
        v390: 0_u64,
        v391: 0_i64,
        v392: 0_u64,
        v393: 0_u64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_u64,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i32,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_u64,
        v404: 0_u64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_u64,
        v408: 0_u64,
        v409: 0_i64,
        v41: 0_u32,
        v410: 0_i64,
        v411: 0_u64,
        v412: 0_i64,
        v413: 0_u64,
        v414: 0_i8,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i8,
        v42: 0_i32,
        v420: 0_i8,
        v421: 0_i64,
        v422: 0_u64,
        v423: 0.0_f64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_u64,
        v429: 0_u64,
        v43: 0_i32,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_u64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_u64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_u64,
        v479: 0_u64,
        v48: 0_i128,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i128,
        v483: 0_i128,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i128,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0.0_f64,
        v491: 0_i128,
        v492: 0_i64,
        v493: 0_u64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i8,
        v498: 0_i8,
        v499: 0_i64,
        v5: 0_i128,
        v50: 0_u64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i128,
        v504: 0_i64,
        v506: 0_i64,
        v508: 0_i8,
        v509: 0_i32,
        v51: 0_i64,
        v510: 0_i64,
        v511: 0_i64,
        v512: 0_u64,
        v513: 0_i64,
        v514: 0_u64,
        v515: 0_u64,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i64,
        v519: 0_i32,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i128,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_u64,
        v533: 0_u64,
        v534: 0_i64,
        v535: 0_i32,
        v536: 0_i32,
        v537: 0_i32,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_u64,
        v540: 0_i64,
        v541: 0_u64,
        v542: 0_u64,
        v543: 0_i64,
        v544: 0_i128,
        v545: 0_i32,
        v546: 0_i128,
        v547: 0_i128,
        v548: 0_i128,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i128,
        v552: 0_u64,
        v553: 0_i64,
        v554: 0_u64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_u64,
        v558: 0_i32,
        v559: 0_i128,
        v56: 0_u64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0_i128,
        v570: 0_i64,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_i64,
        v575: 0_i128,
        v577: 0_i64,
        v578: 0_u64,
        v579: 0_i64,
        v58: 0_i128,
        v580: 0_i64,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_u64,
        v587: 0_u32,
        v589: 0_i64,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0.0_f32,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v596: 0_i64,
        v597: 0_i64,
        v598: 0.0_f32,
        v599: 0.0_f32,
        v6: 0_i128,
        v60: 0_i64,
        v600: 0.0_f32,
        v601: 0.0_f32,
        v602: 0.0_f32,
        v603: 0_i128,
        v604: 0_i64,
        v605: 0_i64,
        v606: 0_i64,
        v607: 0_u64,
        v608: 0_i32,
        v609: 0_i32,
        v61: 0_i64,
        v610: 0_i64,
        v611: 0_i64,
        v612: 0_i64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_u64,
        v617: 0_i64,
        v618: 0_u32,
        v619: 0_i128,
        v62: 0_i64,
        v620: 0_i128,
        v621: 0_i64,
        v622: 0_u64,
        v623: 0_i128,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_u64,
        v628: 0_i64,
        v629: 0_i64,
        v63: 0_i64,
        v630: 0_i32,
        v631: 0_u32,
        v632: 0_i32,
        v633: 0_i32,
        v634: 0_i32,
        v635: 0_i64,
        v636: 0_i64,
        v637: 0_i128,
        v638: 0_i64,
        v639: 0_i128,
        v64: 0_i64,
        v640: 0_i64,
        v641: 0_i128,
        v642: 0_i64,
        v643: 0_i128,
        v644: 0_i64,
        v645: 0_u64,
        v646: 0_i64,
        v647: 0_u64,
        v648: 0_i64,
        v649: 0_i64,
        v65: 0_i64,
        v650: 0_i64,
        v651: 0_i128,
        v652: 0_u64,
        v653: 0_i64,
        v654: 0_u64,
        v655: 0_i64,
        v656: 0_i128,
        v657: 0_i64,
        v659: 0_i64,
        v66: 0_i8,
        v660: 0_i128,
        v661: 0_i64,
        v662: 0_i128,
        v663: 0_i64,
        v664: 0_i128,
        v665: 0_i64,
        v666: 0_i128,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i32,
        v67: 0_i64,
        v670: 0_i8,
        v671: 0_i64,
        v673: 0_i128,
        v674: 0_i64,
        v675: 0_i8,
        v676: 0_i16,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_i64,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i128,
        v682: 0_i64,
        v683: 0_i128,
        v684: 0_i64,
        v685: 0_i128,
        v686: 0_i64,
        v687: 0_i128,
        v688: 0_i64,
        v689: 0_i64,
        v69: 0_u8,
        v690: 0_i16,
        v691: 0_i8,
        v692: 0_i8,
        v693: 0_i8,
        v694: 0_i128,
        v695: 0_i64,
        v696: 0_i64,
        v697: 0_i64,
        v698: 0_i64,
        v699: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v700: 0_i64,
        v701: 0_u64,
        v702: 0_i64,
        v71: 0_i64,
        v72: 0_u32,
        v73: 0_i32,
        v74: 0_i32,
        v75: 0_i32,
        v76: 0_u32,
        v77: 0_u64,
        v78: 0.0_f64,
        v79: 0_u64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i8,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i32,
        v87: 0_i32,
        v88: 0_i32,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_u64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0.0_f64,
        v97: 0.0_f64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_917c20_part0(&mut l, _pc),
            1 => sub_917c20_part1(&mut l, _pc),
            2 => sub_917c20_part2(&mut l, _pc),
            3 => sub_917c20_part3(&mut l, _pc),
            4 => sub_917c20_part4(&mut l, _pc),
            5 => sub_917c20_part5(&mut l, _pc),
            6 => sub_917c20_part6(&mut l, _pc),
            7 => sub_917c20_part7(&mut l, _pc),
            8 => sub_917c20_part8(&mut l, _pc),
            9 => sub_917c20_part9(&mut l, _pc),
            10 => sub_917c20_part10(&mut l, _pc),
            11 => sub_917c20_part11(&mut l, _pc),
            12 => sub_917c20_part12(&mut l, _pc),
            13 => sub_917c20_part13(&mut l, _pc),
            14 => sub_917c20_part14(&mut l, _pc),
            15 => sub_917c20_part15(&mut l, _pc),
            16 => sub_917c20_part16(&mut l, _pc),
            17 => sub_917c20_part17(&mut l, _pc),
            18 => sub_917c20_part18(&mut l, _pc),
            19 => sub_917c20_part19(&mut l, _pc),
            20 => sub_917c20_part20(&mut l, _pc),
            21 => sub_917c20_part21(&mut l, _pc),
            22 => sub_917c20_part22(&mut l, _pc),
            23 => sub_917c20_part23(&mut l, _pc),
            24 => sub_917c20_part24(&mut l, _pc),
            25 => sub_917c20_part25(&mut l, _pc),
            26 => sub_917c20_part26(&mut l, _pc),
            27 => sub_917c20_part27(&mut l, _pc),
            28 => sub_917c20_part28(&mut l, _pc),
            29 => sub_917c20_part29(&mut l, _pc),
            30 => sub_917c20_part30(&mut l, _pc),
            31 => sub_917c20_part31(&mut l, _pc),
            32 => sub_917c20_part32(&mut l, _pc),
            33 => sub_917c20_part33(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x988900 | source=crates/kr-assets/src/loaders/obj.rs:319 | blocks=62 | chunks=2
#[allow(dead_code)]
struct Locals988900 {
    a1: i64,
    a2: i64,
    v10: bool,
    v11: i64,
    v12: i64,
    v13: f64,
    v2: i64,
    v3: i64,
    v4: f64,
    v5: i64,
    v6: i32,
    v7: i64,
    v8: i8,
    v9: i32,
    _ret: i128,
}

// split-helper 1/2 | addr=0x988900 | source=crates/kr-assets/src/loaders/obj.rs:319 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_988900_part0(l: &mut Locals988900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_a05910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v2 = sub_a05910(&[l.a1, l.a2]);
            l.v5 = l.v2;
            return Some(if (l.v3 == 0_i64) { 1 } else { 6 });
        }
        1 => {
            return Some(if (l.v2 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            l.v7 = 0_i64;
            return Some(47);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l._ret = (2143289344_i64 as i128);
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v6 = (l.v2 as i32);
            return Some(if (((l.v6 as i64) != 46_i64) && ((((l.v6 as i64).wrapping_sub(48_i64)) >= 10_i64) && (((l.v6 as i64) != 45_i64) && ((l.v6 as i64) != 43_i64)))) { 7 } else { 9 });
        }
        7 => {
            l._ret = (2143289344_i64 as i128);
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v7 = 1_i64;
            return Some(if (l.v3 == 1_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(49);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v8 = (0_i64 as i8);
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 45 });
        }
        14 => {
            l.v9 = ((l.v5.wrapping_add(l.v7)) as i32);
            return Some(if (((l.v9 as i64) == 46_i64) || (((l.v9 as i64).wrapping_sub(48_i64)) < 10_i64)) { 15 } else { 17 });
        }
        15 => {
            return Some(41);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(match (l.v9 as i64) {
                0_i64 => 19, /* serde enum PrefabGen::CustomAsset */
                _ => 32, /* unrecovered default arm at 0x988900 */
            });
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(27);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v10 = ((if (((l.v8 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v8 = (1_i64 as i8);
            return Some(if (!((l.v10 as i64) != 0_i64)) { 22 } else { 24 });
        }
        22 => {
            return Some(49);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(41);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if (((l.v5.wrapping_add((l.v7.wrapping_sub(1_i64)))) | 32_i64) != 101_i64) { 28 } else { 30 });
        }
        28 => {
            return Some(49);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(41);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(34);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if ((l.v9 as i64) != 69_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(45);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v10 = ((if (((l.v8 as i64) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v8 = (1_i64 as i8);
            return Some(if (!((l.v10 as i64) != 0_i64)) { 38 } else { 40 });
        }
        38 => {
            return Some(45);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x988900 | source=crates/kr-assets/src/loaders/obj.rs:319 | blocks=40..62
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_988900_part1(l: &mut Locals988900, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_359530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(if (l.v3 == 0_i64) { 42 } else { 44 });
        }
        42 => {
            l.v7 = l.v3;
            return Some(49);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(13);
        }
        45 => {
            return Some(if ((l.v9 as i64) < -64_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_1726a0(&[l.v5, l.v3, 0_i64, l.v7, 0_i64, (l.v4 as i64)]);
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if true { 51 } else { 60 });
        }
        51 => {
            l.v11 = l.v7;
            l.v12 = sub_359530(&[l.v5, l.v7]);
            return Some(if ((l.v12 & 1_i64) == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(60);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(if (l.v11 == 1_i64) { 55 } else { 57 });
        }
        55 => {
            l._ret = (2143289344_i64 as i128);
            return None;
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v7 = (l.v11.wrapping_sub(1_i64));
            return Some(if ((l.v5.wrapping_add((l.v11.wrapping_sub(1_i64)))) <= -65_i64) { 58 } else { 59 });
        }
        58 => {
            let _ = sub_1726a0(&[l.v5, l.v11, 0_i64, l.v7, 0_i64, (l.v13 as i64)]);
            return Some(59);
        }
        59 => {
            return Some(50);
        }
        60 => {
            l._ret = (_mm_cvtsi32_si128(&[(((l.v12 as u64) >> 32) as i64)]) as i128);
            return None;
        }
        61 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x988900 | size=304B | source=crates/kr-assets/src/loaders/obj.rs:319
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_988900(mut a1: i64, mut a2: i64) -> i128 {
    let mut l = Locals988900 {
        a1,
        a2,
        v10: false,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0.0_f64,
        v2: 0_i64,
        v3: 0_i64,
        v4: 0.0_f64,
        v5: 0_i64,
        v6: 0_i32,
        v7: 0_i64,
        v8: 0_i8,
        v9: 0_i32,
        _ret: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_988900_part0(&mut l, _pc),
            1 => sub_988900_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
