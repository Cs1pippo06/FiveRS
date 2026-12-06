"""Turns benchmark runs into results and charts.

Each run is the bench-<variant>-<run>.json file that the oxbench resource
writes, for the variants js (the original oxmysql) and rust (this one). The
results keep the median of the runs for each workload:

    python oxmysql/bench/chart.py oxmysql/bench/results/NAME.json bench-js-1.json bench-rust-1.json ...

Without runs, the charts are drawn again from the results file:

    python oxmysql/bench/chart.py oxmysql/bench/results/NAME.json

The server measurements (CPU time, peak memory and the longest hitch of each
run) do not come from the resource: write them in the results file under
"server", as {"cpu_s": {"js": .., "rust": ..}, ...}, and they are kept.

The charts are NAME-light.svg and NAME-dark.svg next to the results file.
"""

import json
import pathlib
import statistics
import sys

VARIANTS = ['js', 'rust']
NAMES = {'js': 'oxmysql (JS)', 'rust': 'FiveRS oxmysql (Rust)'}

# Workloads drawn as time per 1,000 operations: (name in the runs, label).
QUERIES = [
    ('select by id', 'Select a row by id'),
    ('select by identifier', 'Select a row by identifier'),
    ('prepare by id', 'Prepared select by id'),
    ('scalar', 'Scalar'),
    ('named placeholders', 'Named placeholders'),
    ('insert concurrent', 'Insert'),
    ('update', 'Update'),
    ('transactions x5', 'Transaction of 5 queries'),
    ('batch prepare insert', 'Batch insert, prepared'),
    ('mixed 128 players', '128 players: load, save, log'),
]
# Workloads drawn as time per 10,000 rows.
ROWS = [
    ('large result 5000 rows', '5,000 rows, 20 times'),
    ('large result prepare', '5,000 rows prepared, 20 times'),
    ('full table 10000 rows', '10,000 rows, 10 at once'),
]
# One query at a time, from the sequential workload: (key, label).
LATENCY = [('p50', 'Median'), ('p99', '99th percentile')]
# The server, for the whole run: (key, label, unit).
SERVER = [
    ('cpu_s', 'CPU time of the server', 's'),
    ('memory_mb', 'Peak memory of the server', 'MB'),
    ('hitch_ms', 'Longest server hitch', 'ms'),
]

THEMES = {
    'light': {
        'surface': '#ffffff', 'panel': '#f6f6f6', 'border': '#e7e7e7', 'text': '#191919',
        'muted': '#666666', 'track': '#efefef', 'js': '#257de0', 'rust': '#f47230',
        'up': 'rgba(244,114,48,0.16)',
    },
    'dark': {
        'surface': '#191919', 'panel': '#222222', 'border': '#303030', 'text': '#efefef',
        'muted': '#9c9c9c', 'track': '#262626', 'js': '#338ced', 'rust': '#e76624',
        'up': 'rgba(231,102,36,0.22)',
    },
}


def esc(text):
    return text.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')


def number(value):
    if value < 1:
        return f'{value:.2f}'
    if value < 10:
        return f'{value:.1f}'
    return f'{value:,.0f}'


def bar(x, y, w, h, color):
    """A bar from x, square at the start and rounded at the end."""
    r = min(h / 2, 4, w)
    if w <= r:
        return f'<rect x="{x:.1f}" y="{y:.1f}" width="{max(w, 2):.1f}" height="{h}" rx="1" fill="{color}"/>'
    return (f'<path d="M{x:.1f},{y:.1f} h{w - r:.1f} a{r},{r} 0 0 1 {r},{r} v{h - 2 * r} '
            f'a{r},{r} 0 0 1 {-r},{r} h{-(w - r):.1f} z" fill="{color}"/>')


def median_of(runs, variant, name, pick):
    values = []
    for run in runs[variant]:
        for result in run['results']:
            if result['name'] == name:
                values.append(pick(result))
    if not values:
        raise SystemExit(f'no result for "{name}" in the {variant} runs')
    return statistics.median(values)


