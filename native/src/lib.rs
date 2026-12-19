use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;

#[repr(C)]
pub struct JavaVM {
    _private: [u8; 0],
}
#[repr(C)]
pub struct JNIEnv {
    _private: [u8; 0],
}
pub type jclass = *mut c_void;
pub type jobject = *mut c_void;
pub type jstring = *mut c_void;
pub type jmethodID = *mut c_void;

pub type GetStringUtfCharsFn = unsafe extern "system" fn(*mut JNIEnv, jstring, *mut u8) -> *const c_char;

fn part_a() -> [u8; 16] {
    [0x53, 0x61, 0x68, 0x70, 0x6f, 0x65, 0x2d, 0x32, 0x30, 0x32, 0x36, 0x2d, 0x50, 0x61, 0x6e, 0x65]
}
fn part_b() -> [u8; 16] {
    [0x6c, 0x2d, 0x4b, 0x65, 0x79, 0x2d, 0x71, 0x5a, 0x78, 0x39, 0x2d, 0x4d, 0x70, 0x38, 0x77, 0x72]
}

fn derive_key() -> [u8; 32] {
    let a = part_a();
    let b = part_b();
    let mut k = [0u8; 32];
    for i in 0..16 {
        k[i] = a[i] ^ b[i] ^ ((i as u8).wrapping_mul(7).wrapping_add(13));
        k[i + 16] = b[i] ^ a[(i + 5) % 16] ^ (255u8.wrapping_sub((i as u8).wrapping_mul(3)));
    }
    k
}

// --- AES-256-GCM decrypt di Rust murni (tanpa crate eksternal) ---
// Implementasi ringkas: key expansion AES + GCM GHASH.
const SBOX: [u8; 256] = [
    0x63,0x7c,0x77,0x7b,0xf2,0x6b,0x6f,0xc5,0x30,0x01,0x67,0x2b,0xfe,0xd7,0xab,0x76,
    0xca,0x82,0xc9,0x7d,0xfa,0x59,0x47,0xf0,0xad,0xd4,0xa2,0xaf,0x9c,0xa4,0x72,0xc0,
    0xb7,0xfd,0x93,0x26,0x36,0x3f,0xf7,0xcc,0x34,0xa5,0xe5,0xf1,0x71,0xd8,0x31,0x15,
    0x04,0xc7,0x23,0xc3,0x18,0x96,0x05,0x9a,0x07,0x12,0x80,0xe2,0xeb,0x27,0xb2,0x75,
    0x09,0x83,0x2c,0x1a,0x1b,0x6e,0x5a,0xa0,0x52,0x3b,0xd6,0xb3,0x29,0xe3,0x2f,0x84,
    0x53,0xd1,0x00,0xed,0x20,0xfc,0xb1,0x5b,0x6a,0xcb,0xbe,0x39,0x4a,0x4c,0x58,0xcf,
    0xd0,0xef,0xaa,0xfb,0x43,0x4d,0x33,0x85,0x45,0xf9,0x02,0x7f,0x50,0x3c,0x9f,0xa8,
    0x51,0xa3,0x40,0x8f,0x92,0x9d,0x38,0xf5,0xbc,0xb6,0xda,0x21,0x10,0xff,0xf3,0xd2,
    0xcd,0x0c,0x13,0xec,0x5f,0x97,0x44,0x17,0xc4,0xa7,0x7e,0x3d,0x64,0x5d,0x19,0x73,
    0x60,0x81,0x4f,0xdc,0x22,0x2a,0x90,0x88,0x46,0xee,0xb8,0x14,0xde,0x5e,0x0b,0xdb,
    0xe0,0x32,0x3a,0x0a,0x49,0x06,0x24,0x5c,0xc2,0xd3,0xac,0x62,0x91,0x95,0xe4,0x79,
    0xe7,0xc8,0x37,0x6d,0x8d,0xd5,0x4e,0xa9,0x6c,0x56,0xf4,0xea,0x65,0x7a,0xae,0x08,
    0xba,0x78,0x25,0x2e,0x1c,0xa6,0xb4,0xc6,0xe8,0xdd,0x74,0x1f,0x4b,0xbd,0x8b,0x8a,
    0x70,0x3e,0xb5,0x66,0x48,0x03,0xf6,0x0e,0x61,0x35,0x57,0xb9,0x86,0xc1,0x1d,0x9e,
    0xe1,0xf8,0x98,0x11,0x69,0xd9,0x8e,0x94,0x9b,0x1e,0x87,0xe9,0xce,0x55,0x28,0xdf,
    0x8c,0xa1,0x89,0x0d,0xbf,0xe6,0x42,0x68,0x41,0x99,0x2d,0x0f,0xb0,0x54,0xbb,0x16,
];
const RCON: [u8; 7] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40];

