// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-audio/src/binaural.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// evidence=ida-playable | addr=0x9b3d20 | size=1073B | source=crates/kr-audio/src/binaural.rs:172
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub unsafe fn sub_9b3d20(a1: *mut u8, a2: *mut u8, a3: usize) {
    #[inline]
    fn _mm_add_ps(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
    }
    #[inline]
    fn _mm_sub_ps(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
    }
    #[inline]
    fn _mm_mul_ps(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
        [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
    }
    #[inline]
    fn _mm_shuffle_ps(a: [f32; 4], b: [f32; 4], imm: u8) -> [f32; 4] {
        [
            a[(imm & 3) as usize],
            a[((imm >> 2) & 3) as usize],
            b[((imm >> 4) & 3) as usize],
            b[((imm >> 6) & 3) as usize],
        ]
    }
    #[inline]
    fn _mm_unpacklo_ps(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
        [a[0], b[0], a[1], b[1]]
    }
    #[inline]
    unsafe fn _mm_storel_ps(dst: *mut u8, a: [f32; 4]) {
        *(dst as *mut f32) = a[0];
        *(dst.add(4) as *mut f32) = a[1];
    }
    #[inline]
    unsafe fn load_f32_scalar(ptr: *const u8) -> [f32; 4] {
        [*(ptr as *const f32), 0.0, 0.0, 0.0]
    }
    #[inline]
    unsafe fn load_f32_pair(ptr: *const u8) -> [f32; 4] {
        [*(ptr as *const f32), *(ptr.add(4) as *const f32), 0.0, 0.0]
    }
    #[inline]
    unsafe fn load_f32_quad(ptr: *const u8) -> [f32; 4] {
        [
            *(ptr as *const f32),
            *(ptr.add(4) as *const f32),
            *(ptr.add(8) as *const f32),
            *(ptr.add(12) as *const f32),
        ]
    }
    let sub_172658 = |idx: u64, len: u64| -> ! {
        panic!("index out of bounds: the len is {len} but the index is {idx}")
    };
    let sub_1fa2410 = |x: f32| -> f32 { x.floor() };

    // Per-sample ITD smoothing factor (xmmword_1FA6AC0) and unit vector (xmmword_1FA4290).
    const XMMWORD_1FA6AC0: [f32; 4] = [0.005, 0.005, 0.005, 0.005];
    const XMMWORD_1FA4290: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

    if a3 != 0 {
        let mut v3: *mut u8 = a2;
        let v44: *mut u8 = a2.add(8 * a3);
        let mut v4: *mut u8 = *(a1.add(8) as *const *mut u8);
        let mut v5: u64 = *(a1.add(16) as *const u64);
        let v6: u64 = *(a1.add(40) as *const u64);
        let mut v7: *mut u8 = *(a1.add(32) as *const *mut u8);
        let v8: [f32; 4] = load_f32_scalar(a1.add(132));
        let mut v9: [f32; 4] = [f32::from_bits(0x3F800000_u32), 0.0, 0.0, 0.0];
        v9[0] = 1.0 - v8[0];
        let v49: [f32; 4] = load_f32_pair(a1.add(120));
        let v53: [f32; 4] = load_f32_pair(a1.add(64));
        let mut v10: [f32; 4] = load_f32_pair(a1.add(56));
        let mut v11: u64 = *(a1.add(48) as *const u64);
        let v12: [f32; 4] = load_f32_quad(a1.add(88));
        let v13: [f32; 4] = load_f32_quad(a1.add(72));
        let v14: [f32; 4] = load_f32_pair(a1.add(104));
        let mut v15: [f32; 4] = load_f32_pair(a1.add(112));
        let mut v16: [f32; 4] = _mm_unpacklo_ps(_mm_shuffle_ps(v13, v13, 255), v14);
        let mut v17: [f32; 4] = _mm_shuffle_ps(_mm_shuffle_ps(v14, v12, 1), v12, 226);
        let v51: [f32; 4] = _mm_shuffle_ps(v9, v9, 0);
        let v47: [f32; 4] = _mm_shuffle_ps(_mm_shuffle_ps(v12, v13, 1), v13, 226);
        let v52: [f32; 4] = _mm_shuffle_ps(v8, v8, 0);
        let v46: [f32; 4] = _mm_shuffle_ps(_mm_shuffle_ps(v12, v13, 18), v13, 226);
        let v48: [f32; 4] = _mm_shuffle_ps(_mm_shuffle_ps(v12, v13, 35), v13, 226);
        let v50: [f32; 4] = _mm_shuffle_ps(
            load_f32_quad(a1.add(136)),
            load_f32_quad(a1.add(136)),
            0,
        );
        let v43: *mut u8 = v7;
        let mut v45: [f32; 4];

        loop {
            let v18: f32 = (*(v3 as *const f32) + *(v3.add(4) as *const f32)) * 0.5;
            let v19: [f32; 4] = _mm_add_ps(_mm_mul_ps(_mm_sub_ps(v53, v10), XMMWORD_1FA6AC0), v10);
            if v11 >= v5 {
                *(a1.add(56) as *mut u32) = v19[0].to_bits();
                *(a1.add(60) as *mut f32) = _mm_shuffle_ps(v19, v19, 85)[0];
                sub_172658(v11, v5);
            }
            let v55: [f32; 4] = v15;
            let v56: [f32; 4] = v17;
            let v57: [f32; 4] = v16;
            *(v4.add((4 * v11) as usize) as *mut f32) = v18;
            if v11 >= v6 {
                v5 = v6;
                *(a1.add(56) as *mut u32) = v19[0].to_bits();
                *(a1.add(60) as *mut f32) = _mm_shuffle_ps(v19, v19, 85)[0];
                sub_172658(v11, v5);
            }
            let v20: *mut u8 = v4;
            *(v7.add((4 * v11) as usize) as *mut f32) = v18;
            v45 = v19;
            let v54: [f32; 4] = [sub_1fa2410(v45[0]), 0.0, 0.0, 0.0];
            let v22: [f32; 4] = [sub_1fa2410(_mm_shuffle_ps(v45, v45, 85)[0]), 0.0, 0.0, 0.0];
            let mut v23: u64 = (v54[0] as i32 as u32) as u64;
            if v54[0] < 0.0 {
                v23 = 0;
            }
            if v54[0] > 1.8446743e19 {
                v23 = (-1_i64) as u64;
            }
            let v24: u64 = if ((v5 | v23) >> 32) != 0 {
                v23 % v5
            } else {
                ((v23 as u32) % (v5 as u32)) as u64
            };
            let v25: u64 = v5 + v11 - v24;
            v4 = v20;
            v10 = v45;
            let v26: u64 = if ((v5 | v25) >> 32) != 0 {
                v25 % v5
            } else {
                ((v25 as u32) % (v5 as u32)) as u64
            };
            let v27: [f32; 4] = load_f32_scalar(v20.add((4 * v26) as usize));
            let v28: u64 = v5 - 1 + v26;
            let v29: u64 = if ((v5 | v28) >> 32) != 0 {
                v28 % v5
            } else {
                ((v28 as u32) % (v5 as u32)) as u64
            };
            let v30: [f32; 4] = _mm_unpacklo_ps(v54, v22);
            let v31: f32 = _mm_shuffle_ps(v30, v30, 85)[0];
            let mut v32: u64;
            v32 = 0;
            if v31 >= 0.0 {
                v32 = (v31 as i32 as u32) as u64;
            }
            if v31 > 1.8446743e19 {
                v32 = (-1_i64) as u64;
            }
            let v33: [f32; 4] = load_f32_scalar(v20.add((4 * v29) as usize));
            let v34: u64 = if ((v6 | v32) >> 32) != 0 {
                v32 % v6
            } else {
                ((v32 as u32) % (v6 as u32)) as u64
            };
            v7 = v43;
            let v35: u64 = v11 + v6 - v34;
            let v36: u64 = if ((v6 | v35) >> 32) != 0 {
                v35 % v6
            } else {
                ((v35 as u32) % (v6 as u32)) as u64
            };
            let v37: [f32; 4] = load_f32_scalar(v43.add((4 * v36) as usize));
            let v38: u64 = v6 - 1 + v36;
            let v39: u64 = if ((v6 | v38) >> 32) != 0 {
                v38 % v6
            } else {
                ((v38 as u32) % (v6 as u32)) as u64
            };
            let v40: [f32; 4] = _mm_sub_ps(v45, v30);
            v16 = _mm_add_ps(
                _mm_mul_ps(
                    _mm_unpacklo_ps(v33, load_f32_scalar(v43.add((4 * v39) as usize))),
                    v40,
                ),
                _mm_mul_ps(
                    _mm_unpacklo_ps(v27, v37),
                    _mm_sub_ps(XMMWORD_1FA4290, v40),
                ),
            );
            *(a1.add(84) as *mut u32) = v16[0].to_bits();
            v17 = _mm_sub_ps(
                _mm_add_ps(_mm_mul_ps(v47, v16), _mm_mul_ps(v57, v46)),
                _mm_mul_ps(v56, v48),
            );
            *(a1.add(88) as *mut u32) = v17[0].to_bits();
            *(a1.add(104) as *mut u32) = _mm_shuffle_ps(v16, v16, 85)[0].to_bits();
            *(a1.add(108) as *mut u32) = _mm_shuffle_ps(v17, v17, 85)[0].to_bits();
            v15 = _mm_add_ps(_mm_mul_ps(v51, v17), _mm_mul_ps(v55, v52));
            _mm_storel_ps(a1.add(112), v15);
            let v41: u64 = v11 + 1;
            v11 = if ((v5 | v41) >> 32) != 0 {
                v41 % v5
            } else {
                ((v41 as u32) % (v5 as u32)) as u64
            };
            *(a1.add(48) as *mut u64) = v11;
            _mm_storel_ps(v3, _mm_mul_ps(_mm_mul_ps(v15, v50), v49));
            v3 = v3.add(8);
            if v3 == v44 {
                break;
            }
        }
        _mm_storel_ps(a1.add(56), v45);
    }
}

#[cfg(test)]
mod tests_binaural {
    use super::sub_9b3d20;

    #[test]
    fn test_9b3d20_binaural_spatializer_delay_and_filter() {
        let mut delay_l = [0.0f32; 8];
        let mut delay_r = [0.0f32; 8];
        let mut state = [0u8; 160];

        // Delay ring buffers L (+8/+16) and R (+32/+40), write cursor (+48)
        state[8..16].copy_from_slice(&(delay_l.as_mut_ptr() as usize).to_le_bytes());
        state[16..24].copy_from_slice(&(delay_l.len() as u64).to_le_bytes());
        state[32..40].copy_from_slice(&(delay_r.as_mut_ptr() as usize).to_le_bytes());
        state[40..48].copy_from_slice(&(delay_r.len() as u64).to_le_bytes());
        state[48..56].copy_from_slice(&0u64.to_le_bytes());

        // Current & target ITD delays: 0.0 samples L, 1.0 sample R
        state[56..60].copy_from_slice(&0.0f32.to_le_bytes());
        state[60..64].copy_from_slice(&1.0f32.to_le_bytes());
        state[64..68].copy_from_slice(&0.0f32.to_le_bytes());
        state[68..72].copy_from_slice(&1.0f32.to_le_bytes());

        // Identity 1-pole filter: b0_L=1.0 (+72), b1_L=0 (+76), a1_L=0 (+80)
        // b0_R=1.0 (+92), b1_R=0 (+96), a1_R=0 (+100)
        state[72..76].copy_from_slice(&1.0f32.to_le_bytes());
        state[92..96].copy_from_slice(&1.0f32.to_le_bytes());

        // Channel gains (+120/+124) = (1.0, 0.5), smooth (+132) = 0.0, master gain (+136) = 1.0
        state[120..124].copy_from_slice(&1.0f32.to_le_bytes());
        state[124..128].copy_from_slice(&0.5f32.to_le_bytes());
        state[132..136].copy_from_slice(&0.0f32.to_le_bytes());
        state[136..140].copy_from_slice(&1.0f32.to_le_bytes());

        // 2 stereo frames: impulse [1.0, 1.0], then [0.0, 0.0]
        let mut stereo: [f32; 4] = [1.0, 1.0, 0.0, 0.0];
        unsafe {
            sub_9b3d20(state.as_mut_ptr(), stereo.as_mut_ptr() as *mut u8, 2);
        }

        // Frame 0: L has 0-sample delay -> 1.0; R has 1-sample delay -> 0.0
        assert!((stereo[0] - 1.0).abs() < 1e-5);
        assert!(stereo[1].abs() < 1e-5);
        // Frame 1: L has 0.0; R sees delayed impulse * 0.5 gain = 0.5
        assert!(stereo[2].abs() < 1e-5);
        assert!((stereo[3] - 0.5).abs() < 1e-5);
        // Write cursor advanced to 2
        assert_eq!(u64::from_le_bytes(state[48..56].try_into().unwrap()), 2);
    }
}
