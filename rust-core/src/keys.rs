use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rsa::pkcs8::{DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding};
use rsa::signature::hazmat::{PrehashSigner, PrehashVerifier, RandomizedPrehashSigner};
use rsa::signature::SignatureEncoding;
use rsa::{Oaep, Pkcs1v15Encrypt, RsaPrivateKey, RsaPublicKey};
use rsa::pss::{BlindedSigningKey, VerifyingKey as PssVerifyingKey, Signature as PssSignature};
use rsa::pkcs1v15::{SigningKey as Pkcs1v15SigningKey, VerifyingKey as Pkcs1v15VerifyingKey, Signature as Pkcs1v15Signature};
use sha2::{Digest, Sha256};
use std::ffi::{c_char, CStr, CString};

// ---------------------------------------------------------------------------
// Inner helpers — pure Rust, no FFI
// ---------------------------------------------------------------------------

pub fn generate_keypair_inner(bits: usize) -> Result<(String, String), String> {
    let mut rng = rand_core::OsRng;
    let priv_key = RsaPrivateKey::new(&mut rng, bits).map_err(|e| e.to_string())?;
    let pub_key = RsaPublicKey::from(&priv_key);

    let priv_pem = priv_key
        .to_pkcs8_pem(LineEnding::LF)
        .map_err(|e| e.to_string())?
        .to_string();
    let pub_pem = pub_key
        .to_public_key_pem(LineEnding::LF)
        .map_err(|e| e.to_string())?;

    Ok((pub_pem, priv_pem))
}

pub fn encrypt_inner(pub_pem: &str, plaintext: &[u8], padding: &str) -> Result<String, String> {
    let pub_key = RsaPublicKey::from_public_key_pem(pub_pem).map_err(|e| e.to_string())?;
    let mut rng = rand_core::OsRng;

    let ciphertext = match padding {
        "oaep-sha256" => pub_key
            .encrypt(&mut rng, Oaep::new::<Sha256>(), plaintext)
            .map_err(|e| e.to_string())?,
        "pkcs1v15" => pub_key
            .encrypt(&mut rng, Pkcs1v15Encrypt, plaintext)
            .map_err(|e| e.to_string())?,
        _ => return Err(format!("unknown padding: {padding}")),
    };

    Ok(B64.encode(&ciphertext))
}

pub fn decrypt_inner(priv_pem: &str, ciphertext_b64: &str, padding: &str) -> Result<String, String> {
    let priv_key = RsaPrivateKey::from_pkcs8_pem(priv_pem).map_err(|e| e.to_string())?;
    let ciphertext = B64.decode(ciphertext_b64).map_err(|e| e.to_string())?;

    let plaintext = match padding {
        "oaep-sha256" => priv_key
            .decrypt(Oaep::new::<Sha256>(), &ciphertext)
            .map_err(|e| e.to_string())?,
        "pkcs1v15" => priv_key
            .decrypt(Pkcs1v15Encrypt, &ciphertext)
            .map_err(|e| e.to_string())?,
        _ => return Err(format!("unknown padding: {padding}")),
    };

    String::from_utf8(plaintext).map_err(|e| e.to_string())
}

pub fn sign_inner(priv_pem: &str, message: &[u8], scheme: &str) -> Result<String, String> {
    let priv_key = RsaPrivateKey::from_pkcs8_pem(priv_pem).map_err(|e| e.to_string())?;
    let digest = Sha256::digest(message);

    let signature = match scheme {
        "pkcs1v15-sha256" => {
            let signing_key = Pkcs1v15SigningKey::<Sha256>::new(priv_key);
            let sig: Pkcs1v15Signature = signing_key
                .sign_prehash(&digest)
                .map_err(|e| e.to_string())?;
            sig.to_vec()
        }
        "pss-sha256" => {
            let signing_key = BlindedSigningKey::<Sha256>::new(priv_key);
            let mut rng = rand_core::OsRng;
            let sig: PssSignature = signing_key
                .sign_prehash_with_rng(&mut rng, &digest)
                .map_err(|e: rsa::signature::Error| e.to_string())?;
            sig.to_vec()
        }
        _ => return Err(format!("unknown scheme: {scheme}")),
    };

    Ok(B64.encode(&signature))
}

