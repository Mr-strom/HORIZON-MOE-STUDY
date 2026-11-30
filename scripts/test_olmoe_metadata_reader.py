"""Trusted offline tests, no HTTP calls and no generated Python execution."""
import struct
import unittest
import http.client
from unittest.mock import patch, Mock
from olmoe_metadata_reader import Reader, Ranges, parse, layout, validate_response, validate_url, FILE_BYTES, CAP


class Memory:
    def __init__(self, b):
        self.b = b
        self.reads = []
    def read(self, at, n):
        if at+n > len(self.b):
            raise ValueError("Forbidden past-directory read")
        self.reads.append((at, n))
        return self.b[at:at+n]


def fixture():
    b = bytearray(struct.pack("<4sIQQ", b"GGUF", 3, 1, 2))
    def string(v):
        b.extend(struct.pack("<Q", len(v)))
        b.extend(v)
    string(b"general.architecture")
    b.extend(struct.pack("<I", 8))
    string(b"olmoe")
    string(b"tokenizer.ggml.tokens")
    b.extend(struct.pack("<IIQ", 9, 8, 300))
    for i in range(300):
        string((b"x"*(i % 25)))
    string(b"blk.0.ffn_gate_exps.weight")
    b.extend(struct.pack("<IQQQIQ", 3, 2048, 1024, 64, 12, 0))
    return b


class Checks(unittest.TestCase):
    def test_exact_metadata_stop_and_string_array_coalescing(self):
        source = Memory(fixture())
        result, prefix = parse(source)
        self.assertEqual(len(prefix), len(source.b))
        self.assertEqual(result["weight_bytes_received"], 0)
        self.assertLessEqual(len(source.reads), 64)  # Far below a request per token; no directory overshoot.
        self.assertEqual(result["tensors"][0]["bytes"], 75497472)
    def test_partial_response_guard(self):
        good = {"Content-Range": f"bytes 0-23/{FILE_BYTES}", "Content-Length": "24"}
        validate_response(206, good, 0, 24)
        for status, headers in [(200, good), (206, {}), (206, dict(good, **{"Content-Length": "25"})),
                                (206, dict(good, **{"Content-Encoding": "gzip"}))]:
            with self.assertRaises(ValueError):
                validate_response(status, headers, 0, 24)
    def test_unsafe_redirects(self):
        for url in ["http://huggingface.co/a", "https://evil.example/a", "https://huggingface.co.evil/a", "https://u:p@huggingface.co/a"]:
            with self.assertRaises(ValueError):
                validate_url(url)
    def test_bounds_before_source(self):
        r = Reader(Memory(b""))
        with self.assertRaises(ValueError):
            r.take(CAP+1)
    def test_layouts_and_unsupported_types(self):
        self.assertEqual(layout([1024, 2048, 64], 14)[0], 110100480)
        for dims, kind in [([513, 8, 64], 12), ([2048, 0], 12), ([2**63, 2], 0), ([256], 99)]:
            with self.assertRaises(ValueError):
                layout(dims, kind)
    def test_bad_header_and_truncation(self):
        b = fixture()
        for at in [0, 3, 20, len(b)-1]:
            with self.assertRaises((ValueError, struct.error)):
                parse(Memory(b[:at]))
        b[4:8] = struct.pack("<I", 2)
        with self.assertRaises(ValueError):
            parse(Memory(b))
    def test_no_body_consumed_when_range_ignored(self):
        response = Mock(status=200)
        response.getheaders.return_value = []
        conn = Mock()
        conn.getresponse.return_value = response
        with patch("olmoe_metadata_reader.http.client.HTTPSConnection", return_value=conn):
            source = Ranges()
            with self.assertRaises(ValueError):
                source.read(0, 24)
        response.read.assert_not_called()
        conn.close.assert_called_once()
        self.assertEqual(source.used, 0)
        self.assertEqual(len(source.requests), 1)
    def test_failed_partial_bytes_stay_charged(self):
        response = Mock(status=206)
        response.getheaders.return_value = [("Content-Range", f"bytes 0-23/{FILE_BYTES}"), ("Content-Length", "24")]
        response.read.side_effect = [b"x"*8, http.client.IncompleteRead(b"y"*4, 12)]
        conn = Mock()
        conn.getresponse.return_value = response
        with patch("olmoe_metadata_reader.http.client.HTTPSConnection", return_value=conn):
            source = Ranges()
            with self.assertRaises(http.client.IncompleteRead):
                source.read(0, 24)
        self.assertEqual(source.used, 12)
        self.assertEqual(source.requests[0]["body_bytes"], 12)
    def test_short_source_rejected(self):
        source = Mock()
        source.read.return_value = b""
        with self.assertRaises(ValueError):
            Reader(source).take(24)
    def test_recovery_cannot_expand_original_byte_budget(self):
        source=Ranges(previous_bytes=CAP-8,maximum_requests=512)
        with self.assertRaises(ValueError):
            source.read(0,24)
        self.assertEqual(source.used,CAP-8)
        self.assertEqual(len(source.requests),0)
    def test_installed_parser_accepts_metadata_without_weight_data(self):
        from compare_olmoe_native_metadata import compare
        parsed,prefix=parse(Memory(fixture()))
        result=compare(parsed,prefix)
        self.assertEqual(result["tensor_descriptors_agree"],1)
        self.assertFalse(result["weight_context_created"])
        self.assertFalse(result["weights_read"])


if __name__ == "__main__":
    unittest.main()
