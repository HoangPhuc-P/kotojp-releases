#!/usr/bin/env python3
"""
KotoJP Design System Icon & Asset Generator.
Generates:
  1. Individual 24x24 rounded-stroke UI SVG files in shared-design/icons/
  2. PC Windows icon (icon.ico) in apppc-rs/icons/
  3. Android Adaptive Icons (mipmap-anydpi-v26, background/foreground/monochrome XMLs,
     mipmap-* fallback PNGs, and drawable/ic_ui_*.xml VectorDrawables) in appandroid-kt/
"""

from pathlib import Path
import struct
import zlib

try:
    from PIL import Image, ImageDraw
    HAS_PIL = True
except ImportError:
    HAS_PIL = False

ROOT = Path(__file__).resolve().parent.parent
DESIGN_DIR = ROOT / "shared-design"
ICONS_DIR = DESIGN_DIR / "icons"
PC_ICONS_DIR = ROOT / "apppc-rs" / "icons"
ANDROID_RES_DIR = ROOT / "appandroid-kt" / "app" / "src" / "main" / "res"

# Master 24x24 rounded 2px stroke UI icons (Lucide-compatible clean vector paths)
UI_ICONS = {
    "home": [
        '<path d="M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z"/>'
    ],
    "search": [
        '<circle cx="11" cy="11" r="7"/>',
        '<path d="M21 21l-4.35-4.35"/>'
    ],
    "layers": [
        '<path d="M12 2L2 7l10 5 10-5-10-5z"/>',
        '<path d="M2 12l10 5 10-5"/>',
        '<path d="M2 17l10 5 10-5"/>'
    ],
    "book": [
        '<path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/>',
        '<path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/>'
    ],
    "bar-chart": [
        '<path d="M18 20V10"/>',
        '<path d="M12 20V4"/>',
        '<path d="M6 20v-6"/>'
    ],
    "speaker": [
        '<path d="M11 5L6 9H2v6h4l5 4V5z"/>',
        '<path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>',
        '<path d="M19.07 4.93a10 10 0 0 1 0 14.14"/>'
    ],
    "star": [
        '<path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"/>'
    ],
    "star-filled": [
        '<path fill="currentColor" d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"/>'
    ],
    "shuffle": [
        '<path d="M16 3h5v5"/>',
        '<path d="M4 20L21 3"/>',
        '<path d="M21 16v5h-5"/>',
        '<path d="M15 15l6 6"/>',
        '<path d="M4 4l5 5"/>'
    ],
    "sync": [
        '<path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/>',
        '<path d="M3 3v5h5"/>',
        '<path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"/>',
        '<path d="M16 16h5v5"/>'
    ],
    "sun": [
        '<circle cx="12" cy="12" r="4"/>',
        '<path d="M12 2v2"/>',
        '<path d="M12 20v2"/>',
        '<path d="M4.93 4.93l1.41 1.41"/>',
        '<path d="M17.66 17.66l1.41 1.41"/>',
        '<path d="M2 12h2"/>',
        '<path d="M20 12h2"/>',
        '<path d="M6.34 17.66l-1.41 1.41"/>',
        '<path d="M19.07 4.93l-1.41 1.41"/>'
    ],
    "moon": [
        '<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/>'
    ],
    "check": [
        '<path d="M20 6L9 17l-5-5"/>'
    ],
    "flame": [
        '<path d="M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.07-2.14-.22-4.05 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.15.43-2.29 1-3a2.5 2.5 0 0 0 2.5 2.5z"/>'
    ],
    "chevron-right": [
        '<path d="M9 18l6-6-6-6"/>'
    ],
    "close": [
        '<path d="M18 6L6 18"/>',
        '<path d="M6 6l12 12"/>'
    ],
    "play": [
        '<path d="M5 3l14 9-14 9V3z"/>'
    ],
    "download": [
        '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>',
        '<path d="M7 10l5 5 5-5"/>',
        '<path d="M12 15V3"/>'
    ],
    "upload": [
        '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>',
        '<path d="M17 8l-5-5-5 5"/>',
        '<path d="M12 3v12"/>'
    ],
    "speaker-slow": [
        '<path d="M11 5L6 9H2v6h4l5 4V5z"/>',
        '<path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>'
    ],
    "sparkles": [
        '<path d="M12 3l1.9 5.8L20 11l-6.1 2.2L12 19l-1.9-5.8L4 11l6.1-2.2z"/>',
        '<path d="M5 3v4"/>',
        '<path d="M3 5h4"/>',
        '<path d="M19 17v4"/>',
        '<path d="M17 19h4"/>'
    ],
    "target": [
        '<circle cx="12" cy="12" r="9"/>',
        '<circle cx="12" cy="12" r="5"/>',
        '<path fill="currentColor" d="M12 12m-1.5 0a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0"/>'
    ],
    "undo": [
        '<path d="M3 7v6h6"/>',
        '<path d="M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13"/>'
    ],
    "quiz": [
        '<circle cx="12" cy="12" r="9"/>',
        '<path d="M9.1 9a3 3 0 0 1 5.8 1c0 2-3 2.5-3 4"/>',
        '<path fill="currentColor" d="M12 17.2m-0.9 0a0.9 0.9 0 1 0 1.8 0a0.9 0.9 0 1 0-1.8 0"/>'
    ],
    "chevron-down": [
        '<path d="M6 9l6 6 6-6"/>'
    ],
    "app-mark": [
        '<path fill="currentColor" d="M3 6.2Q12 7.4 21 6.2L21.3 8.2Q12 9.4 2.7 8.2Z"/>',
        '<path fill="currentColor" d="M11.1 7.8h1.8v2.7h-1.8z"/>',
        '<path fill="currentColor" d="M5.2 10.3h13.6a1 1 0 0 1 0 2H5.2a1 1 0 0 1 0-2z"/>',
        '<path fill="currentColor" d="M6.8 8.2h2.3l-.5 11.8a1 1 0 0 1-1 1h-.5a1 1 0 0 1-1-1z"/>',
        '<path fill="currentColor" d="M14.9 8.2h2.3l.7 11.8a1 1 0 0 1-1 1h-.5a1 1 0 0 1-1-1z"/>',
        '<path fill="currentColor" d="M12 16.2m-2.1 0a2.1 2.1 0 1 0 4.2 0a2.1 2.1 0 1 0-4.2 0"/>'
    ]
}


