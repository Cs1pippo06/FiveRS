"""Turns client benchmark runs into results and charts.

Each run is a text file with the lines that `/bench_client_lua`,
`/bench_client_js` and `/bench_client_rust` print in the F8 console. The
results keep the median of the runs for each operation:

    python benchmarks/client-chart.py results/NAME.json run1.txt run2.txt run3.txt

Without runs, the charts are drawn again from the results file. The charts
are results/NAME-light.svg and results/NAME-dark.svg.
"""

import json
import pathlib
import re
import statistics
import sys

# The rows, by section: (title, [(key, label)]).
SECTIONS = [
    ('A script', [('script', 'Interaction loop, 50 points')]),
    ('Script logic', [('sort', 'Sort 1000 numbers'), ('string', 'Build a string of 100 numbers')]),
    ('Native calls', [
        ('timer', 'GetGameTimer'),
        ('hash', 'GetHashKey, a string'),
        ('void', 'DisableControlAction, no result'),
        ('coords', 'GetEntityCoords, a vector'),
        ('ground', 'GetGroundZFor_3dCoord, out-param'),
        ('name', 'GetCurrentResourceName, a string back'),
        ('distance', 'GetDistanceBetweenCoords'),
    ]),
]
KEYS = [key for _, rows in SECTIONS for key, _ in rows]
# Rows where the generated Rust natives give the value without calling the
# game, with the same result: they are marked in the chart.
COMPUTED = {'timer', 'hash', 'name', 'distance'}
RUNTIMES = ['lua', 'js', 'rust']

THEMES = {
    'light': {
        'surface': '#ffffff', 'panel': '#f6f6f6', 'border': '#e7e7e7', 'text': '#191919',
        'muted': '#666666', 'track': '#efefef', 'lua': '#b0b0b0', 'js': '#257de0', 'rust': '#f47230',
        'up': 'rgba(244,114,48,0.16)', 'down': 'rgba(120,120,120,0.16)',
    },
    'dark': {
        'surface': '#191919', 'panel': '#222222', 'border': '#303030', 'text': '#efefef',
        'muted': '#9c9c9c', 'track': '#262626', 'lua': '#6b6b6b', 'js': '#338ced', 'rust': '#e76624',
        'up': 'rgba(231,102,36,0.22)', 'down': 'rgba(160,160,160,0.16)',
    },
}


def parse(path):
    text = pathlib.Path(path).read_text(encoding='utf-8', errors='replace')
    run = {}
    for runtime in RUNTIMES:
        found = re.findall(rf'bench-client {runtime}: (.*?) ns', text)
        if not found:
            raise SystemExit(f'{path}: no line of bench-client {runtime}')
        values = dict(re.findall(r'(\w+) (\d+)', found[-1]))
        run[runtime] = {key: int(values[key]) for key in KEYS}
    return run


def esc(text):
    return text.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')


def duration(ns):
    if ns >= 10000:
        return f'{ns / 1000:.0f} µs'
    if ns >= 1000:
        return f'{ns / 1000:.1f} µs'
    return f'{ns:.0f} ns'


def bar(x, y, w, h, color):
    r = min(h / 2, 4, w)
    if w <= r:
        return f'<rect x="{x:.1f}" y="{y:.1f}" width="{max(w, 2):.1f}" height="{h}" rx="1" fill="{color}"/>'
    return (f'<path d="M{x:.1f},{y:.1f} h{w - r:.1f} a{r},{r} 0 0 1 {r},{r} v{h - 2 * r} '
            f'a{r},{r} 0 0 1 {-r},{r} h{-(w - r):.1f} z" fill="{color}"/>')