pub fn verify_inner(pub_pem: &str, message: &[u8], sig_b64: &str, scheme: &str) -> Result<bool, String> {
    let pub_key = RsaPublicKey::from_public_key_pem(pub_pem).map_err(|e| e.to_string())?;
    let sig_bytes = B64.decode(sig_b64).map_err(|e| e.to_string())?;
    let digest = Sha256::digest(message);

    match scheme {
        "pkcs1v15-sha256" => {
            let verifying_key = Pkcs1v15VerifyingKey::<Sha256>::new(pub_key);
            let sig = Pkcs1v15Signature::try_from(sig_bytes.as_slice()).map_err(|e| e.to_string())?;
            match verifying_key.verify_prehash(&digest, &sig) {
                Ok(()) => Ok(true),
                Err(_) => Ok(false),
            }
        }
        "pss-sha256" => {
            let verifying_key = PssVerifyingKey::<Sha256>::new(pub_key);
            let sig = PssSignature::try_from(sig_bytes.as_slice()).map_err(|e| e.to_string())?;
            match verifying_key.verify_prehash(&digest, &sig) {
                Ok(()) => Ok(true),
                Err(_) => Ok(false),
            }
        }
        _ => Err(format!("unknown scheme: {scheme}")),
    }
}

// ---------------------------------------------------------------------------
// Helpers for C-ABI JSON responses
// ---------------------------------------------------------------------------

fn ok_json(value: serde_json::Value) -> *mut c_char {
    let s = serde_json::json!({ "ok": value }).to_string();
    CString::new(s).unwrap().into_raw()
}

fn err_json(msg: &str) -> *mut c_char {
    let s = serde_json::json!({ "err": msg }).to_string();
    CString::new(s).unwrap().into_raw()
}

unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> &'a str {
    CStr::from_ptr(ptr).to_str().unwrap_or("")
}

// ---------------------------------------------------------------------------
// C-ABI exports (iOS)
// ---------------------------------------------------------------------------

/// Free a string returned by any rnrsa_* function.
#[no_mangle]
pub extern "C" fn rnrsa_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe { drop(CString::from_raw(ptr)); }
    }
}

#[no_mangle]
pub extern "C" fn rnrsa_generate_keypair(bits: u32) -> *mut c_char {
    match generate_keypair_inner(bits as usize) {
        Ok((pub_pem, priv_pem)) => ok_json(serde_json::json!({
            "publicKey": pub_pem,
            "privateKey": priv_pem,
        })),
        Err(e) => err_json(&e),
    }
}

#[no_mangle]
pub extern "C" fn rnrsa_encrypt(
    pub_pem: *const c_char,
    plaintext: *const c_char,
    padding: *const c_char,
) -> *mut c_char {
    let (pub_pem, plaintext, padding) = unsafe {
        (cstr_to_str(pub_pem), cstr_to_str(plaintext), cstr_to_str(padding))
    };
    match encrypt_inner(pub_pem, plaintext.as_bytes(), padding) {
        Ok(ct) => ok_json(serde_json::json!(ct)),
        Err(e) => err_json(&e),
    }
}

#[no_mangle]
pub extern "C" fn rnrsa_decrypt(
    priv_pem: *const c_char,
    ciphertext: *const c_char,
    padding: *const c_char,
) -> *mut c_char {
    let (priv_pem, ciphertext, padding) = unsafe {
        (cstr_to_str(priv_pem), cstr_to_str(ciphertext), cstr_to_str(padding))
    };
    match decrypt_inner(priv_pem, ciphertext, padding) {
        Ok(pt) => ok_json(serde_json::json!(pt)),
        Err(e) => err_json(&e),
    }
}

