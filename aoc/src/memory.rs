use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering},
};

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct CountingAllocator;

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            let size = layout.size();
            record_growth(size);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        record_shrink(layout.size());
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let ptr = unsafe { System.realloc(ptr, layout, new_size) };
        let old_size = layout.size();
        if !ptr.is_null() {
            if new_size > old_size {
                let diff = new_size - old_size;
                record_growth(diff);
            } else {
                let diff = old_size - new_size;
                record_shrink(diff);
            }
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            let size = layout.size();
            record_growth(size);
        }
        ptr
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn record_growth(size: usize) {
    let before = CURRENT.fetch_add(size, Ordering::Relaxed);
    PEAK.fetch_max(before + size, Ordering::Relaxed);
}

fn record_shrink(size: usize) {
    CURRENT.fetch_sub(size, Ordering::Relaxed);
}

pub(crate) fn reset_peak() -> usize {
    let current = CURRENT.load(Ordering::Relaxed);
    PEAK.store(current, Ordering::Relaxed);
    current
}

pub(crate) fn peak() -> usize {
    PEAK.load(Ordering::Relaxed)
}
