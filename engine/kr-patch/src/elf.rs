//! Minimal ELF64 parser and structural validator (pure std).

/// Parsed ELF64 section range inside the binary image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElfSection {
    pub offset: usize,
    pub size: usize,
    pub sh_type: u32,
}

/// Validated ELF64 metadata.
#[derive(Debug, Clone)]
pub struct ElfInfo {
    pub little_endian: bool,
    pub machine: u16,
    pub sections: Vec<ElfSection>,
}

pub fn is_elf(data: &[u8]) -> bool {
    data.len() >= 64 && &data[0..4] == b"\x7fELF"
}

pub fn parse_elf64(data: &[u8]) -> Result<ElfInfo, String> {
    if !is_elf(data) {
        return Err("not an ELF binary (missing \\x7fELF magic)".into());
    }
    if data[4] != 2 {
        return Err(format!("unsupported ELF class {} (expected ELF64 = 2)", data[4]));
    }
    let little_endian = match data[5] {
        1 => true,
        2 => false,
        other => return Err(format!("invalid ELF endianness byte {other}")),
    };

    let read_u16 = |off: usize| -> u16 {
        let b = [data[off], data[off + 1]];
        if little_endian {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        }
    };
    let read_u32 = |off: usize| -> u32 {
        let b = [data[off], data[off + 1], data[off + 2], data[off + 3]];
        if little_endian {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        }
    };
    let read_u64 = |off: usize| -> u64 {
        let b = [
            data[off],
            data[off + 1],
            data[off + 2],
            data[off + 3],
            data[off + 4],
            data[off + 5],
            data[off + 6],
            data[off + 7],
        ];
        if little_endian {
            u64::from_le_bytes(b)
        } else {
            u64::from_be_bytes(b)
        }
    };

    let machine = read_u16(18);
    let e_shoff = read_u64(40) as usize;
    let e_shentsize = read_u16(58) as usize;
    let e_shnum = read_u16(60) as usize;

    let mut sections = Vec::new();
    if e_shoff != 0 && e_shnum != 0 {
        if e_shentsize < 64 {
            return Err(format!("invalid ELF64 section header size {e_shentsize}"));
        }
        let table_end = e_shoff
            .checked_add(e_shentsize.saturating_mul(e_shnum))
            .ok_or_else(|| "ELF64 section table overflow".to_string())?;
        if table_end > data.len() {
            return Err(format!(
                "ELF64 section table end {table_end} exceeds file length {}",
                data.len()
            ));
        }
        for i in 0..e_shnum {
            let base = e_shoff + i * e_shentsize;
            let sh_type = read_u32(base + 4);
            let sh_offset = read_u64(base + 24) as usize;
            let sh_size = read_u64(base + 32) as usize;
            // SHT_NOBITS = 8 has no file bytes
            if sh_type != 8 && sh_size > 0 {
                let end = sh_offset
                    .checked_add(sh_size)
                    .ok_or_else(|| "ELF64 section range overflow".to_string())?;
                if end > data.len() {
                    return Err(format!(
                        "ELF64 section {i} range {sh_offset}..{end} exceeds file length {}",
                        data.len()
                    ));
                }
                sections.push(ElfSection {
                    offset: sh_offset,
                    size: sh_size,
                    sh_type,
                });
            }
        }
    }

    Ok(ElfInfo {
        little_endian,
        machine,
        sections,
    })
}
