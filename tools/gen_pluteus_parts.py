#!/usr/bin/env python3
"""Generate src/pluteus_parts.rs from PluteusMaximusInk.svg (the labeled parts)."""
import re, sys

svg = open('demo/PluteusMaximusInk.svg').read()
items = re.findall(r'<(path|ellipse)\b([^>]*?)/?>', svg)

class Seg:  # kind: M,L,Q,C (cubic), H, V, Z
    def __init__(self, kind, pts): self.kind, self.pts = kind, pts

def parse_path(d):
    toks = re.findall(r'[MmLlCcHhVvZz]|-?[\d.]+(?:e-?\d+)?', d)
    x = y = sx = sy = 0.0
    cmd = None; i = 0
    segs = []
    def num():
        nonlocal i
        v = float(toks[i]); i += 1; return v
    def pair(rel):
        nonlocal x, y
        dx, dy = num(), num()
        p = (x+dx, y+dy) if rel else (dx, dy)
        return p
    while i < len(toks):
        t = toks[i]
        if t in 'MmLlCcHhVvZz':
            cmd = t; i += 1
        c = cmd; rel = c.islower()
        if c in 'Mm':
            p = pair(rel); x, y = p; sx, sy = x, y
            segs.append(Seg('M', [p]))
            while i < len(toks) and not re.match(r'[MmLlCcHhVvZz]', toks[i]):
                p = pair(rel); x, y = p; segs.append(Seg('L', [p]))
        elif c in 'Ll':
            while i < len(toks) and not re.match(r'[MmLlCcHhVvZz]', toks[i]):
                p = pair(rel); x, y = p; segs.append(Seg('L', [p]))
        elif c in 'Cc':
            while i < len(toks) and not re.match(r'[MmLlCcHhVvZz]', toks[i]):
                c1 = pair(rel); c2 = pair(rel); e = pair(rel)
                segs.append(Seg('C', [c1, c2, e])); x, y = e
        elif c in 'Hh':
            while i < len(toks) and not re.match(r'[MmLlCcHhVvZz]', toks[i]):
                v = num(); x = x + v if rel else v
                segs.append(Seg('L', [(x, y)]))
        elif c in 'Vv':
            while i < len(toks) and not re.match(r'[MmLlCcHhVvZz]', toks[i]):
                v = num(); y = y + v if rel else v
                segs.append(Seg('L', [(x, y)]))
        elif c in 'Zz':
            segs.append(Seg('Z', [])); x, y = sx, sy
        else:
            break
    return segs

def fmt(v):
    r = round(v, 2)
    if r == int(r): return f"{int(r)}.0"
    return f"{r:.2f}".rstrip('0').rstrip('.')

def color(hexstr, opacity=None):
    h = hexstr.lstrip('#')
    r, g, b = int(h[0:2],16), int(h[2:4],16), int(h[4:6],16)
    a = "1.0" if opacity is None else f"{float(opacity):.3f}"
    return f"Color::from_rgba8(0x{r:02x}, 0x{g:02x}, 0x{b:02x}, {a})"

def seg_rust(segs):
    lines = ["        b,".join([])]  # placeholder
    out = []
    first = True
    for s in segs:
        if s.kind == 'M':
            p = s.pts[0]
            out.append(f"b.move_to(Point::new({fmt(p[0])}, {fmt(p[1])}));")
        elif s.kind == 'L':
            p = s.pts[0]
            out.append(f"b.line_to(Point::new({fmt(p[0])}, {fmt(p[1])}));")
        elif s.kind == 'C':
            (a, b2), (c, dd), (e, f2) = s.pts
            out.append(f"b.bezier_curve_to(Point::new({fmt(a)}, {fmt(b2)}), Point::new({fmt(c)}, {fmt(dd)}), Point::new({fmt(e)}, {fmt(f2)}));")
        elif s.kind == 'Z':
            out.append("b.close();")
    return "\n".join(out)

def ellipse_rust(cx, cy, rx, ry):
    pts = []
    import math
    for k in range(40):
        th = 2*math.pi*k/40
        pts.append((cx + rx*math.cos(th), cy + ry*math.sin(th)))
    out = [f"b.move_to(Point::new({fmt(pts[0][0])}, {fmt(pts[0][1])}));"]
    for (px, py) in pts[1:]:
        out.append(f"b.line_to(Point::new({fmt(px)}, {fmt(py)}));")
    out.append("b.close();")
    return "\n".join(out)

