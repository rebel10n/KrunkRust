use kr_patch::{
    detect_format, patch_binary, sha256_hex, BinaryFormat, PatchError, PatchMode, PatchOptions,
};

/// Build a valid minimal ELF64 binary in memory containing `payload` in section 1 (.rodata).
fn build_synthetic_elf64(payload: &[u8]) -> Vec<u8> {
    let shoff = 64usize;
    let data_off = shoff + 2 * 64; // 2 section headers: NULL + .rodata
    let mut buf = vec![0u8; data_off + payload.len()];

    // ELF64 header
    buf[0..4].copy_from_slice(b"\x7fELF");
    buf[4] = 2; // ELFCLASS64
    buf[5] = 1; // ELFDATA2LSB
    buf[6] = 1; // EV_CURRENT
    buf[16..18].copy_from_slice(&3u16.to_le_bytes()); // ET_DYN
    buf[18..20].copy_from_slice(&62u16.to_le_bytes()); // EM_X86_64
    buf[40..48].copy_from_slice(&(shoff as u64).to_le_bytes()); // e_shoff
    buf[52..54].copy_from_slice(&64u16.to_le_bytes()); // e_ehsize
    buf[58..60].copy_from_slice(&64u16.to_le_bytes()); // e_shentsize
    buf[60..62].copy_from_slice(&2u16.to_le_bytes()); // e_shnum

    // Section 1 (.rodata): SHT_PROGBITS = 1
    let s1 = shoff + 64;
    buf[s1 + 4..s1 + 8].copy_from_slice(&1u32.to_le_bytes());
    buf[s1 + 24..s1 + 32].copy_from_slice(&(data_off as u64).to_le_bytes());
    buf[s1 + 32..s1 + 40].copy_from_slice(&(payload.len() as u64).to_le_bytes());

    buf[data_off..data_off + payload.len()].copy_from_slice(payload);
    buf
}