def collect(paths):
    runs = {variant: [] for variant in VARIANTS}
    for path in paths:
        run = json.loads(pathlib.Path(path).read_text(encoding='utf-8'))
        if run['variant'] not in runs:
            raise SystemExit(f'{path}: unknown variant {run["variant"]}')
        runs[run['variant']].append(run)
    for variant in VARIANTS:
        if not runs[variant]:
            raise SystemExit(f'no runs of {variant}')
    workloads = {}
    for name, _ in QUERIES + ROWS + [('sequential await', '')]:
        workloads[name] = {
            variant: {
                'ops_per_s': round(median_of(runs, variant, name, lambda r: r['opsPerSec']), 1),
                'max_tick_ms': round(median_of(runs, variant, name, lambda r: r['main']['maxGapMs']), 1),
            }
            for variant in VARIANTS
        }
    latency = {
        key: {variant: round(median_of(runs, variant, 'sequential await', lambda r: r['extra'][key]), 3)
              for variant in VARIANTS}
        for key in ('p50', 'p90', 'p99', 'max')
    }
    return {variant: len(runs[variant]) for variant in VARIANTS}, workloads, latency


def rows_of(results):
    """The rows of the chart by section: (title, unit text, [(label, js, rust, unit)])."""
    w = results['workloads']
    sections = [
        ('Queries', 'ms per 1,000 operations',
         [(label, 1e6 / w[name]['js']['ops_per_s'], 1e6 / w[name]['rust']['ops_per_s'], 'ms')
          for name, label in QUERIES]),
        ('Large results', 'ms per 10,000 rows',
         [(label, 1e7 / w[name]['js']['ops_per_s'], 1e7 / w[name]['rust']['ops_per_s'], 'ms')
          for name, label in ROWS]),
        ('One query at a time', 'ms from the call to the result',
         [(label, results['latency'][key]['js'], results['latency'][key]['rust'], 'ms')
          for key, label in LATENCY]),
    ]
    sections.append(('Server thread blocked by large results', 'longest tick, ms',
                     [(label, w[name]['js']['max_tick_ms'], w[name]['rust']['max_tick_ms'], 'ms')
                      for name, label in ROWS]))
    if 'server' in results:
        s = results['server']
        sections.append(('Server, for the whole run', 'lower is lighter',
                         [(label, s[key]['js'], s[key]['rust'], unit) for key, label, unit in SERVER]))
    return sections