def chart(results, theme):
    t = THEMES[theme]
    data = results['results']
    width, pad = 920, 32
    label_w, plot_w = 270, 380
    plot_x = pad + label_w
    pill_x = width - pad - 112
    bar_h, gap, row_h, section_h = 8, 3, 42, 40

    out = []
    y = pad
    out.append(f'<text x="{pad}" y="{y + 22}" font-size="24" font-weight="700" fill="{t["text"]}">'
               f'FiveRS on the game client (preview)</text>')
    out.append(f'<text x="{pad}" y="{y + 46}" font-size="13" fill="{t["muted"]}">'
               f'Time per call in the game, through the client bridge, lower is better. {esc(results["setup"])}.</text>')
    y += 70
    lx = plot_x
    for key, name in (('lua', 'Lua'), ('js', 'JS'), ('rust', 'Rust')):
        out.append(f'<rect x="{lx}" y="{y - 10}" width="12" height="12" rx="3" fill="{t[key]}"/>')
        out.append(f'<text x="{lx + 18}" y="{y + 0.5}" font-size="13" fill="{t["text"]}">{name}</text>')
        lx += 72
    out.append(f'<text x="{pill_x + 56}" y="{y + 0.5}" font-size="12" text-anchor="middle" fill="{t["muted"]}">'
               f'Rust vs Lua</text>')
    y += 10
    for title, rows in SECTIONS:
        y += section_h
        out.append(f'<text x="{pad}" y="{y - 10}" font-size="11" font-weight="700" letter-spacing="1.2" '
                   f'fill="{t["muted"]}">{esc(title.upper())}</text>')
        out.append(f'<line x1="{pad}" y1="{y - 4}" x2="{width - pad}" y2="{y - 4}" stroke="{t["border"]}"/>')
        for key, label in rows:
            values = data[key]
            top = max(values.values())
            group_h = len(RUNTIMES) * bar_h + (len(RUNTIMES) - 1) * gap
            by = y + (row_h - group_h) / 2
            out.append(f'<text x="{pad}" y="{by + group_h / 2 + 4.5:.1f}" font-size="13.5" fill="{t["text"]}">'
                       f'{esc(label)}{" *" if key in COMPUTED else ""}</text>')
            for j, runtime in enumerate(RUNTIMES):
                yy = by + j * (bar_h + gap)
                out.append(f'<rect x="{plot_x}" y="{yy:.1f}" width="{plot_w}" height="{bar_h}" rx="4" fill="{t["track"]}"/>')
                out.append(bar(plot_x, yy, values[runtime] / top * plot_w, bar_h, t[runtime]))
                weight = ' font-weight="600"' if runtime == 'rust' else ''
                color = t['text'] if runtime == 'rust' else t['muted']
                out.append(f'<text x="{plot_x + plot_w + 8}" y="{yy + bar_h - 0.5:.1f}" font-size="10.5"{weight} '
                           f'fill="{color}">{duration(values[runtime])}</text>')
            ratio = values['lua'] / values['rust']
            times = (lambda r: f'{r:.0f}×' if r >= 100 else f'{r:.1f}×')
            text = f'{times(ratio)} faster' if ratio >= 1.05 else (
                'level' if ratio > 0.95 else f'{times(1 / ratio)} slower')
            pill = t['up'] if ratio >= 1.05 else t['down']
            out.append(f'<rect x="{pill_x}" y="{by + group_h / 2 - 12:.1f}" width="112" height="24" rx="12" fill="{pill}"/>')
            out.append(f'<text x="{pill_x + 56}" y="{by + group_h / 2 + 4.5:.1f}" font-size="12.5" font-weight="600" '
                       f'text-anchor="middle" fill="{t["text"]}">{text}</text>')
            y += row_h
    y += 18
    out.append(f'<text x="{pad}" y="{y + 10}" font-size="11.5" fill="{t["muted"]}">'
               f'Each bar is scaled to the slower of its row. Run it in your game: see benchmarks/ in the repository.</text>')
    if any(key in COMPUTED for key in KEYS):
        y += 18
        out.append(f'<text x="{pad}" y="{y + 10}" font-size="11.5" fill="{t["muted"]}">'
                   f'* Rust gives the same value without calling the game: computed in the script, or asked once '
                   f'per frame or per resource.</text>')
    height = y + 10 + pad
    font = 'font-family="-apple-system, BlinkMacSystemFont, \'Segoe UI\', Helvetica, Arial, sans-serif"'
    head = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height:.0f}" '
        f'viewBox="0 0 {width} {height:.0f}" {font} role="img" '
        f'aria-label="FiveRS on the game client: time per call of Lua, JS and Rust">',
        f'<rect x="0.5" y="0.5" width="{width - 1}" height="{height - 1:.0f}" rx="14" fill="{t["surface"]}" '
        f'stroke="{t["border"]}"/>',
    ]
    return '\n'.join(head + out + ['</svg>']) + '\n'


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    target = pathlib.Path(sys.argv[1])
    if sys.argv[2:]:
        runs = [parse(path) for path in sys.argv[2:]]
        results = json.loads(target.read_text(encoding='utf-8')) if target.exists() else {}
        results.setdefault('setup', 'the median of the runs')
        results['runs'] = len(runs)
        results['results'] = {
            key: {rt: round(statistics.median(run[rt][key] for run in runs)) for rt in RUNTIMES}
            for key in KEYS
        }
        target.write_text(json.dumps(results, indent=2) + '\n', encoding='utf-8', newline='\n')
    results = json.loads(target.read_text(encoding='utf-8'))
    for theme in THEMES:
        path = target.with_name(f'{target.stem}-{theme}.svg')
        path.write_text(chart(results, theme), encoding='utf-8', newline='\n')
        print(f'wrote {path}')


if __name__ == '__main__':
    main()