def write_ui_svgs():
    ICONS_DIR.mkdir(parents=True, exist_ok=True)
    for name, elements in UI_ICONS.items():
        inner = "\n  ".join(elements)
        svg = (
            '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" '
            'width="24" height="24" fill="none" stroke="currentColor" '
            'stroke-width="2" stroke-linecap="round" stroke-linejoin="round">\n'
            f"  {inner}\n"
            "</svg>\n"
        )
        (ICONS_DIR / f"{name}.svg").write_text(svg, encoding="utf-8", newline="\n")


def svg_elem_to_android_paths(elem: str) -> list[str]:
    import re
    paths = []
    if elem.startswith("<path "):
        d = re.search(r'd="([^"]+)"', elem).group(1)
        filled = 'fill="currentColor"' in elem
        if filled:
            paths.append(f'    <path android:fillColor="#FF000000" android:pathData="{d}" />')
        else:
            paths.append(
                '    <path\n'
                '        android:fillColor="#00000000"\n'
                '        android:strokeColor="#FF000000"\n'
                '        android:strokeWidth="2"\n'
                '        android:strokeLineCap="round"\n'
                '        android:strokeLineJoin="round"\n'
                f'        android:pathData="{d}" />'
            )
    elif elem.startswith("<circle "):
        cx = float(re.search(r'cx="([^"]+)"', elem).group(1))
        cy = float(re.search(r'cy="([^"]+)"', elem).group(1))
        r = float(re.search(r'r="([^"]+)"', elem).group(1))
        d = f"M{cx - r:g},{cy:g} a{r:g},{r:g} 0 1,0 {2*r:g},0 a{r:g},{r:g} 0 1,0 {-2*r:g},0"
        paths.append(
            '    <path\n'
            '        android:fillColor="#00000000"\n'
            '        android:strokeColor="#FF000000"\n'
            '        android:strokeWidth="2"\n'
            '        android:strokeLineCap="round"\n'
            '        android:strokeLineJoin="round"\n'
            f'        android:pathData="{d}" />'
        )
    elif elem.startswith("<rect "):
        x = float(re.search(r'x="([^"]+)"', elem).group(1))
        y = float(re.search(r'y="([^"]+)"', elem).group(1))
        w = float(re.search(r'width="([^"]+)"', elem).group(1))
        h = float(re.search(r'height="([^"]+)"', elem).group(1))
        rx_m = re.search(r'rx="([^"]+)"', elem)
        rx = float(rx_m.group(1)) if rx_m else 0.0
        if rx > 0:
            d = (
                f"M{x+rx:g},{y:g} L{x+w-rx:g},{y:g} "
                f"Q{x+w:g},{y:g} {x+w:g},{y+rx:g} L{x+w:g},{y+h-rx:g} "
                f"Q{x+w:g},{y+h:g} {x+w-rx:g},{y+h:g} L{x+rx:g},{y+h:g} "
                f"Q{x:g},{y+h:g} {x:g},{y+h-rx:g} L{x:g},{y+rx:g} "
                f"Q{x:g},{y:g} {x+rx:g},{y:g} Z"
            )
        else:
            d = f"M{x:g},{y:g} h{w:g} v{h:g} h{-w:g} z"
        paths.append(
            '    <path\n'
            '        android:fillColor="#00000000"\n'
            '        android:strokeColor="#FF000000"\n'
            '        android:strokeWidth="2"\n'
            '        android:strokeLineCap="round"\n'
            '        android:strokeLineJoin="round"\n'
            f'        android:pathData="{d}" />'
        )
    return paths


