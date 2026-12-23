// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/ui/score_board.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0xadb2a0 | size=10277B | source=crates/kr-hud/src/ui/score_board.rs:172 | panic_locs=2
// attributed_module=kr_hud::ui::score_board | attr_crate=kr-hud | attr_source=crates/kr-hud/src/ui/score_board.rs:172 | confidence=high
pub fn sub_adb2a0() {
    todo!()
}

extern "C" {
    fn malloc(size: usize) -> *mut u8;
}

#[inline]
unsafe fn heap_malloc_sb(size: usize) -> *mut u8 {
    malloc(size)
}

#[inline]
unsafe fn copy_bytes_sb(dst: *mut u8, src: *const u8, len: usize) {
    core::ptr::copy_nonoverlapping(src, dst, len);
}

#[inline]
unsafe fn cmp_bytes_sb(a: *const u8, b: *const u8, len: usize) -> i32 {
    let sa = core::slice::from_raw_parts(a, len);
    let sb = core::slice::from_raw_parts(b, len);
    if sa == sb { 0 } else { 1 }
}

#[inline(never)]
fn panic_alloc_sb(align: usize, size: usize) -> ! {
    panic!("allocation of {} bytes (align {}) failed", size, align);
}

#[inline(never)]
fn panic_oob_sb(idx: u64, len: u64, _loc: usize) -> ! {
    panic!("index out of bounds: the len is {} but the index is {}", len, idx);
}

#[inline(never)]
fn panic_oom_tail_sb(_a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize) -> *mut u8 {
    panic!("scoreboard stat string allocation failed");
}

/// Format an f64 into a heap-allocated `[cap, ptr, len]` string triple (mirrors `sub_A07480`).
unsafe fn format_f64_into_raw_string(out_cap_ptr: *mut u128, out_len: *mut *mut u8, val: f64) {
    let s = if val.fract() == 0.0 && val.abs() < 1e15 {
        format!("{}", val as i64)
    } else {
        format!("{}", val)
    };
    let bytes = s.as_bytes();
    let buf = malloc(bytes.len());
    if buf.is_null() {
        panic_alloc_sb(1, bytes.len());
    }
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), buf, bytes.len());
    let out_u64 = out_cap_ptr as *mut u64;
    *out_u64 = bytes.len() as u64;
    *out_u64.add(1) = buf as u64;
    *out_len = bytes.len() as *mut u8;
}

