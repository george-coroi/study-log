"""Renders the Aero look's backgrounds: a summer sky over grassy hills (day) and deep water with light rays (night),
one pair per colour theme. Run from the repository root: python3 tools/aero_scene.py
Writes art/aero-<theme>-<day|night>.webp. Everything is drawn from noise, so the output is the same on every run."""
import numpy as np
from PIL import Image, ImageFilter

W, H = 1920, 1200
THEMES = {
    'night':  dict(s=('#1E7FD8', '#6FC2F5', '#D8F1FF'), h=('#A6E45E', '#48B03F', '#2C8A2E'), w=('#127A98', '#074A66', '#022231'), sun=(0.80, 0.13), warm='#FFF6DA'),
    'mint':   dict(s=('#138F86', '#5FD3BE', '#E0FAF0'), h=('#B5EA55', '#4FB43A', '#2E8A2A'), w=('#0F7A66', '#064A3E', '#02221C'), sun=(0.80, 0.13), warm='#F6FFE4'),
    'ember':  dict(s=('#D9602A', '#FFB45C', '#FFF0CC'), h=('#BFE35A', '#6DAA36', '#4A8A2A'), w=('#9A4A2C', '#4E2018', '#1A0A08'), sun=(0.70, 0.40), warm='#FFE7B0'),
    'sakura': dict(s=('#D9578F', '#FFB2D1', '#FFEEF6'), h=('#A9E07E', '#55AB5A', '#3A8A44'), w=('#8A2A62', '#4A1238', '#1C0614'), sun=(0.80, 0.13), warm='#FFF0F6'),
}

def rgb(h): h = h.lstrip('#'); return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], np.float32) / 255
def mix(a, b, t): t = np.asarray(t, np.float32)[..., None] if np.ndim(t) else t; return a * (1 - t) + b * t
def smooth(e0, e1, x): t = np.clip((x - e0) / (e1 - e0), 0, 1); return t * t * (3 - 2 * t)

def noise(rng, w, h, cell):
    gw, gh = w // cell + 3, h // cell + 3
    g = Image.fromarray(rng.random((gh, gw)).astype(np.float32), 'F').resize((gw * cell, gh * cell), Image.BICUBIC)
    ox, oy = rng.integers(0, cell), rng.integers(0, cell)
    return np.asarray(g, np.float32)[oy:oy + h, ox:ox + w]

def fbm(rng, w, h, cell, octaves, sx=1.0, sy=1.0, gain=0.5):
    iw, ih = max(8, int(w / sx)), max(8, int(h / sy))
    out, amp, tot = np.zeros((ih, iw), np.float32), 1.0, 0.0
    for i in range(octaves):
        c = max(2, int(cell / 2 ** i)); out += amp * noise(rng, iw, ih, c); tot += amp; amp *= gain
    out /= tot
    if (iw, ih) != (w, h): out = np.asarray(Image.fromarray(out, 'F').resize((w, h), Image.BICUBIC), np.float32)
    return out

def ridge(rng, cell, octaves, amp):
    return (fbm(rng, W, 4, cell, octaves)[1] - 0.5) * 2 * amp

def bubble(img, cx, cy, r, alpha, tint):
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    d = np.sqrt((xx - cx) ** 2 + (yy - cy) ** 2) / r
    inside = d < 1
    rim = np.exp(-((d - 0.94) / 0.05) ** 2) * inside
    body = (0.10 + 0.25 * d ** 4) * inside
    spec = np.exp(-(((xx - (cx - r * 0.38)) / (r * 0.22)) ** 2 + ((yy - (cy - r * 0.42)) / (r * 0.13)) ** 2))
    low = np.exp(-(((xx - (cx + r * 0.25)) / (r * 0.35)) ** 2 + ((yy - (cy + r * 0.55)) / (r * 0.12)) ** 2)) * 0.5
    a = np.clip((body + rim * 0.8 + spec * 0.9 + low * 0.4) * alpha, 0, 1)
    return mix(img, mix(tint, np.ones(3, np.float32), 0.6), a)