fn aes_key_expand(key: &[u8; 32]) -> [[u8; 16]; 15] {
    let mut w = [[0u8; 4]; 60];
    for i in 0..8 {
        w[i] = [key[4 * i], key[4 * i + 1], key[4 * i + 2], key[4 * i + 3]];
    }
    for i in 8..60 {
        let mut t = w[i - 1];
        if i % 8 == 0 {
            t = [SBOX[t[1] as usize] ^ RCON[i / 8 - 1], SBOX[t[2] as usize], SBOX[t[3] as usize], SBOX[t[0] as usize]];
        } else if i % 8 == 4 {
            t = [SBOX[t[0] as usize], SBOX[t[1] as usize], SBOX[t[2] as usize], SBOX[t[3] as usize]];
        }
        for j in 0..4 {
            w[i][j] = w[i - 8][j] ^ t[j];
        }
    }
    let mut rk = [[0u8; 16]; 15];
    for r in 0..15 {
        for c in 0..4 {
            for j in 0..4 {
                rk[r][4 * c + j] = w[4 * r + c][j];
            }
        }
    }
    rk
}

fn xtime(x: u8) -> u8 {
    (x << 1) ^ if x & 0x80 != 0 { 0x1b } else { 0x00 }
}
fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 { p ^= a; }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 { a ^= 0x1b; }
        b >>= 1;
    }
    p
}

fn aes_encrypt_block(rk: &[[u8; 16]; 15], input: &[u8; 16]) -> [u8; 16] {
    let mut s = *input;
    // AddRoundKey 0 (state kolom-mayor: s[4*c+r] = input[4*c+r], rk sama)
    for i in 0..16 { s[i] ^= rk[0][i]; }
    for round in 1..14 {
        // SubBytes
        for i in 0..16 { s[i] = SBOX[s[i] as usize]; }
        // ShiftRows
        let mut t = s;
        for r in 0..4 {
            for c in 0..4 {
                t[4 * c + r] = s[4 * ((c + r) % 4) + r];
            }
        }
        s = t;
        // MixColumns
        for c in 0..4 {
            let a0 = s[4 * c]; let a1 = s[4 * c + 1]; let a2 = s[4 * c + 2]; let a3 = s[4 * c + 3];
            s[4 * c]     = gmul(a0, 2) ^ gmul(a1, 3) ^ a2 ^ a3;
            s[4 * c + 1] = a0 ^ gmul(a1, 2) ^ gmul(a2, 3) ^ a3;
            s[4 * c + 2] = a0 ^ a1 ^ gmul(a2, 2) ^ gmul(a3, 3);
            s[4 * c + 3] = gmul(a0, 3) ^ a1 ^ a2 ^ gmul(a3, 2);
        }
        for i in 0..16 { s[i] ^= rk[round][i]; }
    }
    for i in 0..16 { s[i] = SBOX[s[i] as usize]; }
    let mut t = s;
    for r in 0..4 {
        for c in 0..4 {
            t[4 * c + r] = s[4 * ((c + r) % 4) + r];
        }
    }
    s = t;
    for i in 0..16 { s[i] ^= rk[14][i]; }
    s
}

fn ghash_mul(x: &[u8; 16], h: &[u8; 16]) -> [u8; 16] {
    let mut z = [0u8; 16];
    let mut v = *h;
    for i in 0..16 {
        for j in (0..8).rev() {
            if (x[i] >> j) & 1 == 1 {
                for k in 0..16 { z[k] ^= v[k]; }
            }
            let lsb = v[15] & 1;
            // shift v right 1 bit (big-endian bit order)
            let mut carry = 0u8;
            for k in 0..16 {
                let new_carry = v[k] & 1;
                v[k] = (v[k] >> 1) | (carry << 7);
                carry = new_carry;
            }
            if lsb == 1 { v[0] ^= 0xe1; }
        }
    }
    z
}

