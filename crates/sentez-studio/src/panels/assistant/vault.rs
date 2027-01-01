//! Each normalized provider endpoint owns a Windows generic credential.
use super::provider::endpoint;
use windows_sys::Win32::Security::Credentials::*;

fn target(base: &str) -> Option<Vec<u16>> {
    // Credential names are case-insensitive, while provider URL paths need not be.
    let url = endpoint(base)?;
    let mut scope = String::new();
    for byte in url.bytes() {
        use std::fmt::Write;
        write!(&mut scope, "{byte:02x}").ok()?;
    }
    Some(
        format!("sentez:assistant:{scope}")
            .encode_utf16()
            .chain([0])
            .collect(),
    )
}

fn save(name: &mut [u16], key: &str) -> bool {
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return false;
    }
    let Ok(size) = u32::try_from(key.len()) else {
        return false;
    };
    let record = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: name.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        CredentialBlobSize: size,
        CredentialBlob: key.as_ptr().cast_mut(),
        ..Default::default()
    };
    // CredWriteW copies the input blob before returning.
    unsafe { CredWriteW(&record, 0) != 0 }
}

fn load(name: &[u16]) -> Option<String> {
    let mut ptr = std::ptr::null_mut();
    // The credential and its blob are valid until the single CredFree below.
    unsafe {
        if CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut ptr) == 0 || ptr.is_null() {
            return None;
        }
        let record = &*ptr;
        let key = if record.CredentialBlob.is_null() {
            None
        } else {
            let bytes = std::slice::from_raw_parts(
                record.CredentialBlob,
                record.CredentialBlobSize as usize,
            );
            std::str::from_utf8(bytes).ok().map(str::to_owned)
        };
        CredFree(ptr.cast());
        key
    }
}

pub(super) fn recall(base: &str) -> Option<String> {
    load(&target(base)?)
}

pub(super) fn remember(base: &str, key: &str) -> bool {
    target(base).is_some_and(|mut name| save(&mut name, key))
}

pub(super) fn delete(base: &str) -> bool {
    target(base).is_some_and(|name| forget(&name))
}

fn forget(name: &[u16]) -> bool {
    // target() supplies a terminated UTF-16 string.
    unsafe { CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) != 0 }
}

#[test]
fn credential_names_are_bound_to_the_full_endpoint() {
    assert_ne!(
        target("https://example.org/api/a"),
        target("https://example.org/api/b")
    );
    assert_eq!(
        target("https://example.org/v1"),
        target("https://example.org/v1/chat/completions/")
    );
    assert!(target("http://example.org").is_none());
    assert_ne!(
        target("https://example.org/A"),
        target("https://example.org/a")
    );
}

#[test]
fn round_trip_disposable_credential() {
    let mut name = target(&format!("https://example.invalid/{}", fastrand::u64(..))).unwrap();
    if !save(&mut name, "test-token") {
        return;
    } // Headless Windows service accounts may have no vault.
    let value = load(&name);
    assert!(forget(&name));
    assert_eq!(value.as_deref(), Some("test-token"));
    assert!(load(&name).is_none());
}
