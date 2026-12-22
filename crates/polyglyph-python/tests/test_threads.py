import threading
import time
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass

import polyglyph as pg
from pages import area, views

PAGE = [area(outline=8.0)] * 150
SHORTEST_CPU_TIME = 0.3


@dataclass(frozen=True)
class Work:
    wall: float
    process: float
    calling_thread: float


def measured(work: Callable[[], object]) -> Work:
    start = time.perf_counter(), time.process_time(), time.thread_time()
    work()
    end = time.perf_counter(), time.process_time(), time.thread_time()
    return Work(*(after - before for before, after in zip(start, end, strict=True)))


def drawn(pool: pg.ThreadPool | None) -> tuple[bytes, bytes]:
    text, mask = views()
    pg.draw(pg.Canvas(text, mask, pool=pool), PAGE).check()
    return text.tobytes(), mask.tobytes()


def repeated(work: Callable[[], object], times: int) -> Callable[[], object]:
    return lambda: [work() for _ in range(times)]


def test_only_the_threads_of_the_pool_work() -> None:
    times = 1
    while (alone := measured(repeated(lambda: drawn(None), times))).process < SHORTEST_CPU_TIME:
        times *= 2
    assert alone.calling_thread > 0.9 * alone.process

    pool = pg.ThreadPool(2)
    pooled = measured(repeated(lambda: drawn(pool), times))
    assert pooled.calling_thread < 0.2 * pooled.process

    pages: list[tuple[bytes, bytes]] = []
    with ThreadPoolExecutor(4) as callers:
        shared = measured(lambda: pages.extend(callers.map(drawn, [pool] * 4 * times)))
    assert shared.process < 2.3 * shared.wall
    assert pages == [drawn(None)] * 4 * times


def longest_pause_of_another_thread(work: Callable[[], object]) -> float:
    pauses, finished = [0.0], threading.Event()

    def watch() -> None:
        last = time.perf_counter()
        while not finished.is_set():
            now = time.perf_counter()
            pauses[0] = max(pauses[0], now - last)
            last = now

    watcher = threading.Thread(target=watch)
    watcher.start()
    try:
        work()
    finally:
        finished.set()
        watcher.join()
    return pauses[0]


def draws_at_once(threads: int) -> tuple[int, tuple[bytes, bytes]]:
    text, mask = views()
    canvas = pg.Canvas(text, mask)
    together = threading.Barrier(threads)

    def draw(_: int) -> bool:
        together.wait()
        try:
            pg.draw(canvas, PAGE).check()
        except RuntimeError as error:
            assert "another call is drawing" in str(error)
            return False
        return True

    with ThreadPoolExecutor(threads) as callers:
        succeeded = sum(callers.map(draw, range(threads)))
    return succeeded, (text.tobytes(), mask.tobytes())


def test_a_mask_that_is_being_drawn_on_cannot_become_a_region() -> None:
    text, mask = views()
    mask[:] = 1
    refused: list[str] = []
    with ThreadPoolExecutor(1) as caller:
        drawing = caller.submit(pg.draw, pg.Canvas(text, mask), PAGE)
        while not drawing.done():
            try:
                pg.Region.from_mask(mask)
            except RuntimeError as error:
                refused.append(str(error))
    assert set(refused) == {"another call is drawing on this array"}


def test_other_threads_run_and_cannot_damage_the_picture() -> None:
    one = PAGE[0]
    long_text = pg.FitOptions(min_size=1, max_size=60, tolerance=0.5, resolution=1000)
    works: list[Callable[[], object]] = [
        lambda: pg.fit(one.region, one.text * 12, one.font, long_text),
        lambda: drawn(None),
    ]
    for work in works:
        wall = measured(work).wall
        assert longest_pause_of_another_thread(work) < wall / 2

    succeeded, picture = draws_at_once(4)
    assert 1 <= succeeded < 4
    text, mask = views()
    for _ in range(succeeded):
        pg.draw(pg.Canvas(text, mask), PAGE).check()
    assert picture == (text.tobytes(), mask.tobytes())