def day(name, t, seed):
    rng = np.random.default_rng(seed)
    s1, s2, s3 = map(rgb, t['s']); h1, h2, h3 = map(rgb, t['h']); warm = rgb(t['warm'])
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32); y, x = yy / H, xx / W
    # sky: deep overhead, paler toward the horizon, a warm bloom around the sun
    sky = mix(mix(s1, s2, smooth(0.0, 0.42, y)), s3, smooth(0.30, 0.66, y))
    sx, sy = t['sun']
    d = np.sqrt(((x - sx) * W / H) ** 2 + (y - sy) ** 2)
    sky = mix(sky, warm, np.clip(np.exp(-(d / 0.42) ** 2) * 0.55, 0, 1))
    sky = mix(sky, np.ones(3, np.float32), np.clip(np.exp(-(d / 0.11) ** 2) * 0.9 + np.exp(-(d / 0.03) ** 2), 0, 1))
    # high cirrus: long faint streaks
    ci = fbm(rng, W, H, 260, 6, sx=6, sy=1)
    sky = mix(sky, np.ones(3, np.float32), smooth(0.52, 0.8, ci) * smooth(0.55, 0.05, y) * 0.35)
    # cumulus: puffy noise in a band, flat-ish bases, lit from the sun side, blue-grey underneath
    D = fbm(rng, W, H, 340, 6, sx=1.5, sy=1.0, gain=0.47)
    band = np.exp(-((y - 0.27) / 0.2) ** 2) * smooth(0.52, 0.40, y)
    D = D * (0.62 + 0.62 * band)
    dens = smooth(0.545, 0.62, D)
    vx, vy = (sx - x), (sy - y); n = np.sqrt(vx ** 2 + vy ** 2) + 1e-6
    k = 10
    Ds = np.zeros_like(D)
    for dy in (-k, 0, k):
        for dx in (-k, 0, k):
            w8 = np.clip((dx * vx + dy * vy) / (n * k * 1.41), 0, 1)
            Ds += np.roll(D, (-dy, -dx), (0, 1)) * w8
    Ds /= np.maximum(1e-3, sum(np.clip((dx * vx + dy * vy) / (n * k * 1.41), 0, 1) for dy in (-k, 0, k) for dx in (-k, 0, k)))
    under = np.clip((D - np.roll(D, -14, 0)) * 7, -1, 1)   # density rising below: the cloud's shaded base
    light = np.clip(0.66 + (D - Ds) * 12 + under * 0.5 - smooth(0.6, 0.75, D) * 0.25 + (0.4 - y) * 0.5, 0, 1)
    shade = mix(s1 * 0.35 + s2 * 0.3 + 0.28, s3 * 0.85, 0.2)
    light = np.asarray(Image.fromarray((light * 255).astype(np.uint8), 'L').filter(ImageFilter.GaussianBlur(1.6)), np.float32) / 255
    cloud = mix(shade, np.ones(3, np.float32), light)
    cloud = mix(cloud, warm, np.clip(np.exp(-(d / 0.35) ** 2) * 0.35 * light, 0, 1))
    img = mix(sky, cloud, dens * 0.96)
    # far hills: hazy, blue with distance
    haze = mix(s3, s2, 0.25)
    far = 0.60 + ridge(rng, 700, 6, 0.035) + 0.02 * np.sin(x[0] * 5.0 + 1.3)
    m_far = smooth(-0.002, 0.002, y - far[None, :])
    far_col = mix(mix(h3, s2, 0.55), haze, 0.45)
    far_tex = fbm(rng, W, H, 90, 5)
    img = mix(img, far_col * (0.92 + 0.12 * far_tex[..., None]), m_far * 0.95)
    # two rolling green hills; light from the sun side, cloud shadows drifting over, grass texture, a glow on the crest
    blades = fbm(rng, W, H, 18, 3, sx=0.35, sy=3.0)
    speck = fbm(rng, W, H, 3, 2)
    patches = fbm(rng, W, H, 420, 4)
    def hill(img, top, col_top, col_low, depth):
        m = smooth(-0.0015, 0.0015, y - top[None, :])
        below = np.clip((y - top[None, :]) / depth, 0, 1)
        slope = np.gradient(top)[None, :] * W
        lit = np.clip(0.55 - slope * (1.0 if sx > 0.5 else -1.0) * 1.2, 0.15, 1)
        col = mix(col_top, col_low, smooth(0, 1, below) ** 0.8)
        col = col * (0.82 + 0.3 * lit[..., None])
        col = col * (0.86 + 0.22 * smooth(0.3, 0.7, patches)[..., None])
        col = col * (0.9 + 0.16 * blades[..., None] + 0.06 * speck[..., None])
        crest = np.exp(-((y - top[None, :]) / 0.010) ** 2) * m
        col = mix(col, mix(h1, np.ones(3, np.float32), 0.45), crest * 0.55)
        sheen = np.exp(-((below - 0.12) / 0.10) ** 2) * 0.22
        col = mix(col, mix(h1, warm, 0.4), sheen)
        return mix(img, col, m)
    mid = 0.70 + ridge(rng, 900, 5, 0.02) - 0.06 * np.exp(-((x[0] - 0.25) / 0.28) ** 2)
    img = hill(img, mid, mix(h2, s3, 0.18), h3, 0.35)
    front = 0.83 + ridge(rng, 800, 5, 0.012) - 0.11 * np.exp(-((x[0] - 0.78) / 0.32) ** 2) + 0.04 * x[0]
    img = hill(img, front, h1, h2 * 0.8, 0.22)
    # atmosphere: a whisper of haze on the horizon, then bubbles and a faint lens flare
    img = mix(img, s3, np.exp(-((y - 0.62) / 0.05) ** 2) * 0.25)
    for (bx, by, br, ba) in [(0.10, 0.30, 70, 0.55), (0.17, 0.20, 34, 0.5), (0.06, 0.45, 22, 0.45), (0.93, 0.52, 48, 0.4), (0.62, 0.08, 26, 0.35)]:
        img = bubble(img, bx * W, by * H, br, ba, s2)
    for f, r, a in [(0.35, 60, 0.10), (0.6, 28, 0.12), (1.25, 90, 0.06)]:
        fx, fy = sx + (0.5 - sx) * f * 2, sy + (0.55 - sy) * f * 2
        dd = np.sqrt((xx - fx * W) ** 2 + (yy - fy * H) ** 2) / r
        img = mix(img, mix(warm, s2, 0.5), np.clip((dd < 1) * (0.4 + 0.6 * dd ** 6) * a, 0, 1))
    if name == 'sakura':
        for _ in range(26):
            px, py, ps = rng.random() * W, rng.random() * H * 0.9, 5 + rng.random() * 9
            ang = rng.random() * np.pi
            u = ((xx - px) * np.cos(ang) + (yy - py) * np.sin(ang)) / ps
            v = (-(xx - px) * np.sin(ang) + (yy - py) * np.cos(ang)) / (ps * 0.6)
            img = mix(img, rgb('#FFD6E8'), np.clip(1 - (u ** 2 + v ** 2), 0, 1) ** 0.5 * 0.85)
    return img

