"""Ses cihazlarını listeleme ve sanal kablo (VB-Cable) bulma."""

from dataclasses import dataclass

import sounddevice as sd

_HOST_API = "Windows WASAPI"
_CABLE_MARKER = "CABLE Input"


@dataclass(frozen=True)
class Device:
    index: int
    name: str
    is_input: bool
    is_output: bool


def list_devices(raw: list[dict] | None = None, hostapis: list[dict] | None = None) -> list[Device]:
    """WASAPI cihazlarını döndürür (aynı cihazın MME/DirectSound kopyaları elenir)."""
    raw = list(sd.query_devices()) if raw is None else raw
    hostapis = list(sd.query_hostapis()) if hostapis is None else hostapis
    wasapi = {i for i, api in enumerate(hostapis) if api["name"] == _HOST_API}
    devices = []
    for index, info in enumerate(raw):
        if wasapi and info["hostapi"] not in wasapi:
            continue
        is_input = info["max_input_channels"] > 0
        is_output = info["max_output_channels"] > 0
        if is_input or is_output:
            devices.append(Device(index, info["name"], is_input, is_output))
    return devices


def is_virtual_cable(device: Device) -> bool:
    """VB-Cable uçları ("CABLE Input", "CABLE Output", "CABLE In 16ch"...).

    Kablonun çıkış ucu mikrofon olarak seçilirse program kendi yazdığı kablodan
    sessizlik okur; bu yüzden kablo uçları asla mikrofon/kulaklık olarak sunulmaz.
    """
    return "VB-Audio" in device.name or device.name.startswith("CABLE ")


def find_virtual_cable(devices: list[Device]) -> Device | None:
    return next((d for d in devices if d.is_output and _CABLE_MARKER in d.name), None)


def resolve(devices: list[Device], saved_name: str | None, want_input: bool) -> Device | None:
    """Kayıtlı adı bulursa onu, bulamazsa ilk uygun (sanal kablo olmayan) cihazı döndürür."""
    candidates = [d for d in devices if (d.is_input if want_input else d.is_output)]
    if saved_name:
        for d in candidates:
            if d.name == saved_name:
                return d
    real = [d for d in candidates if not is_virtual_cable(d)]
    return (real or candidates or [None])[0]