/// Build a valid minimal PE32+ binary in memory containing `payload` in `.rdata`.
fn build_synthetic_pe64(payload: &[u8]) -> Vec<u8> {
    let lfanew = 64usize;
    let coff_off = lfanew + 4;
    let opt_off = coff_off + 20;
    let opt_size = 112usize;
    let sec_off = opt_off + opt_size;
    let data_off = sec_off + 40;
    let mut buf = vec![0u8; data_off + payload.len()];

    buf[0..2].copy_from_slice(b"MZ");
    buf[60..64].copy_from_slice(&(lfanew as u32).to_le_bytes());
    buf[lfanew..lfanew + 4].copy_from_slice(b"PE\0\0");

    // COFF header
    buf[coff_off..coff_off + 2].copy_from_slice(&0x8664u16.to_le_bytes()); // AMD64
    buf[coff_off + 2..coff_off + 4].copy_from_slice(&1u16.to_le_bytes()); // 1 section
    buf[coff_off + 16..coff_off + 18].copy_from_slice(&(opt_size as u16).to_le_bytes());

    // Optional header magic PE32+
    buf[opt_off..opt_off + 2].copy_from_slice(&0x020Bu16.to_le_bytes());

    // Section header .rdata
    buf[sec_off..sec_off + 6].copy_from_slice(b".rdata");
    buf[sec_off + 16..sec_off + 20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    buf[sec_off + 20..sec_off + 24].copy_from_slice(&(data_off as u32).to_le_bytes());

    buf[data_off..data_off + payload.len()].copy_from_slice(payload);
    buf
}

/// Build a valid minimal Mach-O 64-bit binary in memory containing `payload` in `__TEXT,__cstring`.
fn build_synthetic_macho64(payload: &[u8]) -> Vec<u8> {
    let cmdsize = 72 + 80; // LC_SEGMENT_64 + 1 section_64
    let data_off = 32 + cmdsize;
    let mut buf = vec![0u8; data_off + payload.len()];

    // Mach-O 64 header
    buf[0..4].copy_from_slice(&0xFEED_FACFu32.to_le_bytes());
    buf[4..8].copy_from_slice(&0x0100_000Cu32.to_le_bytes()); // ARM64
    buf[16..20].copy_from_slice(&1u32.to_le_bytes()); // ncmds
    buf[20..24].copy_from_slice(&(cmdsize as u32).to_le_bytes()); // sizeofcmds

    // LC_SEGMENT_64 (0x19)
    let lc = 32;
    buf[lc..lc + 4].copy_from_slice(&0x19u32.to_le_bytes());
    buf[lc + 4..lc + 8].copy_from_slice(&(cmdsize as u32).to_le_bytes());
    buf[lc + 8..lc + 14].copy_from_slice(b"__TEXT");
    buf[lc + 64..lc + 68].copy_from_slice(&1u32.to_le_bytes()); // nsects

    // section_64 (__cstring)
    let sc = lc + 72;
    buf[sc..sc + 9].copy_from_slice(b"__cstring");
    buf[sc + 16..sc + 22].copy_from_slice(b"__TEXT");
    buf[sc + 40..sc + 48].copy_from_slice(&(payload.len() as u64).to_le_bytes());
    buf[sc + 48..sc + 52].copy_from_slice(&(data_off as u32).to_le_bytes());

    buf[data_off..data_off + payload.len()].copy_from_slice(payload);
    buf
}

#[test]
fn roundtrip_elf_pe_macho_server_and_frontend_patch() {
    let payload =
        b"https://beta.krunker.io/\0https://gamefrontend.beta.krunker.io\0https://matchmaker.krunker.io\0";

    for (mut bin, expected_fmt) in [
        (build_synthetic_elf64(payload), BinaryFormat::Elf64),
        (build_synthetic_pe64(payload), BinaryFormat::PeCoff),
        (build_synthetic_macho64(payload), BinaryFormat::MachO64),
    ] {
        assert_eq!(detect_format(&bin).unwrap(), expected_fmt);
        let before_hash = sha256_hex(&bin);

        // 1. Repoint gamefrontend (36B) -> https://beta.krunk.io/ (22B, fits in-place)
        let mut fe_opts = PatchOptions::new(
            PatchMode::FrontendBase,
            "https://gamefrontend.beta.krunker.io",
            "https://beta.krunk.io/",
        );
        fe_opts.expected_sha256 = Some(before_hash.clone());
        let fe_report = patch_binary(&mut bin, &fe_opts).expect("frontend patch");
        assert_eq!(fe_report.format, expected_fmt);
        assert_eq!(fe_report.sites.len(), 1);
        assert_eq!(fe_report.sha256_before, before_hash);
        assert_ne!(fe_report.sha256_before, fe_report.sha256_after);
        assert!(fe_report.to_json().contains("\"mode\":\"frontend\""));

        // 1b. Repoint default base URL 0x7b0a90 (24B) -> https://beta.krunk.io/ (22B, fits in-place)
        let base_opts = PatchOptions::new(
            PatchMode::FrontendBase,
            "https://beta.krunker.io/",
            "https://beta.krunk.io/",
        );
        let base_report = patch_binary(&mut bin, &base_opts).expect("base url patch");
        assert_eq!(base_report.sites.len(), 1);

        // 2. Repoint matchmaker server URL
        let srv_opts = PatchOptions::new(
            PatchMode::ServerEndpoint,
            "https://matchmaker.krunker.io",
            "https://mm.krunk.io",
        );
        let srv_report = patch_binary(&mut bin, &srv_opts).expect("server patch");
        assert_eq!(srv_report.sites.len(), 1);
        assert!(srv_report.to_json().contains("\"mode\":\"server\""));
    }
}

#[test]
fn safety_exit_codes_no_match_and_refused() {
    let mut bin = build_synthetic_elf64(b"https://krunker.io/\0");

    // Exit code 2: no match
    let err_nomatch = patch_binary(
        &mut bin,
        &PatchOptions::new(PatchMode::Custom, "https://nonexistent.invalid/", "http://a/"),
    )
    .unwrap_err();
    assert!(matches!(err_nomatch, PatchError::NoMatch(_)));
    assert_eq!(err_nomatch.exit_code(), 2);

    // Exit code 3: replacement longer than original
    let err_long = patch_binary(
        &mut bin,
        &PatchOptions::new(
            PatchMode::FrontendBase,
            "https://krunker.io/",
            "https://much-longer-rehost.example.com/",
        ),
    )
    .unwrap_err();
    assert!(matches!(err_long, PatchError::Refused(_)));
    assert_eq!(err_long.exit_code(), 3);

    // Exit code 3: checksum mismatch
    let mut bad_sha = PatchOptions::new(
        PatchMode::FrontendBase,
        "https://krunker.io/",
        "https://a.eli.gift/",
    );
    bad_sha.expected_sha256 = Some("0".repeat(64));
    let err_sha = patch_binary(&mut bin, &bad_sha).unwrap_err();
    assert!(matches!(err_sha, PatchError::Refused(_)));
    assert_eq!(err_sha.exit_code(), 3);
}
