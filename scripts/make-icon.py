"""Create the code-native Horizon icon with only Python's standard library."""
from pathlib import Path
import struct
import zlib

root = Path(__file__).resolve().parent.parent / "src-tauri" / "icons"
size = 128
scanlines = bytearray()
for y in range(size):
    scanlines.append(0)
    for x in range(size):
        color = (21, 26, 29, 255)
        for x1, x2, cy in [(49, 79, 43), (37, 91, 64), (25, 103, 85)]:
            closest = min(x2, max(x1, x))
            if (x - closest) ** 2 + (y - cy) ** 2 <= 9:
                color = (183, 217, 189, 255)
        scanlines.extend(color)

def chunk(kind, content):
    return struct.pack('>I', len(content)) + kind + content + struct.pack('>I', zlib.crc32(kind + content))

png = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', size, size, 8, 6, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(scanlines)) + chunk(b'IEND', b'')
root.mkdir(exist_ok=True)
(root / 'icon.png').write_bytes(png)
(root / 'icon.ico').write_bytes(struct.pack('<HHH', 0, 1, 1) + struct.pack('<BBBBHHII', size, size, 0, 0, 1, 32, len(png), 22) + png)
print('Created src-tauri/icons/icon.png and icon.ico')