def night(name, t, seed):
    rng = np.random.default_rng(seed)
    w1, w2, w3 = map(rgb, t['w']); s2 = rgb(t['s'][1])
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32); y, x = yy / H, xx / W
    img = mix(mix(w1 * 1.15, w2, smooth(0.0, 0.45, y)), w3, smooth(0.35, 1.0, y))
    # light from the surface: a bright glow overhead, rays fanning down through the water
    ox, oy = 0.58, -0.35
    ang = np.arctan2(x - ox, (y - oy) * H / W)
    r1 = fbm(rng, 4096, 4, 40, 5)[1]
    ri = np.interp((ang + 1.2) / 2.4 * 4095, np.arange(4096), r1)
    rays = smooth(0.48, 0.78, ri) * smooth(1.05, 0.05, y) * np.exp(-((x - 0.55) / 0.55) ** 2)
    img = mix(img, mix(s2, np.ones(3, np.float32), 0.4), rays * 0.32)
    img = mix(img, mix(w1, np.ones(3, np.float32), 0.6), np.clip(np.exp(-(((x - 0.58) / 0.45) ** 2 + (y / 0.18) ** 2)) * 0.5, 0, 1))
    # caustics near the surface: bright net-like lines
    a = fbm(rng, W, H, 260, 3); b = fbm(rng, W, H, 260, 3)
    ca = (1 - np.abs(np.sin((a * 5 + b * 2) * np.pi))) ** 18 + (1 - np.abs(np.sin((b * 5 - a * 2) * np.pi))) ** 18
    ca = np.asarray(Image.fromarray((np.clip(ca, 0, 1) * 255).astype(np.uint8), 'L').filter(ImageFilter.GaussianBlur(1.2)), np.float32) / 255
    img = mix(img, mix(s2, np.ones(3, np.float32), 0.5), np.clip(ca * smooth(0.26, 0.0, y) * 0.28, 0, 1))
    # the sea floor: soft dunes, lit faintly by caustics
    floor = 0.86 + ridge(rng, 700, 5, 0.035) - 0.05 * np.exp(-((x[0] - 0.3) / 0.25) ** 2)
    m = smooth(-0.002, 0.002, y - floor[None, :])
    sand = mix(mix(w2, rgb('#C9B98F'), 0.18), w3, smooth(0, 0.12, y - floor[None, :]))
    sand = sand * (0.85 + 0.25 * fbm(rng, W, H, 40, 4, sx=0.5, sy=2)[..., None])
    sand = mix(sand, mix(w1, np.ones(3, np.float32), 0.3), np.clip(ca * 0.18, 0, 1))
    img = mix(img, sand, m)
    # kelp: tall swaying strands on the left and right edges
    for kx, kh, ph in [(0.04, 0.55, 0.0), (0.075, 0.42, 1.3), (0.94, 0.5, 2.1), (0.965, 0.36, 0.6)]:
        top = 1 - kh
        cx_ = kx + 0.018 * np.sin(y * 9 + ph) * smooth(1, top, y)
        width = 0.011 * (0.5 + 0.5 * smooth(top, 1, y)) * (0.8 + 0.2 * np.sin(y * 60 + ph))
        km = smooth(width, width * 0.5, np.abs(x - cx_)) * smooth(top - 0.01, top + 0.04, y)
        edge = smooth(width * 0.5, width * 0.2, np.abs(x - cx_ - width * 0.35))
        kelp = mix(mix(w3, rgb('#2F7A4A'), 0.55), mix(w1, rgb('#7FD08A'), 0.4), edge * 0.5)
        img = mix(img, kelp, km * 0.92)
    # marine snow and bubbles
    for _ in range(260):
        px, py = int(rng.random() * W), int(rng.random() * H)
        r = 1 + int(rng.random() * 2)
        img[max(0, py - r):py + r, max(0, px - r):px + r] = mix(img[max(0, py - r):py + r, max(0, px - r):px + r], np.ones(3, np.float32), 0.25 + rng.random() * 0.3)
    for i in range(16):
        bx = 0.12 + 0.03 * np.sin(i * 1.7) + 0.01 * i * 0.2
        img = bubble(img, bx * W, (0.85 - i * 0.05) * H, 8 + (i % 4) * 6, 0.65, s2)
    for (bx, by, br) in [(0.9, 0.3, 40), (0.86, 0.4, 22), (0.93, 0.22, 16)]:
        img = bubble(img, bx * W, by * H, br, 0.6, s2)
    return img

def finish(img, seed, dark):
    rng = np.random.default_rng(seed)
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    v = 1 - 0.18 * (((xx / W - 0.5) ** 2 + (yy / H - 0.5) ** 2) * 2.2)
    img = img * v[..., None]
    img = img + (rng.random((H, W, 1)).astype(np.float32) - 0.5) * (0.035 if dark else 0.025)
    return Image.fromarray((np.clip(img, 0, 1) * 255 + 0.5).astype(np.uint8), 'RGB')

if __name__ == '__main__':
    import os, sys
    os.makedirs('art', exist_ok=True)
    only = sys.argv[1:] or list(THEMES)
    for i, name in enumerate(THEMES):
        if name not in only: continue
        t = THEMES[name]
        finish(day(name, t, 11 + i), 101 + i, False).save(f'art/aero-{name}-day.webp', quality=82, method=6)
        finish(night(name, t, 31 + i), 201 + i, True).save(f'art/aero-{name}-night.webp', quality=80, method=6)
        print(name, 'done')
