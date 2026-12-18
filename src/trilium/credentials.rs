use crate::win::{until_nul, wide};
use sha2::{Digest, Sha256};
use windows::{
    Win32::{Foundation::*, Security::Credentials::*},
    core::{PCWSTR, PWSTR},
};

fn target(server: &str) -> String {
    let digest: String = Sha256::digest(server.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    format!("RustDesktopIcons/Trilium/{digest}")
}

pub struct Secret(pub String);

impl Drop for Secret {
    fn drop(&mut self) {
        unsafe {
            for byte in self.0.as_bytes_mut() {
                std::ptr::write_volatile(byte, 0);
            }
        }
    }
}

pub fn load(server: &str) -> Result<Secret, String> {
    let target = wide(&target(server));
    let mut credential = std::ptr::null_mut();
    unsafe { CredReadW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, None, &mut credential) }
        .map_err(|_| "No ETAPI token in Windows Credential Manager. Use Trilium: connect again.".to_string())?;
    if unsafe { (*credential).CredentialBlobSize == 0 || (*credential).CredentialBlobSize > 2000 || (*credential).CredentialBlob.is_null() }
    {
        unsafe { CredFree(credential.cast()) };
        return Err("Invalid saved ETAPI token. Use Trilium: connect again.".into());
    }
    let bytes = unsafe { std::slice::from_raw_parts((*credential).CredentialBlob, (*credential).CredentialBlobSize as usize) };
    let result = String::from_utf8(bytes.to_vec()).map(Secret).map_err(|_| "Invalid saved ETAPI token.".into());
    unsafe { CredFree(credential.cast()) };
    result
}

fn save(server: &str, token: &Secret) -> Result<(), String> {
    let mut target = wide(&target(server));
    let mut user = wide("ETAPI");
    let value = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target.as_mut_ptr()),
        UserName: PWSTR(user.as_mut_ptr()),
        CredentialBlob: token.0.as_ptr().cast_mut(),
        CredentialBlobSize: token.0.len() as u32,
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    unsafe { CredWriteW(&value, 0) }.map_err(|_| "Could not save ETAPI token in Windows Credential Manager.".into())
}

pub fn ask(owner: HWND, server: &str, initial_id: &str) -> Result<Option<String>, String> {
    let caption = wide("Trilium - connect existing note");
    let message = wide(&format!(
        "Server: {server}\nUser name: Trilium note ID (not your login).\nPassword: ETAPI token from Options > ETAPI.\nThe token is saved in Windows Credential Manager."
    ));
    let target = wide(&target(server));
    let info = CREDUI_INFOW {
        cbSize: size_of::<CREDUI_INFOW>() as u32,
        hwndParent: owner,
        pszCaptionText: PCWSTR(caption.as_ptr()),
        pszMessageText: PCWSTR(message.as_ptr()),
        ..Default::default()
    };
    let mut user = vec![0u16; CREDUI_MAX_USERNAME_LENGTH as usize + 1];
    for (out, c) in user.iter_mut().zip(initial_id.encode_utf16()) {
        *out = c;
    }
    let mut password = vec![0u16; 1024];
    let result = unsafe {
        CredUIPromptForCredentialsW(
            Some(&info),
            PCWSTR(target.as_ptr()),
            None,
            0,
            &mut user,
            &mut password,
            None,
            CREDUI_FLAGS_GENERIC_CREDENTIALS | CREDUI_FLAGS_ALWAYS_SHOW_UI | CREDUI_FLAGS_DO_NOT_PERSIST,
        )
    };
    let token = Secret(String::from_utf16_lossy(until_nul(&password)));
    for c in &mut password {
        unsafe { std::ptr::write_volatile(c, 0) };
    }
    if result == ERROR_CANCELLED {
        return Ok(None);
    }
    if result != ERROR_SUCCESS {
        return Err(format!("Windows credential dialog failed ({}).", result.0));
    }
    let id = String::from_utf16_lossy(until_nul(&user)).trim().to_string();
    if !crate::domain::note::sync::valid_id(&id) {
        return Err("Enter a Trilium note ID, not a URL or login name.".into());
    }
    if token.0.is_empty() || token.0.len() > 2000 || !token.0.bytes().all(|c| c.is_ascii_graphic()) {
        return Err("Enter a valid ETAPI token in the password field.".into());
    }
    save(server, &token)?;
    Ok(Some(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_are_scoped_to_the_server_address() {
        assert_ne!(target("https://one.example.com"), target("https://two.example.com"));
        assert_ne!(target("https://one.example.com"), target("https://one.example.com/trilium"));
    }
}
