"""Turns benchmark runs into results and charts.

Each run is a server console log with the table that bench-lua prints. The
results keep the median of the runs for each operation and runtime:

    python benchmarks/chart.py results/NAME.json run1.log run2.log run3.log

Without logs, the charts are drawn again from the results file:

    python benchmarks/chart.py results/NAME.json

The charts are results/NAME-light.svg and results/NAME-dark.svg: the time
per operation of each runtime, by section, and how Rust compares with Lua.
"""

import json
import pathlib
import re
import statistics
import sys

# The rows of the table, in order: (step, label, unit).
ROWS = [
    ('native_timer', 'Native call (GetGameTimer)', 'ns'),
    ('native_hash', 'Native call (GetHashKey)', 'ns'),
    ('event_empty', 'Event, no arguments', 'ns'),
    ('event_payload', 'Event with a table', 'ns'),
    ('export_echo', 'Export call with a table', 'ns'),
    ('msgpack', 'msgpack encode + decode', 'ns'),
    ('json', 'JSON encode + decode', 'ns'),
    ('sort', 'Sort 1000 numbers', 'ns'),
    ('nearest', 'Nearest of 500 points', 'ns'),
    ('string', 'Build a string of 100 numbers', 'ns'),
    ('restart', 'Restart a resource', 'us'),
]
RUNTIMES = ['lua', 'js', 'rust']

THEMES = {
    'light': {
        'surface': '#ffffff', 'panel': '#f6f6f6', 'border': '#e7e7e7', 'text': '#191919',
        'muted': '#666666', 'track': '#efefef', 'lua': '#b0b0b0', 'js': '#257de0',
        'rust': '#f47230', 'up': 'rgba(244,114,48,0.16)', 'down': 'rgba(120,120,120,0.16)',
    },
    'dark': {
        'surface': '#191919', 'panel': '#222222', 'border': '#303030', 'text': '#efefef',
        'muted': '#9c9c9c', 'track': '#262626', 'lua': '#6b6b6b', 'js': '#338ced',
        'rust': '#e76624', 'up': 'rgba(231,102,36,0.22)', 'down': 'rgba(160,160,160,0.16)',
    },
}

# The sections of the chart: (title, steps).
SECTIONS = [
    ('Script logic', ['sort', 'nearest', 'string']),
    ('Events, exports and data', ['event_empty', 'event_payload', 'export_echo', 'msgpack', 'json']),
    ('Resources', ['restart']),
    ('Native calls', ['native_timer', 'native_hash']),
]

# The tiles at the top: (step, text under the number).
TILES = [
    ('nearest', 'faster script logic', 'nearest of 500 points'),
    ('event_empty', 'faster events', 'TriggerEvent, no arguments'),
    ('export_echo', 'faster exports', 'export call with a table'),
]


def parse_log(path):
    """The values of the table in a console log: {step: {runtime: value}}."""
    text = re.sub(r'\x1b\[[0-9;]*m', '', pathlib.Path(path).read_text(encoding='utf-8', errors='replace'))
    values = {}
    for step, label, unit in ROWS:
        pattern = re.escape(label) + r'\s+' + unit + r'\s+(\S+)\s+(\S+)\s+(\S+)'
        found = re.findall(pattern, text)
        if not found:
            raise SystemExit(f'{path}: no result for "{label}"')
        values[step] = {rt: int(v) for rt, v in zip(RUNTIMES, found[-1]) if v != '-'}
    return values


def esc(text):
    return text.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')


def ratio_text(ratio):
    if ratio >= 1:
        return f'{ratio:.1f}× faster'
    return f'{1 / ratio:.1f}× slower'


def duration(value, unit):
    """Milliseconds per 1000 operations, or per restart: both are value / 1000."""
    ms = value / 1000
    if ms < 10:
        return f'{ms:.2f} ms'
    if ms < 100:
        return f'{ms:.1f} ms'
    return f'{ms:.0f} ms'


def bar(x, y, w, h, color):
    """A bar from x, square at the start and rounded at the end."""
    r = min(h / 2, 4, w)
    if w <= r:
        return f'<rect x="{x:.1f}" y="{y:.1f}" width="{max(w, 2):.1f}" height="{h}" rx="1" fill="{color}"/>'
    return (f'<path d="M{x:.1f},{y:.1f} h{w - r:.1f} a{r},{r} 0 0 1 {r},{r} v{h - 2 * r} '
            f'a{r},{r} 0 0 1 {-r},{r} h{-(w - r):.1f} z" fill="{color}"/>')


