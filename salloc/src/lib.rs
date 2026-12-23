#![cfg_attr(not(feature = "link_std_for_wasm"), no_std)]

use core::ffi::c_void;

#[cfg(feature = "link_std_for_wasm")]
use core::ptr::{self, copy_nonoverlapping, write_bytes};
#[cfg(feature = "link_std_for_wasm")]
use libc::{aligned_alloc, free, realloc};

#[cfg(feature = "link_std_for_wasm")]
pub unsafe extern "C" fn aligned_malloc(size: usize, align: usize) -> *mut c_void {
  unsafe { aligned_alloc(align, size) }
}

#[cfg(feature = "link_std_for_wasm")]
pub unsafe extern "C" fn aligned_zalloc(size: usize, align: usize) -> *mut c_void {
  unsafe {
    let p = aligned_malloc(size, align);
    write_bytes(p as *mut u8, 0, size);

    p
  }
}

#[cfg(feature = "link_std_for_wasm")]
pub unsafe extern "C" fn aligned_realloc(
  ptr: *mut c_void,
  size: usize,
  align: usize,
) -> *mut c_void {
  unsafe {
    let reallocd = realloc(ptr, size);
    if reallocd.is_null() {
      return ptr::null_mut();
    }

    let new = aligned_malloc(size, align);
    if new.is_null() {
      free(reallocd);
      return ptr::null_mut();
    }

    copy_nonoverlapping(reallocd as *mut u8 as *const u8, new as *mut u8, size);
    free(reallocd);

    new
  }
}

#[cfg(feature = "link_std_for_wasm")]
pub unsafe extern "C" fn aligned_free(ptr: *mut c_void) {
  unsafe {
    free(ptr);
  }
}

#[cfg(not(feature = "link_std_for_wasm"))]
#[cfg_attr(windows, link(name = "salloc", kind = "raw-dylib"))]
#[cfg_attr(not(windows), link(name = "salloc", kind = "dylib"))]
unsafe extern "C" {
  /// Allocates a pointer using the size, align.
  pub unsafe fn aligned_malloc(size: usize, align: usize) -> *mut c_void;

  /// Zero allocates a pointer using the size, align.
  pub unsafe fn aligned_zalloc(size: usize, align: usize) -> *mut c_void;

  /// Reallocate a previously aligned allocation.
  ///
  /// # Safety
  ///
  /// `ptr` must have been returned by one of `aligned_malloc`, `aligned_zalloc`, or `aligned_realloc` from
  /// this dylib.
  ///
  /// # Behavior
  ///
  /// Refer to MiMalloc documentation for more details
  pub unsafe fn aligned_realloc(ptr: *mut c_void, size: usize, align: usize) -> *mut c_void;

  /// Frees an allocated pointer.
  pub unsafe fn aligned_free(ptr: *mut c_void);
}