def write_android_vector_ui_icons():
    drawable_dir = ANDROID_RES_DIR / "drawable"
    drawable_dir.mkdir(parents=True, exist_ok=True)
    for name, elements in UI_ICONS.items():
        android_name = name.replace("-", "_")
        path_nodes = []
        for elem in elements:
            path_nodes.extend(svg_elem_to_android_paths(elem))
        xml = (
            '<?xml version="1.0" encoding="utf-8"?>\n'
            '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
            '    android:width="24dp"\n'
            '    android:height="24dp"\n'
            '    android:viewportWidth="24"\n'
            '    android:viewportHeight="24">\n'
            + "\n".join(path_nodes)
            + "\n</vector>\n"
        )
        (drawable_dir / f"ic_ui_{android_name}.xml").write_text(xml, encoding="utf-8", newline="\n")


def lerp_color(c1, c2, t):
    return tuple(int(c1[i] + (c2[i] - c1[i]) * t) for i in range(3)) + (255,)


def render_app_icon(size: int, round_mask: bool = False, rounded_rect: bool = True, tray: bool = False) -> Image.Image:
    """Render crisp supersampled App Icon (4x AA) matching shared-design/app-icon.svg."""
    ss = 4
    S = size * ss
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    if tray:
        # High-contrast tray emblem on deep indigo rounded badge
        pad = int(S * 0.06)
        draw.rounded_rectangle([pad, pad, S - pad, S - pad], radius=int(S * 0.22), fill=(55, 48, 163, 255))
        scale = S / 108.0
        # Bold Torii
        draw.polygon([
            (18 * scale, 26 * scale),
            (90 * scale, 26 * scale),
            (88 * scale, 37 * scale),
            (20 * scale, 37 * scale),
        ], fill=(255, 255, 255, 255))
        draw.rounded_rectangle(
            [26 * scale, 45 * scale, 82 * scale, 54 * scale],
            radius=3 * scale,
            fill=(224, 231, 255, 255),
        )
        draw.polygon([
            (32 * scale, 36 * scale),
            (42 * scale, 36 * scale),
            (40 * scale, 84 * scale),
            (30 * scale, 84 * scale),
        ], fill=(255, 255, 255, 255))
        draw.polygon([
            (66 * scale, 36 * scale),
            (76 * scale, 36 * scale),
            (78 * scale, 84 * scale),
            (68 * scale, 84 * scale),
        ], fill=(255, 255, 255, 255))
        cx, cy, r = 54 * scale, 69 * scale, 9 * scale
        draw.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(251, 113, 133, 255))
        return img.resize((size, size), Image.Resampling.LANCZOS)

    # Gradient background: #3730A3 -> #4F46E5 -> #6366F1 diagonal
    c_start = (55, 48, 163)
    c_mid = (79, 70, 229)
    c_end = (99, 102, 241)
    bg = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    px = bg.load()
    for y in range(S):
        for x in range(S):
            t = (x + y) / (2.0 * max(S - 1, 1))
            if t < 0.55:
                col = lerp_color(c_start, c_mid, t / 0.55)
            else:
                col = lerp_color(c_mid, c_end, (t - 0.55) / 0.45)
            px[x, y] = col

    # Apply shape mask (circle for round Android icon, rounded square for desktop/legacy)
    mask = Image.new("L", (S, S), 0)
    mdraw = ImageDraw.Draw(mask)
    if round_mask:
        mdraw.ellipse([0, 0, S - 1, S - 1], fill=255)
    elif rounded_rect:
        mdraw.rounded_rectangle([0, 0, S - 1, S - 1], radius=int(S * 22 / 108), fill=255)
    else:
        mdraw.rectangle([0, 0, S - 1, S - 1], fill=255)

    img = Image.composite(bg, img, mask)
    draw = ImageDraw.Draw(img)

    scale = S / 108.0

    # Subtle top sheen
    sheen = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    sdraw = ImageDraw.Draw(sheen)
    sdraw.rounded_rectangle(
        [16 * scale, 12 * scale, 92 * scale, 54 * scale],
        radius=8 * scale,
        fill=(255, 255, 255, 34),
    )
    sheen = Image.composite(sheen, Image.new("RGBA", (S, S), (0, 0, 0, 0)), mask)
    img = Image.alpha_composite(img, sheen)
    draw = ImageDraw.Draw(img)

    # Kasagi (curved top Torii lintel)
    kasagi_pts = []
    for i in range(25):
        t = i / 24.0
        x = (24 + 60 * t) * scale
        y = (33 + 2.5 * (4 * t * (1 - t))) * scale
        kasagi_pts.append((x, y))
    for i in range(24, -1, -1):
        t = i / 24.0
        x = (23 + 62 * t) * scale
        y = (39 + 2.5 * (4 * t * (1 - t))) * scale
        kasagi_pts.append((x, y))
    draw.polygon(kasagi_pts, fill=(255, 255, 255, 255))

    # Gakuzuka (center strut)
    draw.rounded_rectangle(
        [51.5 * scale, 38 * scale, 56.5 * scale, 48 * scale],
        radius=1.5 * scale,
        fill=(224, 231, 255, 255),
    )

    # Nuki (secondary beam)
    draw.rounded_rectangle(
        [30 * scale, 47 * scale, 78 * scale, 53 * scale],
        radius=2.5 * scale,
        fill=(224, 231, 255, 255),
    )

    # Left & Right Pillars
    draw.polygon([
        (36 * scale, 39 * scale),
        (43 * scale, 39 * scale),
        (41 * scale, 79 * scale),
        (34 * scale, 79 * scale),
    ], fill=(255, 255, 255, 255))
    draw.polygon([
        (65 * scale, 39 * scale),
        (72 * scale, 39 * scale),
        (74 * scale, 79 * scale),
        (67 * scale, 79 * scale),
    ], fill=(255, 255, 255, 255))

    # Sakura Coral accent dot
    cx, cy, r = 54 * scale, 64 * scale, 6.5 * scale
    draw.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(251, 113, 133, 255))
    r2 = 2.8 * scale
    draw.ellipse([cx - r2, cy - r2, cx + r2, cy + r2], fill=(255, 241, 242, 140))

    return img.resize((size, size), Image.Resampling.LANCZOS)


