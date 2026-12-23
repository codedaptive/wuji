use std::ffi::{c_char, c_void, CStr};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

mod sys {
    use std::ffi::{c_char, c_ulong, c_void};

    pub(super) const K_CF_NUMBER_SINT64_TYPE: isize = 4;
    pub(super) const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        pub(super) fn CFGetTypeID(cf: *const c_void) -> c_ulong;
        pub(super) fn CFRelease(cf: *const c_void);
        pub(super) static kCFURLVolumeAvailableCapacityForImportantUsageKey: *const c_void;
        pub(super) fn CFURLCreateFromFileSystemRepresentation(
            allocator: *const c_void,
            buffer: *const u8,
            buf_len: isize,
            is_directory: u8,
        ) -> *const c_void;
        pub(super) fn CFURLCopyResourcePropertyForKey(
            url: *const c_void,
            key: *const c_void,
            property_value_type_ref_ptr: *mut *const c_void,
            error: *mut *const c_void,
        ) -> u8;
        pub(super) fn CFNumberGetTypeID() -> c_ulong;
        pub(super) fn CFNumberGetValue(number: *const c_void, the_type: isize, value_ptr: *mut c_void) -> u8;
        pub(super) fn CFErrorCopyDescription(err: *const c_void) -> *const c_void;
        pub(super) fn CFStringGetLength(the_string: *const c_void) -> isize;
        pub(super) fn CFStringGetMaximumSizeForEncoding(length: isize, encoding: u32) -> isize;
        pub(super) fn CFStringGetCString(
            the_string: *const c_void,
            buffer: *mut c_char,
            buffer_size: isize,
            encoding: u32,
        ) -> u8;
    }
}

#[cfg(test)]
#[path = "volume_available_capacity_tests.rs"]
mod volume_available_capacity_tests;

struct Owned(*const c_void);

impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the pointer came from a Create or Copy call, so this file holds one reference to release.
            unsafe { sys::CFRelease(self.0) }
        }
    }
}

pub(crate) fn volume_available_capacity(path: &Path) -> Result<u64, String> {
    let bytes = path.as_os_str().as_bytes();
    let len = isize::try_from(bytes.len()).map_err(|_| "the path is longer than CoreFoundation takes".to_string())?;
    // SAFETY: `bytes` is valid for `len` bytes and outlives the call, which copies them; a null allocator is the
    // default allocator.
    let url = Owned(unsafe {
        sys::CFURLCreateFromFileSystemRepresentation(ptr::null(), bytes.as_ptr(), len, u8::from(path.is_dir()))
    });
    if url.0.is_null() {
        return Err("the system made no URL of the path".to_string());
    }
    capacity_result(capacity_reply(&url))
}

enum CapacityReply {
    Failed(String),
    Missing,
    NotNumber,
    OutOfRange,
    Figure(i64),
}

fn capacity_result(reply: CapacityReply) -> Result<u64, String> {
    match reply {
        CapacityReply::Failed(text) => Err(text),
        CapacityReply::Missing => Err("the system gave no figure".to_string()),
        CapacityReply::NotNumber => Err("the system's figure is not a number".to_string()),
        CapacityReply::OutOfRange => Err("the system's figure does not fit a 64-bit integer".to_string()),
        CapacityReply::Figure(n) => u64::try_from(n).map_err(|_| format!("the system's figure is negative ({n})")),
    }
}

fn capacity_reply(url: &Owned) -> CapacityReply {
    let (mut value, mut error) = (ptr::null(), ptr::null());
    // SAFETY: `url` is a live CFURL; the key is CoreFoundation's own constant; `value` and `error` are valid
    // out-pointers, each written with an object this file then owns or left null.
    let ok = unsafe {
        sys::CFURLCopyResourcePropertyForKey(
            url.0,
            sys::kCFURLVolumeAvailableCapacityForImportantUsageKey,
            &mut value,
            &mut error,
        )
    };
    let (value, error) = (Owned(value), Owned(error));
    if ok == 0 {
        return CapacityReply::Failed(description(&error));
    }
    if value.0.is_null() {
        return CapacityReply::Missing;
    }
    // SAFETY: `value` is a live CoreFoundation object; asking its type ID and CFNumber's only reads.
    if unsafe { sys::CFGetTypeID(value.0) != sys::CFNumberGetTypeID() } {
        return CapacityReply::NotNumber;
    }
    let mut figure: i64 = 0;
    // SAFETY: `value` is a live CFNumber; `figure` is a valid i64 for the SInt64 type asked.
    match unsafe {
        sys::CFNumberGetValue(value.0, sys::K_CF_NUMBER_SINT64_TYPE, ptr::addr_of_mut!(figure).cast::<c_void>())
    } {
        0 => CapacityReply::OutOfRange,
        _ => CapacityReply::Figure(figure),
    }
}

fn description(error: &Owned) -> String {
    if error.0.is_null() {
        return "the system failed and gave no error".to_string();
    }
    // SAFETY: `error` is a live CFError; the description is a new CFString this file owns.
    let text = Owned(unsafe { sys::CFErrorCopyDescription(error.0) });
    if text.0.is_null() {
        return "the system's error has no description".to_string();
    }
    // SAFETY: `text` is a live CFString; both calls only read it.
    let size = unsafe {
        sys::CFStringGetMaximumSizeForEncoding(sys::CFStringGetLength(text.0), sys::K_CF_STRING_ENCODING_UTF8)
    }
    .checked_add(1);
    let Some((size, Ok(room @ 1..))) = size.map(|size| (size, usize::try_from(size))) else {
        return "the system's error description is too long to read".to_string();
    };
    let mut buffer = vec![0u8; room];
    // SAFETY: `buffer` holds exactly `size` writable bytes, room for the UTF-8 text and its NUL; the call writes
    // no more than `size`.
    let copied = unsafe {
        sys::CFStringGetCString(text.0, buffer.as_mut_ptr().cast::<c_char>(), size, sys::K_CF_STRING_ENCODING_UTF8)
    };
    match CStr::from_bytes_until_nul(&buffer) {
        Ok(c) if copied != 0 => c.to_string_lossy().into_owned(),
        _ => "the system's error description could not be read".to_string(),
    }
}
