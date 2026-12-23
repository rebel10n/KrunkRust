//! Minimal PE/COFF (PE32 / PE32+) parser and structural validator (pure std).

/// Parsed PE section file range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeSection {
    pub name: String,
    pub raw_offset: usize,
    pub raw_size: usize,
}

/// Validated PE/COFF metadata.
#[derive(Debug, Clone)]
pub struct PeInfo {
    pub machine: u16,
    pub is_pe64: bool,
    pub sections: Vec<PeSection>,
}

pub fn is_pe(data: &[u8]) -> bool {
    if data.len() < 64 || &data[0..2] != b"MZ" {
        return false;
    }
    let lfanew = u32::from_le_bytes([data[60], data[61], data[62], data[63]]) as usize;
    lfanew + 4 <= data.len() && &data[lfanew..lfanew + 4] == b"PE\0\0"
}

pub fn parse_pe(data: &[u8]) -> Result<PeInfo, String> {
    if !is_pe(data) {
        return Err("not a PE/COFF binary (missing MZ / PE\\0\\0 signature)".into());
    }
    let lfanew = u32::from_le_bytes([data[60], data[61], data[62], data[63]]) as usize;
    let coff_off = lfanew + 4;
    if coff_off + 20 > data.len() {
        return Err("truncated COFF header".into());
    }

    let machine = u16::from_le_bytes([data[coff_off], data[coff_off + 1]]);
    let num_sections = u16::from_le_bytes([data[coff_off + 2], data[coff_off + 3]]) as usize;
    let opt_size = u16::from_le_bytes([data[coff_off + 16], data[coff_off + 17]]) as usize;

    let opt_off = coff_off + 20;
    if opt_off + opt_size > data.len() || opt_size < 2 {
        return Err("truncated PE optional header".into());
    }
    let opt_magic = u16::from_le_bytes([data[opt_off], data[opt_off + 1]]);
    let is_pe64 = match opt_magic {
        0x010B => false,
        0x020B => true,
        other => return Err(format!("unknown PE optional magic 0x{other:04x}")),
    };

    let sec_table_off = opt_off + opt_size;
    let sec_table_end = sec_table_off
        .checked_add(num_sections.saturating_mul(40))
        .ok_or_else(|| "PE section table overflow".to_string())?;
    if sec_table_end > data.len() {
        return Err(format!(
            "PE section table end {sec_table_end} exceeds file length {}",
            data.len()
        ));
    }

    let mut sections = Vec::with_capacity(num_sections);
    for i in 0..num_sections {
        let base = sec_table_off + i * 40;
        let name_raw = &data[base..base + 8];
        let name_end = name_raw.iter().position(|&b| b == 0).unwrap_or(8);
        let name = String::from_utf8_lossy(&name_raw[..name_end]).into_owned();
        let raw_size = u32::from_le_bytes([
            data[base + 16],
            data[base + 17],
            data[base + 18],
            data[base + 19],
        ]) as usize;
        let raw_offset = u32::from_le_bytes([
            data[base + 20],
            data[base + 21],
            data[base + 22],
            data[base + 23],
        ]) as usize;
        if raw_size > 0 {
            let end = raw_offset
                .checked_add(raw_size)
                .ok_or_else(|| "PE section range overflow".to_string())?;
            if end > data.len() {
                return Err(format!(
                    "PE section '{name}' range {raw_offset}..{end} exceeds file length {}",
                    data.len()
                ));
            }
            sections.push(PeSection {
                name,
                raw_offset,
                raw_size,
            });
        }
    }

    Ok(PeInfo {
        machine,
        is_pe64,
        sections,
    })
}
