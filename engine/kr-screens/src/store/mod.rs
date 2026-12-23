// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-screens/src/store/mod.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod cards;
pub mod common;
pub mod core;
pub mod legacy;
pub mod lottie;
pub mod lucky_draw;
pub mod market;
pub mod new_store;
pub mod reg;
pub mod spin;
pub mod viewer;
pub mod wheel;
pub mod wheels;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xd360e1 | size=1259B | source=crates/kr-screens/src/store/mod.rs:1418
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_d360e1(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: bool = false;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: u64 = 0_u64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i8 = 0_i8;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labd36209,
        Labd361bb2,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = ((v1 as i64) as i128);
                v4 = 0_i64;
                v5 = 0_i64;
                if (v5 == 0_i64) {
                    return 0_i64;
                }
                v6 = (v5.wrapping_add(48_i64));
                v7 = (0_i64 as u64);
                v8 = a4;
                if ((v7 as i64) >= 2_i64) {
                    v11 = (v5.wrapping_add(40_i64));
                    v13 = 0_i64;
                    v14 = 0_i64;
                    v15 = v14;
                    v16 = 0_i64;
                    // __asm_rep_movsb_memcpy((char *)&v17, (char *)(v14 + 8), 336);
                    // memmove(v15, (int64_t *)(v14 + 344), 344 * (int32_t)v7 - 344);
                    v18 = ((v7 as i64).wrapping_sub(1_i64));
                    // *v6 = v18;
                    v19 = v18;
                    while (v16 != 2_i64) {
                        v10 = (v16 as i128);
                        // __asm_rep_movsb_memcpy((char *)&v9, (char *)&v17, 336);
                        // function_ce52ec((int64_t *)&v10, v13);
                        if (0_i64 == 0_i64) {
                            { _block = CfgBlock::Labd361bb2; continue; }
                        }
                        if (0_i64 != 0_i64) {
                            { _block = CfgBlock::Labd361bb2; continue; }
                        }
                        v20 = (0_i64 as u64);
                        v8 = 0_i64;
                        if ((v20 as i64) < 2_i64) {
                            { _block = CfgBlock::Labd36209; continue; }
                        }
                        v14 = 0_i64;
                        v15 = v14;
                        v16 = 0_i64;
                        // __asm_rep_movsb_memcpy((char *)&v17, (char *)(v14 + 8), 336);
                        // memmove(v15, (int64_t *)(v14 + 344), 344 * (int32_t)v20 - 344);
                        v18 = ((v20 as i64).wrapping_sub(1_i64));
                        // *v6 = v18;
                        v19 = v18;
                    }
                    panic!("slice index out of bounds");
                }
                _block = CfgBlock::Labd36209;
                continue;
            }
            CfgBlock::Labd36209 => {
                // *(char *)(v5 + 133) = 1;
                v21 = (v5.wrapping_add(112_i64));
                v22 = 0_i64;
                // *v21 = 0;
                if (0_i64 != 0_i64) {
                    v10 = (0_i64 as i128);
                    // function_f32513(a2, *(int64_t *)(v5 + 8), (int64_t *)&v10);
                }
                if (v22 != 0_i64) {
                    v9 = v22;
                    v10 = (7_i64 as i128);
                    // function_d34d03(a1, (int64_t *)&v10);
                }
                v23 = 2_i64;
                // function_d34d03(a1, &v23);
                v24 = 0_i64;
                v25 = (0_i64 as i8);
                // function_a6eb60(v25 != 0 ? v24 : 0);
                v26 = (0_i64 as i128);
                // __asm_ucomisd(__asm_movsd_92(v4), v26);
                // __asm_ucomisd(v3, v26);
                v27 = v8;
                if ((v25 as i64) == 0_i64) {
                    v27 = v8;
                    if (0_i64 != 0_i64) {
                        v28 = 0_i64;
                        v27 = v8;
                        if (0_i64 != 0_i64) {
                            v29 = 0_i64;
                            v30 = 0_i64;
                            v27 = v30;
                            if (v29 == 0_i64) {
                                // *v28 = 0;
                                // function_d34d03(a1, &v23);
                                v27 = v30;
                            }
                        }
                    }
                }
                v31 = 0_i64;
                v32 = 0_i64;
                v33 = 0_i64;
                // *v32 = v33 + 1;
                v34 = 0_i64;
                // *(int64_t *)v34 = (int64_t)"first_conversion_bundle_popup_seenpremium-accountendDatatmsseasonal event assets failed to loadkr_services::seasonalseasonal_event_tokensgroupIdkr_services::native_authnetworkErrorNetwork Errorkr_services::tournamentclaimedTrophiesRewardsclaim_hof_slot1_1002_100kr_services::progressionadfb_shortcut_last_auto_promptpersistOnStepChangexpkrdaily_kr_gaineddiscord_quest_seenkr_services::chatbotTypeError: Cannot read properties of undefined (reading 'id')discord_quest_rewardkr_services::discordcampaign_notice_ack_successcampaign_notice_failureanimateshowXPProgressionAfterAdinterstitialclaimantIdchannelDataclaim_rewardTypeError: Cannot read properties of null (reading 'channelData')kr_services::referral./img/frvr-ui/nudge-image.pngfacebookInstantrewarded_referee_claimedI just registered. Claim your reward!ctaClaim Rewardsuccessrewarded_referral_refereerewarded_referral_claim_referee_popup";
                // *(int64_t *)(v34 + 8) = 34;
                // function_cea3ff(function_ee5a44(a2 + 840, v33, v34, &g318), v34);
                v35 = 0_i64;
                // function_b56ba0();
                v36 = 0_i64;
                v37 = 0_i64;
                while (v37 == 0_i64) {
                    v37 = 1_i64;
                }
                // g460 = v37 + 1;
                v38 = v36;
                v39 = 0_i64;
                // *v38 = v39 + 1;
                if (0_i64 != 1_i64) {
                    if (v39 < 0_i64) {
                        panic!("slice index out of bounds");
                    }
                    v42 = 0_i64;
                    v43 = 0_i64;
                    v44 = v43;
                    // *v44 = 204;
                    // *(int64_t *)(v43 + 8) = 0;
                    // *(int64_t *)(v43 + 16) = (int64_t)&g429;
                    // *(int64_t *)(v43 + 24) = 0;
                    // *(int64_t *)(v43 + 32) = v36;
                    // *(int64_t *)(v43 + 40) = v37;
                    // *(int32_t *)(v43 + 48) = 0;
                    // *(int64_t *)(v43 + 56) = v35;
                    // *(int64_t *)(v43 + 64) = v34;
                    // *(int64_t *)(v43 + 72) = v31;
                    // *(int64_t *)(v43 + 80) = 34;
                    // *(int64_t *)(v43 + 88) = v33;
                    // *(char *)(v43 + 112) = 0;
                    // *(int64_t *)(v43 + 136) = 0;
                    // __asm_movupd(*(int128_t *)(v43 + 120), __asm_xorpd(v3, v3));
                    // *(int64_t *)(v43 + 152) = v42;
                    // *(int64_t *)(v43 + 160) = v34;
                    v45 = 0_i64;
                    v10 = (v37 as i128);
                    v40 = v44;
                    v41 = v43;
                    if (v45 != 0_i64) {
                        // function_19d4920(v36, v45);
                        v40 = v44;
                        v41 = v43;
                    }
                } else {
                    if (v39 < 0_i64) {
                        panic!("slice index out of bounds");
                    }
                    v46 = 0_i64;
                    v47 = 0_i64;
                    v48 = v47;
                    // *v48 = 204;
                    // *(int64_t *)(v47 + 8) = 0;
                    // *(int64_t *)(v47 + 16) = (int64_t)&g430;
                    // *(int64_t *)(v47 + 24) = 0;
                    // *(int64_t *)(v47 + 32) = v36;
                    // *(int64_t *)(v47 + 40) = v37;
                    // *(int32_t *)(v47 + 48) = 0;
                    // *(int64_t *)(v47 + 56) = v35;
                    // *(int64_t *)(v47 + 64) = v34;
                    // *(int64_t *)(v47 + 72) = v31;
                    // *(int64_t *)(v47 + 80) = 34;
                    // *(int64_t *)(v47 + 88) = v33;
                    // *(char *)(v47 + 112) = 0;
                    // *(int64_t *)(v47 + 136) = 0;
                    // __asm_movupd(*(int128_t *)(v47 + 120), __asm_xorpd(v3, v3));
                    // *(int64_t *)(v47 + 152) = v46;
                    // *(int64_t *)(v47 + 160) = v34;
                    v10 = (v37 as i128);
                    // function_19d2520(v36 + 128, function_15fc719(v36 + 496, v47, v47));
                    v40 = v48;
                    v41 = v47;
                }
                v49 = 0_i64;
                // *v40 = v49 == 204 ? 132 : v49;
                result = 204_i64;
                if (v49 != 204_i64) {
                    result = 0_i64;
                }
                return result;
                _block = CfgBlock::Labd361bb2;
                continue;
            }
            CfgBlock::Labd361bb2 => {
                // *(char *)(v5 + 130) = 0;
                v50 = (v5.wrapping_add(96_i64));
                // function_cd7a40(v50);
                // *(int64_t *)v50 = 0;
                // *(char *)(v5 + 131) = 0;
                // *(int64_t *)(v5 + 16) = 0;
                // *(char *)(v5 + 129) = 0;
                v51 = 0_i64;
                v52 = (v5.wrapping_add(80_i64));
                v53 = 0_i64;
                // *v52 = v51;
                result = v53;
                return result;
                break;
            }
        }
    }
    0_i64
}
