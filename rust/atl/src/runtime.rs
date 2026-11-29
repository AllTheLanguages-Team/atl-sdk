// Memory allocator for the AllTheLanguages Rust SDK: the global allocator and the
// panic handler a freestanding (#![no_std]) WASM build needs.
// Copyright (c) 2026 The ATL Team.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;

/// The mod's heap: size-classed free lists (16 to 2048 bytes) plus a first-fit list for
/// larger blocks, carved from linear memory that grows on demand.
struct Heap {
    classes: [*mut FreeNode; NUM_CLASSES],
    large: *mut FreeNode,
    bump: usize,
    limit: usize,
}

/// Prefix stored before every block: its usable size and a live/free marker.
#[repr(C, align(16))]
struct Header {
    size: u32,
    magic: u32,
}
/// Link stored in a freed block.
struct FreeNode {
    next: *mut FreeNode,
}

const HEADER: usize = core::mem::size_of::<Header>(); // 16: keeps blocks 16-aligned
const HEADER_MAGIC: u32 = 0xA110_C8ED;
const FREE_MAGIC: u32 = 0xF4EE_B10C;
const NUM_CLASSES: usize = 8;
const PAGE: usize = 65536;
const ALIGN: usize = 16;

extern "C" {
    /// The first free byte after the module's static data; the linker defines it.
    static __heap_base: u8;
}

impl Heap {
    /// The size class index for n bytes, or None if it's larger than every class.
    fn class_of(n: usize) -> Option<usize> {
        let mut c = 16;
        for i in 0..NUM_CLASSES {
            if n <= c {
                return Some(i);
            }
            c <<= 1;
        }
        None
    }

    /// Takes a new block from the end of the heap, growing linear memory if needed. Returns
    /// None when memory can't grow.
    unsafe fn carve(&mut self, usable: usize) -> *mut u8 {
        if self.bump == 0 {
            let base = core::ptr::addr_of!(__heap_base) as usize;
            self.bump = (base + ALIGN - 1) & !(ALIGN - 1);
            self.limit = memory_size() * PAGE;
        }
        let total = HEADER + usable;
        if self.bump + total > self.limit {
            let need = self.bump + total - self.limit;
            let pages = need.div_ceil(PAGE);
            if memory_grow(pages) == usize::MAX {
                return core::ptr::null_mut();
            }
            self.limit += pages * PAGE;
        }
        let h = self.bump as *mut Header;
        self.bump += total;
        (*h).size = usable as u32;
        (*h).magic = HEADER_MAGIC;
        h.add(1) as *mut u8
    }

    /// Allocates n bytes (rounded up to 16), reusing a freed block when possible.
    unsafe fn alloc(&mut self, n: usize) -> *mut u8 {
        let n = (n.max(1) + ALIGN - 1) & !(ALIGN - 1);
        if let Some(c) = Self::class_of(n) {
            let node = self.classes[c];
            if !node.is_null() {
                self.classes[c] = (*node).next;
                (*(node as *mut Header).sub(1)).magic = HEADER_MAGIC;
                return node as *mut u8;
            }
            return self.carve(16usize << c);
        }
        let mut link: *mut *mut FreeNode = &mut self.large;
        while !(*link).is_null() {
            let node = *link;
            let h = (node as *mut Header).sub(1);
            if (*h).size as usize >= n {
                *link = (*node).next;
                (*h).magic = HEADER_MAGIC;
                return node as *mut u8;
            }
            link = &mut (*node).next;
        }
        self.carve(n)
    }

    /// Frees a block. Traps the mod on a double free or a foreign pointer.
    unsafe fn release(&mut self, p: *mut u8) {
        if p.is_null() {
            return;
        }
        let h = (p as *mut Header).sub(1);
        if (*h).magic != HEADER_MAGIC {
            crate::sys::abort_str(if (*h).magic == FREE_MAGIC {
                "atl: double free"
            } else {
                "atl: free of a pointer the allocator didn't return"
            });
        }
        (*h).magic = FREE_MAGIC;
        let node = p as *mut FreeNode;
        match Self::class_of((*h).size as usize) {
            Some(c) if (*h).size as usize == 16usize << c => {
                (*node).next = self.classes[c];
                self.classes[c] = node;
            }
            _ => {
                (*node).next = self.large;
                self.large = node;
            }
        }
    }

    /// The usable size of an allocated block.
    unsafe fn usable_size(p: *mut u8) -> usize {
        (*(p as *mut Header).sub(1)).size as usize
    }
}

#[cfg(target_arch = "wasm32")]
fn memory_size() -> usize {
    core::arch::wasm32::memory_size(0)
}
#[cfg(target_arch = "wasm32")]
fn memory_grow(pages: usize) -> usize {
    core::arch::wasm32::memory_grow(0, pages)
}
#[cfg(not(target_arch = "wasm32"))]
fn memory_size() -> usize {
    0
}
#[cfg(not(target_arch = "wasm32"))]
fn memory_grow(_: usize) -> usize {
    usize::MAX
}

/// The single heap instance.
pub struct Allocator(UnsafeCell<Heap>);
// WASM mods are single-threaded.
unsafe impl Sync for Allocator {}

impl Allocator {
    const fn new() -> Self {
        Allocator(UnsafeCell::new(Heap {
            classes: [core::ptr::null_mut(); NUM_CLASSES],
            large: core::ptr::null_mut(),
            bump: 0,
            limit: 0,
        }))
    }
}

unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.align() > ALIGN {
            crate::sys::abort_str("atl: allocations aligned over 16 bytes are not supported");
        }
        (*self.0.get()).alloc(layout.size())
    }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) {
        (*self.0.get()).release(p)
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let old = Heap::usable_size(p);
        if new_size <= old {
            return p;
        }
        let q = self.alloc(Layout::from_size_align_unchecked(new_size, layout.align()));
        if !q.is_null() {
            core::ptr::copy_nonoverlapping(p, q, old.min(layout.size()));
            self.dealloc(p, layout);
        }
        q
    }
}

#[cfg(target_arch = "wasm32")]
#[global_allocator]
static ALLOCATOR: Allocator = Allocator::new();

/// Traps the mod with the panic message and its location.
#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    use alloc::string::String;
    use core::fmt::Write;
    let mut msg = String::from("atl: panic: ");
    let _ = write!(msg, "{}", info.message());
    if let Some(loc) = info.location() {
        let _ = write!(msg, " ({}:{})", loc.file(), loc.line());
    }
    crate::sys::abort_str(&msg)
}