#[no_mangle]
pub extern "C" fn rnrsa_sign(
    priv_pem: *const c_char,
    message: *const c_char,
    scheme: *const c_char,
) -> *mut c_char {
    let (priv_pem, message, scheme) = unsafe {
        (cstr_to_str(priv_pem), cstr_to_str(message), cstr_to_str(scheme))
    };
    match sign_inner(priv_pem, message.as_bytes(), scheme) {
        Ok(sig) => ok_json(serde_json::json!(sig)),
        Err(e) => err_json(&e),
    }
}

#[no_mangle]
pub extern "C" fn rnrsa_verify(
    pub_pem: *const c_char,
    message: *const c_char,
    signature: *const c_char,
    scheme: *const c_char,
) -> *mut c_char {
    let (pub_pem, message, signature, scheme) = unsafe {
        (cstr_to_str(pub_pem), cstr_to_str(message), cstr_to_str(signature), cstr_to_str(scheme))
    };
    match verify_inner(pub_pem, message.as_bytes(), signature, scheme) {
        Ok(valid) => ok_json(serde_json::json!(valid)),
        Err(e) => err_json(&e),
    }
}

// ---------------------------------------------------------------------------
// JNI exports (Android)
// ---------------------------------------------------------------------------

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use jni::objects::{JClass, JString};
    use jni::sys::jint;
    use jni::JNIEnv;

    fn jstring_to_string(env: &mut JNIEnv, s: &JString) -> String {
        env.get_string(s)
            .map(|js| js.into())
            .unwrap_or_default()
    }

    fn result_to_jstring<'a>(env: &mut JNIEnv<'a>, json: serde_json::Value) -> JString<'a> {
        let s = json.to_string();
        env.new_string(&s).unwrap()
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rnrsa_RnRsaModule_nativeGenerateKeypair<'a>(
        mut env: JNIEnv<'a>,
        _class: JClass<'a>,
        bits: jint,
    ) -> JString<'a> {
        let json = match generate_keypair_inner(bits as usize) {
            Ok((pub_pem, priv_pem)) => serde_json::json!({ "ok": { "publicKey": pub_pem, "privateKey": priv_pem } }),
            Err(e) => serde_json::json!({ "err": e }),
        };
        result_to_jstring(&mut env, json)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rnrsa_RnRsaModule_nativeEncrypt<'a>(
        mut env: JNIEnv<'a>,
        _class: JClass<'a>,
        pub_pem: JString<'a>,
        plaintext: JString<'a>,
        padding: JString<'a>,
    ) -> JString<'a> {
        let pub_pem = jstring_to_string(&mut env, &pub_pem);
        let plaintext = jstring_to_string(&mut env, &plaintext);
        let padding = jstring_to_string(&mut env, &padding);
        let json = match encrypt_inner(&pub_pem, plaintext.as_bytes(), &padding) {
            Ok(ct) => serde_json::json!({ "ok": ct }),
            Err(e) => serde_json::json!({ "err": e }),
        };
        result_to_jstring(&mut env, json)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rnrsa_RnRsaModule_nativeDecrypt<'a>(
        mut env: JNIEnv<'a>,
        _class: JClass<'a>,
        priv_pem: JString<'a>,
        ciphertext: JString<'a>,
        padding: JString<'a>,
    ) -> JString<'a> {
        let priv_pem = jstring_to_string(&mut env, &priv_pem);
        let ciphertext = jstring_to_string(&mut env, &ciphertext);
        let padding = jstring_to_string(&mut env, &padding);
        let json = match decrypt_inner(&priv_pem, &ciphertext, &padding) {
            Ok(pt) => serde_json::json!({ "ok": pt }),
            Err(e) => serde_json::json!({ "err": e }),
        };
        result_to_jstring(&mut env, json)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rnrsa_RnRsaModule_nativeSign<'a>(
        mut env: JNIEnv<'a>,
        _class: JClass<'a>,
        priv_pem: JString<'a>,
        message: JString<'a>,
        scheme: JString<'a>,
    ) -> JString<'a> {
        let priv_pem = jstring_to_string(&mut env, &priv_pem);
        let message = jstring_to_string(&mut env, &message);
        let scheme = jstring_to_string(&mut env, &scheme);
        let json = match sign_inner(&priv_pem, message.as_bytes(), &scheme) {
            Ok(sig) => serde_json::json!({ "ok": sig }),
            Err(e) => serde_json::json!({ "err": e }),
        };
        result_to_jstring(&mut env, json)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_rnrsa_RnRsaModule_nativeVerify<'a>(
        mut env: JNIEnv<'a>,
        _class: JClass<'a>,
        pub_pem: JString<'a>,
        message: JString<'a>,
        signature: JString<'a>,
        scheme: JString<'a>,
    ) -> JString<'a> {
        let pub_pem = jstring_to_string(&mut env, &pub_pem);
        let message = jstring_to_string(&mut env, &message);
        let signature = jstring_to_string(&mut env, &signature);
        let scheme = jstring_to_string(&mut env, &scheme);
        let json = match verify_inner(&pub_pem, message.as_bytes(), &signature, &scheme) {
            Ok(valid) => serde_json::json!({ "ok": valid }),
            Err(e) => serde_json::json!({ "err": e }),
        };
        result_to_jstring(&mut env, json)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn test_keypair() -> (String, String) {
        generate_keypair_inner(2048).expect("keygen failed")
    }

    #[test]
    fn test_generate_keypair() {
        let (pub_pem, priv_pem) = test_keypair();
        assert!(pub_pem.starts_with("-----BEGIN PUBLIC KEY-----"));
        assert!(priv_pem.starts_with("-----BEGIN PRIVATE KEY-----"));
    }

    #[test]
    fn test_encrypt_decrypt_oaep() {
        let (pub_pem, priv_pem) = test_keypair();
        let plaintext = "hello RSA OAEP";
        let ct = encrypt_inner(&pub_pem, plaintext.as_bytes(), "oaep-sha256").unwrap();
        let pt = decrypt_inner(&priv_pem, &ct, "oaep-sha256").unwrap();
        assert_eq!(pt, plaintext);
    }

    #[test]
    fn test_encrypt_decrypt_pkcs1v15() {
        let (pub_pem, priv_pem) = test_keypair();
        let plaintext = "hello PKCS1v15";
        let ct = encrypt_inner(&pub_pem, plaintext.as_bytes(), "pkcs1v15").unwrap();
        let pt = decrypt_inner(&priv_pem, &ct, "pkcs1v15").unwrap();
        assert_eq!(pt, plaintext);
    }

    #[test]
    fn test_sign_verify_pkcs1v15() {
        let (pub_pem, priv_pem) = test_keypair();
        let msg = b"sign me pkcs1v15";
        let sig = sign_inner(&priv_pem, msg, "pkcs1v15-sha256").unwrap();
        assert!(verify_inner(&pub_pem, msg, &sig, "pkcs1v15-sha256").unwrap());
        assert!(!verify_inner(&pub_pem, b"tampered", &sig, "pkcs1v15-sha256").unwrap());
    }

    #[test]
    fn test_sign_verify_pss() {
        let (pub_pem, priv_pem) = test_keypair();
        let msg = b"sign me pss";
        let sig = sign_inner(&priv_pem, msg, "pss-sha256").unwrap();
        assert!(verify_inner(&pub_pem, msg, &sig, "pss-sha256").unwrap());
        assert!(!verify_inner(&pub_pem, b"tampered", &sig, "pss-sha256").unwrap());
    }

    #[test]
    fn test_unknown_padding() {
        let (pub_pem, _) = test_keypair();
        assert!(encrypt_inner(&pub_pem, b"x", "unknown").is_err());
    }

    #[test]
    fn test_unknown_scheme() {
        let (_, priv_pem) = test_keypair();
        assert!(sign_inner(&priv_pem, b"x", "unknown").is_err());
    }
}
