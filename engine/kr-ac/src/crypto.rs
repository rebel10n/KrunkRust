//! SHA-384, HMAC-SHA384, and report stream encryption reconstructed from
//! `kr_ac_bg-1fc1502df31a.wasm`.

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine as _;

/// 48-byte repeating XOR key embedded at `0x100c1c` in `kr_ac_bg.wasm`.
pub const BLOB_XOR_KEY: [u8; 48] = [
    0xa6, 0x2c, 0xc4, 0x22, 0x28, 0xd4, 0x38, 0x9c, 0xb7, 0x09, 0x16, 0x43, 0x54, 0xcf, 0x9c, 0x22,
    0x12, 0x7b, 0xfb, 0x1d, 0xa6, 0xec, 0xbd, 0x6a, 0xb0, 0xcf, 0xb3, 0x6a, 0x25, 0x40, 0x90, 0x7b,
    0xe7, 0xa9, 0xc4, 0x5f, 0xda, 0xf3, 0x1e, 0x48, 0x65, 0xf3, 0xe5, 0x43, 0x8e, 0xf9, 0x8b, 0xaa,
];

/// 64-byte HMAC-SHA384 key decoded from `0x100cd2..0x100d12` in `kr_ac_bg.wasm`.
pub const REPORT_HMAC_KEY: &[u8; 64] =
    b"OA29LYTbb5QxHxwCHR262u2aNhAVNcFjzRNRSWGu0kArgsvhbccljgN51M2hqvKW";

/// XOR-deobfuscate a byte slice with `BLOB_XOR_KEY` (same transform for encode/decode).
pub fn xor_blob(data: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, &b)| b ^ BLOB_XOR_KEY[i % BLOB_XOR_KEY.len()])
        .collect()
}

// ---------------------------------------------------------------------------
// FIPS 180-4 SHA-384
// ---------------------------------------------------------------------------

const SHA384_IV: [u64; 8] = [
    0xcbbb_9d5d_c105_9ed8,
    0x629a_292a_367c_d507,
    0x9159_015a_3070_dd17,
    0x152f_ecd8_f70e_5939,
    0x6733_2667_ffc0_0b31,
    0x8eb4_4a87_6858_1511,
    0xdb0c_2e0d_64f9_8fa7,
    0x47b5_481d_befa_4fa4,
];

