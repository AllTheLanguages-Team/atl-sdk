// Memory allocator for the AllTheLanguages C++ SDK: malloc/free, operator new/delete
// and the C++ runtime hooks a freestanding WASM build needs.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "base.hpp"

extern "C" {
#include "../../c/atl.h"
}

#if !__has_builtin(__builtin_wasm_memory_size)
extern "C" size_t __builtin_wasm_memory_size(int);
extern "C" size_t __builtin_wasm_memory_grow(int, size_t);
#endif


/// The first free byte after the module's static data; the linker defines it.
extern "C" unsigned char __heap_base;

namespace atl::detail {

/// The mod's heap: size-classed free lists (16 to 2048 bytes) plus a first-fit
/// list for larger blocks, carved from linear memory that grows on demand.
struct Heap {
    /// Prefix stored before every block: its usable size and a live/free marker.
    struct Header {
        uint32_t size;
        uint32_t magic;
    };
    /// Link stored in a freed block.
    struct FreeNode {
        FreeNode *next;
    };

    /// Marker of a live block.
    static constexpr uint32_t HEADER_MAGIC = 0xA110C8EDu;
    /// Marker of a freed block, used to detect double frees.
    static constexpr uint32_t FREE_MAGIC = 0xF4EEB10Cu;
    /// Number of size classes: 16, 32, ... 2048 bytes.
    static constexpr int NUM_CLASSES = 8;
    /// Size of one WASM memory page.
    static constexpr size_t PAGE = 65536;

    FreeNode *classes[NUM_CLASSES] = {};
    FreeNode *large = nullptr;
    uintptr_t bump = 0;
    uintptr_t limit = 0;

    /// The size class index for n bytes, or -1 if it's larger than every class.
    static int classOf(size_t n) {
        size_t c = 16;
        for (int i = 0; i < NUM_CLASSES; i++, c <<= 1)
            if (n <= c) return i;
        return -1;
    }

    /// Takes a new block from the end of the heap, growing linear memory if
    /// needed. Returns nullptr when memory can't grow.
    void *carve(size_t usable) {
        if (!bump) {
            bump = (reinterpret_cast<uintptr_t>(&__heap_base) + 7) & ~uintptr_t(7);
            
            limit = __builtin_wasm_memory_size(0) * PAGE;
        }
        size_t total = sizeof(Header) + usable;
        if (bump + total > limit) {
            size_t need = bump + total - limit;
            size_t pages = (need + PAGE - 1) / PAGE;
            if (__builtin_wasm_memory_grow(0, pages) == static_cast<size_t>(-1)) return nullptr;
            limit += pages * PAGE;
        }
        auto *h = reinterpret_cast<Header *>(bump);
        bump += total;
        h->size = static_cast<uint32_t>(usable);
        h->magic = HEADER_MAGIC;
        return h + 1;
    }

    /// Allocates n bytes (rounded up to 8), reusing a freed block when possible.
    void *alloc(size_t n) {
        if (n == 0) n = 1;
        n = (n + 7) & ~size_t(7);
        int c = classOf(n);
        if (c >= 0) {
            if (FreeNode *node = classes[c]) {
                classes[c] = node->next;
                reinterpret_cast<Header *>(node)[-1].magic = HEADER_MAGIC;
                return node;
            }
            return carve(size_t(16) << c);
        }
        for (FreeNode **link = &large; *link; link = &(*link)->next) {
            Header *h = reinterpret_cast<Header *>(*link) - 1;
            if (h->size >= n) {
                FreeNode *node = *link;
                *link = node->next;
                h->magic = HEADER_MAGIC;
                return node;
            }
        }
        return carve(n);
    }

    /// Frees a block. Aborts the mod on a double free or a foreign pointer.
    void release(void *p) {
        if (!p) return;
        Header *h = static_cast<Header *>(p) - 1;
        if (h->magic != HEADER_MAGIC) {
            atl_abort(h->magic == FREE_MAGIC ? "atl: double free" : "atl: free of a pointer malloc didn't return");
            return;
        }
        h->magic = FREE_MAGIC;
        auto *node = static_cast<FreeNode *>(p);
        int c = classOf(h->size);
        if (c >= 0 && h->size == (uint32_t(16) << c)) {
            node->next = classes[c];
            classes[c] = node;
        } else {
            node->next = large;
            large = node;
        }
    }

    /// The usable size of an allocated block.
    static size_t usableSize(void *p) { return static_cast<Header *>(p)[-1].size; }
};

/// The single heap instance.
inline Heap heap;

} // namespace atl::detail

extern "C" {

/// Standard C allocation functions over the SDK heap. They are weak, so a
/// linked libc can replace them.
__attribute__((weak)) void *malloc(atl::size_t n) { return atl::detail::heap.alloc(n); }
__attribute__((weak)) void free(void *p) { atl::detail::heap.release(p); }
__attribute__((weak)) void *calloc(atl::size_t count, atl::size_t size) {
    atl::size_t n = count * size;
    void *p = malloc(n);
    if (p) memset(p, 0, n);
    return p;
}
__attribute__((weak)) void *realloc(void *p, atl::size_t n) {
    if (!p) return malloc(n);
    atl::size_t old = atl::detail::Heap::usableSize(p);
    if (n <= old) return p;
    void *q = malloc(n);
    if (q) {
        memcpy(q, p, old);
        free(p);
    }
    return q;
}

/// Stubs for the C++ runtime: static destructors never run, a pure virtual
/// call aborts, and function-local statics need no locking (single-threaded).
__attribute__((weak)) void *__dso_handle = nullptr;
__attribute__((weak)) int __cxa_atexit(void (*)(void *), void *, void *) { return 0; }
__attribute__((weak)) void __cxa_pure_virtual() { atl_abort("atl: pure virtual function called"); }
__attribute__((weak)) int __cxa_guard_acquire(int64_t *guard) { return *reinterpret_cast<char *>(guard) == 0; }
__attribute__((weak)) void __cxa_guard_release(int64_t *guard) { *reinterpret_cast<char *>(guard) = 1; }
__attribute__((weak)) void __cxa_guard_abort(int64_t *) {}

} // extern "C"

/// Global operator new/delete over malloc/free; new aborts when out of memory.
__attribute__((weak)) void *operator new(atl::size_t n) {
    void *p = malloc(n);
    if (!p) atl_abort("atl: out of memory");
    return p;
}
__attribute__((weak)) void *operator new[](atl::size_t n) { return operator new(n); }
__attribute__((weak)) void operator delete(void *p) noexcept { free(p); }
__attribute__((weak)) void operator delete[](void *p) noexcept { free(p); }
__attribute__((weak)) void operator delete(void *p, atl::size_t) noexcept { free(p); }
__attribute__((weak)) void operator delete[](void *p, atl::size_t) noexcept { free(p); }
