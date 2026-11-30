"""Offline mocked HTTP only. Does not execute model-generated code."""
import hashlib
import tempfile
import unittest
from pathlib import Path
from horizon_source_journal import Journal, read_source, replay


class Response:
    status = 200

    def __init__(self, body, length=None):
        self.body = body
        self.length = str(len(body)) if length is None else length

    def getheader(self, name, default=None):
        return self.length if name == "Content-Length" else default

    def read(self, count):
        block, self.body = self.body[:count], self.body[count:]
        return block


class Connection:
    def __init__(self, journal, response):
        self.journal, self.response, self.started = journal, response, False

    def request(self, *args, **kwargs):
        assert replay(self.journal.path)["charged_body_bytes"] > 0
        self.started = True

    def getresponse(self):
        return self.response

    def close(self):
        pass


class Tests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.path = Path(self.temp.name) / "receipts.jsonl"
        self.j = Journal(self.path, 16, 2)
        self.entry = {"path": "ggml/include/example.h", "bytes": 4,
                      "git_blob_sha1": hashlib.sha1(b"blob 4\0abcd").hexdigest()}

    def tearDown(self):
        self.j.close()
        self.temp.cleanup()

    def test_reservation_precedes_network_and_completion(self):
        body, sha = read_source(self.j, self.entry, "a" * 40, Connection(self.j, Response(b"abcd")))
        self.assertEqual(body, b"abcd")
        self.j.event(self.entry["path"], kind="complete", actual_body_bytes=4, sha256=sha)
        self.assertEqual(replay(self.path)["charged_body_bytes"], 4)

    def test_interruption_charges_full_reservation(self):
        self.j.reserve("one", "https://example.invalid", "a" * 40, 12)
        self.j.event("one", kind="progress", actual_body_bytes=1)
        self.assertEqual(replay(self.path)["charged_body_bytes"], 12)

    def test_partial_tail_cannot_erase_reservation(self):
        self.j.reserve("one", "https://example.invalid", "a" * 40, 12)
        with self.path.open("ab") as f:
            f.write(b'{"kind":"complete"')
        self.assertEqual(replay(self.path)["charged_body_bytes"], 12)

    def test_budget_and_count_reject_before_request(self):
        self.j.reserve("one", "https://example.invalid", "a" * 40, 12)
        with self.assertRaises(RuntimeError):
            self.j.reserve("two", "https://example.invalid", "a" * 40, 5)

    def test_redirect_rejected_without_body(self):
        r = Response(b"abcd")
        r.status = 302
        with self.assertRaises(RuntimeError):
            read_source(self.j, self.entry, "a" * 40, Connection(self.j, r))
        self.assertEqual(r.body, b"abcd")
        self.assertEqual(replay(self.path)["charged_body_bytes"], 4)

    def test_oversize_header_rejected_before_body(self):
        r = Response(b"abcde")
        with self.assertRaises(RuntimeError):
            read_source(self.j, self.entry, "a" * 40, Connection(self.j, r))
        self.assertEqual(r.body, b"abcde")

    def test_corrupt_body_rejected(self):
        with self.assertRaises(RuntimeError):
            read_source(self.j, self.entry, "a" * 40, Connection(self.j, Response(b"bad!")))
        self.assertEqual(replay(self.path)["charged_body_bytes"], 4)

    def test_cancel_before_network(self):
        c = Connection(self.j, Response(b"abcd"))
        with self.assertRaises(RuntimeError):
            read_source(self.j, self.entry, "a" * 40, c, lambda: True)
        self.assertFalse(c.started)
        self.assertEqual(replay(self.path)["charged_body_bytes"], 4)

    def test_existing_journal_cannot_be_reset(self):
        with self.assertRaises(FileExistsError):
            Journal(self.path, 16, 2)


if __name__ == "__main__":
    unittest.main()