const SHA512_K: [u64; 80] = [
    0x428a_2f98_d728_ae22, 0x7137_4491_23ef_65cd, 0xb5c0_fbcf_ec4d_3b2f, 0xe9b5_dba5_8189_dbbc,
    0x3956_c25b_f348_b538, 0x59f1_11f1_b605_d019, 0x923f_82a4_af19_4f9b, 0xab1c_5ed5_da6d_8118,
    0xd807_aa98_a303_0242, 0x1283_5b01_4570_6fbe, 0x2431_85be_4ee4_b28c, 0x550c_7dc3_d5ff_b4e2,
    0x72be_5d74_f27b_896f, 0x80de_b1fe_3b16_96b1, 0x9bdc_06a7_25c7_1235, 0xc19b_f174_cf69_2694,
    0xe49b_69c1_9ef1_4ad2, 0xefbe_4786_384f_25e3, 0x0fc1_9dc6_8b8c_d5b5, 0x240c_a1cc_77ac_9c65,
    0x2de9_2c6f_592b_0275, 0x4a74_84aa_6ea6_e483, 0x5cb0_a9dc_bd41_fbd4, 0x76f9_88da_8311_53b5,
    0x983e_5152_ee66_dfab, 0xa831_c66d_2db4_3210, 0xb003_27c8_98fb_213f, 0xbf59_7fc7_beef_0ee4,
    0xc6e0_0bf3_3da8_8fc2, 0xd5a7_9147_930a_a725, 0x06ca_6351_e003_826f, 0x1429_2967_0a0e_6e70,
    0x27b7_0a85_46d2_2ffc, 0x2e1b_2138_5c26_c926, 0x4d2c_6dfc_5ac4_2aed, 0x5338_0d13_9d95_b3df,
    0x650a_7354_8baf_63de, 0x766a_0abb_3c77_b2a8, 0x81c2_c92e_47ed_aee6, 0x9272_2c85_1482_353b,
    0xa2bf_e8a1_4cf1_0364, 0xa81a_664b_bc42_3001, 0xc24b_8b70_d0f8_9791, 0xc76c_51a3_0654_be30,
    0xd192_e819_d6ef_5218, 0xd699_0624_5565_a910, 0xf40e_3585_5771_202a, 0x106a_a070_32bb_d1b8,
    0x19a4_c116_b8d2_d0c8, 0x1e37_6c08_5141_ab53, 0x2748_774c_df8e_eb99, 0x34b0_bcb5_e19b_48a8,
    0x391c_0cb3_c5c9_5a63, 0x4ed8_aa4a_e341_8acb, 0x5b9c_ca4f_7763_e373, 0x682e_6ff3_d6b2_b8a3,
    0x748f_82ee_5def_b2fc, 0x78a5_636f_4317_2f60, 0x84c8_7814_a1f0_ab72, 0x8cc7_0208_1a64_39ec,
    0x90be_fffa_2363_1e28, 0xa450_6ceb_de82_bde9, 0xbef9_a3f7_b2c6_7915, 0xc671_78f2_e372_532b,
    0xca27_3ece_ea26_619c, 0xd186_b8c7_21c0_c207, 0xeada_7dd6_cde0_eb1e, 0xf57d_4f7f_ee6e_d178,
    0x06f0_67aa_7217_6fba, 0x0a63_7dc5_a2c8_98a6, 0x113f_9804_bef9_0dae, 0x1b71_0b35_131c_471b,
    0x28db_77f5_2304_7d84, 0x32ca_ab7b_40c7_2493, 0x3c9e_be0a_15c9_bebc, 0x431d_67c4_9c10_0d4c,
    0x4cc5_d4be_cb3e_42b6, 0x597f_299c_fc65_7e2a, 0x5fcb_6fab_3ad6_faec, 0x6c44_198c_4a47_5817,
];

#[derive(Clone)]
struct Sha384 {
    state: [u64; 8],
    buf: [u8; 128],
    buf_len: usize,
    total_len: u128,
}

impl Sha384 {
    fn new() -> Self {
        Self {
            state: SHA384_IV,
            buf: [0u8; 128],
            buf_len: 0,
            total_len: 0,
        }
    }