fn gcm_decrypt(key: &[u8; 32], nonce: &[u8; 12], ct_and_tag: &[u8]) -> Option<Vec<u8>> {
    if ct_and_tag.len() < 16 { return None; }
    let (ct, tag) = ct_and_tag.split_at(ct_and_tag.len() - 16);
    let rk = aes_key_expand(key);
    let zero = [0u8; 16];
    let h = aes_encrypt_block(&rk, &zero);
    // J0 = nonce || 0x00000001
    let mut j0 = [0u8; 16];
    j0[..12].copy_from_slice(nonce);
    j0[15] = 1;
    // GHASH over ct padded + len block (aad empty)
    let mut y = [0u8; 16];
    let mut i = 0;
    while i < ct.len() {
        let take = core::cmp::min(16, ct.len() - i);
        let mut blk = [0u8; 16];
        blk[..take].copy_from_slice(&ct[i..i + take]);
        for k in 0..16 { y[k] ^= blk[k]; }
        y = ghash_mul(&y, &h);
        i += take;
    }
    let mut lenblk = [0u8; 16];
    lenblk[8..16].copy_from_slice(&((ct.len() as u64) * 8).to_be_bytes());
    for k in 0..16 { y[k] ^= lenblk[k]; }
    y = ghash_mul(&y, &h);
    // S = E(K,J0) xor GHASH
    let ej0 = aes_encrypt_block(&rk, &j0);
    let mut s = [0u8; 16];
    for k in 0..16 { s[k] = y[k] ^ ej0[k]; }
    if s != tag[..16] { return None; }
    // CTR decrypt: counter inc32 mulai J0+1
    let mut out = Vec::with_capacity(ct.len());
    let mut ctr = j0;
    let mut idx = 0;
    while idx < ct.len() {
        // inc32 ctr
        let c = u32::from_be_bytes([ctr[12], ctr[13], ctr[14], ctr[15]]).wrapping_add(1);
        ctr[12..16].copy_from_slice(&c.to_be_bytes());
        let ks = aes_encrypt_block(&rk, &ctr);
        let take = core::cmp::min(16, ct.len() - idx);
        for k in 0..take { out.push(ct[idx + k] ^ ks[k]); }
        idx += take;
    }
    Some(out)
}

fn decrypt_blob(enc: &[u8]) -> Option<String> {
    if enc.len() < 31 || &enc[0..3] != b"SP1" { return None; }
    let nonce: [u8; 12] = enc[3..15].try_into().ok()?;
    let key = derive_key();
    let plain = gcm_decrypt(&key, &nonce, &enc[15..])?;
    String::from_utf8(plain).ok()
}

unsafe fn read_asset(env: *mut JNIEnv, activity: jobject, name: &str) -> Option<Vec<u8>> {
    // env->GetObjectClass via vtable offset 31*8 (JNIEnv funcs start at 0, GetObjectClass idx 31)
    let vt = *(env as *const *const usize);
    let get_object_class: unsafe extern "system" fn(*mut JNIEnv, jobject) -> jclass =
        std::mem::transmute(*vt.add(31));
    let cls = get_object_class(env, activity);
    // GetMethodID idx 33
    let get_method_id: unsafe extern "system" fn(*mut JNIEnv, jclass, *const c_char, *const c_char) -> *mut c_void =
        std::mem::transmute(*vt.add(33));
    let get_assets = get_method_id(env, cls, b"getAssets\0".as_ptr() as *const c_char,
        b"()Landroid/content/res/AssetManager;\0".as_ptr() as *const c_char);
    // CallObjectMethod idx 34
    let call_obj: unsafe extern "system" fn(*mut JNIEnv, jobject, *mut c_void) -> jobject =
        std::mem::transmute(*vt.add(34));
    let am = call_obj(env, activity, get_assets);
    let am_cls = get_object_class(env, am);
    let open_id = get_method_id(env, am_cls, b"open\0".as_ptr() as *const c_char,
        b"(Ljava/lang/String;)Ljava/io/InputStream;\0".as_ptr() as *const c_char);
    let jname = {
        let new_string_utf: unsafe extern "system" fn(*mut JNIEnv, *const c_char) -> jstring =
            std::mem::transmute(*vt.add(167));
        let cs = CString::new(name).ok()?;
        new_string_utf(env, cs.as_ptr())
    };
    let call_obj2: unsafe extern "system" fn(*mut JNIEnv, jobject, *mut c_void, jstring) -> jobject =
        std::mem::transmute(*vt.add(34));
    let stream = call_obj2(env, am, open_id, jname);
    // read() loop aman di semua Android API: read([B)I berulang, bukan readAllBytes (API 33+).
    let stream_cls = get_object_class(env, stream);
    let read_id = get_method_id(env, stream_cls, b"read\0".as_ptr() as *const c_char,
        b"([B)I\0".as_ptr() as *const c_char);
    let new_byte_array: unsafe extern "system" fn(*mut JNIEnv, usize) -> jobject =
        std::mem::transmute(*vt.add(176));
    let get_elems2: unsafe extern "system" fn(*mut JNIEnv, jobject, *mut u8) -> *mut i8 =
        std::mem::transmute(*vt.add(184));
    let rel2: unsafe extern "system" fn(*mut JNIEnv, jobject, *mut i8, c_int) =
        std::mem::transmute(*vt.add(192));
    let call_int_id: unsafe extern "system" fn(*mut JNIEnv, jobject, *mut c_void, jobject) -> c_int =
        std::mem::transmute(*vt.add(49));
    let mut out: Vec<u8> = Vec::new();
    loop {
        let buf = new_byte_array(env, 8192);
        let nread = call_int_id(env, stream, read_id, buf);
        if nread <= 0 { break; }
        let p = get_elems2(env, buf, ptr::null_mut());
        if p.is_null() { return None; }
        let chunk = std::slice::from_raw_parts(p as *const u8, nread as usize);
        out.extend_from_slice(chunk);
        rel2(env, buf, p, 0);
    }
    Some(out)
}