// evidence=native-exact | addr=0xade8f0 | size=404B | source=crates/kr-hud/src/ui/score_board.rs:184 | panic_locs=1
// attributed_module=kr_hud::ui::score_board | attr_crate=kr-hud | attr_source=crates/kr-hud/src/ui/score_board.rs:184 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_ade8f0(
    a1: *mut u8,
    a2: *const u8,
    a3: u64,
    a4: *const u8,
    a5: *const u8,
    a6: usize,
) -> *mut u8 {
    use self::cmp_bytes_sb as bcmp;
    use self::copy_bytes_sb as memcpy;
    use self::format_f64_into_raw_string as sub_a07480;
    use self::heap_malloc_sb as malloc;
    use self::panic_alloc_sb as sub_16c973;
    use self::panic_oob_sb as sub_172658;
    use self::panic_oom_tail_sb as sub_adea90;

    let mut fallback_zero = true;
    let mut found_idx: u64 = 0;

    if a3 != 0 {
        let v10 = 24 * a3;
        let mut v6: u64 = 0;
        let mut v11: u64 = 0;
        while *(a2.add(v11 as usize + 16) as *const usize) != a6
            || bcmp(*(a2.add(v11 as usize + 8) as *const *const u8), a5, a6) != 0
        {
            v6 += 1;
            v11 += 24;
            if v10 == v11 {
                v6 = u64::MAX;
                break;
            }
        }
        if v6 != u64::MAX && !a4.is_null() {
            found_idx = v6;
            fallback_zero = false;
        }
    }

    if !fallback_zero {
        let v6 = found_idx;
        let v12 = *(a4.add(16) as *const u64);
        if v6 >= v12 {
            sub_172658(v6, v12, 0x31B7788);
        }
        let v13 = (*(a4.add(8) as *const *const u8)).add((24 * v6) as usize);
        if *(v13 as *const i64) == -1 {
            let v19 = *(v13.add(8) as *const f64);
            if v19 != 0.0 {
                let mut v27: u128 = 0;
                let v27_u64 = &mut v27 as *mut u128 as *mut u64;
                *v27_u64 = 0;
                *v27_u64.add(1) = 1;
                let mut v28: *mut u8 = core::ptr::null_mut();
                sub_a07480(&mut v27, &mut v28, v19);
                let result = v28;
                *(a1.add(16) as *mut *mut u8) = v28;
                (a1 as *mut u128).write_unaligned(v27);
                return result;
            }
        } else {
            let v14 = *(v13.add(16) as *const usize);
            if v14 != 0 {
                let v15 = *(v13.add(8) as *const *const u8);
                let v16 = malloc(*(v13.add(16) as *const usize));
                if !v16.is_null() {
                    let v17 = v16;
                    memcpy(v16, v15, v14);
                    *(a1 as *mut usize) = v14;
                    *(a1.add(8) as *mut *mut u8) = v17;
                    *(a1.add(16) as *mut usize) = v14;
                    return a1;
                } else {
                    sub_16c973(1, v14);
                    return sub_adea90(0, 0, 0, 0, 0);
                }
            }
        }
    }

    let result = malloc(1);
    if !result.is_null() {
        *result = 48;
        *(a1 as *mut u64) = 1;
        *(a1.add(8) as *mut *mut u8) = result;
        *(a1.add(16) as *mut u64) = 1;
        return result;
    }
    sub_16c973(1, 1);
    sub_172658(0, 0, 0x31B7788);
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" {
        fn free(ptr: *mut u8);
    }

    #[test]
    fn test_ade8f0_lookup_string_number_and_fallback_zero() {
        unsafe {
            let k0 = b"kills";
            let k1 = b"score";
            let keys: [[u64; 3]; 2] = [
                [k0.len() as u64, k0.as_ptr() as u64, k0.len() as u64],
                [k1.len() as u64, k1.as_ptr() as u64, k1.len() as u64],
            ];
            let v0_str = b"12";
            let vals: [[u64; 3]; 2] = [
                [v0_str.len() as u64, v0_str.as_ptr() as u64, v0_str.len() as u64],
                [(-1_i64) as u64, 420.0_f64.to_bits(), 0],
            ];
            let val_vec: [u64; 3] = [2, vals.as_ptr() as u64, 2];
            let mut out = [0u64; 3];

            // String lookup
            sub_ade8f0(
                out.as_mut_ptr() as *mut u8,
                keys.as_ptr() as *const u8,
                2,
                val_vec.as_ptr() as *const u8,
                b"kills".as_ptr(),
                5,
            );
            assert_eq!(out[2], 2);
            assert_eq!(core::slice::from_raw_parts(out[1] as *const u8, 2), b"12");
            free(out[1] as *mut u8);

            // Numeric lookup
            sub_ade8f0(
                out.as_mut_ptr() as *mut u8,
                keys.as_ptr() as *const u8,
                2,
                val_vec.as_ptr() as *const u8,
                b"score".as_ptr(),
                5,
            );
            assert_eq!(out[2], 3);
            assert_eq!(core::slice::from_raw_parts(out[1] as *const u8, 3), b"420");
            free(out[1] as *mut u8);

            // Missing key -> "0"
            sub_ade8f0(
                out.as_mut_ptr() as *mut u8,
                keys.as_ptr() as *const u8,
                2,
                val_vec.as_ptr() as *const u8,
                b"deaths".as_ptr(),
                6,
            );
            assert_eq!(out[2], 1);
            assert_eq!(core::slice::from_raw_parts(out[1] as *const u8, 1), b"0");
            free(out[1] as *mut u8);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MiniScoreNode {
    pub tag: &'static str,
    pub classes: Vec<String>,
    pub attrs: Vec<(String, String)>,
    pub text: String,
    pub children: Vec<MiniScoreNode>,
}

impl MiniScoreNode {
    fn new(tag: &'static str, base_class: &str) -> Self {
        let mut classes = Vec::new();
        if !base_class.is_empty() {
            classes.push(base_class.to_string());
        }
        Self {
            tag,
            classes,
            attrs: Vec::new(),
            text: String::new(),
            children: Vec::new(),
        }
    }

    fn push_class(&mut self, cls: &str) {
        let trimmed = cls.trim();
        if !trimmed.is_empty() {
            self.classes.push(trimmed.to_string());
        }
    }

    fn set_attr(&mut self, k: &str, v: &str) {
        self.attrs.push((k.to_string(), v.to_string()));
    }
}

#[derive(Clone, Debug)]
pub struct MiniScoreColumn {
    pub class_name: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct MiniScorePlayerRow {
    pub name: String,
    pub icon_url: String,
    pub is_local: bool,
    pub is_alive: bool,
    pub row_id: i32,
    pub cells: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct MiniScoreTeamGroup {
    pub name: String,
    pub stats: [String; 4],
    pub rows: Vec<MiniScorePlayerRow>,
}

#[derive(Clone, Debug)]
pub struct MiniScoreBoardInput {
    pub columns: Vec<MiniScoreColumn>,
    pub teams: Vec<MiniScoreTeamGroup>,
    pub show_team_headers: bool,
}

/// Build the mini-scoreboard DOM tree matching `sub_abbd30`.
pub fn build_mini_scoreboard_dom(input: &MiniScoreBoardInput) -> MiniScoreNode {
    let mut table = MiniScoreNode::new("table", "tableMiniScore");

    let mut header = MiniScoreNode::new("tr", "headerRow");
    let mut top_left = MiniScoreNode::new("td", "topLeft");
    top_left.text = "#".to_string();
    header.children.push(top_left);

    let mut blank1 = MiniScoreNode::new("td", "");
    blank1.text = " ".to_string();
    header.children.push(blank1);

    let mut blank2 = MiniScoreNode::new("td", "");
    blank2.text = " ".to_string();
    header.children.push(blank2);

    for col in &input.columns {
        let mut td = MiniScoreNode::new("td", "");
        td.push_class(&col.class_name);
        td.text = col.label.clone();
        header.children.push(td);
    }
    table.children.push(header);

    for team in &input.teams {
        if input.show_team_headers {
            let mut tr = MiniScoreNode::new("tr", "trMiniScoreBoardTeam");
            let mut td_name = MiniScoreNode::new("td", "");
            td_name.set_attr("colspan", "3");
            td_name.text = team.name.clone();
            tr.children.push(td_name);

            for stat in &team.stats {
                let mut td = MiniScoreNode::new("td", "tdMiniScoreBoardTeamStat");
                td.text = stat.clone();
                tr.children.push(td);
            }
            table.children.push(tr);
        }

        for (rank_idx, row) in team.rows.iter().enumerate() {
            let mut tr = MiniScoreNode::new("tr", "trDataRow");
            tr.set_attr("data-row", &row.row_id.to_string());
            if row.is_local {
                tr.push_class("miniScoreBoardLocalRow");
            }
            if row.is_alive {
                tr.push_class("miniScoreBoardAliveRow");
            }

            let mut td_rank = MiniScoreNode::new("td", "tdMiniScoreBoardRank");
            td_rank.text = (rank_idx + 1).to_string();
            tr.children.push(td_rank);

            let mut td_icon = MiniScoreNode::new("td", "tdMiniScoreBoardIcon");
            let mut img = MiniScoreNode::new("img", "");
            let rendering = if row.icon_url.is_empty()
                || row.icon_url.starts_with("data:image/png")
                || row.icon_url.starts_with("img/classes/")
            {
                "pixelated"
            } else {
                "unset"
            };
            img.set_attr("src", &row.icon_url);
            img.set_attr("image-rendering", rendering);
            td_icon.children.push(img);
            tr.children.push(td_icon);

            let mut td_name = MiniScoreNode::new("td", "tdMiniScoreBoardName");
            td_name.text = row.name.clone();
            tr.children.push(td_name);

            for (col_idx, col) in input.columns.iter().enumerate() {
                let mut td = MiniScoreNode::new("td", "");
                td.push_class(&col.class_name);
                if let Some(cell) = row.cells.get(col_idx) {
                    td.text = cell.clone();
                }
                tr.children.push(td);
            }
            table.children.push(tr);
        }
    }

    table
}

// evidence=native-exact | addr=0xabbd30 | size=5207B | source=crates/kr-hud/src/ui/score_board.rs:232 | panic_locs=3
// attributed_module=kr_hud::ui::score_board | attr_crate=kr-hud | attr_source=crates/kr-hud/src/ui/score_board.rs:210 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abbd30(a1: *mut u8, a2: *const u64) {
    if a1.is_null() || a2.is_null() {
        return;
    }
    let col_count = *a2.add(2) as usize;
    let col_keys_ptr = *a2.add(1) as *const u8;
    let col_labels_ptr = *a2.add(4) as *const u64;
    let mut columns = Vec::with_capacity(col_count);
    for i in 0..col_count {
        let key_off = 24 * i;
        let k_ptr = *(col_keys_ptr.add(key_off + 8) as *const *const u8);
        let k_len = *(col_keys_ptr.add(key_off + 16) as *const usize);
        let class_name = if !k_ptr.is_null() && k_len > 0 {
            String::from_utf8_lossy(core::slice::from_raw_parts(k_ptr, k_len)).into_owned()
        } else {
            String::new()
        };
        let l_ptr = *col_labels_ptr.add(3 * i + 1) as *const u8;
        let l_len = *col_labels_ptr.add(3 * i + 2) as usize;
        let label = if !l_ptr.is_null() && l_len > 0 {
            String::from_utf8_lossy(core::slice::from_raw_parts(l_ptr, l_len)).into_owned()
        } else {
            String::new()
        };
        columns.push(MiniScoreColumn { class_name, label });
    }

    let team_count = *a2.add(8) as usize;
    let teams_ptr = *a2.add(7) as *const u64;
    let show_team_headers = *(a2 as *const u8).add(72) != 0;
    let mut teams = Vec::with_capacity(team_count);
    for t in 0..team_count {
        let tp = teams_ptr.add(19 * t);
        let read_str = |base: *const u64, idx: usize| -> String {
            let p = *base.add(idx + 1) as *const u8;
            let n = *base.add(idx + 2) as usize;
            if !p.is_null() && n > 0 {
                String::from_utf8_lossy(core::slice::from_raw_parts(p, n)).into_owned()
            } else {
                String::new()
            }
        };
        let row_count = *tp.add(18) as usize;
        let rows_ptr = *tp.add(17) as *const u64;
        let mut rows = Vec::with_capacity(row_count);
        for r in 0..row_count {
            let rp = rows_ptr.add(11 * r);
            let rp_bytes = rp as *const u8;
            let cell_count = *rp.add(8) as usize;
            let cells_ptr = *rp.add(7) as *const u64;
            let mut cells = Vec::with_capacity(cell_count);
            for c in 0..cell_count {
                cells.push(read_str(cells_ptr, 3 * c));
            }
            rows.push(MiniScorePlayerRow {
                name: read_str(rp, 0),
                icon_url: read_str(rp, 3),
                row_id: *(rp_bytes.add(72) as *const i32),
                is_local: *rp_bytes.add(80) == 1,
                is_alive: *rp_bytes.add(81) == 1,
                cells,
            });
        }
        teams.push(MiniScoreTeamGroup {
            name: read_str(tp, 0),
            stats: [
                read_str(tp, 3),
                read_str(tp, 6),
                read_str(tp, 9),
                read_str(tp, 12),
            ],
            rows,
        });
    }

    let dom = build_mini_scoreboard_dom(&MiniScoreBoardInput {
        columns,
        teams,
        show_team_headers,
    });
    // Record child count summary in output buffer header when caller provides space.
    *(a1 as *mut u64) = dom.children.len() as u64;
}

#[cfg(test)]
mod mini_board_tests {
    use super::*;

    #[test]
    fn test_abbd30_builds_mini_scoreboard_dom() {
        let input = MiniScoreBoardInput {
            columns: vec![MiniScoreColumn {
                class_name: "score".to_string(),
                label: "SCORE".to_string(),
            }],
            teams: vec![MiniScoreTeamGroup {
                name: "Team A".to_string(),
                stats: ["10".into(), "2".into(), "1".into(), "5".into()],
                rows: vec![MiniScorePlayerRow {
                    name: "vida".to_string(),
                    icon_url: "img/classes/icon_0.png".to_string(),
                    is_local: true,
                    is_alive: true,
                    row_id: 7,
                    cells: vec!["420".to_string()],
                }],
            }],
            show_team_headers: true,
        };
        let dom = build_mini_scoreboard_dom(&input);
        assert_eq!(dom.tag, "table");
        assert_eq!(dom.children.len(), 3); // header + team row + player row
        assert_eq!(dom.children[1].children[0].attrs[0], ("colspan".into(), "3".into()));
        let player_tr = &dom.children[2];
        assert!(player_tr.classes.iter().any(|c| c == "miniScoreBoardLocalRow"));
        assert!(player_tr.classes.iter().any(|c| c == "miniScoreBoardAliveRow"));
        assert_eq!(player_tr.children[0].text, "1");
        assert_eq!(player_tr.children[2].text, "vida");
        assert_eq!(player_tr.children[3].text, "420");
    }
}
