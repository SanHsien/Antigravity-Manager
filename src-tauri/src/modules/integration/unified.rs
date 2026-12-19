//! Windows unified session support (upstream #4280, #4315).
use super::{version, Account};

const TARGET: &str = "gemini:antigravity-unified";

fn uses_unified_app_keyring(version: &str) -> bool {
    version::compare_version(version, "2.40.0") != std::cmp::Ordering::Less
}

fn unified_app_payload(raw: &str, account: &crate::models::Account) -> Result<String, String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let raw = raw.trim();
    let encoded = raw.starts_with("go-keyring-base64:");
    let decoded = if let Some(value) = raw.strip_prefix("go-keyring-base64:") {
        let bytes = STANDARD
            .decode(value.trim())
            .map_err(|e| format!("Failed to decode unified credential base64: {}", e))?;
        String::from_utf8(bytes)
            .map_err(|e| format!("Unified credential is not valid UTF-8: {}", e))?
    } else {
        raw.to_owned()
    };
    let mut value: serde_json::Value = serde_json::from_str(&decoded)
        .map_err(|e| format!("Unified credential is not valid JSON: {}", e))?;
    let object = value
        .as_object_mut()
        .ok_or_else(|| "Unified credential is not an object".to_string())?;
    let token = object
        .get_mut("token")
        .and_then(|v| v.as_object_mut())
        .ok_or_else(|| "Unified credential has no token object".to_string())?;
    let raw_expiry = account.token.expiry_timestamp;
    let expiry = if raw_expiry > 10_000_000_000 {
        raw_expiry / 1000
    } else {
        raw_expiry
    };
    let expiry = chrono::DateTime::from_timestamp(expiry, 0)
        .ok_or_else(|| "Invalid token expiry".to_string())?
        .to_rfc3339_opts(chrono::SecondsFormat::Micros, true);
    token.insert(
        "access_token".into(),
        account.token.access_token.clone().into(),
    );
    token.insert(
        "refresh_token".into(),
        account.token.refresh_token.clone().into(),
    );
    token.insert("token_type".into(), "Bearer".into());
    token.insert("expiry".into(), expiry.into());
    token.insert("expires_in".into(), 3599.into());
    object.insert("id_token_email".into(), account.email.clone().into());
    object.insert(
        "id_token".into(),
        serde_json::to_value(&account.token.id_token)
            .map_err(|e| format!("Failed to serialize id_token: {}", e))?,
    );
    let json = serde_json::to_string(&value)
        .map_err(|e| format!("Failed to serialize unified credential: {}", e))?;
    Ok(if encoded {
        format!("go-keyring-base64:{}", STANDARD.encode(json))
    } else {
        json
    })
}

fn sync_with(
    account: &Account,
    required: bool,
    read: impl Fn(&str) -> Result<Option<String>, String>,
    write: impl Fn(&str, &str) -> Result<(), String>,
) -> Result<bool, String> {
    let Some(old) = read(TARGET)? else {
        if required {
            return Err(
                "Unified credential missing. Sign in once in Antigravity Desktop and retry.".into(),
            );
        }
        return Ok(false);
    };
    let updated = unified_app_payload(&old, account)?;
    write(TARGET, &updated)?;
    if read(TARGET)?.as_deref().map(str::trim) != Some(updated.as_str()) {
        return Err("Unified Windows credential verification failed".into());
    }
    Ok(true)
}

pub(super) fn sync(account: &Account, exe: Option<&std::path::Path>) -> Result<bool, String> {
    let marker = dirs::home_dir()
        .is_some_and(|home| home.join(".gemini/antigravity-unified-session").exists());
    let required = marker
        && version::get_antigravity_version_with_path(Some("classic"), exe)
            .map(|v| uses_unified_app_keyring(&v.short_version))
            .unwrap_or(true);
    sync_with(account, required, read, |target, value| {
        write(target, "antigravity-unified", value)
    })
}

use std::os::windows::ffi::OsStrExt;
use std::ptr;

const CRED_TYPE_GENERIC: u32 = 1;
const CRED_PERSIST_LOCAL_MACHINE: u32 = 2;
const ERROR_NOT_FOUND: i32 = 1168;

#[repr(C)]
struct FileTime {
    dw_low_date_time: u32,
    dw_high_date_time: u32,
}

#[repr(C)]
struct CredentialW {
    flags: u32,
    cred_type: u32,
    target_name: *const u16,
    comment: *const u16,
    last_written: FileTime,
    credential_blob_size: u32,
    credential_blob: *const u8,
    persist: u32,
    attribute_count: u32,
    attributes: *const std::ffi::c_void,
    target_alias: *const u16,
    user_name: *const u16,
}

#[link(name = "advapi32")]
extern "system" {
    fn CredReadW(
        target_name: *const u16,
        type_: u32,
        flags: u32,
        credential: *mut *mut CredentialW,
    ) -> i32;
    fn CredWriteW(credential: *const CredentialW, flags: u32) -> i32;
    fn CredFree(buffer: *mut std::ffi::c_void);
}

