//! The page and the game talk through two imports (see `web/app.js`):
//! `symb_state(ptr, len)` hands the page a JSON snapshot; `symb_poll(ptr, cap) -> len` takes the
//! next command the page queued ("chapter:2", "advance", "spend:1"…), or returns 0.

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn symb_state(ptr: *const u8, len: u32);
    fn symb_poll(ptr: *mut u8, cap: u32) -> u32;
}

#[cfg(target_arch = "wasm32")]
pub fn publish(json: &str) {
    // SAFETY: the page copies `len` bytes of UTF-8 out of our memory synchronously.
    unsafe { symb_state(json.as_ptr(), json.len() as u32) }
}

#[cfg(target_arch = "wasm32")]
pub fn poll() -> Option<String> {
    let mut buf = vec![0u8; 256];
    // SAFETY: the page writes at most `cap` bytes into the buffer and returns how many.
    let n = unsafe { symb_poll(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 {
        return None;
    }
    buf.truncate(n.min(256));
    String::from_utf8(buf).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn publish(_json: &str) {}

#[cfg(not(target_arch = "wasm32"))]
pub fn poll() -> Option<String> {
    None
}
