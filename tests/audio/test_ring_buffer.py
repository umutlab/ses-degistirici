import numpy as np

from ses_degistirici.audio.ring_buffer import RingBuffer


def test_preserves_order_across_wraparound():
    rb = RingBuffer(8)
    out = np.empty(5, dtype=np.float32)
    rb.write(np.arange(5, dtype=np.float32))
    assert rb.read_into(out) == 5
    rb.write(np.arange(5, 11, dtype=np.float32))  # sarar
    out6 = np.empty(6, dtype=np.float32)
    assert rb.read_into(out6) == 6
    assert out6.tolist() == [5, 6, 7, 8, 9, 10]


def test_reading_empty_fills_zeros_and_returns_count():
    rb = RingBuffer(8)
    rb.write(np.array([1, 2], dtype=np.float32))
    out = np.full(4, 9.0, dtype=np.float32)
    assert rb.read_into(out) == 2
    assert out.tolist() == [1, 2, 0, 0]
    assert rb.available == 0


def test_overflow_drops_excess_and_counts():
    rb = RingBuffer(4)
    assert rb.write(np.arange(6, dtype=np.float32)) == 4
    assert rb.dropped == 2
    out = np.empty(4, dtype=np.float32)
    rb.read_into(out)
    assert out.tolist() == [0, 1, 2, 3]