def _encode_png_rgba(width: int, height: int, rgba_bytes: bytes) -> bytes:
    """Minimal stdlib PNG encoder for RGBA byte arrays (no Pillow needed)."""
    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    stride = width * 4
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        raw.extend(rgba_bytes[y * stride:(y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")


def _write_ico_from_pngs(path: Path, png_frames: list[tuple[int, bytes]]) -> None:
    """Pack PNG-in-ICO frames cleanly (supported natively by Windows Vista+ and LoadImageW)."""
    count = len(png_frames)
    header = struct.pack("<HHH", 0, 1, count)
    offset = 6 + 16 * count
    entries = bytearray()
    payload = bytearray()
    for sz, png in png_frames:
        dim = 0 if sz >= 256 else sz
        entries.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(png), offset))
        payload.extend(png)
        offset += len(png)
    path.write_bytes(header + bytes(entries) + bytes(payload))


def _inside_rounded_rect(x: float, y: float, x0: float, y0: float, x1: float, y1: float, r: float) -> bool:
    if x < x0 or x > x1 or y < y0 or y > y1:
        return False
    cx = min(max(x, x0 + r), x1 - r)
    cy = min(max(y, y0 + r), y1 - r)
    dx = x - cx
    dy = y - cy
    return dx * dx + dy * dy <= r * r


def _render_app_icon_stdlib(size: int, round_mask: bool = False, rounded_rect: bool = True) -> bytes:
    """Pure-Python 2x-supersampled RGBA renderer matching shared-design/app-icon.svg."""
    ss = 2 if size >= 96 else 4
    S = size * ss
    c_start = (55, 48, 163)
    c_mid = (79, 70, 229)
    c_end = (99, 102, 241)
    scale = S / 108.0
    inv_scale = 108.0 / S
    buf = bytearray(S * S * 4)

    for py in range(S):
        vy = (py + 0.5) * inv_scale
        for px in range(S):
            vx = (px + 0.5) * inv_scale
            # Shape mask in 108x108 coordinates
            if round_mask:
                dx = vx - 54.0
                dy = vy - 54.0
                if dx * dx + dy * dy > 54.0 * 54.0:
                    continue
            elif rounded_rect:
                if not _inside_rounded_rect(vx, vy, 0.0, 0.0, 108.0, 108.0, 22.0):
                    continue

            t = (vx + vy) / 216.0
            if t < 0.55:
                u = t / 0.55
                r = c_start[0] + (c_mid[0] - c_start[0]) * u
                g = c_start[1] + (c_mid[1] - c_start[1]) * u
                b = c_start[2] + (c_mid[2] - c_start[2]) * u
            else:
                u = (t - 0.55) / 0.45
                r = c_mid[0] + (c_end[0] - c_mid[0]) * u
                g = c_mid[1] + (c_end[1] - c_mid[1]) * u
                b = c_mid[2] + (c_end[2] - c_mid[2]) * u

            # Subtle top sheen
            if _inside_rounded_rect(vx, vy, 16.0, 12.0, 92.0, 54.0, 8.0):
                alpha = 34.0 / 255.0
                r = r * (1.0 - alpha) + 255.0 * alpha
                g = g * (1.0 - alpha) + 255.0 * alpha
                b = b * (1.0 - alpha) + 255.0 * alpha

            # Kasagi (curved top lintel)
            tn = (vx - 23.0) / 62.0
            if 0.0 <= tn <= 1.0:
                curve = 2.5 * (4.0 * tn * (1.0 - tn))
                y_top = 33.0 + curve
                y_bot = 39.0 + curve
                if y_top <= vy <= y_bot and 23.5 <= vx <= 84.5:
                    r, g, b = 255.0, 255.0, 255.0

            # Gakuzuka (center strut)
            if _inside_rounded_rect(vx, vy, 51.5, 38.0, 56.5, 48.0, 1.5):
                r, g, b = 224.0, 231.0, 255.0

            # Nuki (secondary beam)
            if _inside_rounded_rect(vx, vy, 30.0, 47.0, 78.0, 53.0, 2.5):
                r, g, b = 224.0, 231.0, 255.0

            # Left & Right Pillars (slight inward taper)
            if 39.0 <= vy <= 79.0:
                f = (vy - 39.0) / 40.0
                if (36.0 - 2.0 * f) <= vx <= (43.0 - 2.0 * f):
                    r, g, b = 255.0, 255.0, 255.0
                elif (65.0 + 2.0 * f) <= vx <= (72.0 + 2.0 * f):
                    r, g, b = 255.0, 255.0, 255.0

            # Sakura Coral accent dot
            dx_c = vx - 54.0
            dy_c = vy - 64.0
            dist_sq = dx_c * dx_c + dy_c * dy_c
            if dist_sq <= 6.5 * 6.5:
                r, g, b = 251.0, 113.0, 133.0
                if dist_sq <= 2.8 * 2.8:
                    sa = 140.0 / 255.0
                    r = r * (1.0 - sa) + 255.0 * sa
                    g = g * (1.0 - sa) + 241.0 * sa
                    b = b * (1.0 - sa) + 242.0 * sa

            idx = (py * S + px) * 4
            buf[idx] = int(round(r))
            buf[idx + 1] = int(round(g))
            buf[idx + 2] = int(round(b))
            buf[idx + 3] = 255

    # Box-filter downsample S -> size (premultiplied alpha)
    out = bytearray(size * size * 4)
    ss_sq = ss * ss
    for y in range(size):
        for x in range(size):
            sr = sg = sb = sa = 0.0
            for oy in range(ss):
                row_off = (y * ss + oy) * S
                for ox in range(ss):
                    idx = (row_off + x * ss + ox) * 4
                    a = buf[idx + 3] / 255.0
                    sr += buf[idx] * a
                    sg += buf[idx + 1] * a
                    sb += buf[idx + 2] * a
                    sa += a
            avg_a = sa / ss_sq
            oi = (y * size + x) * 4
            if avg_a > 0.0:
                out[oi] = min(255, int(round(sr / sa)))
                out[oi + 1] = min(255, int(round(sg / sa)))
                out[oi + 2] = min(255, int(round(sb / sa)))
                out[oi + 3] = min(255, int(round(avg_a * 255.0)))
    return bytes(out)


def generate_pc_icons():
    PC_ICONS_DIR.mkdir(parents=True, exist_ok=True)
    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    if HAS_PIL:
        base_256 = render_app_icon(256, round_mask=False, rounded_rect=True)
        base_256.save(
            PC_ICONS_DIR / "icon.ico",
            format="ICO",
            sizes=[(s, s) for s in ico_sizes],
        )
    else:
        frames = [
            (s, _encode_png_rgba(s, s, _render_app_icon_stdlib(s, round_mask=False, rounded_rect=True)))
            for s in ico_sizes
        ]
        _write_ico_from_pngs(PC_ICONS_DIR / "icon.ico", frames)


def generate_android_icons():
    drawable_dir = ANDROID_RES_DIR / "drawable"
    anydpi_dir = ANDROID_RES_DIR / "mipmap-anydpi-v26"
    drawable_dir.mkdir(parents=True, exist_ok=True)
    anydpi_dir.mkdir(parents=True, exist_ok=True)

    # Adaptive icon XMLs
    adaptive_xml = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        '    <background android:drawable="@drawable/ic_launcher_background" />\n'
        '    <foreground android:drawable="@drawable/ic_launcher_foreground" />\n'
        '    <monochrome android:drawable="@drawable/ic_launcher_monochrome" />\n'
        '</adaptive-icon>\n'
    )
    (anydpi_dir / "ic_launcher.xml").write_text(adaptive_xml, encoding="utf-8")
    (anydpi_dir / "ic_launcher_round.xml").write_text(adaptive_xml, encoding="utf-8")

    # Background gradient layer (108dp)
    bg_xml = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
        '    xmlns:aapt="http://schemas.android.com/aapt"\n'
        '    android:width="108dp"\n'
        '    android:height="108dp"\n'
        '    android:viewportWidth="108"\n'
        '    android:viewportHeight="108">\n'
        '    <path android:pathData="M0,0h108v108h-108z">\n'
        '        <aapt:attr name="android:fillColor">\n'
        '            <gradient\n'
        '                android:startX="0"\n'
        '                android:startY="0"\n'
        '                android:endX="108"\n'
        '                android:endY="108"\n'
        '                android:type="linear">\n'
        '                <item android:offset="0.0" android:color="#FF3730A3" />\n'
        '                <item android:offset="0.55" android:color="#FF4F46E5" />\n'
        '                <item android:offset="1.0" android:color="#FF6366F1" />\n'
        '            </gradient>\n'
        '        </aapt:attr>\n'
        '    </path>\n'
        '</vector>\n'
    )
    (drawable_dir / "ic_launcher_background.xml").write_text(bg_xml, encoding="utf-8")

    # Foreground layer (Torii + Sakura dot safely inside 66x66dp center zone: x/y in 21..87)
    fg_xml = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
        '    android:width="108dp"\n'
        '    android:height="108dp"\n'
        '    android:viewportWidth="108"\n'
        '    android:viewportHeight="108">\n'
        '    <!-- Kasagi (Top Lintel) -->\n'
        '    <path\n'
        '        android:fillColor="#FFFFFFFF"\n'
        '        android:pathData="M24,33 Q54,37 84,33 L85,39 Q54,43 23,39 Z" />\n'
        '    <!-- Gakuzuka (Center Strut) -->\n'
        '    <path\n'
        '        android:fillColor="#FFE0E7FF"\n'
        '        android:pathData="M51.5,38 L56.5,38 L56.5,48 L51.5,48 Z" />\n'
        '    <!-- Nuki (Secondary Beam) -->\n'
        '    <path\n'
        '        android:fillColor="#FFE0E7FF"\n'
        '        android:pathData="M32,47 L76,47 Q78,47 78,49.5 L78,50.5 Q78,53 76,53 L32,53 Q30,53 30,50.5 L30,49.5 Q30,47 32,47 Z" />\n'
        '    <!-- Left Pillar -->\n'
        '    <path\n'
        '        android:fillColor="#FFFFFFFF"\n'
        '        android:pathData="M36,39 L43,39 L41,77 Q41,79 39,79 L36,79 Q34,79 34,77 Z" />\n'
        '    <!-- Right Pillar -->\n'
        '    <path\n'
        '        android:fillColor="#FFFFFFFF"\n'
        '        android:pathData="M65,39 L72,39 L74,77 Q74,79 72,79 L69,79 Q67,79 67,77 Z" />\n'
        '    <!-- Sakura Coral Accent Dot -->\n'
        '    <path\n'
        '        android:fillColor="#FFFB7185"\n'
        '        android:pathData="M54,64 m-6.5,0 a6.5,6.5 0 1,0 13,0 a6.5,6.5 0 1,0 -13,0" />\n'
        '</vector>\n'
    )
    (drawable_dir / "ic_launcher_foreground.xml").write_text(fg_xml, encoding="utf-8")

    # Monochrome layer for Android 13+ Themed Icons
    mono_xml = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
        '    android:width="108dp"\n'
        '    android:height="108dp"\n'
        '    android:viewportWidth="108"\n'
        '    android:viewportHeight="108">\n'
        '    <path\n'
        '        android:fillColor="#FF000000"\n'
        '        android:pathData="M24,33 Q54,37 84,33 L85,39 Q54,43 23,39 Z" />\n'
        '    <path\n'
        '        android:fillColor="#FF000000"\n'
        '        android:pathData="M32,47 L76,47 Q78,47 78,49.5 L78,50.5 Q78,53 76,53 L32,53 Q30,53 30,50.5 L30,49.5 Q30,47 32,47 Z" />\n'
        '    <path\n'
        '        android:fillColor="#FF000000"\n'
        '        android:pathData="M36,39 L43,39 L41,77 Q41,79 39,79 L36,79 Q34,79 34,77 Z" />\n'
        '    <path\n'
        '        android:fillColor="#FF000000"\n'
        '        android:pathData="M65,39 L72,39 L74,77 Q74,79 72,79 L69,79 Q67,79 67,77 Z" />\n'
        '    <path\n'
        '        android:fillColor="#FF000000"\n'
        '        android:pathData="M54,64 m-6.5,0 a6.5,6.5 0 1,0 13,0 a6.5,6.5 0 1,0 -13,0" />\n'
        '</vector>\n'
    )
    (drawable_dir / "ic_launcher_monochrome.xml").write_text(mono_xml, encoding="utf-8")

    # Fallback mipmap PNGs
    densities = {
        "mipmap-mdpi": 48,
        "mipmap-hdpi": 72,
        "mipmap-xhdpi": 96,
        "mipmap-xxhdpi": 144,
        "mipmap-xxxhdpi": 192,
    }
    for folder, px in densities.items():
        d = ANDROID_RES_DIR / folder
        d.mkdir(parents=True, exist_ok=True)
        if HAS_PIL:
            render_app_icon(px, round_mask=False, rounded_rect=True).save(d / "ic_launcher.png", format="PNG")
            render_app_icon(px, round_mask=True, rounded_rect=False).save(d / "ic_launcher_round.png", format="PNG")
        else:
            (d / "ic_launcher.png").write_bytes(
                _encode_png_rgba(px, px, _render_app_icon_stdlib(px, round_mask=False, rounded_rect=True))
            )
            (d / "ic_launcher_round.png").write_bytes(
                _encode_png_rgba(px, px, _render_app_icon_stdlib(px, round_mask=True, rounded_rect=False))
            )


def main():
    write_ui_svgs()
    write_android_vector_ui_icons()
    generate_pc_icons()
    generate_android_icons()
    print(f"Generated {len(UI_ICONS)} UI icons + PC & Android App Icons successfully.")


if __name__ == "__main__":
    main()
