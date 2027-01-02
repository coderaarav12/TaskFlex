"""On-demand, read-only Windows sensors. A thermal zone is not a CPU probe."""
import math
import os
from pathlib import Path
import subprocess
import threading
import time

KEYS = {"Temperature", "CPU Temperature", "GPU", "GPU Temperature", "GPU Memory", "GPU Power", "Fan Speed"}
_lock = threading.Lock()
_cache = {}


def number(raw, limit=1000000):
    try:
        value = float(raw)
        return value if math.isfinite(value) and 0 <= value <= limit else None
    except (TypeError, ValueError):
        return None


def nvidia():
    root = Path(os.environ.get("SystemRoot", r"C:\Windows"))
    binary = root / "System32/nvidia-smi.exe"
    if not binary.is_file():
        binary = Path(os.environ.get("ProgramFiles", r"C:\Program Files")) / "NVIDIA Corporation/NVSMI/nvidia-smi.exe"
    if not binary.is_file():
        return {}
    try:
        raw = subprocess.check_output([
            str(binary), "--query-gpu=name,temperature.gpu,utilization.gpu,memory.used,memory.total,power.draw",
            "--format=csv,noheader,nounits"], text=True, timeout=3, creationflags=subprocess.CREATE_NO_WINDOW,
            stderr=subprocess.DEVNULL)
    except (OSError, subprocess.SubprocessError):
        return {}
    return parse_nvidia(raw)


def parse_nvidia(raw):
    adapters = []
    for line in raw.splitlines():
        parts = [s.strip() for s in line.rsplit(",", 5)]
        if len(parts) != 6:
            continue
        name, temp, load, used, total, watts = parts
        adapters.append(dict(name=name, temp=number(temp, 150), load=number(load, 100),
                             used=number(used), total=number(total), watts=number(watts)))
    return max(adapters, key=lambda gpu: gpu["load"] or 0, default={})


def query(namespace, table):
    import win32com.client
    service = win32com.client.GetObject(r"winmgmts:\\.\root" + "\\" + namespace)
    return service.ExecQuery("SELECT * FROM " + table, "WQL", 48)


def read_windows(gpu):
    import pythoncom
    pythoncom.CoInitialize()
    try:
        return _windows(gpu)
    finally:
        pythoncom.CoUninitialize()


def _windows(gpu):
    result = {}
    try:
        if not gpu:
            for instance in query("CIMV2", "Win32_PerfFormattedData_Counters_ThermalZoneInformation"):
                k = number(instance.Temperature, 450)
                if k is not None and k >= 273:
                    result["zone"] = round(k - 273.15)
                    break
    except Exception:
        pass
    if not gpu:
        try:
            for device in query("WMI", "LENOVO_GAMEZONE_DATA"):
                for key, method, limit in (("cpu", "GetCPUTemp", 150), ("fan1", "GetFan1Speed", 20000), ("fan2", "GetFan2Speed", 20000)):
                    try:
                        value = number(device.ExecMethod_(method).Properties_("Data").Value, limit)
                        if value is not None and (key != "cpu" or value > 0):
                            result[key] = value
                    except Exception:
                        continue
                break
        except Exception:
            pass
    for namespace in ("LibreHardwareMonitor", "OpenHardwareMonitor"):
        try:
            for sensor in query(namespace, "Sensor"):
                ident = str(sensor.Identifier).lower()
                label = str(sensor.Name).lower()
                value = number(sensor.Value)
                if value is None:
                    continue
                if gpu and "gpu" in ident:
                    if sensor.SensorType == "Temperature" and "core" in label:
                        result["temp"] = value
                    if sensor.SensorType == "Load" and "core" in label:
                        result["load"] = value
                    if sensor.SensorType == "Power" and ("package" in label or "board" in label):
                        result["watts"] = value
                    if "memory" in label and "used" in label:
                        result["used"] = value
                    if "memory" in label and "total" in label:
                        result["total"] = value
                elif not gpu and "cpu" in ident and sensor.SensorType == "Temperature" and 0 < value <= 150:
                    if any(labelpart in label for labelpart in ("package", "tctl", "tdie")):
                        result["cpu"] = value
                    else:
                        result["core"] = max(result.get("core", 0), value)
                elif not gpu and sensor.SensorType == "Fan" and "cpu" in label:
                    result.setdefault("fan1", value)
        except Exception:
            continue
    if not gpu and "cpu" not in result and "core" in result:
        result["cpu"] = result["core"]
    return result



def sample(gpu):
    # Multiple pinned counters share one query. No hardware polling if unpinned.
    with _lock:
        when, cached = _cache.get(gpu, (-10, {}))
        if time.monotonic() - when < 3.5:
            return cached
        values = nvidia() if gpu else {}
        if not values:
            try:
                values = read_windows(gpu)
            except ImportError:
                values = {}
        _cache[gpu] = time.monotonic(), values
        return values


def describe(key, values):
    labels = {"GPU": ("load", "%"), "GPU Memory": ("used", " MiB"), "GPU Power": ("watts", " W"),
              "GPU Temperature": ("temp", "°C"), "CPU Temperature": ("cpu", "°C"),
              "Temperature": ("zone", "°C"), "Fan Speed": ("fan1", " RPM")}
    rows = []
    for label, (code, unit) in labels.items():
        value = values.get(code)
        if value is None:
            continue
        name = {"Temperature": "System thermal zone", "Fan Speed": "Fan 1", "GPU": "GPU load"}.get(label, label)
        text = f"{value:.0f}{unit}"
        if code == "used" and values.get("total"):
            text = f"{value/1024:.1f} / {values['total']/1024:.1f} GiB"
        rows.append(f"{name}    {text}")
    if "fan2" in values:
        rows.append(f"Fan 2    {values['fan2']:.0f} RPM")
    code, unit = labels[key]
    reading = values.get(code)
    if reading is None:
        hint = "Start a supported hardware monitor with WMI enabled." if key == "CPU Temperature" else "Windows has no reading for this sensor."
        return dict(value="—", error="Sensor unavailable", detail=hint, rows=rows)
    val = f"{reading:.0f}{unit}" if code != "used" else f"{reading/1024:.1f} GiB"
    if code == "watts":
        val = f"{reading:.1f} W"
    return dict(value=val, detail=values.get("name") or ("System thermal zone" if code == "zone" else "Hardware sensors"),
                rows=rows, reading=reading)


def read(key):
    return describe(key, sample(key.startswith("GPU")))