    fn compress(&mut self, block: &[u8; 128]) {
        let mut w = [0u64; 80];
        for i in 0..16 {
            let off = i * 8;
            w[i] = u64::from_be_bytes([
                block[off],
                block[off + 1],
                block[off + 2],
                block[off + 3],
                block[off + 4],
                block[off + 5],
                block[off + 6],
                block[off + 7],
            ]);
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA512_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_len += data.len() as u128;
        if self.buf_len > 0 {
            let need = 128 - self.buf_len;
            if data.len() < need {
                self.buf[self.buf_len..self.buf_len + data.len()].copy_from_slice(data);
                self.buf_len += data.len();
                return;
            }
            self.buf[self.buf_len..128].copy_from_slice(&data[..need]);
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
            data = &data[need..];
        }
        while data.len() >= 128 {
            let mut block = [0u8; 128];
            block.copy_from_slice(&data[..128]);
            self.compress(&block);
            data = &data[128..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn finalize(mut self) -> [u8; 48] {
        let bit_len = self.total_len * 8;
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;

        if self.buf_len > 112 {
            self.buf[self.buf_len..128].fill(0);
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
        }
        self.buf[self.buf_len..112].fill(0);
        self.buf[112..128].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buf;
        self.compress(&block);

        let mut out = [0u8; 48];
        for i in 0..6 {
            out[i * 8..(i + 1) * 8].copy_from_slice(&self.state[i].to_be_bytes());
        }
        out
    }
}

/// Compute SHA-384 over `data`.
pub fn sha384(data: &[u8]) -> [u8; 48] {
    let mut hasher = Sha384::new();
    hasher.update(data);
    hasher.finalize()
}

/// Compute RFC 2104 HMAC-SHA384 over multiple message chunks (`func 34` in `kr_ac_bg.wasm`).
pub fn hmac_sha384_chunks(key: &[u8], chunks: &[&[u8]]) -> [u8; 48] {
    let mut key_block = [0u8; 128];
    if key.len() > 128 {
        let digest = sha384(key);
        key_block[..48].copy_from_slice(&digest);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; 128];
    let mut opad = [0x5cu8; 128];
    for i in 0..128 {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }

    let mut inner = Sha384::new();
    inner.update(&ipad);
    for chunk in chunks {
        inner.update(chunk);
    }
    let inner_hash = inner.finalize();

    let mut outer = Sha384::new();
    outer.update(&opad);
    outer.update(&inner_hash);
    outer.finalize()
}

/// Encrypt and MAC a JSON detector report exactly as `func 30` in `kr_ac_bg.wasm` does:
///
/// 1. For block counter `k = 0, 1, ...`, derive 48 keystream bytes via
///    `HMAC-SHA384(REPORT_HMAC_KEY, iv_hex.as_bytes() || k.to_string().as_bytes())`.
/// 2. XOR `plaintext_json` with the keystream to obtain `ciphertext`.
/// 3. Compute 48-byte MAC `tag = HMAC-SHA384(REPORT_HMAC_KEY, iv_hex.as_bytes() || ciphertext)`.
/// 4. Base64-encode `iv_hex.as_bytes() || ciphertext || tag`.
pub fn encrypt_report(plaintext_json: &str, iv_hex: &str) -> String {
    let pt = plaintext_json.as_bytes();
    let iv = iv_hex.as_bytes();

    let mut ciphertext = Vec::with_capacity(pt.len());
    let mut block_idx: u32 = 0;
    while ciphertext.len() < pt.len() {
        let counter = block_idx.to_string();
        let ks = hmac_sha384_chunks(REPORT_HMAC_KEY, &[iv, counter.as_bytes()]);
        for &kbyte in &ks {
            if ciphertext.len() >= pt.len() {
                break;
            }
            let pos = ciphertext.len();
            ciphertext.push(pt[pos] ^ kbyte);
        }
        block_idx = block_idx.wrapping_add(1);
    }

    let tag = hmac_sha384_chunks(REPORT_HMAC_KEY, &[iv, &ciphertext]);

    let mut frame = Vec::with_capacity(iv.len() + ciphertext.len() + tag.len());
    frame.extend_from_slice(iv);
    frame.extend_from_slice(&ciphertext);
    frame.extend_from_slice(&tag);
    BASE64_STANDARD.encode(&frame)
}

/// Verify the HMAC-SHA384 tag and decrypt a Base64-encoded detector report produced by
/// `encrypt_report` (assuming standard 32-byte ASCII hex IV).
pub fn decrypt_report(b64: &str) -> Option<String> {
    let frame = BASE64_STANDARD.decode(b64).ok()?;
    if frame.len() < 32 + 48 {
        return None;
    }
    let (iv, rest) = frame.split_at(32);
    let (ciphertext, tag) = rest.split_at(rest.len() - 48);

    let expected_tag = hmac_sha384_chunks(REPORT_HMAC_KEY, &[iv, ciphertext]);
    let mut diff = 0u8;
    for i in 0..48 {
        diff |= tag[i] ^ expected_tag[i];
    }
    if diff != 0 {
        return None;
    }

    let mut plaintext = Vec::with_capacity(ciphertext.len());
    let mut block_idx: u32 = 0;
    while plaintext.len() < ciphertext.len() {
        let counter = block_idx.to_string();
        let ks = hmac_sha384_chunks(REPORT_HMAC_KEY, &[iv, counter.as_bytes()]);
        for &kbyte in &ks {
            if plaintext.len() >= ciphertext.len() {
                break;
            }
            let pos = plaintext.len();
            plaintext.push(ciphertext[pos] ^ kbyte);
        }
        block_idx = block_idx.wrapping_add(1);
    }

    String::from_utf8(plaintext).ok()
}