pub(super) fn read(target: &str) -> Result<Option<String>, String> {
    let target_wide: Vec<u16> = std::ffi::OsStr::new(target)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut cred_ptr: *mut CredentialW = ptr::null_mut();
    let ok = unsafe { CredReadW(target_wide.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred_ptr) };
    if ok == 0 {
        let err = std::io::Error::last_os_error();
        if err.raw_os_error() == Some(ERROR_NOT_FOUND) {
            return Ok(None);
        }
        return Err(format!("Cannot read Windows credential: {}", err));
    }
    if cred_ptr.is_null() {
        return Ok(None);
    }
    let result = unsafe {
        let cred = &*cred_ptr;
        let bytes = if cred.credential_blob.is_null() || cred.credential_blob_size == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(cred.credential_blob, cred.credential_blob_size as usize)
        };
        String::from_utf8(bytes.to_vec())
            .map_err(|e| format!("Windows credential is not valid UTF-8: {}", e))
    };
    unsafe {
        CredFree(cred_ptr as *mut std::ffi::c_void);
    }
    result.map(Some)
}

pub(super) fn write(target: &str, user: &str, value: &str) -> Result<(), String> {
    let user_wide: Vec<u16> = std::ffi::OsStr::new(user)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let target_wide: Vec<u16> = std::ffi::OsStr::new(target)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let secret = value.as_bytes();
    let cred = CredentialW {
        flags: 0,
        cred_type: CRED_TYPE_GENERIC,
        target_name: target_wide.as_ptr(),
        comment: ptr::null(),
        last_written: FileTime {
            dw_low_date_time: 0,
            dw_high_date_time: 0,
        },
        credential_blob_size: secret.len() as u32,
        credential_blob: secret.as_ptr(),
        persist: CRED_PERSIST_LOCAL_MACHINE,
        attribute_count: 0,
        attributes: ptr::null(),
        target_alias: ptr::null(),
        user_name: user_wide.as_ptr(),
    };
    let ok = unsafe { CredWriteW(&cred, 0) };
    if ok == 0 {
        let err = std::io::Error::last_os_error();
        return Err(format!("Cannot update Windows credential: {}", err));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    use std::cell::RefCell;

    fn fixture() -> Account {
        let mut token = crate::models::TokenData::new(
            "new".into(),
            "refresh".into(),
            3599,
            None,
            None,
            None,
            false,
            Some("id".into()),
        );
        token.expiry_timestamp = 1_800_000_000_000;
        Account::new("1".into(), "user@example.invalid".into(), token)
    }

    #[test]
    fn writes_and_verifies_windows_unified_target() {
        for encoded in [false, true] {
            let raw = r#"{"token":{"access_token":"old","scope":"keep"},"client":42}"#;
            let store = RefCell::new(if encoded {
                format!("go-keyring-base64:{}", STANDARD.encode(raw))
            } else {
                raw.to_string()
            });
            assert!(sync_with(
                &fixture(),
                false,
                |target| {
                    assert_eq!(target, "gemini:antigravity-unified");
                    Ok(Some(store.borrow().clone()))
                },
                |target, value| {
                    assert_eq!(target, "gemini:antigravity-unified");
                    store.replace(value.to_owned());
                    Ok(())
                }
            )
            .unwrap());
            let actual = store.into_inner();
            let json = if encoded {
                STANDARD
                    .decode(actual.strip_prefix("go-keyring-base64:").unwrap())
                    .unwrap()
            } else {
                actual.into_bytes()
            };
            let v: serde_json::Value = serde_json::from_slice(&json).unwrap();
            assert_eq!(v["client"], 42);
            assert_eq!(v["token"]["scope"], "keep");
            assert_eq!(v["token"]["access_token"], "new");
            assert_eq!(v["token"]["refresh_token"], "refresh");
            assert_eq!(v["token"]["expiry"], "2027-01-15T08:00:00.000000Z");
            assert_eq!(v["id_token_email"], "user@example.invalid");
            assert_eq!(v["id_token"], "id");
        }
    }

    #[test]
    fn unified_errors_cannot_silently_fall_back() {
        assert!(!uses_unified_app_keyring("2.39.9"));
        assert!(uses_unified_app_keyring("2.40.0"));
        let a = fixture();
        assert!(!sync_with(&a, false, |_| Ok(None), |_, _| panic!()).unwrap());
        assert!(sync_with(&a, true, |_| Ok(None), |_, _| panic!()).is_err());
        assert!(sync_with(&a, true, |_| Ok(Some("{}".into())), |_, _| panic!()).is_err());
        assert!(sync_with(
            &a,
            true,
            |_| Ok(Some(r#"{"token":{}}"#.into())),
            |_, _| Ok(())
        )
        .is_err());
    }
}
