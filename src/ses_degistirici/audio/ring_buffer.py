"""Tek üretici / tek tüketici halka tampon (ses iş parçacığı ↔ diğer iş parçacıkları).

Kilit kullanmaz: üretici yalnızca `_write_pos`, tüketici yalnızca `_read_pos`
değiştirir; Python'da tamsayı ataması atomiktir.
"""

import numpy as np


class RingBuffer:
    def __init__(self, capacity: int) -> None:
        if capacity <= 0:
            raise ValueError("capacity pozitif olmalı")
        self._data = np.zeros(capacity, dtype=np.float32)
        self._capacity = capacity
        self._write_pos = 0  # toplam yazılan (monoton)
        self._read_pos = 0  # toplam okunan (monoton)
        self.dropped = 0

    @property
    def available(self) -> int:
        return self._write_pos - self._read_pos

    def write(self, x: np.ndarray) -> int:
        """Sığdığı kadarını yazar; fazlasını atar ve `dropped`'a ekler."""
        free = self._capacity - self.available
        n = min(len(x), free)
        self.dropped += len(x) - n
        if n:
            start = self._write_pos % self._capacity
            first = min(n, self._capacity - start)
            self._data[start : start + first] = x[:first]
            self._data[: n - first] = x[first:n]
            self._write_pos += n
        return n

    def read_into(self, out: np.ndarray) -> int:
        """`out`'u doldurur; veri yetmezse kalanı sıfırlar. Okunan örnek sayısını döndürür."""
        n = min(len(out), self.available)
        if n:
            start = self._read_pos % self._capacity
            first = min(n, self._capacity - start)
            out[:first] = self._data[start : start + first]
            out[first:n] = self._data[: n - first]
            self._read_pos += n
        out[n:] = 0.0
        return n
