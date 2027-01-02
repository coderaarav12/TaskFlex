import unittest
from unittest.mock import patch

import hardware


class HardwareTests(unittest.TestCase):
    def test_independent_temperatures(self):
        data = {"zone": 50}
        self.assertEqual(hardware.describe("Temperature", data)["value"], "50°C")
        self.assertEqual(hardware.describe("CPU Temperature", data)["error"], "Sensor unavailable")
        data.update(cpu=68, temp=43)
        self.assertEqual(hardware.describe("CPU Temperature", data)["value"], "68°C")
        self.assertEqual(hardware.describe("GPU Temperature", data)["value"], "43°C")

    def test_gpu_counters(self):
        info = hardware.parse_nvidia("Card, 54, 7, 640, 4096, [N/A]\nActive, 65, 40, 2048, 6144, 24.5")
        self.assertEqual(hardware.describe("GPU", info)["value"], "40%")
        self.assertEqual(hardware.describe("GPU Memory", info)["value"], "2.0 GiB")
        self.assertEqual(hardware.describe("GPU Power", info)["value"], "24.5 W")
        self.assertEqual(hardware.describe("GPU Temperature", info)["value"], "65°C")
        self.assertEqual(len(hardware.describe("GPU", info)["rows"]), 4)

    def test_missing_and_out_of_range(self):
        data = hardware.parse_nvidia("Card, -1, 103, NaN, 4096, [N/A]")
        for key in ("GPU", "GPU Temperature", "GPU Memory", "GPU Power"):
            self.assertEqual(hardware.describe(key, data)["value"], "—")

    def test_shared_query(self):
        with patch.object(hardware, "_cache", {}), patch.object(hardware, "nvidia", return_value={"temp": 41, "load": 12}) as probe:
            self.assertEqual(hardware.read("GPU Temperature")["value"], "41°C")
            self.assertEqual(hardware.read("GPU")["value"], "12%")
            probe.assert_called_once()