include!("gen.rs");

#[repr(C)]
struct JNINativeMethod {
    name: *const c_char,
    signature: *const c_char,
    fn_ptr: *mut c_void,
}

extern "system" fn fn_decrypt(env: *mut JNIEnv, activity: jobject) -> jstring {
    unsafe {
        let vt = *(env as *const *const usize);
        let new_string_utf: unsafe extern "system" fn(*mut JNIEnv, *const c_char) -> jstring =
            std::mem::transmute(*vt.add(167));
        let empty = CString::new("").unwrap();
        let enc = match read_asset(env, activity, "panel.enc") {
            Some(v) => v,
            None => return new_string_utf(env, empty.as_ptr()),
        };
        match decrypt_blob(&enc) {
            Some(html) => match CString::new(html) {
                Ok(cs) => new_string_utf(env, cs.as_ptr()),
                Err(_) => new_string_utf(env, empty.as_ptr()),
            },
            None => new_string_utf(env, empty.as_ptr()),
        }
    }
}

extern "system" fn fn_tracer(_env: *mut JNIEnv, _activity: jobject) -> c_int {
    if let Ok(s) = std::fs::read_to_string("/proc/self/status") {
        for line in s.lines() {
            if let Some(v) = line.strip_prefix("TracerPid:") {
                return if v.trim() == "0" { 0 } else { 1 };
            }
        }
    }
    0
}

#[no_mangle]
pub extern "system" fn JNI_OnLoad(vm: *mut JavaVM, _reserved: *mut c_void) -> c_int {
    const JNI_VERSION_1_6: c_int = 0x0001_0006;
    const JNI_ERR: c_int = -1;
    unsafe {
        let vt_vm = *(vm as *const *const usize);
        // JavaVM.GetEnv idx 3 (3 reserved + urut)
        let get_env: unsafe extern "system" fn(*mut JavaVM, *mut *mut JNIEnv, c_int) -> c_int =
            std::mem::transmute(*vt_vm.add(3));
        let mut env: *mut JNIEnv = ptr::null_mut();
        if get_env(vm, &mut env, JNI_VERSION_1_6) != 0 || env.is_null() {
            return JNI_ERR;
        }
        let vt = *(env as *const *const usize);
        // FindClass idx 6
        let find_class: unsafe extern "system" fn(*mut JNIEnv, *const c_char) -> jclass =
            std::mem::transmute(*vt.add(6));
        let cls = find_class(env, CLASS_PATH.as_ptr() as *const c_char);
        if cls.is_null() {
            return JNI_ERR;
        }
        let methods = [
            JNINativeMethod {
                name: M_DECRYPT.as_ptr() as *const c_char,
                signature: SIG_DECRYPT.as_ptr() as *const c_char,
                fn_ptr: fn_decrypt as *mut c_void,
            },
            JNINativeMethod {
                name: M_TRACER.as_ptr() as *const c_char,
                signature: SIG_TRACER.as_ptr() as *const c_char,
                fn_ptr: fn_tracer as *mut c_void,
            },
        ];
        // RegisterNatives idx 215 (urut 211 + 4 reserved, jni.h resmi)
        let register: unsafe extern "system" fn(*mut JNIEnv, jclass, *const JNINativeMethod, c_int) -> c_int =
            std::mem::transmute(*vt.add(215));
        let rc = register(env, cls, methods.as_ptr(), methods.len() as c_int);
        if rc != 0 {
            return JNI_ERR;
        }
        JNI_VERSION_1_6
    }
}
