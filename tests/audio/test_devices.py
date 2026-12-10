from ses_degistirici.audio.devices import Device, find_virtual_cable, list_devices, resolve

HOSTAPIS = [{"name": "MME"}, {"name": "Windows WASAPI"}]


def raw(name, ins, outs, api=1):
    return {"name": name, "max_input_channels": ins, "max_output_channels": outs, "hostapi": api}


RAW = [
    raw("Mikrofon (Realtek)", 2, 0, api=0),  # MME → elenir
    raw("Mikrofon (Realtek)", 2, 0),
    raw("Hoparlör (Realtek)", 0, 2),
    raw("CABLE Input (VB-Audio Virtual Cable)", 0, 2),
    raw("CABLE Output (VB-Audio Virtual Cable)", 2, 0),
]


def test_lists_only_wasapi_devices_with_flags():
    devices = list_devices(RAW, HOSTAPIS)
    assert [d.name for d in devices] == [
        "Mikrofon (Realtek)", "Hoparlör (Realtek)",
        "CABLE Input (VB-Audio Virtual Cable)", "CABLE Output (VB-Audio Virtual Cable)"]
    assert devices[0] == Device(1, "Mikrofon (Realtek)", True, False)


def test_finds_virtual_cable_output_device():
    cable = find_virtual_cable(list_devices(RAW, HOSTAPIS))
    assert cable is not None and cable.name.startswith("CABLE Input")


def test_no_virtual_cable_returns_none():
    assert find_virtual_cable(list_devices(RAW[:3], HOSTAPIS)) is None


def test_resolve_prefers_saved_name_and_falls_back_when_missing():
    devices = list_devices(RAW, HOSTAPIS)
    assert resolve(devices, "CABLE Output (VB-Audio Virtual Cable)", want_input=True).index == 4
    assert resolve(devices, "Eski USB Mikrofon", want_input=True).name == "Mikrofon (Realtek)"
    assert resolve(devices, None, want_input=False).name == "Hoparlör (Realtek)"
    assert resolve([], None, want_input=True) is None


def test_virtual_cable_is_recognised_by_name():
    from ses_degistirici.audio.devices import is_virtual_cable
    assert is_virtual_cable(Device(5, "CABLE Output (VB-Audio Virtual Cable)", True, False))
    assert is_virtual_cable(Device(6, "CABLE In 16ch (VB-Audio Virtual Cable)", False, True))
    assert not is_virtual_cable(Device(1, "Mikrofon (Realtek)", True, False))
