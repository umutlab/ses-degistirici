import numpy as np
import pytest
import sounddevice as sd

from ses_degistirici.audio.devices import Device
from ses_degistirici.audio.live_session import AudioError, LiveSession
from ses_degistirici.audio.recorder import Recorder
from ses_degistirici.engine.presets import VoiceParams
from ses_degistirici.engine.voice_processor import VoiceProcessor

MIC = Device(1, "Mikrofon", True, False)
CABLE = Device(2, "CABLE Input", False, True)
PHONES = Device(3, "Kulaklık", False, True)


class FakeStream:
    instances: list["FakeStream"] = []

    def __init__(self, **kwargs):
        self.kwargs = kwargs
        self.latency = kwargs.pop("_latency", (0.010, 0.012) if "device" in kwargs and isinstance(kwargs["device"], tuple) else 0.010)
        self.started = self.closed = False
        FakeStream.instances.append(self)

    def start(self):
        self.started = True

    def stop(self):
        pass

    def close(self):
        self.closed = True


class DoublingProcessor(VoiceProcessor):
    def process(self, block):
        return (np.asarray(block, dtype=np.float32) * 2).reshape(-1)


class BrokenProcessor(VoiceProcessor):
    def process(self, block):
        raise RuntimeError("boom")


@pytest.fixture(autouse=True)
def reset_fakes():
    FakeStream.instances = []


def make_session(tmp_path, processor=None, **factories):
    defaults = dict(stream_factory=FakeStream, input_factory=FakeStream, output_factory=FakeStream)
    defaults.update(factories)
    return LiveSession(processor or DoublingProcessor(), Recorder(tmp_path), **defaults)


def blocks(value=0.1, frames=256):
    indata = np.full((frames, 1), value, dtype=np.float32)
    outdata = np.zeros((frames, 1), dtype=np.float32)
    return indata, outdata


def test_callback_writes_processed_audio_and_feeds_recorder_and_monitor(tmp_path):
    s = make_session(tmp_path)
    s.start(MIC, CABLE, PHONES)
    s.recorder.start()
    indata, outdata = blocks()
    s._callback(indata, outdata, 256, None, None)
    assert np.allclose(outdata[:, 0], 0.2)
    assert s.recorder.elapsed_seconds == pytest.approx(256 / 48000)
    mon = np.zeros((256, 1), dtype=np.float32)
    s._monitor_callback(mon, 256, None, None)
    assert np.allclose(mon[:, 0], 0.2)
    assert s.output_level == pytest.approx(0.2, abs=1e-3)
    assert s.input_level == pytest.approx(0.1, abs=1e-3)
    s.recorder.stop()


def test_start_opens_duplex_stream_with_low_latency_settings(tmp_path):
    s = make_session(tmp_path)
    s.start(MIC, CABLE, None)
    main = FakeStream.instances[0]
    assert main.kwargs["device"] == (1, 2)
    assert main.kwargs["samplerate"] == 48000 and main.kwargs["blocksize"] == 256
    assert main.kwargs["dtype"] == "float32" and main.kwargs["channels"] == 1
    assert main.kwargs["latency"] == "low" and main.started
    assert s.is_running
    assert s.latency_ms == pytest.approx(22.0 + 1024 / 48)


def test_without_output_device_uses_input_only_stream(tmp_path):
    s = make_session(tmp_path)
    s.start(MIC, None, PHONES)
    assert FakeStream.instances[0].kwargs["device"] == 1
    assert len(FakeStream.instances) == 2  # giriş + kendini duy


def test_processor_exception_mutes_output_instead_of_leaking_real_voice(tmp_path):
    s = make_session(tmp_path, processor=BrokenProcessor())
    s.start(MIC, CABLE, None)
    indata, outdata = blocks()
    s._callback(indata, outdata, 256, None, None)
    assert np.allclose(outdata[:, 0], 0.0)  # gerçek ses asla değiştirilmeden gitmemeli
    assert "susturuldu" in s.last_error
    assert s.last_error is not None


def test_unsupported_sample_rate_raises_friendly_error(tmp_path):
    def failing(**kwargs):
        raise sd.PortAudioError("Error opening Stream: Invalid sample rate [PaErrorCode -9997]")

    s = make_session(tmp_path, stream_factory=failing)
    with pytest.raises(AudioError) as exc:
        s.start(MIC, CABLE, None)
    assert "48 kHz" in exc.value.user_message
    assert not s.is_running


def test_device_unplugged_marks_session_stopped(tmp_path):
    s = make_session(tmp_path)
    s.start(MIC, CABLE, None)
    FakeStream.instances[0].kwargs["finished_callback"]()
    assert not s.is_running
    assert "Ses cihazı bağlantısı kesildi" in s.last_error


def test_user_stop_closes_streams_without_error(tmp_path):
    s = make_session(tmp_path)
    s.start(MIC, CABLE, PHONES)
    s.stop()
    for stream in FakeStream.instances:
        stream.kwargs["finished_callback"]() if "finished_callback" in stream.kwargs else None
        assert stream.closed
    assert not s.is_running and s.last_error is None


def test_set_params_forwards_to_processor(tmp_path):
    proc = VoiceProcessor()
    s = make_session(tmp_path, processor=proc)
    s.set_params(VoiceParams(6.0, 1.2))
    assert proc._params == VoiceParams(6.0, 1.2)


@pytest.mark.skipif(not hasattr(sd, "WasapiSettings"), reason="yalnızca Windows")
def test_streams_request_wasapi_auto_convert_for_non_48k_devices(tmp_path):
    # Gerçek donanımda 192 kHz mikrofon "Invalid sample rate" verdi; Windows dönüştürmeli.
    s = make_session(tmp_path)
    s.start(MIC, CABLE, PHONES)
    for stream in FakeStream.instances:
        assert isinstance(stream.kwargs["extra_settings"], sd.WasapiSettings)


def test_failed_stream_start_leaves_session_stopped_without_bogus_error(tmp_path):
    class FailingStart(FakeStream):
        def start(self):
            raise sd.PortAudioError("Invalid sample rate")

    s = make_session(tmp_path, output_factory=FailingStart)
    with pytest.raises(AudioError):
        s.start(MIC, CABLE, PHONES)
    for stream in FakeStream.instances:
        stream.kwargs["finished_callback"]()
    assert not s.is_running
    assert s.last_error is None


def test_callback_never_raises_even_if_recorder_fails(tmp_path):
    s = make_session(tmp_path)
    s.start(MIC, CABLE, None)

    def boom(block):
        raise ValueError("bad")

    s.recorder.push = boom
    indata, outdata = blocks()
    s._callback(indata, outdata, 256, None, None)
    assert np.allclose(outdata[:, 0], 0.2)
    assert s.last_error is not None


def test_device_lost_message_tells_user_to_restart(tmp_path):
    s = make_session(tmp_path)
    s.start(MIC, CABLE, None)
    FakeStream.instances[0].kwargs["finished_callback"]()
    assert "yeniden başlatın" in s.last_error