def chart(results, theme):
    t = THEMES[theme]
    data, units = results['results'], results['units']
    labels = {step: label for step, label, _ in ROWS}
    width, pad = 920, 32
    label_w, plot_w = 230, 410
    plot_x = pad + label_w
    pill_x = width - pad - 120
    bar_h, gap, row_h, section_h = 8, 3, 46, 34

    out = []
    y = pad
    # Header.
    out.append(f'<text x="{pad}" y="{y + 22}" font-size="24" font-weight="700" fill="{t["text"]}">'
               f'FiveRS performance</text>')
    out.append(f'<text x="{pad}" y="{y + 46}" font-size="13" fill="{t["muted"]}">'
               f'Milliseconds per 1,000 operations on the same server, lower is better. {esc(results["setup"])}.</text>')
    y += 72
    # Tiles.
    tile_gap = 16
    tile_w = (width - 2 * pad - 2 * tile_gap) / 3
    for i, (step, title, detail) in enumerate(TILES):
        tx = pad + i * (tile_w + tile_gap)
        ratio = data[step]['lua'] / data[step]['rust']
        out.append(f'<rect x="{tx:.1f}" y="{y}" width="{tile_w:.1f}" height="96" rx="12" fill="{t["panel"]}"/>')
        out.append(f'<rect x="{tx:.1f}" y="{y + 20}" width="4" height="56" rx="2" fill="{t["rust"]}"/>')
        out.append(f'<text x="{tx + 22:.1f}" y="{y + 50}" font-size="38" font-weight="700" fill="{t["text"]}">'
                   f'{ratio:.1f}<tspan font-size="28" dx="1">×</tspan></text>')
        out.append(f'<text x="{tx + 22:.1f}" y="{y + 72}" font-size="14" font-weight="600" fill="{t["text"]}">'
                   f'{esc(title)} than Lua</text>')
        out.append(f'<text x="{tx + 22:.1f}" y="{y + 88}" font-size="12" fill="{t["muted"]}">{esc(detail)}</text>')
    y += 96 + 30
    # Legend.
    lx = plot_x
    for key, name in (('lua', 'Lua'), ('js', 'JS'), ('rust', 'Rust')):
        out.append(f'<rect x="{lx}" y="{y - 10}" width="12" height="12" rx="3" fill="{t[key]}"/>')
        out.append(f'<text x="{lx + 18}" y="{y + 0.5}" font-size="13" fill="{t["text"]}">{name}</text>')
        lx += 72
    out.append(f'<text x="{pill_x + 60}" y="{y + 0.5}" font-size="12" text-anchor="middle" fill="{t["muted"]}">'
               f'Rust vs Lua</text>')
    y += 14
    # Sections.
    for title, steps in SECTIONS:
        y += section_h
        out.append(f'<text x="{pad}" y="{y - 10}" font-size="11" font-weight="700" letter-spacing="1.2" '
                   f'fill="{t["muted"]}">{esc(title.upper())}</text>')
        out.append(f'<line x1="{pad}" y1="{y - 4}" x2="{width - pad}" y2="{y - 4}" stroke="{t["border"]}"/>')
        for step in steps:
            values, unit = data[step], units[step]
            top = max(values.values())
            group_h = 3 * bar_h + 2 * gap
            by = y + (row_h - group_h) / 2
            out.append(f'<text x="{pad}" y="{by + group_h / 2 + 4.5:.1f}" font-size="13.5" fill="{t["text"]}">'
                       f'{esc(labels[step])}</text>')
            for j, key in enumerate(RUNTIMES):
                yy = by + j * (bar_h + gap)
                w = values[key] / top * plot_w
                out.append(f'<rect x="{plot_x}" y="{yy:.1f}" width="{plot_w}" height="{bar_h}" rx="4" fill="{t["track"]}"/>')
                out.append(bar(plot_x, yy, w, bar_h, t[key]))
                weight = ' font-weight="600"' if key == 'rust' else ''
                color = t['text'] if key == 'rust' else t['muted']
                out.append(f'<text x="{plot_x + plot_w + 8}" y="{yy + bar_h - 0.5:.1f}" font-size="10.5"{weight} '
                           f'fill="{color}">{duration(values[key], unit)}</text>')
            ratio = values['lua'] / values['rust']
            pill = t['up'] if ratio >= 1 else t['down']
            out.append(f'<rect x="{pill_x}" y="{by + group_h / 2 - 12:.1f}" width="120" height="24" rx="12" fill="{pill}"/>')
            out.append(f'<text x="{pill_x + 60}" y="{by + group_h / 2 + 4.5:.1f}" font-size="12.5" font-weight="600" '
                       f'text-anchor="middle" fill="{t["text"]}">{ratio_text(ratio)}</text>')
            y += row_h
    y += 16
    out.append(f'<text x="{pad}" y="{y + 10}" font-size="11.5" fill="{t["muted"]}">'
               f'Restarts: milliseconds per restart. Each bar is scaled to the slowest runtime of its row. '
               f'Run them on your server: see benchmarks/ in the repository.</text>')
    height = y + 10 + pad
    font = 'font-family="-apple-system, BlinkMacSystemFont, \'Segoe UI\', Helvetica, Arial, sans-serif"'
    head = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height:.0f}" '
        f'viewBox="0 0 {width} {height:.0f}" {font} role="img" '
        f'aria-label="FiveRS performance: time per operation of Lua, JS and Rust on the same server">',
        f'<rect x="0.5" y="0.5" width="{width - 1}" height="{height - 1:.0f}" rx="14" fill="{t["surface"]}" '
        f'stroke="{t["border"]}"/>',
    ]
    return '\n'.join(head + out + ['</svg>']) + '\n'


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    target = pathlib.Path(sys.argv[1])
    logs = sys.argv[2:]
    if logs:
        runs = [parse_log(log) for log in logs]
        results = json.loads(target.read_text(encoding='utf-8')) if target.exists() else {}
        results.setdefault('setup', 'FiveRS, official FXServer build, the median of the runs')
        results['runs'] = len(runs)
        results['results'] = {
            step: {rt: round(statistics.median(run[step][rt] for run in runs)) for rt in RUNTIMES}
            for step, _, _ in ROWS
        }
        results['units'] = {step: unit for step, _, unit in ROWS}
        target.write_text(json.dumps(results, indent=2) + '\n', encoding='utf-8')
    results = json.loads(target.read_text(encoding='utf-8'))
    for theme in THEMES:
        path = target.with_name(f'{target.stem}-{theme}.svg')
        path.write_text(chart(results, theme), encoding='utf-8', newline='\n')
        print(f'wrote {path}')


if __name__ == '__main__':
    main()