def style_get(attrs, key, default=None):
    m = re.search(r'style="([^"]*)"', attrs)
    s = m.group(1) if m else ""
    mm = re.search(key + r'\s*:\s*([^;]+)', s)
    if mm: return mm.group(1).strip()
    am = re.search(r'\b' + key + r'="([^"]*)"', attrs)
    if am: return am.group(1).strip()
    return default

def label_of(attrs):
    m = re.search(r'inkscape:label="([^"]+)"', attrs)
    return m.group(1) if m else '?'

def rust_ident(label):
    return re.sub(r'[^A-Za-z0-9]', '', label.title())

# Build ordered list: original order with Toga moved after Body/chesthair (before table).
raw = []
for tag, attrs in items:
    raw.append((tag, attrs, label_of(attrs)))

def name_index(name):
    for k,(tag, attrs, lab) in enumerate(raw):
        if lab == name: return k
    return -1

i_toga = name_index('Toga'); i_table = name_index('table_writing_surface')
ordered = [r for r in raw if r[2] != 'Toga']
ordered.insert(ordered.index(raw[i_table]), raw[i_toga])

out = []
out.append("""//! Generated from demo/PluteusMaximusInk.svg — the labelled Pluteus Maximus
//! parts, each drawn in artwork coordinates (415x623).
//! Do not edit by hand; regenerate with the generator script.

use iced::widget::canvas::path::Path;
use iced::widget::canvas::{Fill, Stroke};
use iced::{Color, Point};

/// The individual artwork parts, in paint order (Toga drawn in front of Body,
/// behind the table), matching the web demo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
""")
for tag, attrs, lab in ordered:
    ident = rust_ident(lab)
    out.append(f"    {ident},")
out.append("""}

/// Draws `part` into the frame at artwork coordinates (415x623 space; the
/// caller applies any transform already).
pub fn draw_part(f: &mut iced::widget::canvas::Frame, part: Part) {
    match part {
""")

def emit_arm(fill, fill_opacity, stroke, sw, stroke_opacity, segs_fn, ellipse=False):
    lines = []
    fill = None if (fill is None or fill_opacity == '0' or fill.lower()=='none') else fill
    stroke = None if (stroke is None or stroke.lower()=='none') else stroke
    if not fill and not stroke: return lines
    lines.append("    let path = Path::new(|b| {")
    lines.extend("        " + l for l in segs_fn())
    lines.append("    });")
    if fill:
        lines.append(f"    f.fill(&path, Fill::from({color(fill, None)}));")
    if stroke:
        lines.append(f"    f.stroke(&path, Stroke::default().with_color({color(stroke, stroke_opacity)}).with_width({fmt(float(sw)*0.5)}));")
    return lines

for tag, attrs, lab in ordered:
    ident = rust_ident(lab)
    fill = style_get(attrs, 'fill')
    fill_op = style_get(attrs, 'fill-opacity', '1')
    stroke = style_get(attrs, 'stroke')
    stroke_op = style_get(attrs, 'stroke-opacity', '1')
    sw = style_get(attrs, 'stroke-width', '0')
    # brand corrections (same as the web demo)
    if lab == 'Toga': fill = '#5b8ce0'
    if lab == 'Body': fill = '#b07a38'
    out.append(f"        Part::{ident} => {{")
    if tag == 'ellipse':
        cx = float(re.search(r'cx="([^"]+)"', attrs).group(1))
        cy = float(re.search(r'cy="([^"]+)"', attrs).group(1))
        rx = float(re.search(r'rx="([^"]+)"', attrs).group(1))
        ry = float(re.search(r'ry="([^"]+)"', attrs).group(1))
        lines = emit_arm(fill, fill_op, stroke, sw, stroke_op,
                         lambda: [ellipse_rust(cx, cy, rx, ry)])
    else:
        d = re.search(r'\bd="([^"]+)"', attrs).group(1)
        segs = parse_path(d) if d else []
        lines = emit_arm(fill, fill_op, stroke, sw, stroke_op,
                         lambda s=segs: [seg_rust(s)])
    if not lines:
        out.append("            // (no visible strokes / fill)")
    else:
        out.extend(lines)
    out.append("        }")

out.append("    }\n}\n")
src = "\n".join(out)
open('src/pluteus_parts.rs', 'w').write(src)
print("generated pluteus_parts.rs:", len(src.splitlines()), "lines")
