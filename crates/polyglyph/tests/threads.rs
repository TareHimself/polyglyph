//! Alone in its file, because it counts every thread of the process that does work.
#![cfg(feature = "render")]

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::thread;

use common::{font, options};
use polyglyph::{Canvas, Colors, Pixels, Region, TextArea, ThreadPool, draw};

/// Fitting and drawing both allocate, so a thread that allocates is a thread that is used.
struct CountsThreads;

static ROUND: AtomicU32 = AtomicU32::new(0);
static THREADS_USED: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static LAST_ROUND: Cell<u32> = const { Cell::new(0) };
    static ALLOCATIONS: Cell<u32> = const { Cell::new(0) };
}

#[global_allocator]
static ALLOCATOR: CountsThreads = CountsThreads;

unsafe impl GlobalAlloc for CountsThreads {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let round = ROUND.load(SeqCst);
        if LAST_ROUND.replace(round) != round {
            THREADS_USED.fetch_add(1, SeqCst);
        }
        ALLOCATIONS.set(ALLOCATIONS.get() + 1);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

struct Used {
    threads: u32,
    on_calling_thread: u32,
}

fn used_by(work: impl FnOnce()) -> Used {
    THREADS_USED.store(0, SeqCst);
    ROUND.fetch_add(1, SeqCst);
    let before = ALLOCATIONS.get();
    work();
    Used {
        threads: THREADS_USED.load(SeqCst),
        on_calling_thread: ALLOCATIONS.get() - before,
    }
}

const SIDE: u32 = 200;
const TEXTS: usize = 24;

fn draw_page(pool: Option<&ThreadPool>) {
    let region = Region::from_mask(200, 200, &vec![1; 200 * 200]).unwrap();
    let font = font();
    let area = TextArea {
        region: &region,
        text: "I never thought we would meet again.",
        font: &font,
        options: options(5.0, 40.0),
        colors: Colors {
            text: [0; 3],
            outline: [255; 3],
        },
    };
    let (mut text, mut mask) = (vec![0; 200 * 200 * 3], vec![0; 200 * 200]);
    let mut canvas = Canvas::new(SIDE, SIDE, Pixels::Rgb, &mut text, &mut mask, pool).unwrap();
    let results = draw(&mut canvas, &[area; TEXTS]);
    assert!(results.iter().all(Result::is_ok));
}

#[test]
fn only_the_threads_of_the_pool_are_used() {
    let alone = used_by(|| draw_page(None));
    assert_eq!(alone.threads, 1);

    let pool = ThreadPool::new(NonZeroUsize::new(3).unwrap()).unwrap();
    let pooled = used_by(|| draw_page(Some(&pool)));
    assert!((3..=4).contains(&pooled.threads), "{}", pooled.threads);
    assert!(pooled.on_calling_thread * 10 < alone.on_calling_thread);

    let canvases = 4;
    let shared = used_by(|| {
        thread::scope(|scope| {
            for _ in 0..canvases {
                scope.spawn(|| draw_page(Some(&pool)));
            }
        });
    });
    let calling = 1 + canvases;
    assert!((calling + 1..=calling + 3).contains(&shared.threads));
}
