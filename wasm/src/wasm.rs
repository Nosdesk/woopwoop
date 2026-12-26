//! The exported functions. The caller copies a pack or an address in with
//! `alloc`, and reads the result from `result_ptr` and the returned length.

use crate::to_json;
use std::cell::RefCell;
use woopwoop::Pack;

thread_local! {
    static PACK: RefCell<Option<Pack>> = const { RefCell::new(None) };
    static RESULT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn set(result: String) -> usize {
    let len = result.len();
    RESULT.with(|r| *r.borrow_mut() = result);
    len
}

/// # Safety
/// The caller frees the buffer with `free`, passing the same length, or gives it to `load`.
#[no_mangle]
pub unsafe extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `p` and `len` must come from one call to `alloc`.
#[no_mangle]
pub unsafe extern "C" fn free(p: *mut u8, len: usize) {
    // SAFETY: the caller guarantees this is the buffer `alloc` returned.
    drop(unsafe { Vec::from_raw_parts(p, 0, len) });
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    RESULT.with(|r| r.borrow().as_ptr())
}

/// Opens a pack, taking the buffer over so the pack is only in memory once. Don't
/// `free` it afterwards, even on failure. Returns 0 on success, otherwise the length
/// of a message saying what's wrong.
///
/// # Safety
/// `p` and `len` must come from one call to `alloc`, with every byte written.
#[no_mangle]
pub unsafe extern "C" fn load(p: *mut u8, len: usize) -> usize {
    // SAFETY: the caller guarantees this is a filled buffer from `alloc`.
    let bytes = unsafe { Vec::from_raw_parts(p, len, len) };
    match Pack::from_bytes(bytes) {
        Ok(pack) => {
            PACK.with(|x| *x.borrow_mut() = Some(pack));
            0
        }
        Err(e) => set(e.to_string()),
    }
}

/// Searches for an address in UTF-8. Returns the length of the JSON result, or 0 when
/// no pack is loaded.
///
/// # Safety
/// `p` and `len` must describe a live, filled buffer from `alloc`, or `len` must be zero.
#[no_mangle]
pub unsafe extern "C" fn search(p: *const u8, len: usize) -> usize {
    let text: &[u8] = if len == 0 {
        &[]
    } else {
        // SAFETY: the caller guarantees the buffer is live and initialised.
        unsafe { std::slice::from_raw_parts(p, len) }
    };
    let text = String::from_utf8_lossy(text);
    PACK.with(|pack| {
        pack.borrow()
            .as_ref()
            .map_or(0, |pack| set(to_json(&pack.search(&text))))
    })
}
