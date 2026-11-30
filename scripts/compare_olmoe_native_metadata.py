"""Installed GGUF parser comparison: metadata-only memory, no weights/context.

Only called after the bounded Python parser has checked the entire directory.
This is an independent C++ GGUF parser, not a second call to the Python parser.
"""
import ctypes as c
import hashlib
from pathlib import Path
import _ctypes

BASE_SHA = "61a47e6f77984148d281f1bea9df5a63f99f9fdd86428692a3d94a8fb8cf465e"


def compare(parsed, prefix):
    path = Path(__file__).resolve().parents[1] / "runtimes/llama-b12015/ggml-base.dll"
    kernel = c.WinDLL("kernel32", use_last_error=True)
    kernel.CreateFileW.argtypes = [c.c_wchar_p, c.c_uint32, c.c_uint32, c.c_void_p, c.c_uint32, c.c_uint32, c.c_void_p]
    kernel.CreateFileW.restype = c.c_void_p
    kernel.CloseHandle.argtypes = [c.c_void_p]
    kernel.CloseHandle.restype = c.c_int
    handle = kernel.CreateFileW(str(path), 0x80000000, 1, None, 3, 0x80, None)
    if handle in (None, c.c_void_p(-1).value):
        raise OSError(c.get_last_error(), "Read-only deny-write/delete DLL lock failed")
    lib = None
    ctx = None
    try:
        with path.open("rb") as f:
            if hashlib.file_digest(f, "sha256").hexdigest() != BASE_SHA:
                raise ValueError("Installed DLL hash mismatch; no fallback")
        lib = c.CDLL(str(path), winmode=0x1100)

        def bind(name, result, *args):
            f = getattr(lib, name)
            f.restype = result
            f.argtypes = args
            return f

        ptr = c.c_void_p
        class Params(c.Structure):
            _fields_ = [("no_alloc", c.c_bool), ("ctx", c.POINTER(ptr))]
        init = bind("gguf_init_from_buffer", ptr, ptr, c.c_size_t, Params)
        free = bind("gguf_free", None, ptr)
        padded = prefix + bytes(parsed["data_offset"]-len(prefix))
        storage = c.create_string_buffer(padded)
        ctx = init(storage, len(padded), Params(True, None))
        if not ctx:
            raise RuntimeError("Installed GGUF parser rejected validated metadata-only prefix")
        for name, result, expected in (
                ("gguf_get_version", c.c_uint32, parsed["version"]),
                ("gguf_get_n_tensors", c.c_int64, parsed["tensor_count"]),
                ("gguf_get_n_kv", c.c_int64, parsed["metadata_count"]),
                ("gguf_get_alignment", c.c_size_t, parsed["alignment"]),
                ("gguf_get_data_offset", c.c_size_t, parsed["data_offset"])):
            if bind(name, result, ptr)(ctx) != expected:
                raise ValueError("Independent header disagreement: "+name)
        name = bind("gguf_get_tensor_name", c.c_char_p, ptr, c.c_int64)
        ne = bind("gguf_get_tensor_ne", c.POINTER(c.c_int64), ptr, c.c_int64)
        kind = bind("gguf_get_tensor_type", c.c_int, ptr, c.c_int64)
        offset = bind("gguf_get_tensor_offset", c.c_size_t, ptr, c.c_int64)
        size = bind("gguf_get_tensor_size", c.c_size_t, ptr, c.c_int64)
        block = bind("ggml_blck_size", c.c_int64, c.c_int)
        block_bytes = bind("ggml_type_size", c.c_size_t, c.c_int)
        from olmoe_metadata_reader import TYPES
        properties = {}
        for i, t in enumerate(parsed["tensors"]):
            if (name(ctx, i).decode("utf-8") != t["name"] or list(ne(ctx, i)[:4]) != t["dims"]+[1]*(4-len(t["dims"]))
                    or kind(ctx, i) != t["type"] or offset(ctx, i) != t["relative_offset"] or size(ctx, i) != t["bytes"]):
                raise ValueError("Independent descriptor disagreement: "+t["name"])
            q, b, _ = TYPES[t["type"]]
            if block(t["type"]) != q or block_bytes(t["type"]) != b:
                raise ValueError("Installed quantization sizing disagreement")
            properties[str(t["type"])] = {"block_values": q, "block_bytes": b}
        free(ctx)
        ctx = None
        return {"parser": "installed gguf_init_from_buffer", "dll_sha256": BASE_SHA,
                "tensor_descriptors_agree": len(parsed["tensors"]), "header_counts_alignment_data_base_agree": True,
                "weight_context_created": False, "weights_read": False, "native_context_freed": True,
                "type_properties": properties, "metadata_values_individually_compared": False}
    finally:
        if ctx:
            free(ctx)
        if lib is not None:
            _ctypes.FreeLibrary(lib._handle)
            lib._handle = 0
        if not kernel.CloseHandle(handle):
            raise OSError(c.get_last_error(), "DLL lock cleanup failed")
