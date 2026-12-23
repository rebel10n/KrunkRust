//! Minimal Mach-O 64-bit parser and structural validator (pure std).

const MH_MAGIC_64: u32 = 0xFEED_FACF;
const MH_CIGAM_64: u32 = 0xCFFA_EDFE;
const LC_SEGMENT_64: u32 = 0x19;

/// Parsed Mach-O 64-bit section file range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachoSection {
    pub segname: String,
    pub sectname: String,
    pub offset: usize,
    pub size: usize,
}

/// Validated Mach-O 64-bit metadata.
#[derive(Debug, Clone)]
pub struct MachoInfo {
    pub cputype: u32,
    pub sections: Vec<MachoSection>,
}

pub fn is_macho64(data: &[u8]) -> bool {
    if data.len() < 32 {
        return false;
    }
    let magic = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    magic == MH_MAGIC_64 || magic == MH_CIGAM_64
}

pub fn parse_macho64(data: &[u8]) -> Result<MachoInfo, String> {
    if data.len() < 32 {
        return Err("truncated Mach-O 64-bit header".into());
    }
    let magic = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let little_endian = match magic {
        MH_MAGIC_64 => true,
        MH_CIGAM_64 => false,
        other => return Err(format!("not a Mach-O 64-bit binary (magic 0x{other:08x})")),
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

    let cputype = read_u32(4);
    let ncmds = read_u32(16) as usize;
    let sizeofcmds = read_u32(20) as usize;
    let cmds_end = 32usize
        .checked_add(sizeofcmds)
        .ok_or_else(|| "Mach-O load commands overflow".to_string())?;
    if cmds_end > data.len() {
        return Err(format!(
            "Mach-O load commands end {cmds_end} exceeds file length {}",
            data.len()
        ));
    }

    let mut sections = Vec::new();
    let mut cursor = 32usize;
    for _ in 0..ncmds {
        if cursor + 8 > cmds_end {
            return Err("truncated Mach-O load command".into());
        }
        let cmd = read_u32(cursor);
        let cmdsize = read_u32(cursor + 4) as usize;
        if cmdsize < 8 || cursor + cmdsize > cmds_end {
            return Err(format!("invalid Mach-O load command size {cmdsize}"));
        }
        if cmd == LC_SEGMENT_64 && cmdsize >= 72 {
            let nsects = read_u32(cursor + 64) as usize;
            let mut sect_off = cursor + 72;
            for _ in 0..nsects {
                if sect_off + 80 > cursor + cmdsize {
                    return Err("truncated Mach-O section_64".into());
                }
                let sectname = cstr16(&data[sect_off..sect_off + 16]);
                let segname = cstr16(&data[sect_off + 16..sect_off + 32]);
                let size = read_u64(sect_off + 40) as usize;
                let offset = read_u32(sect_off + 48) as usize;
                if size > 0 && offset > 0 {
                    let end = offset
                        .checked_add(size)
                        .ok_or_else(|| "Mach-O section range overflow".to_string())?;
                    if end > data.len() {
                        return Err(format!(
                            "Mach-O section '{segname},{sectname}' range {offset}..{end} exceeds file length {}",
                            data.len()
                        ));
                    }
                    sections.push(MachoSection {
                        segname,
                        sectname,
                        offset,
                        size,
                    });
                }
                sect_off += 80;
            }
        }
        cursor += cmdsize;
    }

    Ok(MachoInfo { cputype, sections })
}

fn cstr16(slice: &[u8]) -> String {
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).into_owned()
}
