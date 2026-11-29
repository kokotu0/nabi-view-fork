//! A one-operation, user-selected Files/SAF destination.
use std::{
    path::Path,
    sync::{
        Mutex,
        mpsc::{self, Receiver, Sender},
    },
};
#[derive(Clone, serde::Deserialize)]
pub(crate) struct Folder {
    pub id: String,
    #[serde(default)]
    pub same_source: bool,
    pub token: String,
    pub label: String,
    pub names: Vec<String>,
}
type Selection = Option<Folder>;
static PICKER: Mutex<Option<Sender<Selection>>> = Mutex::new(None);
unsafe extern "C" {
    fn nabi_pick_output_folder(id: *const u8, len: usize, prompt: bool) -> bool;
    fn nabi_store_output_json(data: *const u16, len: i32) -> i32;
}
pub(crate) fn pick(id: &str, prompt: bool) -> Receiver<Selection> {
    let (tx, rx) = mpsc::channel();
    let mut picker = PICKER.lock().unwrap();
    if picker.is_some() {
        let _ = tx.send(None);
        return rx;
    }
    *picker = Some(tx);
    drop(picker);
    if !unsafe { nabi_pick_output_folder(id.as_ptr(), id.len(), prompt) } {
        PICKER.lock().unwrap().take();
    }
    rx
}
#[unsafe(no_mangle)]
extern "C" fn nabi_output_selection(data: *const u16, len: usize) {
    let selection = if data.is_null() {
        None
    } else {
        let json = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(data, len) });
        serde_json::from_str(&json).ok()
    };
    if let Some(tx) = PICKER.lock().unwrap().take() {
        let _ = tx.send(selection);
    }
}
pub(crate) fn store(token: &str, source: &Path, name: &str, mime: &str) -> std::io::Result<()> {
    let json = serde_json::json!([token, source, name, mime])
        .to_string()
        .encode_utf16()
        .collect::<Vec<_>>();
    match unsafe { nabi_store_output_json(json.as_ptr(), json.len() as i32) } {
        0 => Ok(()),
        1 => Err(std::io::ErrorKind::AlreadyExists.into()),
        _ => Err(std::io::Error::other(
            "Could not write to the selected folder",
        )),
    }
}