def chart(results, theme):
    t = THEMES[theme]
    width, pad = 920, 32
    label_w, plot_w = 250, 390
    plot_x = pad + label_w
    pill_x = width - pad - 112
    bar_h, gap, row_h, section_h = 9, 3, 40, 40

    out = []
    y = pad
    out.append(f'<text x="{pad}" y="{y + 22}" font-size="24" font-weight="700" fill="{t["text"]}">'
               f'oxmysql in Rust: FiveRS oxmysql against the original</text>')
    out.append(f'<text x="{pad}" y="{y + 46}" font-size="13" fill="{t["muted"]}">'
               f'The same exports and the same results, under heavy load. Lower is better.</text>')
    out.append(f'<text x="{pad}" y="{y + 64}" font-size="13" fill="{t["muted"]}">'
               f'{esc(results["setup"])}.</text>')
    y += 90

    w = results['workloads']
    tiles = [
        (w['select by id']['rust']['ops_per_s'] / w['select by id']['js']['ops_per_s'],
         'more queries per second', 'selecting rows by id, 20,000 at once'),
        (results['latency']['p50']['js'] / results['latency']['p50']['rust'],
         'faster round trip', 'one query awaited at a time, median'),
    ]
    if 'server' in results:
        s = results['server']
        tiles.append((s['cpu_s']['js'] / s['cpu_s']['rust'], 'less CPU for the server',
                      f'{s["memory_mb"]["js"] / s["memory_mb"]["rust"]:.1f}× less memory'))
    tile_gap = 16
    tile_w = (width - 2 * pad - (len(tiles) - 1) * tile_gap) / len(tiles)
    for i, (ratio, title, detail) in enumerate(tiles):
        tx = pad + i * (tile_w + tile_gap)
        out.append(f'<rect x="{tx:.1f}" y="{y}" width="{tile_w:.1f}" height="96" rx="12" fill="{t["panel"]}"/>')
        out.append(f'<rect x="{tx:.1f}" y="{y + 20}" width="4" height="56" rx="2" fill="{t["rust"]}"/>')
        out.append(f'<text x="{tx + 22:.1f}" y="{y + 50}" font-size="38" font-weight="700" fill="{t["text"]}">'
                   f'{ratio:.1f}<tspan font-size="28" dx="1">×</tspan></text>')
        out.append(f'<text x="{tx + 22:.1f}" y="{y + 72}" font-size="14" font-weight="600" fill="{t["text"]}">'
                   f'{esc(title)}</text>')
        out.append(f'<text x="{tx + 22:.1f}" y="{y + 88}" font-size="12" fill="{t["muted"]}">{esc(detail)}</text>')
    y += 96 + 30

    lx = plot_x
    for key in VARIANTS:
        out.append(f'<rect x="{lx}" y="{y - 10}" width="12" height="12" rx="3" fill="{t[key]}"/>')
        out.append(f'<text x="{lx + 18}" y="{y + 0.5}" font-size="13" fill="{t["text"]}">{esc(NAMES[key])}</text>')
        lx += 150
    out.append(f'<text x="{pill_x + 56}" y="{y + 0.5}" font-size="12" text-anchor="middle" fill="{t["muted"]}">'
               f'Rust vs JS</text>')
    y += 10

    for title, unit_text, rows in rows_of(results):
        y += section_h
        out.append(f'<text x="{pad}" y="{y - 10}" font-size="11" font-weight="700" letter-spacing="1.2" '
                   f'fill="{t["muted"]}">{esc(title.upper())}<tspan font-weight="400" letter-spacing="0" '
                   f'dx="8">{esc(unit_text)}</tspan></text>')
        out.append(f'<line x1="{pad}" y1="{y - 4}" x2="{width - pad}" y2="{y - 4}" stroke="{t["border"]}"/>')
        for label, js, rust, unit in rows:
            top = max(js, rust)
            group_h = 2 * bar_h + gap
            by = y + (row_h - group_h) / 2
            out.append(f'<text x="{pad}" y="{by + group_h / 2 + 4.5:.1f}" font-size="13.5" fill="{t["text"]}">'
                       f'{esc(label)}</text>')
            for j, (key, value) in enumerate((('js', js), ('rust', rust))):
                yy = by + j * (bar_h + gap)
                out.append(f'<rect x="{plot_x}" y="{yy:.1f}" width="{plot_w}" height="{bar_h}" rx="4" fill="{t["track"]}"/>')
                out.append(bar(plot_x, yy, value / top * plot_w, bar_h, t[key]))
                weight = ' font-weight="600"' if key == 'rust' else ''
                color = t['text'] if key == 'rust' else t['muted']
                out.append(f'<text x="{plot_x + plot_w + 8}" y="{yy + bar_h - 0.5:.1f}" font-size="10.5"{weight} '
                           f'fill="{color}">{number(value)} {unit}</text>')
            ratio = js / rust
            if title.startswith('Server'):
                word = 'shorter' if unit == 'ms' else 'less'
            else:
                word = 'faster'
            out.append(f'<rect x="{pill_x}" y="{by + group_h / 2 - 12:.1f}" width="112" height="24" rx="12" fill="{t["up"]}"/>')
            out.append(f'<text x="{pill_x + 56}" y="{by + group_h / 2 + 4.5:.1f}" font-size="12.5" font-weight="600" '
                       f'text-anchor="middle" fill="{t["text"]}">{ratio:.1f}× {word}</text>')
            y += row_h
    y += 18
    out.append(f'<text x="{pad}" y="{y + 10}" font-size="11.5" fill="{t["muted"]}">'
               f'Each bar is scaled to the slower of its row. Run it on your server: see oxmysql/bench in the FiveRS repository.</text>')
    height = y + 10 + pad
    font = 'font-family="-apple-system, BlinkMacSystemFont, \'Segoe UI\', Helvetica, Arial, sans-serif"'
    head = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height:.0f}" '
        f'viewBox="0 0 {width} {height:.0f}" {font} role="img" '
        f'aria-label="oxmysql benchmark: the original JS oxmysql against FiveRS oxmysql in Rust">',
        f'<rect x="0.5" y="0.5" width="{width - 1}" height="{height - 1:.0f}" rx="14" fill="{t["surface"]}" '
        f'stroke="{t["border"]}"/>',
    ]
    return '\n'.join(head + out + ['</svg>']) + '\n'


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    target = pathlib.Path(sys.argv[1])
    if sys.argv[2:]:
        counts, workloads, latency = collect(sys.argv[2:])
        results = json.loads(target.read_text(encoding='utf-8')) if target.exists() else {}
        results.setdefault('setup', 'the median of the runs')
        results['runs'] = counts
        results['workloads'] = workloads
        results['latency'] = latency
        target.write_text(json.dumps(results, indent=2) + '\n', encoding='utf-8', newline='\n')
    results = json.loads(target.read_text(encoding='utf-8'))
    for theme in THEMES:
        path = target.with_name(f'{target.stem}-{theme}.svg')
        path.write_text(chart(results, theme), encoding='utf-8', newline='\n')
        print(f'wrote {path}')


if __name__ == '__main__':
    main()
